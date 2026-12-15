//! A verdict belongs to one target and one exact batch. Discovery always
//! runs, including when all the selected batches are hits.
use super::Launch;
use crate::{
	Session,
	cache::{Inputs, field, file_digest},
	exec::{Origin, Outputs},
	explain::Action,
	link,
};
use anyhow::Result;
use std::{
	collections::{BTreeMap, BTreeSet},
	env, fs,
	path::Path,
	process::Command,
	time::SystemTime,
};
use vango_cache::{Artifact, Digest, Hasher, Input, Output, Payload, Reads, telemetry::Lookup};

pub(super) struct Target<'a> {
	session: &'a Session,
	outputs: &'a Outputs,
	root: usize,
	key: Digest,
}

impl<'a> Target<'a> {
	pub fn new(session: &'a Session, outputs: &'a Outputs, root: usize, library: &Path) -> Result<Option<Self>> {
		let launch = outputs.tests.iter().find(|t| t.unit == root).unwrap();
		let mut hash = Hasher::new();
		hash.update(b"vango-test-v2");
		let unit = &session.graph.units[root];
		// Captured links omit the unified executable digest. A literal linker
		// argument can name an object whose bytes change without changing its path.
		if !launch.objects.is_empty()
			&& session.toolchain.platform(unit.kind).rustflags.iter().any(|flag| {
				let option = flag
					.strip_prefix("-C")
					.or_else(|| flag.strip_prefix("--codegen="))
					.unwrap_or(flag);
				matches!(
					option.split('=').next(),
					Some("link-arg" | "link-args" | "link_arg" | "link_args")
				) || flag.starts_with("-l")
					|| flag.starts_with("-L")
					|| flag.starts_with('@')
			}) {
			return Ok(None);
		}
		let Some(linker) = link::linker(session, unit.kind)?.digest else {
			return Ok(None);
		};
		hash.update(linker.as_bytes());
		field(&mut hash, session.toolchain.version.as_bytes());
		field(&mut hash, launch.package.as_bytes());
		field(&mut hash, launch.target.as_bytes());
		field(&mut hash, &serde_json::to_vec(&(&launch.objects, &launch.rlibs))?);
		if launch.objects.is_empty() {
			if launch.test_id.is_some() || launch.baseline_binary_digest.is_empty() {
				return Ok(None);
			}
			field(&mut hash, launch.baseline_binary_digest.as_bytes());
		}
		// The launch table records every patch on the shared executable.
		// Only a patch to this target or its linked closure affects this verdict.
		let mut patched = false;
		for i in std::iter::once(root).chain(link::linked(session, root, &outputs.built[root])) {
			let built = &outputs.built[i];
			patched |= matches!(built.origin, Origin::Kept | Origin::Spliced(_));
			// A build script can link an archive outside its output tree. Until
			// the linker reports that input, its directives alone are insufficient.
			if built.script.as_ref().is_some_and(|s| {
				!s.directives.link_args.is_empty()
					|| !s.directives.link_libs.is_empty()
					|| !s.directives.link_search.is_empty()
			}) {
				return Ok(None);
			}
			hash.update(built.digest.as_bytes());
		}
		if patched && launch.applied_patch_digests.is_empty() {
			return Ok(None);
		}
		let patches = if patched {
			launch.applied_patch_digests.as_slice()
		} else {
			&[]
		};
		field(&mut hash, &serde_json::to_vec(patches)?);
		hash.update(file_digest(&library.join("preload"))?.as_bytes());
		let Ok(cpu) = fs::read_to_string("/proc/cpuinfo") else {
			return Ok(None);
		};
		let caps = cpu
			.lines()
			.filter(|line| line.starts_with("Features") || line.starts_with("flags"))
			.collect::<BTreeSet<_>>();
		if caps.is_empty() {
			return Ok(None);
		}
		for line in caps {
			field(&mut hash, line.as_bytes())
		}
		Ok(Some(Self {
			session,
			outputs,
			root,
			key: hash.finalize(),
		}))
	}

