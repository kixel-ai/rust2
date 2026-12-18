//! Build steps a driver's integration tests run, each replayed from a stamp while what it reads
//! is unchanged, and file writes that leave a file alone when it already holds what they would
//! write.
//!
//! The target directory's `tmp`, where the steps write, persists between runs, so a second
//! run of the tests compiles and links nothing it did not change. Keys are on content, not
//! mtimes: the export rewrites nothing unchanged, but a copy or a checkout still moves them.
//!
//! The tests name their driver and Cargo's directories for them with [`tests!`], which reads
//! what Cargo gives only an integration test: a library cannot.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;

mod msvc;
mod swift;
#[cfg(test)]
mod test;

pub use msvc::{Msvc, cl, cxx, msvc};
pub use swift::{swift_libs, swift_target};

/// A driver's integration tests: the driver they run and where Cargo builds them. Made by
/// [`tests!`] in the tests' own crate. Use one static per test binary, since [`Tests::driver`]
/// caches the executable for that binary.
pub struct Tests {
	/// The driver's package, whose directory holds the tests' package.
	driver: &'static str,
	/// The tests' package's directory, `CARGO_MANIFEST_DIR`.
	manifest: &'static str,
	/// The target directory's `tmp`, `CARGO_TARGET_TMPDIR`, which Cargo names only to an
	/// integration test.
	tmp: &'static str,
}

/// The [`Tests`] of the integration test this expands in, which run the driver `$driver`.
#[macro_export]
macro_rules! tests {
	($driver:expr) => {
		$crate::Tests::new($driver, env!("CARGO_MANIFEST_DIR"), env!("CARGO_TARGET_TMPDIR"))
	};
}

impl Tests {
	/// The tests of `driver` in the package at `manifest`, whose target's `tmp` is `tmp`: use
	/// [`tests!`], which names Cargo's.
	pub const fn new(driver: &'static str, manifest: &'static str, tmp: &'static str) -> Self {
		Self { driver, manifest, tmp }
	}

	/// The driver's package's directory, which holds the tests' package.
	pub fn driver_dir(&self) -> &'static Path {
		Path::new(self.manifest).parent().unwrap()
	}

	/// The target directory the tests and the driver build in.
	fn target(&self) -> &'static Path {
		Path::new(self.tmp).parent().unwrap()
	}

	/// The tests' scratch, apart from every other driver's in the target's shared `tmp`.
	pub fn scratch(&self) -> PathBuf {
		let dir = Path::new(self.tmp).join(self.driver);
		std::fs::create_dir_all(&dir).unwrap();
		dir
	}
}

/// A build step: its stamp holds the key it last ran with, what it printed, and a digest of
/// what it wrote, so a run with the same key replays that output instead of running it.
pub struct Step<'a> {
	/// The tests whose step it is, which a program they built is known by.
	pub tests: &'a Tests,
	/// Where the key and the output are kept between runs.
	pub stamp: &'a Path,
	/// The files and directories the step reads besides its program, by content.
	pub reads: &'a [&'a Path],
	/// The files and directories it writes, which a replay needs as it left them; each is
	/// removed before the step runs, so nothing an earlier run wrote outlives it, unless the
	/// step updates them itself.
	pub writes: &'a [&'a Path],
}

/// What `cmd` printed, run to its end.
pub fn output(cmd: &mut Command) -> Output {
	cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"))
}

