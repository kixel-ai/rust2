//! One connection per compiler. The trampoline stays alive until the compiler has finished.
use super::*;
use std::os::unix::{
	fs::PermissionsExt,
	net::UnixStream,
	process::{CommandExt, ExitStatusExt},
};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use vango_cache::Producer;

#[derive(Serialize, Deserialize)]
struct Request {
	umask: u32,
	chosen: String,
	args: Vec<String>,
	cwd: PathBuf,
	env: Vec<(OsString, OsString)>,
}

#[derive(Serialize, Deserialize)]
enum Response {
	Local,
	Assembly {
		status: i32,
		stdout: Vec<u8>,
		stderr: Vec<u8>,
	},
	Done {
		code: u8,
		files: Inputs,
		stdout: Vec<u8>,
		stderr: Vec<u8>,
	},
}

// Reading procfs leaves the shared broker process's creation mask untouched.
pub(crate) fn umask() -> Result<u32, String> {
	let status = fs::read_to_string("/proc/self/status").map_err(|error| error.to_string())?;
	status
		.lines()
		.find_map(|line| line.strip_prefix("Umask:"))
		.and_then(|value| u32::from_str_radix(value.trim(), 8).ok())
		.ok_or_else(|| "cannot determine the file creation mask".to_owned())
}

fn inside(out: &Path, output: &Path) -> bool {
	let (Ok(root), Some(parent)) = (out.canonicalize(), output.parent()) else {
		return false;
	};
	if output.file_name().is_none() || !parent.canonicalize().is_ok_and(|dir| dir.starts_with(root)) {
		return false;
	}
	match output.symlink_metadata() {
		Ok(meta) => {
			use std::os::unix::fs::MetadataExt;
			meta.is_file() && meta.nlink() == 1
		}
		Err(error) => error.kind() == io::ErrorKind::NotFound,
	}
}

pub(super) fn request(socket: &OsStr, chosen: &str, args: &[String], output: &str) -> io::Result<Option<(u8, Inputs)>> {
	let cwd = env::current_dir()?;
	// Reject obvious external writes here. Resolve all components in the parent,
	// where canonicalization does not add a trace stop for every directory.
	if !env::var_os("OUT_DIR").is_some_and(|out| cwd.join(output).starts_with(cwd.join(out))) {
		return Ok(None);
	}
	let Ok(umask) = umask() else { return Ok(None) };
	let Ok(mut data) = serde_json::to_vec(&Request {
		umask,
		chosen: chosen.to_owned(),
		args: args.to_vec(),
		cwd,
		env: env::vars_os().collect(),
	}) else {
		return Ok(None);
	};
	let Ok(mut client) = UnixStream::connect(socket) else {
		return Ok(None);
	};
	data.push(b'\n');
	client.write_all(&data)?;
	let mut bytes = Vec::new();
	io::Read::read_to_end(&mut client, &mut bytes)?;
	match serde_json::from_slice(&bytes)? {
		Response::Local => Ok(None),
		Response::Assembly { status, stdout, stderr } => {
			// Like a local exec, count this as a bypass and preserve termination by signal.
			let status = std::process::ExitStatus::from_raw(status);
			crate::telemetry::finish(crate::exit(status));
			io::stdout().write_all(&stdout)?;
			io::stderr().write_all(&stderr)?;
			if let Some(signal) = status.signal() {
				// SAFETY: the wait status supplies a signal number, and this single-threaded
				// trampoline is about to terminate. Exec would reset caught dispositions.
				unsafe {
					libc::signal(signal, libc::SIG_DFL);
					libc::raise(signal);
				}
				return Err(io::Error::other("could not forward compiler signal"));
			}
			Ok(Some((
				status
					.code()
					.ok_or_else(|| io::Error::other("invalid compiler status"))? as u8,
				Err("uncacheable assembly".into()),
			)))
		}
		Response::Done {
			code,
			files,
			stdout,
			stderr,
		} => {
			// The parent already published the compiler outcome, even if replay fails.
			crate::telemetry::probe();
			io::stdout().write_all(&stdout)?;
			io::stderr().write_all(&stderr)?;
			Ok(Some((code, files)))
		}
	}
}

// Cancelling a broker task must terminate the entire compiler group before reaping
// its leader. Only a completed wait for the pipes and pidfd disarms this guard.
struct Group(Option<std::process::Child>);

impl Drop for Group {
	fn drop(&mut self) {
		use rustix::process::{Pid, Signal, kill_process_group};
		if let Some(child) = &mut self.0 {
			let _ = kill_process_group(Pid::from_child(child), Signal::KILL);
			let _ = child.wait();
		}
	}
}