	pub fn key(&self, launch: &Launch, command: &Command, names: &[String]) -> Result<Digest> {
		let mut hash = Hasher::new();
		hash.update(self.key.as_bytes());
		field(
			&mut hash,
			&serde_json::to_vec(&(&launch.invocation.args, names, launch.timeout))?,
		);
		let mut effective: BTreeMap<_, _> = env::vars_os().collect();
		for (name, value) in command.get_envs() {
			if let Some(value) = value {
				effective.insert(name.to_owned(), value.to_owned());
			} else {
				effective.remove(name);
			}
		}
		for (key, value) in effective {
			let name = key.as_encoded_bytes();
			field(&mut hash, name);
			if matches!(name, b"TMPDIR" | b"HOME" | b"TMP" | b"TEMP") {
				continue;
			}
			field(&mut hash, value.as_encoded_bytes());
			if name.starts_with(b"CARGO_BIN_EXE_") {
				let path = launch
					.mounts
					.map_or_else(|| value.clone().into(), |m| m.host(value.clone().into()));
				hash.update(file_digest(&path)?.as_bytes());
			}
		}
		Ok(hash.finalize())
	}

	fn inputs<'b>(&'b self, launch: &'b Launch) -> Inputs<'b> {
		Inputs {
			workspace: &self.session.workspace.root,
			target: &self.outputs.layouts.host.root,
			env: &launch.invocation.env,
			removed: &[],
		}
	}

	pub fn fetch(&self, launch: &Launch, key: Digest, batch: &Path) -> Result<Option<Vec<u8>>> {
		let mut action = Action::test(self.session, self.root, false);
		if let Lookup::Hit(hit) = self
			.outputs
			.cache
			.fetch(key, &self.inputs(launch), batch, &mut action)?
		{
			if self.session.verbose {
				eprintln!("      Cached test verdict {key}")
			}
			return Ok(Some(hit.stdout));
		}
		Ok(None)
	}

	pub fn store(
		&self,
		launch: &Launch,
		key: Digest,
		batch: &Path,
		reads: Reads,
		started: SystemTime,
		part: &super::batch::Part,
	) -> Result<()> {
		let lib = launch.library.as_ref().unwrap().path();
		let inputs = reads.replayable_inputs(|path| {
			path.strip_prefix(batch).is_ok_and(private_path)
				|| path
					.strip_prefix(&self.outputs.layouts.host.tmp)
					.is_ok_and(private_path)
				|| path.strip_prefix(lib).is_ok_and(private_path)
				|| path == Path::new("/dev/null")
		});
		let inputs = match inputs {
			Ok(inputs) => inputs,
			Err(reason) => {
				if self.session.verbose {
					eprintln!("vango: incomplete runtime observations for {key}: {reason}")
				}
				return Ok(());
			}
		};
		let map = self.inputs(launch);
		let mut names = BTreeSet::new();
		for input in inputs {
			let kind = match input {
				Input::File(_) => "fixture",
				Input::Absent(_) => "absent",
				Input::Directory(_) => "directory",
				Input::Listing(_) => "listing",
			};
			let Ok(path) = map.path(input.path()) else {
				return Ok(());
			};
			names.insert(format!("{kind}:{path}"));
		}
		if let Some(inputs) = map.observe(names, started)? {
			self.outputs.cache.commit(
				key,
				inputs,
				part.run.cpu,
				vec![Output {
					artifact: Artifact::Stdout,
					payload: Payload::Bytes {
						data: serde_json::to_vec(part)?,
						mode: vango_cache::Mode::READ_ONLY,
					},
				}],
			);
			if self.session.verbose {
				eprintln!("      Stored test verdict {key}")
			}
		}
		Ok(())
	}
}

// Never discard an observation reached through scratch/../fixture.
fn private_path(relative: &Path) -> bool {
	relative
		.components()
		.all(|part| matches!(part, std::path::Component::Normal(_)))
}