/// Asserts `cmd` succeeded, printing what it printed if not.
pub fn check(cmd: &Command, output: &Output) {
	assert!(
		output.status.success(),
		"{cmd:?} failed with {}:\n{}{}",
		output.status,
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}

/// Wrap only relocatable compiler invocations built from absolute path operands.
/// The CLI owns socket selection, tracing and publication. Keep the test launcher
/// independent of the daemon's database, networking and async dependencies.
fn foreign(cmd: &Command, root: &Path, reads: &[&Path], writes: &[&Path]) -> Option<Command> {
	if !cfg!(target_os = "linux")
		|| std::env::var_os("RUST2_FRESH").is_some()
		|| (cmd.get_program() != "go" && (cmd.get_current_dir().is_some() || cmd.get_envs().next().is_some()))
		|| reads.is_empty()
		|| root.to_str().is_none()
	{
		return None;
	}
	for (index, output) in writes.iter().enumerate() {
		let relative = output.strip_prefix(root).ok()?;
		let parent = output.parent()?;
		if relative.file_name().is_none()
			|| !relative
				.components()
				.all(|c| matches!(c, std::path::Component::Normal(_)))
			|| output.to_str().is_none()
			|| parent.canonicalize().ok()? != parent
			|| writes
				.iter()
				.enumerate()
				.any(|(i, other)| i != index && output.starts_with(other))
		{
			return None;
		}
	}
	// The local stamp includes absent type roots. Their appearance also changes
	// the declared set, and the compiler's failed lookups remain in the trace.
	let mut inputs = Vec::new();
	for input in reads {
		if cmd.get_program() == "tsc" && input.ends_with("node_modules/@types") && !input.try_exists().ok()? {
			continue;
		}
		inputs.push(*input);
		input.to_str()?;
		let path = input.canonicalize().ok()?;
		if !input.is_absolute() || writes.iter().any(|out| path.starts_with(out) || out.starts_with(&path)) {
			return None;
		}
	}
	if inputs.is_empty() {
		return None;
	}
	let exe = std::env::split_paths(&std::env::var_os("PATH")?)
		.map(|p| p.join("vango"))
		.find(|p| p.is_file())?;
	// Probe before delegating. A compiler exit code can also be a CLI
	// error code, so never retry a failed compile based on its status.
	let help = Command::new(&exe).args(["exec", "--help"]).output().ok()?;
	if !help.status.success()
		|| !String::from_utf8_lossy(&help.stdout).contains(if writes.is_empty() { "--compiler" } else { "--inputs" })
	{
		return None;
	}
	// A private GOCACHE is expensive on a miss. Keep the ordinary Go
	// command and its warm cache unless tracing and the daemon are available.
	if cmd.get_program() == "go"
		&& !Command::new(&exe)
			.args(["exec", "--probe"])
			.output()
			.ok()?
			.status
			.success()
	{
		return None;
	}
	let mut wrapped = Command::new(exe);
	// Give compilers a stable environment across nextest jobs. Key exactly
	// what they receive, without passing Cargo's jobserver or CI session metadata.
	wrapped.env_clear();
	for (key, value) in inherited() {
		if !key.as_encoded_bytes().starts_with(b"CARGO") && !key.as_encoded_bytes().starts_with(b"RUST") {
			wrapped.env(key, value);
		}
	}
	if let Some(value) = std::env::var_os("XDG_RUNTIME_DIR") {
		wrapped.env("XDG_RUNTIME_DIR", value);
	}
	wrapped.current_dir(root).arg("exec");
	if writes.is_empty() {
		wrapped.arg("--compiler");
	}
	for input in inputs {
		wrapped.arg("--inputs").arg(input.strip_prefix(root).unwrap_or(input));
	}
	for output in writes {
		wrapped.arg("--outputs").arg(output.strip_prefix(root).ok()?);
	}
	wrapped.arg("--");
	if cmd.get_program() == "kotlinc" {
		// The launcher also starts java -version, so a -J flag alone leaves
		// HotSpot scanning every other JVM's live performance data. Kotlin
		// enumerates java.io.tmpdir too. Create it inside the traced command
		// so it is private from its first observation.
		if std::env::var_os("JAVA_TOOL_OPTIONS").is_some() {
			return None;
		}
		std::fs::create_dir_all(root.join(".tmp")).ok()?;
		wrapped.env("JAVA_TOOL_OPTIONS", "-XX:-UsePerfData").args([
			"sh",
			"-ec",
			r#"scratch=$(mktemp -d .tmp/kotlin.XXXXXXXX)
trap 'rm -rf "$scratch"' EXIT
trap 'exit 1' HUP INT TERM
"$@" "-J-Djava.io.tmpdir=$PWD/$scratch""#,
			"sh",
		]);
	}
	if cmd.get_program() == "go" {
		let module = cmd.get_current_dir()?.strip_prefix(root).ok()?;
		let [output] = writes else { return None };
		let mut args = cmd.get_args();
		if args.next()? != "build" || args.next()? != "-o" || args.next()? != output.as_os_str() {
			return None;
		}
		for (key, value) in cmd.get_envs() {
			wrapped.env(key, value?);
		}
		// The Go cache is mutable, and a traced hit must not depend on it.
		// Use a private one and resolve -o before changing into the module.
		wrapped
			.args([
				"sh",
				"-ec",
				r#"cache=$(mktemp -d)
trap 'rm -rf "$cache"' EXIT
trap 'exit 1' HUP INT TERM
export GOCACHE="$cache"
module=$1 out=$PWD/$2
shift 2
go -C "$module" build -trimpath -ldflags=-buildid= -o "$out" "$@""#,
				"sh",
			])
			.arg(module)
			.arg(output.strip_prefix(root).ok()?)
			.args(args);
		return Some(wrapped);
	}
	wrapped.arg(cmd.get_program());
	if cmd.get_program() == "javac" {
		wrapped.arg("-J-XX:-UsePerfData");
	}
	if cmd.get_program() == "mypy" {
		wrapped.env("PYTHONDONTWRITEBYTECODE", "1");
	}
	for arg in cmd.get_args() {
		let path = Path::new(arg);
		wrapped.arg(path.strip_prefix(root).unwrap_or(path));
	}
	Some(wrapped)
}

#[derive(PartialEq)]
enum Execution {
	Run,
	Compile,
	Update,
	ExpectFailure,
}

impl Step<'_> {
	/// This step, for one whose outcome depends on how threads are scheduled, such as a
	/// thread case or a protocol script: under `RUST2_FRESH`, which the nightly sets, it
	/// forgets its last run, so the nightly samples scheduling afresh each day while edits
	/// and the merge queue replay it.
	pub fn scheduled(self) -> Self {
		if std::env::var_os("RUST2_FRESH").is_some() {
			remove(self.stamp);
		}
		self
	}

	/// The output of `cmd`, which must succeed.
	pub fn run(&self, cmd: &mut Command) -> Output {
		let output = self.attempt(cmd);
		check(cmd, &output);
		output
	}

	/// Run a relocatable compiler whose only effects are the declared outputs.
	pub fn compile(&self, cmd: &mut Command) -> Output {
		let output = self.try_compile(cmd);
		check(cmd, &output);
		output
	}

	/// Capture a relocatable compiler's streams for assertions, including on hits.
	pub fn try_compile(&self, cmd: &mut Command) -> Output {
		self.execute(cmd, Execution::Compile)
	}

	/// The output of `cmd`, replayed only where it succeeded, for a caller that reports a
	/// failure rather than panicking on it.
	pub fn attempt(&self, cmd: &mut Command) -> Output {
		self.execute(cmd, Execution::Run)
	}

	/// The output of `cmd`, which must succeed, left to update its writes in place, as the
	/// exporter does: it rewrites only what changed and prunes what it no longer writes, so a
	/// build reading its files sees new times only where their content changed.
	pub fn update(&self, cmd: &mut Command) -> Output {
		let output = self.execute(cmd, Execution::Update);
		check(cmd, &output);
		output
	}

	/// The output of `cmd`, which the test expects to fail, as a compile of a broken case.
	pub fn output(&self, cmd: &mut Command) -> Output {
		self.execute(cmd, Execution::ExpectFailure)
	}

	/// Runs `check`, which runs programs as `cmd` does over `reads` and panics where what one
	/// did is wrong, unless it passed last with the same key and its writes are intact.
	/// A check that fails keeps no stamp.
	pub fn check(&self, cmd: &Command, check: impl FnOnce()) {
		let key = key(self.tests, cmd, self.reads);
		if let Err(miss) = self.replay(&key) {
			self.missed(&miss);
		} else {
			return;
		}
		remove(self.stamp);
		check();
		let passed = Output {
			status: status(0),
			stdout: Vec::new(),
			stderr: Vec::new(),
		};
		self.record(&key, &passed);
	}

	/// Only the outcome the test expects is kept and replayed: any other runs again, so a
	/// failure that is not what the inputs make, such as a tool's own, never sticks. Nor is
	/// a run a signal ended kept, but for an expected failure's abort: see [`aborted`]. An
	/// expected failure is kept only while the test passes, as its caller checks it is the
	/// right one afterwards: see [`unless_panicking`].
	fn execute(&self, cmd: &mut Command, mode: Execution) -> Output {
		let success = mode != Execution::ExpectFailure;
		let key = key(self.tests, cmd, self.reads);
		if !success {
			unless_panicking(self.stamp);
		}
		match self.replay(&key) {
			Ok(output) if output.status.success() == success => return output,
			Ok(_) => self.missed("outcome"),
			Err(miss) => self.missed(&miss),
		}
		// No stamp may outlive a run that stops partway.
		remove(self.stamp);
		let mut wrapped = (mode == Execution::Compile)
			.then(|| {
				self.tests
					.driver_dir()
					.ancestors()
					.find(|dir| dir.join("moq.toml").is_file())
			})
			.flatten()
			.and_then(|root| foreign(cmd, root, self.reads, self.writes));
		if wrapped.is_none() && mode != Execution::Update {
			for path in self.writes {
				remove(path);
			}
		}
		let cmd = wrapped.as_mut().unwrap_or(cmd);
		let output = output(cmd);
		let ended = output.status.code().is_some() || (!success && aborted(output.status));
		if output.status.success() == success && ended {
			self.record(&key, &output);
		}
		output
	}

	/// The output the stamp keeps for `key`, or why there is none to replay, which names
	/// what changed in the key when the stamp's redacted key says.
	fn replay(&self, key: &str) -> Result<Output, String> {
		let Ok(stamp) = std::fs::read(self.stamp) else {
			return Err("new".into());
		};
		let mut fields = Fields(&stamp);
		let unreadable = || "unreadable".to_string();
		let kept = fields.next().ok_or_else(unreadable)?;
		let writes = fields.next().ok_or_else(unreadable)?;
		let status = status(i64::from_le_bytes(
			fields.next().and_then(|f| f.try_into().ok()).ok_or_else(unreadable)?,
		));
		let stdout = fields.next().ok_or_else(unreadable)?.to_vec();
		let stderr = fields.next().ok_or_else(unreadable)?.to_vec();
		if kept != keyed(key) {
			let old = fields.next().map(String::from_utf8_lossy).unwrap_or_default();
			return Err(changed(&old, &redacted(key)));
		}
		if writes != digest(self.writes).to_le_bytes() {
			return Err("writes".into());
		}
		Ok(Output { status, stdout, stderr })
	}

	/// Appends why this step runs rather than replays to the file `RUST2_STEP_LOG` names, a
	/// line each, so a run shows which steps an edit reached and through which read.
	fn missed(&self, why: &str) {
		let Some(log) = std::env::var_os("RUST2_STEP_LOG") else {
			return;
		};
		use std::io::Write as _;
		let line = format!("{}\t{why}\n", self.stamp.display());
		let mut file = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&log)
			.unwrap_or_else(|err| panic!("opening {}: {err}", Path::new(&log).display()));
		// One write, so lines from concurrent tests never interleave.
		file.write_all(line.as_bytes()).unwrap();
	}

	fn record(&self, key: &str, output: &Output) {
		let code = raw(output.status);
		let mut stamp = Vec::new();
		for field in [
			&keyed(key)[..],
			&digest(self.writes).to_le_bytes(),
			&code.to_le_bytes(),
			&output.stdout,
			&output.stderr,
			redacted(key).as_bytes(),
		] {
			stamp.extend_from_slice(&(field.len() as u64).to_le_bytes());
			stamp.extend_from_slice(field);
		}
		write(self.stamp, stamp);
	}
}

