//! The binary as rustc, run by cargo as rustc's wrapper.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use rustc_ast as ast;
use rustc_driver::{Callbacks, Compilation};
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_session::EarlyDiagCtxt;
use rustc_session::config::ErrorOutputType;

const BUG_REPORT_URL: &str = "https://github.com/kixel-ai/rust2/issues/new";

/// Whether cargo ran this binary as its wrapper, which it does with the rustc it would
/// have run as the first argument.
pub fn wrapped(args: &[String]) -> bool {
	args.get(1).map(Path::new).and_then(Path::file_stem) == Some("rustc".as_ref())
}

/// The callbacks for one rustc invocation.
pub type Job = Box<dyn Callbacks + Send>;

/// The file stem of the shim [`crate::cargo::Wrap::Workspace`] names cargo's rustc: rustc
/// alone, linked to no driver's own code, so its bytes, which a compiler cache keys every
/// crate by, change only with this front end or its nightly.
pub const SHIM: &str = "rust2-rustc";

/// The rustc a build script's compiler probe runs instead of the shim's nightly, as a driver
/// whose output another rustc builds names it, absolute or as cargo found it.
pub const PROBE_RUSTC: &str = "RUST2_DRIVER_PROBE_RUSTC";
/// The rustflags that driver adds after the consumer's, which a probe runs without, separated
/// by `0x1f` as cargo's `CARGO_ENCODED_RUSTFLAGS` are.
pub const PROBE_ADDED: &str = "RUST2_DRIVER_PROBE_ADDED";

/// How Cargo called this driver as rustc.
pub enum Invocation {
	/// Cargo passed the ordinary rustc to wrap.
	Wrapper,
	/// Cargo passed the [`SHIM`] as the compiler to wrap, which a cache must receive unchanged.
	Workspace {
		/// Cargo's spelling of the shim.
		compiler: String,
	},
}

impl Invocation {
	/// Recognize either wrapping protocol by the compiler Cargo passed to wrap.
	pub fn detect(args: &[String]) -> Option<Self> {
		let compiler = args.get(1)?;
		match Path::new(compiler).file_stem()?.to_str()? {
			"rustc" => Some(Self::Wrapper),
			SHIM => Some(Self::Workspace {
				compiler: compiler.clone(),
			}),
			_ => None,
		}
	}

	/// Run the driver, selecting a job only when Cargo passed a compiler to wrap.
	pub fn run(
		self,
		tool: &str,
		mut args: Vec<String>,
		job: impl FnOnce(&[String], &mut Vec<String>) -> Result<Option<Job>, String>,
	) -> ExitCode {
		let early = EarlyDiagCtxt::new(ErrorOutputType::default());
		rustc_driver::init_rustc_env_logger(&early);
		rustc_driver::install_ice_hook(BUG_REPORT_URL, |_| ());
		args.remove(1);
		// The job reads Cargo's argfiles as rustc does. Keep the originals for rustc,
		// since an argument inside an argfile starting with `@` names no other file.
		let expanded = [&args[..1], &rustc_driver::args::arg_expand_all(&early, &args[1..])].concat();
		let selected = job(&expanded, &mut args).unwrap_or_else(|err| early.early_fatal(format!("{tool}: {err}")));
		// mbx probes the compiler's identity with -vV. Answer that probe without reentering mbx.
		if selected.is_none()
			&& expanded[1..] != ["-vV"]
			&& let Self::Workspace { compiler } = self
			&& let Some(cache) = env::var_os("RUSTC_WRAPPER").filter(|path| !path.is_empty() && !is_current_exe(path))
		{
			return match Command::new(&cache).arg(compiler).args(&args[1..]).status() {
				Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
				Err(err) => early.early_fatal(format!("{tool}: running {}: {err}", Path::new(&cache).display())),
			};
		}
		compile(&args, selected)
	}
}

fn is_current_exe(path: &std::ffi::OsStr) -> bool {
	let canonical = |path: &Path| std::fs::canonicalize(path).ok();
	env::current_exe().is_ok_and(|exe| canonical(Path::new(path)).is_some_and(|path| Some(path) == canonical(&exe)))
}

/// rustc's `args` without the last run of them that is [`PROBE_ADDED`]'s rustflags: what they
/// were before the driver added its own after the consumer's.
pub fn without_added(args: &[String]) -> Result<Vec<String>, String> {
	let added = env::var(PROBE_ADDED).map_err(|_| format!("{PROBE_ADDED} is unset or not UTF-8"))?;
	let added: Vec<&str> = added.split('\x1f').filter(|flag| !flag.is_empty()).collect();
	Ok(without(args, &added))
}

fn without(args: &[String], added: &[&str]) -> Vec<String> {
	let at = (!added.is_empty())
		.then(|| args.windows(added.len()).rposition(|run| run == added))
		.flatten();
	match at {
		Some(at) => [&args[..at], &args[at + added.len()..]].concat(),
		None => args.to_vec(),
	}
}

