//! Foreign actions explicitly declare exclusive outputs and promise relocatable, deterministic results.

use crate::{
	cache::{Inputs, action_key, field, restore},
	rustc::utf8,
};
use anyhow::{Context, Result, ensure};
use std::{
	collections::{BTreeMap, BTreeSet},
	env,
	ffi::OsString,
	fs,
	io::{self, Write},
	path::{Component, Path, PathBuf},
	process::{Command, ExitCode, Output, Stdio},
	time::SystemTime,
};
use vango_cache::{
	Artifact, Digest, Hasher, Input, InputSet, Mode, Observation, Payload, Submission, Trace, cache::Cache,
	telemetry::Lookup,
};

#[derive(clap::Args)]
pub struct Action {
	/// Check tracing and local daemon access without executing an action.
	#[arg(long, exclusive = true)]
	probe: bool,
	/// File or tree read by the action. Repeat for multiple inputs.
	#[arg(long, required = true)]
	inputs: Vec<PathBuf>,
	/// Exclusive file or tree to replace, relative to the working directory. Repeat as needed.
	#[arg(long)]
	outputs: Vec<PathBuf>,
	/// Apply the compiler input contract to a read-only lint or compilation.
	#[arg(long, conflicts_with = "outputs")]
	compiler: bool,
	/// Report cache disposition and producer CPU time.
	#[arg(long)]
	verbose: bool,
	#[arg(last = true, required = true)]
	command: Vec<OsString>,
}

impl Action {
	pub fn run(self) -> Result<ExitCode> {
		if self.probe {
			Trace::probe()?;
			let cache = Cache::discover()?;
			let reader = cache.readers().first().context("no readable cache")?;
			// Role sockets need read access, not administrative status access.
			tokio::runtime::Builder::new_current_thread()
				.enable_all()
				.build()?
				.block_on(reader.input_sets_local(Hasher::new().finalize()))?;
			return Ok(ExitCode::SUCCESS);
		}
		let root = env::current_dir()?;
		for (i, path) in self.outputs.iter().enumerate() {
			ensure!(
				path.file_name().is_some()
					&& path.components().all(|c| matches!(c, Component::Normal(_)))
					&& !self
						.outputs
						.iter()
						.enumerate()
						.any(|(j, p)| i != j && path.starts_with(p)),
				"expected disjoint relative output paths"
			);
			let parent = root.join(path.parent().unwrap());
			ensure!(
				parent.canonicalize()? == parent,
				"output parent must be a real directory"
			);
			for input in &self.inputs {
				let input = root.join(input).canonicalize()?;
				ensure!(
					!input.starts_with(root.join(path)) && !root.join(path).starts_with(input),
					"overlapping input and output"
				);
			}
		}
		// Socket discovery needs XDG_RUNTIME_DIR. The action sees exactly
		// the environment we key, including on an offline run.
		let environment: BTreeMap<_, _> = env::vars_os()
			.filter(|(key, _)| !matches!(key.to_str(), Some("PWD" | "OLDPWD" | "SHLVL" | "_" | "XDG_RUNTIME_DIR")))
			.collect();
		let command = || {
			let mut cmd = Command::new(&self.command[0]);
			cmd.args(&self.command[1..])
				.env_clear()
				.envs(&environment)
				.stdin(Stdio::null());
			cmd
		};
		let map = Inputs {
			sysroot: None,
			script: None,
			workspace: &root,
			target: &root,
			env: &BTreeMap::new(),
			removed: &[],
		};
		let result = if let Ok(cache) = Cache::discover()
			&& Trace::probe().is_ok()
			&& let Ok(key) = self.invocation(&map, &environment)
			&& let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build()
		{
			runtime.block_on(self.cached(command, &map, &cache, key))?
		} else {
			self.clear()?;
			command().output()?
		};
		io::stdout().write_all(&result.stdout)?;
		io::stderr().write_all(&result.stderr)?;
		Ok(ExitCode::from(
			result.status.code().and_then(|n| u8::try_from(n).ok()).unwrap_or(1),
		))
	}