/// The digest of `key`, which a stamp keeps in its place, as the key holds the environment's
/// values, such as a registry token, that no file should.
fn keyed(key: &str) -> [u8; 8] {
	let mut hasher = DefaultHasher::new();
	hasher.write(key.as_bytes());
	hasher.finish().to_le_bytes()
}

/// `key` with each environment value replaced by its digest, which a stamp keeps to say what
/// changed when a key misses: its program, arguments, and paths as they are.
fn redacted(key: &str) -> String {
	let mut redacted = String::new();
	for line in key.lines() {
		match line.strip_prefix("env ").and_then(|env| env.split_once('=')) {
			Some((name, value)) => writeln!(redacted, "env {name}={:016x}", u64::from_le_bytes(keyed(value))),
			None => writeln!(redacted, "{line}"),
		}
		.unwrap();
	}
	redacted
}

/// The kind and name of each line only one of the redacted keys `old` and `new` holds, such
/// as `read "<path>"`, `env "NAME"`, or `bytes`, joined by commas: `key` where neither says,
/// as for an old stamp or arguments only reordered.
fn changed(old: &str, new: &str) -> String {
	let label = |line: &str| -> String {
		if let Some((path, _digest)) = line.strip_prefix("read ").and_then(|read| read.rsplit_once(' ')) {
			return format!("read {path}");
		}
		if let Some((name, _)) = line.strip_prefix("env ").and_then(|env| env.split_once('=')) {
			return format!("env {name}");
		}
		line.split(' ').next().unwrap_or_default().to_string()
	};
	let old: std::collections::BTreeSet<&str> = old.lines().collect();
	let new: std::collections::BTreeSet<&str> = new.lines().collect();
	let labels: std::collections::BTreeSet<String> = old.symmetric_difference(&new).map(|line| label(line)).collect();
	match labels.is_empty() {
		true => "key".into(),
		false => labels.into_iter().collect::<Vec<_>>().join(", "),
	}
}

