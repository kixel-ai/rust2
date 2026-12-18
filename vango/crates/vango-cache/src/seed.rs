//! A seed is a local-only result. Its observations age independently of edits that reuse a local
//! session, and eviction of the result drops the observation with it.

use crate::{
	Artifact, CacheHit, Client, Digest, Error, Hasher, InputSet, Observation, Output, Payload, Result, Submission,
};
use std::{
	cmp::Reverse,
	collections::BTreeMap,
	fs, io,
	path::{Path, PathBuf},
	time::Duration,
};

/// Finalized rustc sessions under one invocation's incremental directory.
pub struct Seed {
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

impl Seed {
	/// Use an existing, exclusively owned incremental directory.
	pub fn new(dir: PathBuf) -> Self {
		Self { dir }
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

	/// Whether rustc can start from a finalized session, independent of publication eligibility.
	pub fn available(&self) -> io::Result<bool> {
		Ok(self.dir.try_exists()? && !self.sessions()?.is_empty())
	}

	/// Only the first compile in this worktree publishes a seed, even if it starts from another one's.
	pub async fn start(
		&self,
		readers: &[Client],
		invocation_key: Digest,
		mut digest: impl FnMut(&str) -> io::Result<Digest>,
		key: impl Fn(Digest, &InputSet) -> Digest,
	) -> Result<bool> {
		if self.available()? {
			return Ok(false);
		}
		let mut candidates = Vec::new();
		for client in readers {
			for set in client.input_sets_local(invocation(invocation_key)).await? {
				let score = set
					.0
					.iter()
					.filter(|(name, expected)| digest(name).is_ok_and(|digest| digest == **expected))
					.count();
				candidates.push((Reverse(score), client, action(key(invocation_key, &set))));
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

	async fn restore(&self, mut hit: CacheHit) -> Result<()> {
		let stage = tempfile::tempdir_in(&self.dir)?;
		let mut sessions = BTreeMap::new();
		for (index, output) in hit.result().outputs.clone().into_iter().enumerate() {
			let Artifact::File(name) = output.artifact else {
				return Err(Error::Corrupt("unexpected seed artifact"));
			};
			if Path::new(&name)
				.components()
				.any(|part| !matches!(part, std::path::Component::Normal(_)))
			{
				return Err(Error::Corrupt("invalid seed path"));
			}
			let mut parts = name.split('/');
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

	/// Package the finalized session under its compile key and discovery inputs.
	pub fn snapshot(&self, key: Digest, observation: Observation) -> Result<Option<Submission>> {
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

		Ok(Some(Submission {
			local_only: true,
			key: action(key),
			observation: Some(Observation {
				invocation: invocation(observation.invocation),
				inputs: observation.inputs,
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
