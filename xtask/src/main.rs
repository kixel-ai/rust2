//! The repository's recipes, which the root justfile builds into target/xtask and runs.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus};

mod bench;
mod cut;
mod driver;
mod ffi;
mod mise;
mod moq;
mod project;
mod toolchain;
mod ts;

#[cfg(test)]
mod test;

use project::{PROJECTS, Project};
use toolchain::{Repo, Toolchain};

const USAGE: &str = "\
usage: just <project> <recipe> [args...] | just fix | just xtask manifests | just xtask --help

Run through the root justfile, which builds xtask apart from cargo and runs it from the
checkout's root, passing the caller's directory as RUST2_INVOCATION_DIR.

projects:
  release   rust2-release, on the stable workspace
  vango     vango, vango-cache, vango-exec, vango-graph, vango-shim, and vangod, on the stable workspace
  driver    the driver front end, rust2-lite, rust2-pure and rust2-cancel, on nightly/'s workspace
  ffi       stable bindings exporter and fixtures, with a nightly compiler helper
  ts        TypeScript driver and fixtures, on nightly

recipes:
  check             clippy, then lint
  lint              rustfmt and project checks
  test [ARGS...]    cargo nextest, clippy enforced from the same compile; ARGS go to nextest
  fix               clippy's and rustfmt's fixes
  cancel [ARGS...]  (driver only) sweep tests for cancellation failures
  pure [ARGS...]    (driver only) check reachable host calls with rust2-pure
  lite [ARGS...]    (driver only) build rust2-lite and run it from the caller's directory

  run [ARGS...]     (ts, ffi) run the driver from its project directory
  moq [CHECKOUT]    (ts) translate moq-net and type-check it
  census [CHECKOUT] (ts) write translation reports
  bench [CHECKOUT] [--route NAME=DIR] (ts) run the benchmark
  flate             (ts) build zlib-rs's WASM module
  moq-pin           (ffi, ts) check out the project's pin
  standin [CHECKOUT] [web]  (ffi) generate the moq facade
  moq-write [CHECKOUT]      (ffi) export the native facade
  moq-c [CHECKOUT]          (ffi) build and run its C caller
  moq-c --check-surface     (ffi) run the C caller and check surfaces at the pin
  surface [--check]         (ffi) write or check binding surfaces
  moq-api TARGET [CHECKOUT] (ffi) stage an API to merge into the native export
  moq [CHECKOUT]            (ffi) run all native callers
  moq-cpp, moq-swift, moq-node [CHECKOUT]  run one native binding
  census [CHECKOUT]         (ffi) write export reports
  shapes, protocol, corpus, corpus-update, browsers, sanitize, android  run nightly fixtures
  transcripts DIR           write binding checks relative to the caller
  macros                    update the C macro list
  bench, bench-build, bench-run, bench-android, self-profile, caller-size, count  see bench/ffi

bench build|ffi|generation|ts [args...]    run a benchmark suite
mise --check|--fix: check or regenerate the Windows tools and refresh their lock on --fix
cut [--dry-run] [SHA]: promote a main commit into release (default origin/main), or print the PR
standin-web-package [OUT]: package the web facade for npm
fix (no project): the repository's formatters, then every project's fix
manifests (no project): vango lint over every workspace's manifests, the check `fix` repairs";

/// A failure, or a command's own exit status to pass on.
#[derive(Debug)]
pub enum Error {
	Message(String),
	Failed { command: String, code: Option<i32> },
}

impl Error {
	pub fn msg(message: String) -> Self {
		Self::Message(message)
	}
}

impl From<std::io::Error> for Error {
	fn from(err: std::io::Error) -> Self {
		Self::msg(err.to_string())
	}
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Message(message) => f.write_str(message),
			Self::Failed {
				command,
				code: Some(code),
			} => write!(f, "{command} exited with {code}"),
			Self::Failed { command, code: None } => write!(f, "{command} was killed by a signal"),
		}
	}
}

pub type Result<T> = std::result::Result<T, Error>;