/// Keeps `stamp` only while this process does not panic, but in [`caught`]: the first panic
/// removes it, as a test checks an expected failure's message only once the step returns it,
/// and one that failed some other way, such as for a tool it could not run, must not replay.
fn unless_panicking(stamp: &Path) {
	static STAMPS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
	static HOOK: OnceLock<()> = OnceLock::new();
	HOOK.get_or_init(|| {
		let next = std::panic::take_hook();
		std::panic::set_hook(Box::new(move |info| {
			if !CATCHING.get() {
				// No thread panics holding the lock, which it holds only to push.
				for stamp in STAMPS.lock().unwrap_or_else(PoisonError::into_inner).iter() {
					let _ = std::fs::remove_file(stamp);
				}
			}
			next(info);
		}));
	});
	STAMPS.lock().unwrap().push(stamp.to_path_buf());
}

thread_local! {
	/// Whether this thread runs a [`caught`] closure.
	static CATCHING: Cell<bool> = const { Cell::new(false) };
}

/// What `f` returns or the panic it raises, which the test expects of it, as `catch_unwind`
/// gives them; that panic, unlike any other, keeps the expected failures' stamps.
pub fn caught<R>(f: impl FnOnce() -> R) -> std::thread::Result<R> {
	CATCHING.set(true);
	let result = catch_unwind(AssertUnwindSafe(f));
	CATCHING.set(false);
	result
}

/// The length-prefixed fields of a stamp.
struct Fields<'a>(&'a [u8]);

impl<'a> Iterator for Fields<'a> {
	type Item = &'a [u8];

	fn next(&mut self) -> Option<&'a [u8]> {
		let (len, rest) = self.0.split_first_chunk::<8>()?;
		let len = usize::try_from(u64::from_le_bytes(*len)).ok()?;
		let field = rest.get(..len)?;
		self.0 = &rest[len..];
		Some(field)
	}
}

#[cfg(unix)]
fn raw(status: ExitStatus) -> i64 {
	use std::os::unix::process::ExitStatusExt;
	status.into_raw().into()
}

#[cfg(unix)]
fn status(raw: i64) -> ExitStatus {
	use std::os::unix::process::ExitStatusExt;
	ExitStatus::from_raw(raw as i32)
}

/// Whether `status` is an abort, which a binding raises on purpose where its language has no
/// error of its own, as for a Rust panic or a broken contract: the inputs make it as they
/// make an exit, unlike a kill from outside, such as the OOM killer's or a timeout's.
#[cfg(unix)]
fn aborted(status: ExitStatus) -> bool {
	use std::os::unix::process::ExitStatusExt;
	const SIGABRT: i32 = 6;
	status.signal() == Some(SIGABRT)
}

/// An abort on Windows exits with a code, which a run keeps as any other.
#[cfg(windows)]
fn aborted(_: ExitStatus) -> bool {
	false
}

#[cfg(windows)]
fn raw(status: ExitStatus) -> i64 {
	status.code().unwrap().into()
}

#[cfg(windows)]
fn status(raw: i64) -> ExitStatus {
	use std::os::windows::process::ExitStatusExt;
	ExitStatus::from_raw(raw as u32)
}

/// What a step's output depends on besides its own files: its program, by path, bytes and version
/// or, for one the tests built, its bytes, its arguments, directory, and environment, and
/// the content of each file it `reads`.
fn key(tests: &Tests, cmd: &Command, reads: &[&Path]) -> String {
	let (found, program) = program(cmd);
	let extract = cmd
		.get_envs()
		.find(|(key, _)| *key == "RUST2_EXTRACT")
		.map(|(_, value)| value.map(PathBuf::from))
		.unwrap_or_else(|| std::env::var_os("RUST2_EXTRACT").map(PathBuf::from));
	let identity = match built(tests, &program) {
		Some(bytes) => format!("bytes {bytes:016x}"),
		// The TS tests run the stable exporter outside their own target directory.
		None if extract.is_some() && program.file_stem() == Some("rust2-ffi".as_ref()) => {
			format!("bytes {:016x}", digest_once(&program))
		}
		None => format!("version {:?}\nbytes {:016x}", version(&found), digest_once(&program)),
	};
	let mut key = format!("program {program:?}\n{identity}\n");
	if let Some(path) = extract {
		key += &format!("read {path:?} {:016x}\n", digest_once(&path));
	}
	for arg in cmd.get_args() {
		key += &format!("arg {arg:?}\n");
	}
	key += &format!("dir {:?}\n", cmd.get_current_dir());
	let set: Vec<_> = cmd.get_envs().collect();
	for (name, value) in inherited() {
		if !set.iter().any(|(set, _)| set == name) {
			key += &format!("env {name:?}={value:?}\n");
		}
	}
	for (name, value) in set {
		key += &format!("env {name:?}={value:?}\n");
	}
	for path in reads {
		key += &format!("read {path:?} {:016x}\n", digest(&[path]));
		// A launcher read, as a check that runs it reads it, keys on the driver it runs too.
		if let Some(driver) = launched(tests, path) {
			key += &format!("read {driver:?} {:016x}\n", digest(&[&driver]));
		}
	}
	key
}