enum Execution {
	Pending,
	Started,
	Finished(Duration),
}

pub(super) struct Reply {
	execution: Execution,
	socket: tokio::net::UnixStream,
	pub(super) stdout: Vec<u8>,
	pub(super) stderr: Vec<u8>,
	upload: Option<(Option<Producer>, Submission)>,
}

impl Reply {
	pub(super) fn stage(
		&mut self,
		producer: Option<Producer>,
		mut submission: Submission,
		object: Vec<u8>,
	) -> Result<(), String> {
		// The script can rename or overwrite the object the moment it gets the response.
		let payload = &mut submission.outputs[0].payload;
		let Payload::File(path) = payload else {
			unreachable!("object is first")
		};
		let mode = fs::metadata(path)
			.map_err(|error| error.to_string())?
			.permissions()
			.mode();
		*payload = Payload::Bytes {
			data: object,
			mode: Mode::new(mode & 0o777).map_err(|error| error.to_string())?,
		};
		self.upload = Some((producer, submission));
		Ok(())
	}

	pub(super) async fn run(
		&mut self,
		mut command: Command,
	) -> io::Result<(std::process::ExitStatus, std::time::Duration, Vec<u8>, Vec<u8>)> {
		use rustix::process::{Pid, PidfdFlags, pidfd_open};
		let child = command
			.process_group(0)
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()?;
		self.execution = Execution::Started;
		let pid = Pid::from_child(&child);
		let mut group = Group(Some(child));
		let mut stdout = Vec::new();
		let mut stderr = Vec::new();
		// A helper can keep the pipes open after the leader exits. Keep watching for
		// disconnects, and keep the group ID reserved, until both pipes reach EOF.
		let completed = async {
			use tokio::net::unix::pipe::Receiver;
			let child = group.0.as_mut().expect("running compiler");
			let mut out = Receiver::from_owned_fd(child.stdout.take().expect("piped").into())?;
			let mut err = Receiver::from_owned_fd(child.stderr.take().expect("piped").into())?;
			let pidfd = pidfd_open(pid, PidfdFlags::empty())?;
			// SAFETY: AsyncFd owns the descriptor until deregistration.
			let fd = unsafe { tokio::io::unix::AsyncFd::register(pidfd) }?;
			tokio::try_join!(
				fd.readable(),
				out.read_to_end(&mut stdout),
				err.read_to_end(&mut stderr)
			)
			.map(drop)
		};
		let result = tokio::select! {
			result = completed => result,
			_ = self.socket.read_u8() => Err(io::Error::new(io::ErrorKind::ConnectionAborted, "compiler client disconnected")),
		};
		result?;
		let (status, cpu) = vango_cache::wait(&mut group.0.take().expect("running compiler"))?;
		self.execution = Execution::Finished(cpu);
		Ok((status, cpu, stdout, stderr))
	}
}

pub(super) fn command(compile: &Compile<'_>) -> Command {
	let mut command = Command::new(compile.action.cwd.join(&compile.identity[0]));
	command
		.current_dir(&compile.action.cwd)
		.env_clear()
		.envs(&compile.action.env)
		.args(&compile.invocation.programs[1..])
		.args(&compile.invocation.args);
	for name in [COMPILERS, REPORT, ROOTS, SOCKET, BROKER] {
		command.env_remove(name);
	}
	command
}

pub(crate) enum Outcome {
	Reported(Duration),
	Uncacheable(Duration),
}

async fn local(socket: &mut tokio::net::UnixStream) -> io::Result<Outcome> {
	socket.write_all(&serde_json::to_vec(&Response::Local)?).await?;
	Ok(Outcome::Reported(Duration::ZERO))
}

