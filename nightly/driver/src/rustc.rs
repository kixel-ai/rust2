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

/// The compiler path that marks calls from a workspace check.
pub(crate) const RUSTC: &str = "RUST2_DRIVER_RUSTC";

/// The cache [`crate::cargo::Wrap::All`] found in `RUSTC_WRAPPER` before it took that
/// variable for the driver.
pub(crate) const CACHE: &str = "RUST2_DRIVER_CACHE";

/// The driver path that marks a compile the driver handed to the cache in `RUSTC_WRAPPER`,
/// which the cache runs with the driver as its compiler.
const FORWARDED: &str = "RUST2_DRIVER_FORWARDED";

/// How Cargo called this driver as rustc.
pub enum Invocation {
	/// Cargo passed the ordinary rustc to wrap.
	Wrapper,
	/// Cargo passed this executable as the compiler to wrap, with a distinct path spelling.
	Workspace {
		/// Cargo's spelling of the compiler, which the cache must receive unchanged.
		compiler: String,
		/// The driver's spelling of its own path.
		exe: PathBuf,
	},
	/// Cargo or its cache called this executable as rustc, with only compiler arguments.
	Direct,
	/// The cache the driver handed a compile to ran it as a wrapper again, with the compiler
	/// to wrap: it compiles the crate itself, rather than hand it back without end.
	Reentered,
}

impl Invocation {
	/// Recognize either wrapping protocol, or a direct compiler call marked by the CLI or by
	/// a compile the driver handed to its cache.
	pub fn detect(args: &[String]) -> Option<Self> {
		// The CLI marks its calls with its launcher's path, which cargo runs.
		let current = crate::launch::exe().ok();
		let marked = |var: &str| {
			env::var_os(var)
				.map(PathBuf::from)
				.filter(|exe| current.as_deref().is_some_and(|current| same_path(exe, current)))
		};
		if let Some(exe) = marked(FORWARDED) {
			let wraps = wrapped(args) || args.get(1).is_some_and(|arg| same_path(Path::new(arg), &exe));
			return Some(if wraps { Self::Reentered } else { Self::Direct });
		}
		// A build script can start another driver CLI while it inherits this one's marker.
		if let Some(exe) = marked(RUSTC) {
			return Some(match args.get(1) {
				Some(compiler) if same_path(Path::new(compiler), &exe) => Self::Workspace {
					compiler: compiler.clone(),
					exe,
				},
				_ => Self::Direct,
			});
		}
		wrapped(args).then_some(Self::Wrapper)
	}

	/// Run the driver, selecting a job only when Cargo passed a compiler to wrap. A crate
	/// with no job goes to the cache in `RUSTC_WRAPPER`, or the one
	/// [`crate::cargo::Wrap::All`] kept from it, unless that is this driver, with the driver
	/// as its compiler and the job's added arguments: a cache such as mbx's or vango-shim's
	/// defers every compile to the wrapper it found, and serves only those the wrapper
	/// hands back.
	pub fn run(
		self,
		tool: &str,
		args: Vec<String>,
		job: impl FnOnce(&[String], &mut Vec<String>) -> Result<Option<Job>, String>,
	) -> ExitCode {
		self.compile(tool, args, job, true)
	}

	fn compile(
		self,
		tool: &str,
		mut args: Vec<String>,
		job: impl FnOnce(&[String], &mut Vec<String>) -> Result<Option<Job>, String>,
		forward: bool,
	) -> ExitCode {
		let early = EarlyDiagCtxt::new(ErrorOutputType::default());
		rustc_driver::init_rustc_env_logger(&early);
		rustc_driver::install_ice_hook(BUG_REPORT_URL, |_| ());
		let (compiler, exe) = match self {
			Self::Direct => return compile(&args, None),
			Self::Reentered => {
				args.remove(1);
				return compile(&args, None);
			}
			Self::Workspace { compiler, exe } => (compiler, exe),
			Self::Wrapper => {
				let exe = crate::launch::exe()
					.unwrap_or_else(|err| early.early_fatal(format!("{tool}: finding this executable: {err}")));
				(exe.to_string_lossy().into_owned(), exe)
			}
		};
		args.remove(1);
		// The job reads Cargo's argfiles as rustc does. Keep the originals for rustc,
		// since an argument inside an argfile starting with `@` names no other file.
		let expanded = [&args[..1], &rustc_driver::args::arg_expand_all(&early, &args[1..])].concat();
		let selected = job(&expanded, &mut args).unwrap_or_else(|err| early.early_fatal(format!("{tool}: {err}")));
		// mbx probes the compiler's identity with -vV. Answer that probe without reentering mbx.
		if forward
			&& selected.is_none()
			&& expanded[1..] != ["-vV"]
			&& let Some(cache) = ["RUSTC_WRAPPER", CACHE]
				.into_iter()
				.filter_map(env::var_os)
				.find(|path| !path.is_empty() && !same_path(Path::new(path), &exe))
		{
			let status = Command::new(&cache)
				.arg(compiler)
				.args(&args[1..])
				.env(FORWARDED, &exe)
				.status();
			return match status {
				Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
				Err(err) => early.early_fatal(format!("{tool}: running {}: {err}", Path::new(&cache).display())),
			};
		}
		compile(&args, selected)
	}
}

pub(crate) fn same_path(path: &Path, exe: &Path) -> bool {
	path == exe
		|| (path.is_absolute()
			&& std::fs::canonicalize(path).is_ok_and(|path| std::fs::canonicalize(exe).is_ok_and(|exe| path == exe)))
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
	// Its callers start their CLI on a call that names no rustc to wrap, as a compile handed
	// to the cache would, so they keep every compile.
	Invocation::Wrapper.compile(tool, args, job, false)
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
