//! The binary as rustc: plain for every crate but the configured one, which it also
//! translates once rustc has checked it.

use std::path::PathBuf;
use std::process::ExitCode;

use rust2_driver::rustc::Invocation;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::Compiler;
use rustc_middle::ty::TyCtxt;

use crate::config::{self, Config};
use crate::{check, cli, lower, program};

/// The wrapped rustc's path, which names the commit its std's prebuilt files remap to.
pub(crate) static RUSTC: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Run as rustc, with `args` as cargo passed them: the wrapped rustc's path first, unless a
/// cache the driver handed a crate runs it.
pub(crate) fn run(invocation: Invocation, args: Vec<String>) -> ExitCode {
	if let Invocation::Wrapper = invocation
		&& let Some(rustc) = args.get(1)
	{
		let _ = RUSTC.set(rustc.clone());
	}
	invocation.run("rust2-ts", args, |args, added| {
		// The CLI's, which names it for every compile, so a wrapped call builds none.
		let sysroot = (rust2_driver::launch::sysroot::given(cli::TARGET)?)
			.map(|dir| dir.into_os_string().into_string())
			.transpose()
			.map_err(|dir| format!("the sysroot {} is not UTF-8", dir.display()))?;
		// Cargo's query of the compiler, whose answer it hashes into every unit's fingerprint
		// and `-C metadata`: the sysroot is part of what compiles them, so a target
		// directory keeps what it checks against each sysroot apart.
		if args[1..] == ["-vV"]
			&& let Some(sysroot) = &sysroot
		{
			println!("rust2-ts-sysroot: {sysroot}");
		}
		// The target's crates only: build scripts and proc macros run on the host, with its std.
		if args.windows(2).any(|w| w[0] == "--target" && w[1] == cli::TARGET)
			&& let Some(sysroot) = sysroot
		{
			added.extend(["--sysroot".into(), sysroot]);
		}
		added.extend(remap()?);
		Ok(Translate::for_args(args)?.map(|job| Box::new(job) as rust2_driver::rustc::Job))
	})
}

/// The flag that names the workspace's paths as rustc reads its members': relative to its
/// root, so `file!()` and the census read as they would there, for a crate checked through a
/// browser root. Only for a crate in that workspace, or else for the generated files of one
/// whose `OUT_DIR` is in it, such as under the default target directory: in cargo's rustflags,
/// or naming the workspace for a crate outside it, it would key every crate a cache serves to
/// the workspace's directory, where a target directory's path, which a cache such as
/// vango-shim names relative to the target directory, keys none.
fn remap() -> Result<Option<String>, String> {
	let workspace = match std::env::var_os(config::env::WORKSPACE) {
		Some(dir) if !dir.is_empty() => PathBuf::from(dir),
		_ => return Ok(None),
	};
	let inside = |var: &str| {
		std::env::var_os(var)
			.map(PathBuf::from)
			.filter(|dir| dir.starts_with(&workspace))
	};
	let utf8 = |path: &std::path::Path| {
		path.to_str()
			.map(str::to_owned)
			.ok_or_else(|| format!("{} is not UTF-8", path.display()))
	};
	if inside("CARGO_MANIFEST_DIR").is_some() {
		return Ok(Some(format!("--remap-path-prefix={}/=", utf8(&workspace)?)));
	}
	let Some(out) = inside("OUT_DIR") else {
		return Ok(None);
	};
	let rel = out.strip_prefix(&workspace).expect("a directory in the workspace");
	Ok(Some(format!("--remap-path-prefix={}={}", utf8(&out)?, utf8(rel)?)))
}

/// Compiles the configured crate, translating it after analysis.
struct Translate {
	config: Config,
	output: Output,
}

/// What the job writes.
enum Output {
	/// The translation, into this directory.
	Dir(PathBuf),
	/// A census of the crate, to this file, instead of a translation.
	Census(PathBuf),
}

impl Translate {
	/// The job for this rustc invocation, if it compiles the configured library.
	fn for_args(args: &[String]) -> Result<Option<Self>, String> {
		let Some(path) = std::env::var_os(config::env::CONFIG) else {
			return Ok(None);
		};
		let config = Config::load(path.as_ref())?;
		if !rust2_driver::rustc::compiles_lib(args, &config.package) {
			return Ok(None);
		}
		let output = match (
			std::env::var_os(config::env::OUT),
			std::env::var_os(config::env::CENSUS),
		) {
			(Some(out), None) => Output::Dir(out.into()),
			(None, Some(census)) => Output::Census(census.into()),
			_ => {
				return Err(format!(
					"exactly one of {} and {} must be set",
					config::env::OUT,
					config::env::CENSUS
				));
			}
		};
		Ok(Some(Self { config, output }))
	}
}

impl Callbacks for Translate {
	fn config(&mut self, config: &mut rustc_interface::interface::Config) {
		// rustc prints a crate through any dependency that re-exports its root, such as
		// bytemuck's `pub use ::core as __core` naming core's items `bytemuck::core::...`;
		// without a crate root in the map, every crate prints by its own name.
		config.override_queries = Some(|_, providers| {
			providers.queries.visible_parent_map = |tcx, ()| {
				let map = (rustc_interface::DEFAULT_QUERY_PROVIDERS.queries.visible_parent_map)(tcx, ());
				map.into_items()
					.filter(|(child, _)| child.as_crate_root().is_none())
					.into()
			};
		});
	}

	fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		if tcx.dcx().has_errors().is_some() {
			return Compilation::Stop;
		}
		// Only a program rustc accepts is translated.
		let written = match &self.output {
			Output::Dir(out) => match lower::translate(tcx, &self.config) {
				Some(program) if tcx.dcx().has_errors().is_none() => program
					.write(out)
					.map(|written| check::typecheck(tcx, &program, out, &written)),
				_ => Ok(()),
			},
			Output::Census(path) => match lower::census(tcx, &self.config) {
				Some(census) => program::write_file(path, &census.render(&self.config.package, &self.config.roots)),
				None => Ok(()),
			},
		};
		if let Err(err) = written {
			tcx.dcx().err(format!("rust2-ts: {err}"));
		}
		match tcx.dcx().has_errors() {
			None => Compilation::Continue,
			Some(_) => Compilation::Stop,
		}
	}
}