/// What the arguments ask for.
#[derive(Debug, PartialEq, Eq)]
enum Task<'a> {
	Help,
	Fix,
	Manifests,
	Mise(mise::Mode),
	Cut(cut::Cut),
	Bench(Vec<OsString>),
	Check(&'a Project),
	Lint(&'a Project),
	Test(&'a Project, Vec<OsString>),
	ProjectFix(&'a Project),
	Driver(&'static str, &'static str, Vec<OsString>),
	Ffi(ffi::Task),
	Ts(ts::Task),
	Package(PathBuf),
}

fn parse(args: Vec<OsString>) -> Result<Task<'static>> {
	let mut args = args.into_iter();
	let Some(first) = args.next() else {
		return Err(Error::msg(USAGE.to_owned()));
	};
	let first = first
		.to_str()
		.ok_or_else(|| Error::msg(format!("unknown command {first:?}\n\n{USAGE}")))?;
	if matches!(first, "-h" | "--help" | "help") {
		return Ok(Task::Help);
	}
	let rest = args.collect::<Vec<_>>();
	let none = |task: Task<'static>| {
		if rest.is_empty() {
			Ok(task)
		} else {
			Err(Error::msg(format!("`{first}` takes no arguments, given {rest:?}")))
		}
	};
	if first == "bench" {
		return Ok(Task::Bench(rest));
	}
	if first == "mise" {
		return match rest.as_slice() {
			[arg] if arg == "--check" => Ok(Task::Mise(mise::Mode::Check)),
			[arg] if arg == "--fix" => Ok(Task::Mise(mise::Mode::Fix)),
			_ => Err(Error::msg("usage: just xtask mise --check|--fix".into())),
		};
	}
	if first == "cut" {
		if matches!(rest.as_slice(), [arg] if arg == "--help" || arg == "-h") {
			return Ok(Task::Help);
		}
		return cut::parse(rest).map(Task::Cut);
	}
	if first == "fix" {
		return none(Task::Fix);
	}
	if first == "manifests" {
		return none(Task::Manifests);
	}
	if first == "standin-web-package" {
		return match rest.as_slice() {
			[] => Ok(Task::Package("ffi/.work/standin-web".into())),
			[out] if !out.is_empty() => Ok(Task::Package(out.into())),
			_ => Err(Error::msg(format!("expected an output directory, given {rest:?}"))),
		};
	}
	let project = PROJECTS
		.iter()
		.find(|project| project.name == first)
		.ok_or_else(|| Error::msg(format!("unknown command `{first}`\n\n{USAGE}")))?;
	let mut rest = rest.into_iter();
	let Some(recipe) = rest.next() else {
		return Err(Error::msg(format!("`{first}` needs a recipe\n\n{USAGE}")));
	};
	let rest = rest.collect::<Vec<_>>();
	let none = |task: Task<'static>| {
		if rest.is_empty() {
			Ok(task)
		} else {
			Err(Error::msg(format!(
				"`{first} {}` takes no arguments, given {rest:?}",
				recipe.to_string_lossy()
			)))
		}
	};
	match recipe.to_str() {
		Some("check") => none(Task::Check(project)),
		Some("lint") => none(Task::Lint(project)),
		Some("fix") => none(Task::ProjectFix(project)),
		Some("test") => Ok(Task::Test(project, rest)),
		Some("pure") if project.name == "driver" => Ok(Task::Driver("rust2-pure", "rust2-pure", rest)),
		Some("lite") if project.name == "driver" => Ok(Task::Driver("rust2-lite", "rust2-lite", rest)),
		Some("cancel") if project.name == "driver" => Ok(Task::Driver("rust2-cancel-driver", "rust2-cancel", rest)),
		_ if project.name == "ffi" => ffi::parse(&recipe, rest).map(Task::Ffi),
		_ if project.name == "ts" => ts::parse(&recipe, rest).map(Task::Ts),
		_ => Err(Error::msg(format!("`{first}` has no recipe {recipe:?}\n\n{USAGE}"))),
	}
}