/// Run as the [`SHIM`], with `args` as cargo passed them to rustc: a build script's probe on
/// [`PROBE_RUSTC`] when a driver names one, and otherwise rustc itself.
pub fn shim(args: &[String]) -> ExitCode {
	if let Some(code) = probe(&args[1..]) {
		return code;
	}
	let early = EarlyDiagCtxt::new(ErrorOutputType::default());
	rustc_driver::init_rustc_env_logger(&early);
	rustc_driver::install_ice_hook(BUG_REPORT_URL, |_| ());
	compile(args, None)
}

/// Run a build script's probe of the compiler, as `rustversion` and `autocfg` make, with
/// rustc's `args`, on [`PROBE_RUSTC`], the rustc the driver's output builds with, rather than
/// this nightly, without the driver's [`PROBE_ADDED`] rustflags, as that build would; `None`
/// outside a build script or without one named. Cargo sets `CARGO_CFG_*` for build scripts
/// alone, and the CLI runs cargo without them.
pub fn probe(args: &[String]) -> Option<ExitCode> {
	env::var_os("CARGO_CFG_TARGET_ARCH")?;
	let rustc = env::var_os(PROBE_RUSTC)?;
	let args = match without_added(args) {
		Ok(args) => args,
		Err(err) => {
			eprintln!("rust2: {err}");
			return Some(ExitCode::FAILURE);
		}
	};
	Some(match Command::new(&rustc).args(&args).status() {
		Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
		Err(err) => {
			eprintln!("rust2: running {}: {err}", Path::new(&rustc).display());
			ExitCode::FAILURE
		}
	})
}

/// Run as rustc, with `args` as cargo passed them. `job` picks the callbacks from
/// rustc's own arguments, with their argfiles read, and may add arguments to the second
/// list, or returns `None` to compile the crate as rustc would; its error ends the run
/// before rustc starts, prefixed with `tool`.
pub fn run(
	tool: &str,
	args: Vec<String>,
	job: impl FnOnce(&[String], &mut Vec<String>) -> Result<Option<Job>, String>,
) -> ExitCode {
	Invocation::Wrapper.run(tool, args, job)
}

fn compile(args: &[String], job: Option<Job>) -> ExitCode {
	let ran = job.is_some().then(|| std::env::var_os(RAN)).flatten();
	let mut fresh = Fresh { job, stale: None };
	let code = rustc_driver::catch_with_exit_code(|| {
		rustc_driver::compiler_entrypoint(args, &mut fresh);
		// Tell the CLI its library was compiled with the job, unless the compile that
		// replaces this stopped one does.
		if let Some(ran) = ran
			&& fresh.stale.is_none()
		{
			let _ = std::fs::write(ran, "");
		}
	});
	match fresh.stale {
		Some(saved) => crate::metadata::recompile(&saved),
		None => code,
	}
}

/// The file the wrapper creates once it has run a job, so the CLI knows cargo compiled
/// the configured library at all.
pub(crate) const RAN: &str = "RUST2_DRIVER_RAN";

/// Compiles a crate with a job's callbacks, or as rustc would without one, short of
/// reusing metadata that names stale sources.
struct Fresh {
	job: Option<Job>,
	/// The last session's metadata, which this session stopped short of reusing.
	stale: Option<PathBuf>,
}

impl Callbacks for Fresh {
	fn config(&mut self, config: &mut Config) {
		if let Some(job) = &mut self.job {
			job.config(config);
		}
	}

	fn after_crate_root_parsing(&mut self, compiler: &Compiler, krate: &mut ast::Crate) -> Compilation {
		match &mut self.job {
			Some(job) => job.after_crate_root_parsing(compiler, krate),
			None => Compilation::Continue,
		}
	}

	fn after_expansion<'tcx>(&mut self, compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		match &mut self.job {
			Some(job) => job.after_expansion(compiler, tcx),
			None => Compilation::Continue,
		}
	}

	fn after_analysis<'tcx>(&mut self, compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
		self.stale = crate::metadata::stale(tcx);
		match (&self.stale, &mut self.job) {
			(Some(_), _) => Compilation::Stop,
			(None, Some(job)) => job.after_analysis(compiler, tcx),
			(None, None) => Compilation::Continue,
		}
	}
}

/// Whether rustc's `args` compile the library of the cargo package `package`, not its
/// tests. Cargo names the package being compiled in `CARGO_PKG_NAME`, whatever its
/// library target is called.
pub fn compiles_lib(args: &[String], package: &str) -> bool {
	let ours = std::env::var("CARGO_PKG_NAME").is_ok_and(|name| name == package);
	let lib = args
		.windows(2)
		.any(|w| w[0] == "--crate-type" && matches!(w[1].as_str(), "lib" | "rlib"));
	ours && lib && !args.iter().any(|a| a == "--test")
}

#[cfg(test)]
mod test;