/// The program `cmd` runs, as found on `PATH` the way the command would, and that found
/// path resolved through links, so another toolchain on `PATH`, as another dev shell puts
/// there, is another key.
fn program(cmd: &Command) -> (PathBuf, PathBuf) {
	let program = Path::new(cmd.get_program());
	let found = match program.components().count() {
		1 => find(program),
		_ => program.to_path_buf(),
	};
	let resolved = std::fs::canonicalize(&found).unwrap_or_else(|err| panic!("resolving {}: {err}", found.display()));
	(found, resolved)
}

/// The file `name` names in a directory on `PATH`, as is or, where executables take a
/// suffix and it has none, with it.
fn find(name: &Path) -> PathBuf {
	let suffixed = match name.extension() {
		None => name.with_extension(std::env::consts::EXE_EXTENSION),
		Some(_) => name.to_path_buf(),
	};
	let path = std::env::var_os("PATH").expect("PATH is set");
	std::env::split_paths(&path)
		.flat_map(|dir| [dir.join(name), dir.join(&suffixed)])
		.find(|candidate| candidate.is_file())
		.unwrap_or_else(|| panic!("{} is not on PATH", name.display()))
}

/// The digest of `program` if the tests built it, as they build the exporter and each test
/// program, in the target directory: it has no version to ask. A launcher digests with the
/// `<name>-driver` beside it, which it runs, so an edit to the driver alone is another key.
/// Digested once in a process for each build of it, known by its time and size, as the
/// exporter is large.
fn built(tests: &Tests, program: &Path) -> Option<u64> {
	let target = std::fs::canonicalize(tests.target()).ok()?;
	if !program.starts_with(target) {
		return None;
	}
	let mut hasher = DefaultHasher::new();
	hasher.write_u64(digest_once(program));
	if let Some(driver) = launched(tests, program) {
		hasher.write_u64(digest_once(&driver));
	}
	Some(hasher.finish())
}

/// The `<name>-driver` beside `program`, which a launcher the tests built runs.
fn launched(tests: &Tests, program: &Path) -> Option<PathBuf> {
	let target = std::fs::canonicalize(tests.target()).ok()?;
	let program = std::fs::canonicalize(program).ok()?;
	if !program.starts_with(target) {
		return None;
	}
	let stem = program.file_stem()?.to_string_lossy();
	let driver = program.with_file_name(format!("{stem}-driver{}", std::env::consts::EXE_SUFFIX));
	driver.is_file().then_some(driver)
}

/// [`digest`] of the file `program`, once in a process for each build of it.
fn digest_once(program: &Path) -> u64 {
	/// A build of a program, by its path, time, and size.
	type Build = (PathBuf, std::time::SystemTime, u64);
	static BUILT: OnceLock<Mutex<HashMap<Build, u64>>> = OnceLock::new();
	let meta = std::fs::metadata(program).unwrap_or_else(|err| panic!("reading {}: {err}", program.display()));
	let id = (program.to_path_buf(), meta.modified().unwrap(), meta.len());
	let built = BUILT.get_or_init(Default::default);
	if let Some(digest) = built.lock().unwrap().get(&id) {
		return *digest;
	}
	let digest = digest(&[program]);
	built.lock().unwrap().insert(id, digest);
	digest
}

/// What the program at `found` says its version is, asked once each run by the name the
/// command runs it by, since a driver such as `swiftc` reads it: a toolchain updated in
/// place, or picked by `xcode-select`, keeps its path.
fn version(found: &Path) -> String {
	static VERSIONS: OnceLock<Mutex<HashMap<PathBuf, Arc<OnceLock<String>>>>> = OnceLock::new();
	let once = VERSIONS
		.get_or_init(Default::default)
		.lock()
		.unwrap()
		.entry(found.to_path_buf())
		.or_default()
		.clone();
	once.get_or_init(|| {
		let stem = found.file_stem().and_then(|stem| stem.to_str());
		let flag: &[&str] = match stem {
			Some("go") => &["version"],
			Some("kotlinc" | "kotlin") => &["-version"],
			// MSVC's compiler prints its banner bare, and its status says nothing of it.
			Some("cl") => &[],
			_ => &["--version"],
		};
		let output = Command::new(found)
			.args(flag)
			.output()
			.unwrap_or_else(|err| panic!("running {}: {err}", found.display()));
		assert!(
			output.status.success() || stem == Some("cl"),
			"{} {flag:?} failed, so its version cannot key a step:\n{}",
			found.display(),
			String::from_utf8_lossy(&output.stderr)
		);
		format!(
			"{}{}",
			String::from_utf8_lossy(&output.stdout),
			String::from_utf8_lossy(&output.stderr)
		)
	})
	.clone()
}