fn main() -> ExitCode {
	match start() {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			eprintln!("error: {err}");
			match err {
				// A test runner's own status, such as nextest's, passes through.
				Error::Failed { code: Some(code), .. } => ExitCode::from(u8::try_from(code).unwrap_or(1)),
				_ => ExitCode::FAILURE,
			}
		}
	}
}

fn start() -> Result<()> {
	let task = parse(std::env::args_os().skip(1).collect())?;
	if task == Task::Help {
		println!("{USAGE}");
		return Ok(());
	}
	let root = std::env::current_dir().map_err(|err| Error::msg(format!("the working directory: {err}")))?;
	if !root.join("xtask/Cargo.toml").is_file() {
		return Err(Error::msg(format!(
			"{} is not the checkout's root: run xtask through the root justfile",
			root.display()
		)));
	}
	let invocation = std::env::var_os("RUST2_INVOCATION_DIR").map_or_else(|| root.clone(), PathBuf::from);
	let repo = Repo::new(root);
	match task {
		Task::Help => Ok(()),
		Task::Bench(args) => bench::execute(&repo, args),
		Task::Fix => fix(&repo),
		Task::Manifests => manifests(false),
		Task::Mise(mode) => mise::execute(repo.root(), mode),
		Task::Cut(cut) => cut.run(&repo),
		Task::Check(project) => project.check(&repo),
		Task::Lint(project) => project.lint(&repo),
		Task::Test(project, args) => project.test(&repo, &args),
		Task::ProjectFix(project) => project.fix(&repo),
		Task::Driver(package, binary, args) => driver::run_driver(package, binary, &repo, &invocation, &args),
		Task::Ffi(task) => task.run(&repo, &invocation),
		Task::Ts(task) => task.run(&repo),
		Task::Package(out) => ffi::package(&repo, &out),
	}
}

/// The repository's formatters, then every project's fix.
fn fix(repo: &Repo) -> Result<()> {
	let root = repo.root();
	let mut scripts = Vec::new();
	for dir in ["sh", "ffi/release", "vango"]
		.map(|dir| root.join(dir))
		.into_iter()
		.chain(subdirs(&root.join("bench"))?)
	{
		scripts.extend(files(&dir, "sh")?);
	}
	// Relative to the root, where shfmt runs, so the echoed command stays readable.
	let mut scripts = scripts
		.iter()
		.map(|script| script.strip_prefix(root).unwrap_or(script))
		.collect::<Vec<_>>();
	scripts.sort();
	run(repo.command(Toolchain::Stable, "shfmt")?.arg("-w").args(&scripts))?;
	run(repo.command(Toolchain::Stable, "taplo")?.arg("format"))?;
	run(repo
		.command(Toolchain::Stable, "nixfmt")?
		.args(["flake.nix", "bench/build/nix.nix"])
		.args(files(&root.join("nix"), "nix")?))?;
	// What vango lint cannot fix fails `just fix` only once every other fixer has run.
	let manifests = manifests(true);
	// The stable crates no project owns.
	run(repo.cargo(Toolchain::Stable)?.args([
		"fmt",
		"-p",
		"rust2-std",
		"-p",
		"rust2-ir",
		"-p",
		"rust2-c",
		"-p",
		"rust2-cpp",
		"-p",
		"rust2-go",
		"-p",
		"rust2-js",
		"-p",
		"rust2-kt",
		"-p",
		"rust2-node",
		"-p",
		"rust2-py",
		"-p",
		"rust2-swift",
		"-p",
		"rust2-wasm",
		"-p",
		"rust2-pack",
		"-p",
		"rust2-step",
		"-p",
		"rust2-cancel",
		"-p",
		"rust2-web",
		"-p",
		"rust2-web-harness",
		"-p",
		"rust2-zlib",
	]))?;
	run(repo
		.cargo(Toolchain::Stable)?
		.args(["fmt", "--manifest-path", "xtask/Cargo.toml"]))?;
	PROJECTS.iter().try_for_each(|project| project.fix(repo))?;
	manifests
}

