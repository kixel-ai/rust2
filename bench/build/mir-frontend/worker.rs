// Linux spike only. The harness owns the listening socket on stdin and submits
// one trusted fixture at a time. Re-exec on environment or workspace changes.
use rustix::stdio::{dup2_stderr, dup2_stdout};
use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

pub fn serve() -> crate::Result<ExitCode> {
	let listener = UnixListener::from(io::stdin().as_fd().try_clone_to_owned()?);
	if env::args().nth(2).is_some() {
		let stream = UnixStream::from(io::stdout().as_fd().try_clone_to_owned()?);
		run(stream, env::args().skip(2).collect())?;
	}
	for request in listener.incoming() {
		let mut stream = request?;
		let mut data = String::new();
		stream.read_to_string(&mut data)?;
		let mut fields = data.split('\0');
		let cwd = fields.next().unwrap();
		let vars: Vec<_> = fields
			.by_ref()
			.take_while(|v| !v.is_empty())
			.map(|v| v.split_once('=').unwrap())
			.collect();
		let args: Vec<_> = fields.map(String::from).collect();
		if env::current_dir()? != std::path::Path::new(cwd)
			|| vars.iter().any(|(k, v)| env::var(k).as_deref() != Ok(*v))
		{
			// Keep the same PID and socket. Never mutate a running compiler's environment.
			dup2_stdout(&stream)?;
			return Err(Command::new(env::current_exe()?)
				.arg("--serve")
				.args(args)
				.current_dir(cwd)
				.envs(vars)
				.exec()
				.into());
		}
		run(stream, args)?;
	}
	Ok(ExitCode::SUCCESS)
}

fn run(mut stream: UnixStream, args: Vec<String>) -> crate::Result<()> {
	let log = std::path::Path::new(&args[2]);
	dup2_stderr(File::create(log)?)?;
	dup2_stdout(File::create(log.with_extension("macro"))?)?;
	let code = crate::cli(&args)?;
	io::stdout().flush()?;
	stream.write_all(&[u8::from(code != ExitCode::SUCCESS)])?;
	Ok(())
}