/// The inherited variables a compiler, linker, or JVM reads, by prefix, such as the Nix C
/// wrapper's flags, the SDK an Apple or MSVC toolchain finds, Go's, those cargo and rustc
/// read, which the exporter runs, and the script runtimes', and the locale; others, such as a shell's
/// temporary directory, would make each run's key new. So would a directory on `PATH` in
/// that temporary directory, such as a Cargo shim's session, which is left out.
fn inherited() -> &'static [(OsString, OsString)] {
	const PREFIXES: &[&str] = &[
		"SOURCE_DATE_EPOCH",
		"PATH",
		"NIX_",
		"CC",
		"CXX",
		"CFLAGS",
		"CPPFLAGS",
		"CXXFLAGS",
		"LD",
		"AR",
		"CPATH",
		"C_INCLUDE_PATH",
		"CPLUS_INCLUDE_PATH",
		"LIBRARY_PATH",
		"INCLUDE",
		"LIB",
		"SDKROOT",
		"DEVELOPER_DIR",
		"MACOSX_",
		"JAVA",
		"KOTLIN",
		// The locale picks the bytes a JVM encodes its stdout in, and so a replay's output.
		"LC_ALL",
		"LC_CTYPE",
		"LANG",
		"GO",
		"CGO_",
		"SWIFT",
		"VC",
		"WINDOWSSDK",
		"UCRT",
		"CARGO",
		"RUSTC",
		"RUSTFLAGS",
		"PYTHON",
		"NODE",
		"DENO",
		"BUN",
		"DYLD_",
		// The MIR sysroot a web export and a translation build against, or else the user
		// cache's, and the toolchain a launcher runs its driver on.
		"RUST2_SYSROOT",
		"RUST2_TOOLCHAIN",
	];
	// A Nix shell's own build directory, which each shell makes anew.
	const VOLATILE: &[&str] = &["NIX_BUILD_TOP"];
	static ENV: OnceLock<Vec<(OsString, OsString)>> = OnceLock::new();
	ENV.get_or_init(|| {
		let mut env: Vec<(OsString, OsString)> = std::env::vars_os()
			.filter(|(name, _)| {
				let upper = name.to_string_lossy().to_uppercase();
				PREFIXES.iter().any(|prefix| upper.starts_with(prefix)) && !VOLATILE.contains(&upper.as_str())
			})
			.map(
				|(name, value)| match name.to_string_lossy().eq_ignore_ascii_case("PATH") {
					true => (name, path()),
					false => (name, value),
				},
			)
			.collect();
		env.sort();
		env
	})
}

/// `PATH` without the directories in the temporary one, where a shell, or a Cargo shim's
/// session, puts what it makes anew each run.
pub fn path() -> OsString {
	let temp = std::env::temp_dir();
	let path = std::env::var_os("PATH").unwrap_or_default();
	let kept = std::env::split_paths(&path).filter(|dir| !dir.starts_with(&temp));
	std::env::join_paths(kept).unwrap()
}

/// A digest of the content of `paths`, each a file or a directory of them, by relative
/// path; a missing one digests as missing.
pub fn digest(paths: &[&Path]) -> u64 {
	let mut hasher = DefaultHasher::new();
	for path in paths {
		walk(path, Path::new(""), &mut hasher);
	}
	hasher.finish()
}

fn walk(path: &Path, rel: &Path, hasher: &mut DefaultHasher) {
	hasher.write(rel.as_os_str().as_encoded_bytes());
	hasher.write_u8(0);
	match std::fs::metadata(path) {
		Err(err) if err.kind() == std::io::ErrorKind::NotFound => hasher.write_u8(0),
		Err(err) => panic!("reading {}: {err}", path.display()),
		Ok(meta) if meta.is_dir() => {
			hasher.write_u8(1);
			let mut entries: Vec<_> = std::fs::read_dir(path)
				.unwrap_or_else(|err| panic!("reading {}: {err}", path.display()))
				.map(|entry| entry.unwrap().file_name())
				// Another process's write in progress, renamed over its file once whole, and
				// CPython's bytecode cache, which it writes beside a module it imports and checks
				// against the module's source, so it never changes what a run does.
				.filter(|name| !name.as_encoded_bytes().ends_with(b".partial") && name != "__pycache__")
				.collect();
			entries.sort();
			for name in entries {
				walk(&path.join(&name), &rel.join(&name), hasher);
			}
		}
		Ok(_) => {
			hasher.write_u8(2);
			let bytes = std::fs::read(path).unwrap_or_else(|err| panic!("reading {}: {err}", path.display()));
			hasher.write_usize(bytes.len());
			hasher.write(&bytes);
		}
	}
}

/// Remove the file or directory at `path`, if there is one.
pub fn remove(path: &Path) {
	let removed = match std::fs::symlink_metadata(path) {
		Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
		Ok(_) => std::fs::remove_file(path),
		Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
		Err(err) => Err(err),
	};
	removed.unwrap_or_else(|err| panic!("removing {}: {err}", path.display()));
}

/// Write `text` to `path` unless it already holds it, creating its directory.
pub fn write(path: &Path, text: impl AsRef<[u8]>) {
	let text = text.as_ref();
	if std::fs::read(path).is_ok_and(|old| old == text) {
		return;
	}
	std::fs::create_dir_all(path.parent().unwrap()).unwrap();
	// Whole or not at all, through a file of this process's and thread's own: another test,
	// in this process or another, may be reading or writing it too.
	let mut partial = path.as_os_str().to_owned();
	partial.push(format!(
		".{}-{:?}.partial",
		std::process::id(),
		std::thread::current().id()
	));
	std::fs::write(&partial, text).unwrap_or_else(|err| panic!("writing {}: {err}", path.display()));
	std::fs::rename(&partial, path).unwrap_or_else(|err| panic!("writing {}: {err}", path.display()));
}