	fn clear(&self) -> io::Result<()> {
		for path in &self.outputs {
			match fs::symlink_metadata(path) {
				Ok(m) if m.is_dir() => fs::remove_dir_all(path)?,
				Ok(_) => fs::remove_file(path)?,
				Err(e) if e.kind() == io::ErrorKind::NotFound => (),
				Err(e) => return Err(e),
			}
		}
		Ok(())
	}

	fn invocation(
		&self,
		map: &Inputs,
		environment: &BTreeMap<OsString, OsString>,
	) -> Result<(Digest, BTreeSet<String>)> {
		let mut hash = Hasher::new();
		hash.update(b"vango-foreign-v3\0");
		field(&mut hash, env::consts::ARCH.as_bytes());
		if self.compiler {
			field(&mut hash, b"compiler");
		}
		let program = vango_cache::which_in(&self.command[0], &[])?;
		let mut names = BTreeSet::from([format!("fixture:{}", map.path(&map.workspace.join(program))?)]);
		hash.update(&(self.command.len() as u64).to_le_bytes());
		for arg in &self.command {
			let path = Path::new(arg);
			if let Ok(relative) = path.strip_prefix(map.workspace) {
				hash.update(&[1]);
				field(&mut hash, relative.as_os_str().as_encoded_bytes());
			} else {
				hash.update(&[0]);
				field(&mut hash, arg.as_encoded_bytes());
			}
		}
		for path in &self.inputs {
			names.insert(format!("tree:{}", map.path(&map.workspace.join(path))?));
		}
		field(&mut hash, &serde_json::to_vec(&names)?);
		field(&mut hash, &serde_json::to_vec(&self.outputs)?);
		for (key, value) in environment {
			field(&mut hash, key.as_encoded_bytes());
			// Development shells put checkout-local shims on PATH and nextest
			// prepends its build directory to LD_LIBRARY_PATH. Trace the tools
			// and libraries actually selected from these ordered search paths.
			if matches!(key.to_str(), Some("PATH" | "LD_LIBRARY_PATH")) {
				let paths = env::split_paths(value)
					.map(|p| map.path(&p))
					.collect::<Result<Vec<_>>>()?;
				field(&mut hash, &serde_json::to_vec(&paths)?);
			} else {
				field(&mut hash, value.as_encoded_bytes());
			}
		}
		Ok((hash.finalize(), names))
	}

