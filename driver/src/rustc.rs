//! The binary as rustc, run by cargo as rustc's wrapper.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use rustc_driver::Callbacks;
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
/// The caller's wrapper when the driver takes `RUSTC_WRAPPER` for a synthetic root.
pub(crate) const CACHE: &str = "RUST2_DRIVER_CACHE";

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
}

impl Invocation {
	/// Recognize either wrapping protocol, or a direct compiler call marked by the CLI.
	pub fn detect(args: &[String]) -> Option<Self> {
		// A build script can start another driver CLI while it inherits this one's marker.
		if let Some(exe) = env::var_os(RUSTC).map(PathBuf::from)
			&& env::current_exe().is_ok_and(|current| same_path(&exe, &current))
		{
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

	/// Run the driver. `prepare` can inspect the expanded compiler arguments and change the
	/// original ones for any invocation. `job` only runs when Cargo passed a compiler to wrap.
	pub fn run(
		self,
		tool: &str,
		mut args: Vec<String>,
		prepare: impl FnOnce(&[String], &mut Vec<String>) -> Result<(), String>,
		job: impl FnOnce(&[String], &mut Vec<String>) -> Result<Option<Job>, String>,
	) -> ExitCode {
		if !matches!(self, Self::Direct) {
			args.remove(1);
		}
		let early = EarlyDiagCtxt::new(ErrorOutputType::default());
		let expanded = expand(&early, &args);
		rustc_driver::init_rustc_env_logger(&early);
		rustc_driver::install_ice_hook(BUG_REPORT_URL, |_| ());
		let selected = match self {
			Self::Direct => None,
			_ => job(&expanded, &mut args).unwrap_or_else(|err| early.early_fatal(format!("{tool}: {err}"))),
		};
		if let Err(err) = prepare(&expanded, &mut args) {
			early.early_fatal(format!("{tool}: {err}"));
		}
		if selected.is_none()
			&& expanded[1..] != ["-vV"]
			&& let Self::Workspace { compiler, exe } = self
			&& let Some(cache) = ["RUSTC_WRAPPER", CACHE]
				.into_iter()
				.filter_map(env::var_os)
				.find(|path| !path.is_empty() && !same_path(Path::new(path), &exe))
		{
			return match Command::new(&cache).arg(compiler).args(&args[1..]).status() {
				Ok(status) => ExitCode::from(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1)),
				Err(err) => early.early_fatal(format!("{tool}: running {}: {err}", Path::new(&cache).display())),
			};
		}
		compile(&args, selected)
	}
}

fn same_path(path: &Path, exe: &Path) -> bool {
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
	Invocation::Wrapper.run(tool, args, |_, _| Ok(()), job)
}

fn expand(early: &EarlyDiagCtxt, args: &[String]) -> Vec<String> {
	// The job reads `@path` argfiles' arguments as rustc does: cargo passes them in one once
	// they overflow a command line, as many `-L`s do on Windows. rustc still gets cargo's
	// own, since it reads an argfile once, and an argument inside one starting with `@` is
	// no other file.
	[&args[..1], &rustc_driver::args::arg_expand_all(early, &args[1..])].concat()
}

fn compile(args: &[String], job: Option<Job>) -> ExitCode {
	rustc_driver::catch_with_exit_code(|| match job {
		Some(mut job) => {
			rustc_driver::compiler_entrypoint(args, job.as_mut());
			// Tell the CLI its library was compiled with the job.
			if let Some(ran) = std::env::var_os(RAN) {
				let _ = std::fs::write(ran, "");
			}
		}
		None => rustc_driver::compiler_entrypoint(args, &mut Plain),
	})
}

/// The file the wrapper creates once it has run a job, so the CLI knows cargo compiled
/// the configured library at all.
pub(crate) const RAN: &str = "RUST2_DRIVER_RAN";

/// Compiles a crate as rustc would.
struct Plain;

impl Callbacks for Plain {}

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