impl Tests {
	/// What `init` makes, once per test run, under the lock `name` in the scratch directory.
	/// nextest runs each test in its own process: the first to get here runs `init` and saves
	/// what it made, or the panic that ended it, tagged with the run's ID, and the rest read it
	/// back, rather than each running `init` again while the others wait, or removing what a
	/// step of theirs reads. A failed `init` so fails every test waiting on it at once, with its
	/// message, instead of each retrying it in turn until the run times out.
	pub fn once<'a, T: Serialize + DeserializeOwned>(
		&self,
		cell: &'a OnceLock<T>,
		name: &str,
		init: impl FnOnce() -> T,
	) -> &'a T {
		cell.get_or_init(|| {
			let locks = self.scratch().join("locks");
			std::fs::create_dir_all(&locks).unwrap();
			let path = locks.join(name);
			// Not truncated: on Windows, another process may hold the lock this one waits for.
			let lock = std::fs::OpenOptions::new()
				.create(true)
				.write(true)
				.truncate(false)
				.open(&path)
				.unwrap_or_else(|err| panic!("creating {}: {err}", path.display()));
			// Released as `lock` drops, after `init` and its outcome is saved.
			lock.lock()
				.unwrap_or_else(|err| panic!("locking {}: {err}", path.display()));
			let saved = path.with_extension("json");
			// A value another build of the tests saved may not parse, but its run was another.
			if let Ok(bytes) = std::fs::read(&saved)
				&& let Ok((ran, outcome)) = serde_json::from_slice::<(String, Result<T, String>)>(&bytes)
				&& ran == *run()
			{
				return outcome.unwrap_or_else(|message| {
					panic!("the shared build `{name}` failed earlier in this run:\n{message}")
				});
			}
			let outcome = catch_unwind(AssertUnwindSafe(init)).map_err(|payload| {
				let message = (payload.downcast_ref::<String>().map(String::as_str))
					.or_else(|| payload.downcast_ref::<&str>().copied())
					.unwrap_or("a panic without a message")
					.to_string();
				(message, payload)
			});
			let saved_outcome = outcome.as_ref().map_err(|(message, _)| message);
			write(&saved, serde_json::to_vec(&(run(), saved_outcome)).unwrap());
			outcome.unwrap_or_else(|(_, payload)| resume_unwind(payload))
		})
	}

	/// The driver's binary, as [`build`] builds it, once a run, as [`Tests::once`] shares it:
	/// the one named as its package, a launcher where the package has one.
	pub fn driver(&self) -> &'static Path {
		static DRIVER: OnceLock<PathBuf> = OnceLock::new();
		self.once(&DRIVER, "driver", || {
			let cmd = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
			build(cmd, self.target(), self.driver, self.driver_dir())
		})
	}

	/// Build both halves once per test run in their own workspaces.
	pub fn ffi(&self, root: &Path) -> Command {
		static PAIR: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();
		let (ffi, extract) = self.once(&PAIR, "ffi-pair", || {
			let mut stable = Command::new("cargo");
			stable
				.env_remove("RUSTUP_TOOLCHAIN")
				.env_remove("CARGO")
				.env_remove("RUSTC");
			if let Some(path) = std::env::var_os("RUST2_STABLE_PATH") {
				stable.env("PATH", &path);
				if std::env::var_os("RUSTC_WORKSPACE_WRAPPER").is_some() {
					let clippy = std::env::split_paths(&path)
						.map(|dir| dir.join(format!("clippy-driver{}", std::env::consts::EXE_SUFFIX)))
						.find(|p| p.is_file())
						.expect("stable clippy-driver");
					stable.env("RUSTC_WORKSPACE_WRAPPER", clippy);
				}
			}
			let ffi = build(stable, &root.join("target"), "rust2-ffi", root);
			let nightly = root.join("nightly");
			let mut cargo = Command::new("cargo");
			nightly_env(&mut cargo, &nightly);
			// In nightly/ rustup must read the manifest, including rustc-dev,
			// rust-src and the targets. A channel override only selects a version.
			cargo.env_remove("RUSTUP_TOOLCHAIN");
			let extract = build(cargo, &nightly.join("target"), "rust2-extract", &nightly);
			(ffi, extract)
		});
		let mut cmd = Command::new(ffi);
		cmd.env("RUST2_EXTRACT", extract);
		cmd
	}
}

/// Run a fixture or compiler build on the pinned nightly even from stable nextest.
pub fn nightly_env(cmd: &mut Command, nightly: &Path) {
	cmd.env_remove("CARGO").env_remove("RUSTC");
	if let Some(root) = std::env::var_os("RUST2_TOOLCHAIN").filter(|p| !p.is_empty()) {
		let bin = PathBuf::from(root).join("bin");
		let shim = std::env::var_os("RUST2_CARGO_SHIM")
			.filter(|p| !p.is_empty())
			.map(PathBuf::from);
		let path = path();
		let paths = shim
			.into_iter()
			.chain([bin.clone()])
			.chain(std::env::split_paths(&path));
		cmd.env("PATH", std::env::join_paths(paths).unwrap());
		if std::env::var_os("RUSTC_WORKSPACE_WRAPPER").is_some() {
			cmd.env(
				"RUSTC_WORKSPACE_WRAPPER",
				bin.join(format!("clippy-driver{}", std::env::consts::EXE_SUFFIX)),
			);
		}
	} else {
		let pin = std::fs::read_to_string(nightly.join("rust-toolchain.toml")).unwrap();
		let channel = pin
			.lines()
			.find_map(|l| l.strip_prefix("channel = \"")?.strip_suffix('"'))
			.unwrap();
		cmd.env("RUSTUP_TOOLCHAIN", channel).env("PATH", path());
	}
}