	async fn cached(
		&self,
		command: impl Fn() -> Command,
		map: &Inputs<'_>,
		cache: &Cache,
		(invocation, mut names): (Digest, BTreeSet<String>),
	) -> Result<Output> {
		let found = cache
			.find(invocation, async |inputs| {
				Ok(if map.matches(inputs)? {
					Some(action_key(invocation, inputs))
				} else {
					None
				})
			})
			.await;
		if let Ok(Lookup::Hit(hit)) = found
			&& let Ok(stage) = tempfile::Builder::new()
				.prefix(".vango-stage-")
				.tempdir_in(map.workspace)
		{
			let cpu = hit.result().cpu_time;
			match restore(hit, InputSet::default(), stage.path()).await {
				Ok(result) if self.outputs.iter().all(|p| stage.path().join(p).exists()) => {
					self.clear()?;
					if self
						.outputs
						.iter()
						.all(|path| fs::rename(stage.path().join(path), path).is_ok())
					{
						if self.verbose {
							eprintln!("hit cpu={cpu:?}")
						}
						return Ok(Output {
							stdout: result.stdout,
							stderr: result.stderr,
							status: Default::default(),
						});
					}
				}
				_ => {}
			}
		}
		self.clear()?;
		let started = SystemTime::now();
		let mut cmd = command();
		cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
		let Ok((mut child, trace)) = Trace::spawn(cmd) else {
			return Ok(command().output()?);
		};
		let stdout = child.stdout.take().unwrap();
		let stderr = child.stderr.take().unwrap();
		let out = std::thread::spawn(move || read(stdout));
		let stderr = read(stderr)?;
		let (status, cpu) = child.wait()?;
		let output = Output {
			status,
			stdout: out.join().unwrap()?,
			stderr,
		};
		if self.verbose {
			eprintln!("miss cpu={cpu:?}")
		}
		if status.success() {
			let publish = async {
				let reads = trace.finish()?;
				let inputs = if self.compiler {
					reads.compiler_inputs()?
				} else if self.outputs.is_empty() {
					reads
						.replayable_inputs(|p| p == Path::new("/dev/null"))
						.map_err(anyhow::Error::msg)?
				} else {
					reads.inputs(&self.outputs.iter().map(|p| map.workspace.join(p)).collect::<Vec<_>>())?
				};
				// A Go link probes thousands of siblings under the toolchain.
				// Send their common parent once so the observation fits an IPC frame.
				let mut siblings = BTreeMap::<_, BTreeSet<_>>::new();
				for input in inputs {
					let kind = match input {
						Input::File(_) => "fixture",
						Input::Listing(_) => "listing",
						Input::Directory(_) => "directory",
						Input::Absent(_) => "absent",
					};
					let name = format!("{kind}:{}", map.path(input.path())?);
					if let Some((parent, leaf)) = name.rsplit_once('/') {
						siblings.entry(parent.to_owned()).or_default().insert(leaf.to_owned());
					} else {
						names.insert(name);
					}
				}
				for (parent, leaves) in siblings {
					if leaves.len() == 1 {
						names.insert(format!("{parent}/{}", leaves.first().unwrap()));
					} else {
						names.insert(format!("siblings:{}", serde_json::to_string(&(parent, leaves))?));
					}
				}
				let inputs = map.observe(names, started)?.context("unstable inputs")?;
				let mut files = vec![];
				for path in &self.outputs {
					collect(path, &mut files)?;
				}
				ensure!(
					map.embedded_roots(&output.stdout, &files)?.is_empty()
						&& map.embedded_roots(&output.stderr, &[])?.is_empty(),
					"embedded checkout path"
				);
				let mut outputs = Vec::new();
				for path in files {
					outputs.push(vango_cache::Output {
						artifact: Artifact::File(utf8(&path)?.to_owned()),
						payload: Payload::File(path),
					});
				}
				for (artifact, bytes) in [(Artifact::Stdout, &output.stdout), (Artifact::Stderr, &output.stderr)] {
					outputs.push(vango_cache::Output {
						artifact,
						payload: Payload::Bytes {
							data: bytes.clone(),
							mode: Mode::READ_ONLY,
						},
					});
				}
				let submission = Submission {
					local_only: false,
					key: action_key(invocation, &inputs),
					observation: Some(Observation { invocation, inputs }),
					cpu_time: cpu,
					outputs,
				};
				if let Some(commit) = cache.begin(submission).await? {
					commit.finish().await?;
				}
				Ok::<_, anyhow::Error>(())
			}
			.await;
			if self.verbose
				&& let Err(e) = publish
			{
				eprintln!("uncached: {e:#}")
			}
		} else {
			let _ = trace.finish();
		}
		Ok(output)
	}
}

fn collect(path: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
	let meta = fs::symlink_metadata(path)?;
	if meta.is_dir() {
		let before = files.len();
		for entry in fs::read_dir(path)? {
			collect(&entry?.path(), files)?;
		}
		ensure!(files.len() > before, "empty output directory");
	} else {
		ensure!(meta.is_file(), "non-file output");
		files.push(path.to_owned());
	}
	Ok(())
}

fn read(mut reader: impl io::Read) -> io::Result<Vec<u8>> {
	let mut bytes = Vec::new();
	reader.read_to_end(&mut bytes)?;
	Ok(bytes)
}