/// Every workspace in the repository, by its root's directory.
const WORKSPACES: [&str; 12] = [
	".",
	"xtask",
	"nightly",
	"ffi/fixtures",
	"nightly/ts/fixtures",
	"nightly/ts/fixtures/model",
	"nightly/ts/fixtures/bindgen",
	"nightly/ts/fixtures/encoder",
	"nightly/ts/flate",
	"nightly/ts/fixtures/web",
	"nightly/ts/fixtures/zlib",
	"web/zlib/wasm",
];

/// `vango lint` over every workspace, in-process: manifest order, unused and misplaced
/// dependencies, and path and publish boundaries, repaired where it can when `fix` is set.
fn manifests(fix: bool) -> Result<()> {
	let dirs = WORKSPACES.map(PathBuf::from);
	match vango_graph::lint::run(&dirs, fix) {
		Ok(true) => Ok(()),
		Ok(false) if fix => Err(Error::msg("vango lint found what it cannot fix, above".to_owned())),
		Ok(false) => Err(Error::msg(
			"vango lint found the problems above; `just fix` repairs sorting and unused or misplaced dependencies"
				.to_owned(),
		)),
		Err(err) => Err(Error::msg(format!("vango lint: {err:#}"))),
	}
}

/// `dir`'s subdirectories.
fn subdirs(dir: &Path) -> Result<Vec<PathBuf>> {
	let entries = std::fs::read_dir(dir).map_err(|err| Error::msg(format!("{}: {err}", dir.display())))?;
	let mut dirs = Vec::new();
	for entry in entries {
		let path = entry
			.map_err(|err| Error::msg(format!("{}: {err}", dir.display())))?
			.path();
		if path.is_dir() {
			dirs.push(path);
		}
	}
	Ok(dirs)
}

/// `dir`'s files with `extension`.
fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
	let entries = std::fs::read_dir(dir).map_err(|err| Error::msg(format!("{}: {err}", dir.display())))?;
	let mut files = Vec::new();
	for entry in entries {
		let path = entry
			.map_err(|err| Error::msg(format!("{}: {err}", dir.display())))?
			.path();
		if path.is_file() && path.extension().is_some_and(|ext| ext == extension) {
			files.push(path);
		}
	}
	Ok(files)
}

/// `command` as a shell would spell it, with the variables it sets.
pub fn show(command: &Command) -> String {
	let mut words = Vec::new();
	for (name, value) in command.get_envs() {
		if let Some(value) = value.filter(|_| name != "PATH" && name != "RUST2_STABLE_PATH") {
			words.push(format!("{}={}", name.to_string_lossy(), value.to_string_lossy()));
		}
	}
	words.push(command.get_program().to_string_lossy().into_owned());
	for arg in command.get_args() {
		let arg = arg.to_string_lossy();
		let plain = !arg.is_empty()
			&& arg
				.chars()
				.all(|c| c.is_ascii_alphanumeric() || "-_./=:,+@%".contains(c));
		words.push(if plain { arg.into_owned() } else { format!("{arg:?}") });
	}
	words.join(" ")
}

pub fn spawn(command: &mut Command) -> Result<Child> {
	command
		.spawn()
		.map_err(|err| Error::msg(format!("{}: {err}", show(command))))
}

/// Fail with `command`'s status unless it succeeded.
pub fn status(command: &Command, status: ExitStatus) -> Result<()> {
	if status.success() {
		Ok(())
	} else {
		Err(Error::Failed {
			command: show(command),
			code: status.code(),
		})
	}
}

/// Run `command`, echoing it first, as just does.
pub fn run(command: &mut Command) -> Result<()> {
	eprintln!("{}", show(command));
	let exit = spawn(command)?
		.wait()
		.map_err(|err| Error::msg(format!("{}: {err}", show(command))))?;
	status(command, exit)
}

/// Clear a generated directory before rebuilding it.
fn clear(dir: &Path) -> Result<()> {
	match std::fs::remove_dir_all(dir) {
		Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
		result => result.map_err(|err| Error::msg(format!("{}: {err}", dir.display()))),
	}
}
