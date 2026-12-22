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
use std::{collections::BTreeSet, fs, io::Write, path::Path, time::SystemTime};
use vango_cache::{Artifact, Digest, Hasher, Input, Output, Payload, Reads, telemetry::Lookup};

pub(super) struct Target<'a> {
	session: &'a Session,
	pub(super) outputs: &'a Outputs,
	pub(super) root: usize,
	key: Digest,
}

impl<'a> Target<'a> {
	// Coverage keys include the complete executable, including native objects
	// that the per-target batch verdict cannot account for.
	pub(super) fn coverage(session: &'a Session, outputs: &'a Outputs, root: usize, library: &Path) -> Result<Self> {
		let mut hash = Hasher::new();
		let unit = &session.graph.units[root];
		if outputs
			.layouts
			.get(unit.kind)
			.adapters
			.contains_key(&unit.profile.panic)
		{
			hash.update(include_bytes!("adapter.rs"));
		}
		Self::runtime(session, outputs, root, library, hash)?.ok_or_else(|| anyhow::anyhow!("missing CPU flags"))
	}

	pub fn new(session: &'a Session, outputs: &'a Outputs, root: usize, library: &Path) -> Result<Option<Self>> {
		let launch = outputs.tests.iter().find(|t| t.unit == root).unwrap();
		let mut hash = Hasher::new();
		hash.update(b"vango-test-v6-events-native");
		let unit = &session.graph.units[root];
		hash.update(include_bytes!("adapter.rs"));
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
		} else if let Some(native) = launch.native {
			field(&mut hash, native.as_bytes());
		} else {
			return Ok(None);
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
		Self::runtime(session, outputs, root, library, hash)
	}
	fn runtime(
		session: &'a Session,
		outputs: &'a Outputs,
		root: usize,
		library: &Path,
		mut hash: Hasher,
	) -> Result<Option<Self>> {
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

	pub fn key(&self, launch: &Launch, names: &[String]) -> Result<Option<Digest>> {
		let mut hash = Hasher::new();
		hash.update(self.key.as_bytes());
		field(
			&mut hash,
			&serde_json::to_vec(&(&launch.invocation.args, names, launch.timeout))?,
		);
		for (key, value) in &launch.environment {
			// Coverage runs an isolated image without the unified dispatcher.
			if names.is_empty() && key == link::TEST_ID {
				continue;
			}
			let name = key.as_encoded_bytes();
			field(&mut hash, name);
			field(&mut hash, value.as_encoded_bytes());
			if name.starts_with(b"CARGO_BIN_EXE_") {
				let path = launch
					.mounts
					.map_or_else(|| value.clone().into(), |m| m.host(value.clone().into()));
				let Ok(digest) = file_digest(&path) else {
					return Ok(None);
				};
				hash.update(digest.as_bytes());
			}
		}
		Ok(Some(hash.finalize()))
	}

	pub(super) fn inputs<'b>(&'b self, launch: &'b Launch) -> Inputs<'b> {
		Inputs {
			sysroot: None,
			script: None,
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
				writeln!(launch.stderr.lock().unwrap(), "      Cached test verdict {key}")?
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
		if let Some(inputs) = self.observations(launch, batch, reads, started)? {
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
				writeln!(launch.stderr.lock().unwrap(), "      Stored test verdict {key}")?
			}
		}
		Ok(())
	}
	pub(super) fn observations(
		&self,
		launch: &Launch,
		batch: &Path,
		reads: Reads,
		started: SystemTime,
	) -> Result<Option<vango_cache::InputSet>> {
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
					writeln!(
						launch.stderr.lock().unwrap(),
						"vango: incomplete runtime observations for test: {reason}"
					)?
				}
				return Ok(None);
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
				return Ok(None);
			};
			names.insert(format!("{kind}:{path}"));
		}
		map.observe(names, started)
	}
}

// Never discard an observation reached through scratch/../fixture.
fn private_path(relative: &Path) -> bool {
	relative
		.components()
		.all(|part| matches!(part, std::path::Component::Normal(_)))
}

pub(super) fn write_error(
	clients: Option<&vango_cache::cache::Cache>,
	error: anyhow::Error,
	mut stderr: impl Write,
) -> Result<()> {
	if clients.and_then(vango_cache::cache::Cache::local_tests).is_none() {
		return Err(error.context("cannot store test verdict"));
	}
	writeln!(stderr, "vango: cannot store test verdict: {error:#}")?;
	Ok(())
}

#[cfg(all(test, target_os = "linux"))]
mod test;