// Preparation can run under cargo test even when nextest uses --release.
// Use the same profile to identify a shared run and to build its binaries.
const PROFILE: &str = if cfg!(debug_assertions) { "dev" } else { "release" };

/// The binary of `name`, the package in `dir` of the workspace it names, built now with the
/// package's others, so no test runs a stale one, failing with cargo's errors where they do
/// not build.
/// Cargo gives a package's tests no other package's binary, and an artifact dependency on the
/// driver would be fingerprinted, rebuilding the tests on every edit to it. It builds in the
/// tests' profile and `target` directory and in their environment, wrappers and toolchain
/// included, so it reuses what another `cargo build --bins` of it there built, as
/// xtask's exporter does.
fn build(mut cmd: Command, target: &Path, name: &str, dir: &Path) -> PathBuf {
	cmd.args([
		"build",
		"--locked",
		"--quiet",
		"--message-format=json-render-diagnostics",
	])
	.args(["--profile", PROFILE, "--package", name, "--bins"])
	.arg("--target-dir")
	.arg(target)
	.current_dir(dir);
	let output = cmd.output().unwrap_or_else(|err| panic!("running {cmd:?}: {err}"));
	assert!(
		output.status.success(),
		"{cmd:?} failed with {}:\n{}",
		output.status,
		String::from_utf8_lossy(&output.stderr)
	);
	let built: Vec<(String, PathBuf)> = (output.stdout.split(|&b| b == b'\n'))
		.filter_map(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
		.filter(|message| message["reason"] == "compiler-artifact")
		.filter_map(|message| {
			let exe = message["executable"].as_str()?;
			Some((message["target"]["name"].as_str()?.to_string(), PathBuf::from(exe)))
		})
		.collect();
	let named: Vec<_> = built.iter().filter(|(target, _)| target == name).collect();
	match &named[..] {
		[(_, exe)] => exe.clone(),
		_ => panic!("{cmd:?} built {built:?}, not one {name}"),
	}
}

/// A recipe spanning multiple test runners can give them one shared ID. Otherwise
/// use nextest's ID across its processes, or a process-local one for cargo test.
fn run() -> &'static String {
	static RUN: OnceLock<String> = OnceLock::new();
	RUN.get_or_init(|| {
		std::env::var("RUST2_STEP_RUN_ID")
			.map(|id| format!("{id}-{PROFILE}"))
			.or_else(|_| std::env::var("NEXTEST_RUN_ID"))
			.unwrap_or_else(|_| {
				let started = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.unwrap()
					.as_nanos();
				format!("process-{}-{started}", std::process::id())
			})
	})
}

/// Copy the file `from` to `to` unless `to` already holds what it holds.
pub fn copy(from: &Path, to: &Path) {
	let bytes = std::fs::read(from).unwrap_or_else(|err| panic!("reading {}: {err}", from.display()));
	write(to, bytes);
}

/// Make the directory `to` a copy of `from`, rewriting only what differs and removing what
/// `from` lacks.
pub fn mirror(from: &Path, to: &Path) {
	std::fs::create_dir_all(to).unwrap();
	let mut names = Vec::new();
	for entry in std::fs::read_dir(from).unwrap() {
		let entry = entry.unwrap();
		let target = to.join(entry.file_name());
		if entry.file_type().unwrap().is_dir() {
			if target.is_file() {
				remove(&target);
			}
			mirror(&entry.path(), &target);
		} else {
			if target.is_dir() {
				remove(&target);
			}
			copy(&entry.path(), &target);
		}
		names.push(entry.file_name());
	}
	for entry in std::fs::read_dir(to).unwrap() {
		let entry = entry.unwrap();
		if !names.contains(&entry.file_name()) {
			remove(&entry.path());
		}
	}
}

/// The stamp of a step that writes `output`: beside it, named after all of it.
pub fn stamp(output: &Path) -> PathBuf {
	let mut name = output.as_os_str().to_owned();
	name.push(".stamp");
	name.into()
}

/// Runs `jobs`, each its own build, on as many threads as the host has CPUs, and returns
/// once all have: a job that panics fails the caller after the others finish.
pub fn parallel<'a>(jobs: Vec<Box<dyn FnOnce() + Send + 'a>>) {
	let width = std::thread::available_parallelism()
		.map_or(1, |n| n.get())
		.min(jobs.len());
	let queue = Mutex::new(jobs.into_iter());
	let panic = Mutex::new(None);
	std::thread::scope(|scope| {
		for _ in 0..width {
			scope.spawn(|| {
				loop {
					// Its own statement, so the lock is released before the job runs.
					let job = queue.lock().unwrap().next();
					let Some(job) = job else { break };
					// A panic must not end this worker, or a one-CPU host would leave the queue undrained.
					if let Err(payload) = catch_unwind(AssertUnwindSafe(job)) {
						panic.lock().unwrap().get_or_insert(payload);
					}
				}
			});
		}
	});
	if let Some(payload) = panic.into_inner().unwrap() {
		resume_unwind(payload);
	}
}
