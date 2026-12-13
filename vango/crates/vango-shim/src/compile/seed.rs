//! A seed is a local-only result. Its observations age independently of edits that reuse a local
//! session, and eviction of the result drops the observation with it.

use super::*;
use std::cmp::Reverse;

pub(super) struct Incremental {
	pub mounts: vango_cache::Mounts,
	dir: PathBuf,
}

fn domain(tag: &[u8], key: Digest) -> Digest {
	Hasher::new().update(tag).update(key.as_bytes()).finalize()
}

fn invocation(key: Digest) -> Digest {
	domain(b"vango-seed-invocation/1", key)
}

fn action(key: Digest) -> Digest {
	domain(b"vango-seed/1", key)
}

impl Incremental {
	pub fn prepare(cwd: &Path, out: &Path, unit: &Unit, key: &mut Hasher) -> Option<Self> {
		let parent = unit.incremental.as_ref()?;
		// Replaying an expanded @ argument would expand it a second time. Rustc's own
		// rpath calculation also needs the original layout between outputs and dylibs.
		if !cfg!(target_os = "linux") || unit.args.iter().any(|(_, arg)| arg.starts_with('@')) || unit.rpath {
			return None;
		}
		let mut mounted = key.clone();
		mounted.update(b"vango-mounts/2");
		let dir = cwd.join(parent).join(format!("vango-{}", mounted.finalize().to_hex()));
		fs::create_dir_all(&dir).ok()?;
		let mounts = vango_cache::Mounts::probe(cwd, out, &dir, target_dir(out, unit.target.as_deref())).ok()?;
		mounted.update(mounts.cwd().as_os_str().as_encoded_bytes());
		*key = mounted;
		Some(Self { mounts, dir })
	}

	/// Rustc puts each finalized session in `<crate>/s-<timestamp>-<random>-<hash>`.
	fn sessions(&self) -> io::Result<Vec<PathBuf>> {
		let mut sessions = Vec::new();
		for krate in fs::read_dir(&self.dir)? {
			let krate = krate?;
			if !krate.file_type()?.is_dir() {
				continue;
			}
			for session in fs::read_dir(krate.path())? {
				let session = session?;
				if session.file_type()?.is_dir() && session.file_name().to_str().and_then(lock_name).is_some() {
					sessions.push(session.path());
				}
			}
		}
		Ok(sessions)
	}

	/// Only the first compile in this worktree publishes a seed, even if it starts from another one's.
	pub async fn start(&self, cache: &Cache, session: &Session<'_>) -> vango_cache::Result<bool> {
		if !self.sessions()?.is_empty() {
			return Ok(false);
		}
		let mut candidates = Vec::new();
		for client in cache.readers() {
			for set in client.input_sets_local(invocation(session.invocation)).await? {
				let score = set
					.0
					.iter()
					.filter(|(name, expected)| session.resolver.digest(name).is_ok_and(|digest| digest == **expected))
					.count();
				candidates.push((Reverse(score), client, action(native::key(session.invocation, &set))));
			}
		}
		// Stable sorting keeps the newest observation first on ties.
		candidates.sort_by_key(|(score, _, _)| *score);
		for (_, client, key) in candidates {
			if let Some(hit) = client.lookup_local(key).await? {
				self.restore(hit).await?;
				break;
			}
		}
		Ok(true)
	}

	async fn restore(&self, mut hit: CacheHit) -> vango_cache::Result<()> {
		let stage = tempfile::tempdir_in(&self.dir)?;
		let mut sessions = BTreeMap::new();
		for (index, output) in hit.result().outputs.clone().into_iter().enumerate() {
			let Artifact::File(name) = output.artifact else {
				return Err(Error::Corrupt("unexpected seed artifact"));
			};
			let mut parts = checked(&name)?.split('/');
			let (Some(krate), Some(session), Some(file), None) =
				(parts.next(), parts.next(), parts.next(), parts.next())
			else {
				return Err(Error::Corrupt("invalid seed path"));
			};
			let lock = lock_name(session).ok_or(Error::Corrupt("invalid session name"))?;
			if krate.is_empty() || file.is_empty() || file.ends_with(".lock") {
				return Err(Error::Corrupt("invalid seed file"));
			}
			let relative = Path::new(krate).join(session);
			fs::create_dir_all(stage.path().join(&relative))?;
			hit.restore(index, stage.path().join(name.as_str())).await?;
			sessions.insert(relative, self.dir.join(krate).join(lock));
		}
		// Rustc opens a source session's lock without O_CREAT. Create a fresh empty one here and
		// expose only fully restored session directories, even if a transfer is interrupted.
		for (relative, lock) in sessions {
			fs::create_dir_all(lock.parent().expect("lock has a crate directory"))?;
			fs::File::create_new(lock)?;
			fs::rename(stage.path().join(&relative), self.dir.join(&relative))?;
		}
		hit.finish(true).await
	}

	pub fn snapshot(&self, compile: &Submission) -> vango_cache::Result<Option<Submission>> {
		let mut outputs = Vec::new();
		for session in self.sessions()? {
			for file in fs::read_dir(session)? {
				let file = file?;
				if !file.file_type()?.is_file() || file.path().extension().is_some_and(|ext| ext == "lock") {
					continue;
				}
				let path = file.path();
				let name = path
					.strip_prefix(&self.dir)
					.expect("inside unit")
					.to_str()
					.ok_or(Error::Invalid("non-UTF-8 session file"))?;
				outputs.push(Output {
					artifact: Artifact::File(name.to_owned()),
					payload: Payload::File(path),
				});
			}
		}
		if outputs.is_empty() {
			return Ok(None);
		}
		let observation = compile.observation.as_ref().expect("compile records its inputs");
		Ok(Some(Submission {
			local_only: true,
			key: action(compile.key),
			observation: Some(Observation {
				invocation: invocation(observation.invocation),
				inputs: observation.inputs.clone(),
			}),
			cpu_time: Duration::ZERO,
			outputs,
		}))
	}
}

fn lock_name(session: &str) -> Option<String> {
	let (prefix, hash) = session.rsplit_once('-')?;
	(session.starts_with("s-") && prefix.matches('-').count() == 2 && hash != "working")
		.then(|| format!("{prefix}.lock"))
}