pub async fn handle(
	mut socket: tokio::net::UnixStream,
	parent: Arc<Action>,
	cache: Arc<Cache>,
	compilers: &BTreeMap<String, String>,
) -> io::Result<Outcome> {
	use tokio::io::AsyncBufReadExt;
	let mut buf = Vec::new();
	// Linux execve bounds argv and envp. Allow for JSON byte-array encoding.
	// SAFETY: sysconf reads a process limit and takes no pointers.
	let max = u64::try_from(unsafe { libc::sysconf(libc::_SC_ARG_MAX) }).map_err(io::Error::other)?;
	let mut reader = tokio::io::BufReader::new((&mut socket).take(max.saturating_mul(8)));
	reader.read_until(b'\n', &mut buf).await?;
	let Ok(Request {
		umask: mask,
		chosen,
		args,
		cwd,
		env,
	}) = serde_json::from_slice(&buf)
	else {
		return local(&mut socket).await;
	};
	let action = Arc::new(Action {
		cwd,
		env: env.into_iter().collect(),
		state: parent.state.clone(),
		roots: parent.roots.clone(),
		script: parent.script.clone(),
	});
	if umask().ok() != Some(mask)
		|| !compilers.values().any(|value| value == &chosen)
		|| !action.cwd.is_absolute()
		|| action.var("DEPENDENCIES_OUTPUT").is_some()
		|| action.var("SUNPRO_DEPENDENCIES").is_some()
	{
		return local(&mut socket).await;
	}
	let mut invocation = Invocation::parse(&chosen, &action.cwd);
	invocation.args.extend(args);
	let Some(compiler) = invocation.programs.last() else {
		return local(&mut socket).await;
	};
	let driver = Driver::of(compiler);
	let (source, output, debug, assembly) = match Plan::of(driver, &invocation.args) {
		Plan::Compile { source, output, debug } => (source, output, debug, false),
		Plan::UncachedAssembly { source, output } => (source, output, false, true),
		_ => return local(&mut socket).await,
	};
	if driver != Driver::Gnu
		|| !parent
			.var("OUT_DIR")
			.is_some_and(|dir| inside(&parent.cwd.join(dir), &action.cwd.join(&output)))
	{
		return local(&mut socket).await;
	}
	// Resolve the chosen compiler in the caller's directory and PATH, never the broker's.
	let Some(identity) = invocation
		.programs
		.iter()
		.map(|program| {
			let path = Path::new(program);
			if path.components().count() > 1 {
				return Some(action.cwd.join(path));
			}
			env::split_paths(action.var("PATH")?)
				.map(|dir| action.cwd.join(dir).join(path))
				.find(|path| path.is_file())
		})
		.collect::<Option<Vec<_>>>()
	else {
		return local(&mut socket).await;
	};
	let keyed = action
		.env
		.keys()
		.filter_map(|name| name.to_str())
		.filter(|name| keyed_env(name).is_some())
		.map(str::to_owned)
		.collect::<Vec<_>>();
	let roots = invocation.roots(&action, &output, debug);
	let compile = Compile {
		action,
		invocation: &invocation,
		driver,
		source: source.into(),
		output: output.clone().into(),
		identity: &identity,
		roots,
	};
	let mut reply = Reply {
		execution: Execution::Pending,
		socket,
		stdout: Vec::new(),
		stderr: Vec::new(),
		upload: None,
	};
	if assembly {
		let (status, cpu, stdout, stderr) = match reply.run(command(&compile)).await {
			Ok(done) => done,
			Err(_) if matches!(reply.execution, Execution::Pending) => return local(&mut reply.socket).await,
			Err(error) => return Err(error),
		};
		reply
			.socket
			.write_all(&serde_json::to_vec(&Response::Assembly {
				status: status.into_raw(),
				stdout,
				stderr,
			})?)
			.await?;
		return Ok(Outcome::Uncacheable(cpu));
	}
	let Ok(key) = compile.key(&keyed) else {
		return local(&mut reply.socket).await;
	};
	let mut delivery = Delivery::Broker(Box::new(reply));
	let result = crate::telemetry::broker(compile.serve(key, &cache, &mut delivery)).await;
	let Delivery::Broker(reply) = delivery else {
		unreachable!()
	};
	let Reply {
		execution,
		mut socket,
		stdout,
		stderr,
		upload,
	} = *reply;
	// Only an explicit Local response permits a retry. A lost reply might follow a completed compile.
	let (code, mut files) = match result {
		Ok(done) => done,
		Err(_) if matches!(execution, Execution::Pending) => return local(&mut socket).await,
		Err(error) => return Err(io::Error::other(error)),
	};
	if let Ok((paths, _)) = &mut files {
		paths.extend(identity);
	}
	socket
		.write_all(&serde_json::to_vec(&Response::Done {
			code,
			files,
			stdout,
			stderr,
		})?)
		.await?;
	drop(socket);
	if let Some((producer, submission)) = upload {
		native::store(&cache, producer, submission, &output).await;
	}
	Ok(Outcome::Reported(match execution {
		Execution::Pending => Duration::ZERO, // cache hit
		Execution::Finished(cpu) => cpu,
		Execution::Started => unreachable!("compiler returned without waiting"),
	}))
}
