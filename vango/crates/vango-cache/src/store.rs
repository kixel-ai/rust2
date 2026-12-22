use std::{
	collections::{BTreeSet, HashMap},
	fs::{self, File, OpenOptions},
	io::{self, Seek},
	path::{Path, PathBuf},
	sync::{Arc, Mutex, MutexGuard},
	time::Duration,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, de::IgnoredAny};
use tempfile::TempDir;

use crate::{
	ActionResult, CommitOutcome, Digest, Error, Gc, Hasher, Namespace, Result, Stats,
	model::{INLINE, RECENT_SETS},
};

#[cfg(windows)]
mod windows;

const EVICTION_BATCH: u64 = 64;
/// Log pages after which a checkpoint copies them into the database, SQLite's own default.
const CHECKPOINT_PAGES: std::ffi::c_int = 1000;
/// How long a truncating checkpoint waits for the other connection.
const CHECKPOINT_WAIT: Duration = Duration::from_secs(30);
const MARKER: &str = ".vango-cache-v1";
/// The staged copy of a commit's validated action record, beside its numbered outputs.
const RECORD: &str = "record.json";
#[cfg(unix)]
const SEALED: u32 = 0o444;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Scope {
	pub namespace: Namespace,
	pub uid: u32,
	pub local_only: bool,
}

impl Scope {
	pub(crate) fn remote(self) -> bool {
		!self.local_only && self.namespace.remote()
	}

	fn name(self) -> String {
		let name: String = match self.namespace {
			Namespace::Local => "local".into(),
			Namespace::Agent => format!("agent-v2/{}", self.uid),
			Namespace::Public => "public".into(),
			Namespace::Private => "private".into(),
			Namespace::ReleasePublic => "release/public".into(),
			Namespace::ReleasePrivate => "release/private".into(),
		};
		// Hub reads and imports always use the shared scope, even on a host that also builds locally.
		if self.local_only {
			format!("local-only/{name}")
		} else {
			name
		}
	}
}

pub(crate) struct Store {
	root: PathBuf,
	limit: u64,
	state: Mutex<State>,
	pins: Mutex<HashMap<(Scope, Digest), usize>>,
	stats: Mutex<crate::Counters>,
	checkpoint: std::sync::mpsc::SyncSender<Checkpoint>,
	_lock: File,
}

struct State {
	db: Connection,
	clock: i64,
	touches: HashMap<(Scope, Digest), (i64, i64)>,
	// Only recovery adds entries. Every new installation was hashed while staging.
	unverified: HashMap<Digest, u64>,
}

/// A pinned action. It holds only metadata, so an idle restore costs the daemon about 80 bytes.
pub(crate) struct Lease {
	store: Arc<Store>,
	scope: Scope,
	key: Digest,
	/// The tick that inserted the leased action, so a replacement under the same key never answers for it.
	pub created: i64,
	cpu_time: Duration,
	outputs: usize,
}

/// The fields of a stored record a lease keeps, read without building its observation or output list.
#[derive(Deserialize)]
struct Summary {
	cpu_time: Duration,
	outputs: Vec<IgnoredAny>,
}

pub(crate) struct Staged {
	pub dir: TempDir,
	/// Each large output's digest, in output order.
	pub digests: Vec<Digest>,
}

pub(crate) enum Delivery {
	Inline(Vec<u8>),
	/// A checked blob: its open file for Unix clients, or its path for a same-account Windows client.
	Blob {
		#[cfg(unix)]
		file: File,
		#[cfg(windows)]
		path: PathBuf,
	},
}

impl Store {
	/// Persist the last hit per action since the previous batch.
	pub fn flush_touches(&self) -> Result<()> {
		self.state().flush_touches()
	}

	pub fn open(root: &Path, limit: u64) -> Result<Self> {
		if limit <= INLINE || limit > i64::MAX as u64 / 2 {
			return Err(Error::Invalid("cache budget is outside the supported range"));
		}
		let created = private_dir(root)?;
		let root = root.canonicalize()?;
		#[cfg(unix)]
		anchored(&root)?;
		let marker = root.join(MARKER);
		if !marker.try_exists()? {
			// Windows trusts only a directory whose protected ACL vangod set itself.
			if cfg!(windows) && !created {
				return Err(Error::Invalid("Windows cache directory must be created by vangod"));
			}
			if fs::read_dir(&root)?.next().transpose()?.is_some() {
				return Err(Error::Invalid("cache directory must be empty or contain a Vango store"));
			}
		}
		let lock = OpenOptions::new()
			.create(true)
			.truncate(false)
			.write(true)
			.open(marker)?;
		lock.try_lock().map_err(io::Error::from)?;

		let cas = root.join("cas");
		let staging = root.join("staging");
		fs::create_dir_all(&cas)?;
		remove_staging(&staging)?;
		fs::create_dir(&staging)?;
		sync_dir(&root)?;

		let index = root.join("index.sqlite");
		let mut db = Connection::open(&index)?;
		db.execute_batch(
			"PRAGMA auto_vacuum=INCREMENTAL;
			 PRAGMA journal_mode=WAL;
			 PRAGMA synchronous=NORMAL;
			 -- Commits that outpace a checkpoint grow the log past its usual size, which a restart trims back.
			 PRAGMA journal_size_limit=16777216;
			 PRAGMA cache_size=-8192;
			 PRAGMA temp_store=FILE;
			 PRAGMA mmap_size=0;
			 PRAGMA foreign_keys=ON;
			 CREATE TABLE IF NOT EXISTS actions (
			   scope TEXT NOT NULL,
			   key BLOB NOT NULL,
			   used INTEGER NOT NULL,
			   created INTEGER NOT NULL,
			   record BLOB NOT NULL,
			   size INTEGER NOT NULL,
			   PRIMARY KEY(scope, key)
			 ) WITHOUT ROWID;
			 CREATE INDEX IF NOT EXISTS oldest ON actions(used);
			 CREATE TABLE IF NOT EXISTS blobs (
			   digest BLOB PRIMARY KEY,
			   refs INTEGER NOT NULL CHECK(refs >= 0),
			   size INTEGER NOT NULL
			 ) WITHOUT ROWID;
			 CREATE INDEX IF NOT EXISTS unreferenced ON blobs(refs) WHERE refs = 0;
			 CREATE TABLE IF NOT EXISTS outputs (
			   scope TEXT NOT NULL,
			   key BLOB NOT NULL,
			   ordinal INTEGER NOT NULL,
			   data BLOB,
			   digest BLOB REFERENCES blobs(digest),
			   PRIMARY KEY(scope, key, ordinal),
			   FOREIGN KEY(scope, key) REFERENCES actions(scope, key) ON DELETE CASCADE,
			   CHECK((data IS NULL) != (digest IS NULL))
			 ) WITHOUT ROWID;
			 CREATE INDEX IF NOT EXISTS output_digest ON outputs(digest) WHERE digest IS NOT NULL;
			 CREATE TABLE IF NOT EXISTS observations (
			   scope TEXT NOT NULL,
			   invocation BLOB NOT NULL,
			   used INTEGER NOT NULL,
			   key BLOB NOT NULL,
			   inputs BLOB NOT NULL,
			   PRIMARY KEY(scope, invocation, used),
			   FOREIGN KEY(scope, key) REFERENCES actions(scope, key) ON DELETE CASCADE
			 ) WITHOUT ROWID;
			 CREATE INDEX IF NOT EXISTS observed_action ON observations(scope, key);
			 CREATE TABLE IF NOT EXISTS usage (bytes INTEGER NOT NULL);
			 INSERT INTO usage SELECT 0 WHERE NOT EXISTS (SELECT 1 FROM usage);",
		)?;
		// A checkpoint syncs the database to disk, which on a busy host can take a second, so it runs on its
		// own connection rather than in the commit that fills the log, which holds the index lock that every
		// lookup waits for. This hook replaces SQLite's own checkpoint after a commit.
		let checkpoint = checkpointer(&index)?;
		let due = checkpoint.clone();
		db.wal_hook(Some(move |_: &mut rusqlite::hooks::Wal, pages| {
			if pages >= CHECKPOINT_PAGES {
				// A full channel means a checkpoint is already due.
				let _ = due.try_send(Checkpoint::Due);
			}
			Ok(())
		}))?;
		// A recommit gives an observation a newer tick than its action's, so the clock resumes past both.
		let clock = db.query_row(
			"SELECT MAX((SELECT COALESCE(MAX(used), 0) FROM actions), (SELECT COALESCE(MAX(used), 0) FROM observations))",
			[],
			|row| row.get(0),
		)?;
		let mut id = [0; 16];
		aws_lc_rs::rand::fill(&mut id).map_err(|_| io::Error::other("generating cache reset ID"))?;
		let store = Self {
			root,
			limit,
			state: Mutex::new(State {
				db,
				clock,
				touches: HashMap::new(),
				unverified: HashMap::new(),
			}),
			pins: Mutex::new(HashMap::new()),
			stats: Mutex::new(crate::Counters {
				reset_id: u128::from_le_bytes(id).to_string(),
				local_hits: 0,
				local_misses: 0,
				remote_hits: 0,
				compile_cpu_ns_saved: 0,
				damaged_blobs: 0,
			}),
			checkpoint,
			_lock: lock,
		};
		store.recover()?;
		Ok(store)
	}

	fn state(&self) -> MutexGuard<'_, State> {
		self.state.lock().expect("cache index lock poisoned")
	}

	fn blob_path(&self, digest: Digest) -> PathBuf {
		let hex = digest.to_hex();
		self.root
			.join("cas")
			.join(&hex[..2])
			.join(&hex[2..4])
			.join(hex.as_str())
	}

	fn recover(&self) -> Result<()> {
		let mut state = self.state();
		let mut damaged = Vec::new();
		let State { db, unverified, .. } = &mut *state;
		let mut query = db.prepare("SELECT digest, size FROM blobs WHERE refs > 0")?;
		let mut rows = query.query([])?;
		while let Some(row) = rows.next()? {
			let digest = decode_digest(&row.get::<_, Vec<u8>>(0)?)?;
			let size = db_size(row, 1)?;
			if open_blob(&self.blob_path(digest), size)?.is_some() {
				unverified.insert(digest, size);
			} else {
				damaged.push(digest);
			}
		}
		drop(rows);
		drop(query);
		self.invalidate(&mut state, &damaged)?;
		state.db.execute("DELETE FROM blobs WHERE refs = 0", [])?;

		// Keep only indexed blobs at their digest paths. Anything else under cas/ is abandoned or foreign.
		let mut known = state.db.prepare("SELECT 1 FROM blobs WHERE digest = ?1")?;
		let directories = |path: &Path| -> Result<Vec<PathBuf>> {
			let mut kept = Vec::new();
			for entry in fs::read_dir(path)? {
				let entry = entry?;
				if entry.file_type()?.is_dir() {
					kept.push(entry.path());
				} else {
					discard(&entry.path())?;
				}
			}
			Ok(kept)
		};
		for prefix in directories(&self.root.join("cas"))? {
			for suffix in directories(&prefix)? {
				for blob in fs::read_dir(suffix)? {
					let blob = blob?.path();
					let digest = blob
						.file_name()
						.and_then(|name| name.to_str())
						.and_then(|name| name.parse::<Digest>().ok())
						.filter(|digest| self.blob_path(*digest) == blob);
					let indexed = match digest {
						Some(digest) => known.exists([digest.as_bytes().as_slice()])?,
						None => false,
					};
					if !indexed {
						discard(&blob)?;
					}
				}
			}
		}
		Ok(())
	}

	/// Check a recovered blob before serving or sharing it. Callers must recheck their lease or
	/// scope after dropping the index lock. A concurrent repair is always a fresh, verified upload.
	fn verify<'a>(
		&'a self,
		state: MutexGuard<'a, State>,
		digest: Digest,
		size: u64,
	) -> Result<(MutexGuard<'a, State>, Option<File>)> {
		drop(state);
		let Some(mut file) = open_blob(&self.blob_path(digest), size)? else {
			let mut state = self.state();
			if state.unverified.contains_key(&digest) {
				self.invalidate(&mut state, &[digest])?;
			}
			return Ok((state, None));
		};
		let actual = Hasher::new().update_reader(&mut file)?.finalize();
		file.rewind()?;
		let mut state = self.state();
		if actual != digest {
			drop(file);
			if state.unverified.contains_key(&digest) {
				self.invalidate(&mut state, &[digest])?;
			}
			return Ok((state, None));
		}
		state.unverified.remove(&digest);
		Ok((state, Some(file)))
	}

	/// Report damaged referenced blobs and drop every action using them in one transaction, so a later
	/// repair of the same digest cannot revive an action recorded against the damaged copy.
	fn invalidate(&self, state: &mut State, damaged: &[Digest]) -> Result<()> {
		if damaged.is_empty() {
			return Ok(());
		}
		let tx = state.db.transaction()?;
		let mut victims = BTreeSet::new();
		{
			let mut users = tx.prepare(
				"SELECT DISTINCT actions.scope, actions.key, actions.size FROM outputs
				   JOIN actions ON actions.scope = outputs.scope AND actions.key = outputs.key
				   WHERE outputs.digest = ?1",
			)?;
			for digest in damaged {
				let mut rows = users.query([digest.as_bytes().as_slice()])?;
				while let Some(row) = rows.next()? {
					victims.insert((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?, db_size(row, 2)?));
				}
			}
		}
		let mut freed = 0;
		for (scope, key, size) in &victims {
			remove_action(&tx, scope, key)?;
			freed += size;
		}
		let (dead, blob_bytes) = drop_unreferenced(&tx)?;
		tx.execute("UPDATE usage SET bytes = bytes - ?1", [(freed + blob_bytes) as i64])?;
		tx.commit()?;
		for digest in &dead {
			state.unverified.remove(digest);
			discard(&self.blob_path(*digest))?;
		}
		for digest in damaged {
			eprintln!("vangod: damaged blob {digest}");
		}
		eprintln!("vangod: invalidated {} actions using damaged blobs", victims.len());
		let mut stats = self.stats.lock().expect("stats lock poisoned");
		stats.damaged_blobs = stats.damaged_blobs.saturating_add(damaged.len() as u64);
		Ok(())
	}

	/// Stage a commit with its validated record, so its upload holds only a chunk buffer in memory.
	pub fn begin(&self, record: &[u8]) -> Result<Staged> {
		let dir = tempfile::tempdir_in(self.root.join("staging"))?;
		fs::write(dir.path().join(RECORD), record)?;
		Ok(Staged {
			dir,
			digests: Vec::new(),
		})
	}

	pub fn commit(&self, scope: Scope, staged: Staged) -> Result<CommitOutcome> {
		Ok(self.commit_tracked(scope, staged)?.0)
	}

	/// The commit tick matches a lease's creation tick only if this commit inserted that record.
	pub fn commit_tracked(&self, scope: Scope, staged: Staged) -> Result<(CommitOutcome, i64)> {
		let metadata = fs::read(staged.dir.path().join(RECORD))?;
		let result: ActionResult = serde_json::from_slice(&metadata)?;
		let observation = result
			.observation
			.as_ref()
			.map(|observation| Ok::<_, Error>((observation.invocation, serde_json::to_vec(&observation.inputs)?)))
			.transpose()?;
		let inline_size = result
			.outputs
			.iter()
			.filter(|output| output.size < INLINE)
			.map(|output| output.size)
			.sum::<u64>();
		let size = metadata.len() as u64 + inline_size;
		let mut added = size;
		// The upload hashed each large output in order.
		let mut hashed = staged.digests.iter().copied();
		let digests = result
			.outputs
			.iter()
			.map(|output| {
				if output.size < INLINE {
					return Ok(None);
				}
				hashed
					.next()
					.map(Some)
					.ok_or(Error::Corrupt("staged digests differ from the record"))
			})
			.collect::<Result<Vec<_>>>()?;
		if hashed.next().is_some() {
			return Err(Error::Corrupt("staged digests differ from the record"));
		}
		let scope = scope.name();
		let key = result.key.as_bytes().as_slice();
		// An upload omits a blob it was told this scope holds. Anything else could read or probe another
		// scope's blob by naming its digest, so this runs before any global lookup or install.
		let mut omitted = Vec::new();
		for (index, digest) in digests.iter().enumerate() {
			let Some(digest) = *digest else { continue };
			if staged.path(index).try_exists()? {
				continue;
			}
			omitted.push(digest);
		}
		// Bound prefetch memory even for many small outputs.
		let mut inline = HashMap::new();
		// Larger actions stream the excess one file at a time in the transaction.
		let mut budget = crate::model::FRAME as u64;
		for (index, output) in result.outputs.iter().enumerate() {
			if output.size > 0 && output.size < INLINE && output.size <= budget {
				inline.insert(index, fs::read(staged.path(index))?);
				budget -= output.size;
			}
		}
		let mut state = self.state();
		let check_scope = |state: &State| -> Result<()> {
			for digest in &omitted {
				if !state.db.query_row(
					"SELECT EXISTS(SELECT 1 FROM outputs WHERE scope = ?1 AND digest = ?2)",
					params![scope, digest.as_bytes().as_slice()],
					|row| row.get::<_, bool>(0),
				)? {
					return Err(Error::Omitted);
				}
			}
			Ok(())
		};
		check_scope(&state)?;
		// A failed verification invalidates the old references. A full upload can now repair
		// the blob. An omitted upload must still own every digest after the last unlock.
		let mut unlocked = false;
		for &digest in digests.iter().flatten() {
			if let Some(&size) = state.unverified.get(&digest) {
				state = self.verify(state, digest, size)?.0;
				unlocked = true;
			}
		}
		// An indexed path here has no lease. Keep its last damage check
		// serialized with removal and installation, including concurrent repairs.
		let mut damaged = Vec::new();
		for (output, digest) in result.outputs.iter().zip(&digests) {
			let Some(digest) = *digest else { continue };
			let indexed = state
				.db
				.query_row(
					"SELECT size FROM blobs WHERE digest = ?1",
					[digest.as_bytes().as_slice()],
					|row| db_size(row, 0),
				)
				.optional()?;
			match indexed {
				Some(size) if size != output.size => {
					return Err(Error::Corrupt("blob size differs for the same digest"));
				}
				Some(size) if open_blob(&self.blob_path(digest), size)?.is_none() => damaged.push(digest),
				_ => {}
			}
		}
		// Unindex a damaged copy before committing, so this commit installs the fresh one. An omitted blob
		// that is damaged has no fresh copy.
		self.invalidate(&mut state, &damaged)?;
		if unlocked || !damaged.is_empty() {
			check_scope(&state)?;
		}
		let used = state.tick();
		let tx = state.db.transaction()?;
		let stored = tx
			.query_row(
				"SELECT record FROM actions WHERE scope = ?1 AND key = ?2",
				params![scope, key],
				|row| row.get::<_, Vec<u8>>(0),
			)
			.optional()?;
		let present = stored.is_some();
		// A cached action's own observation, which trimming may have dropped, is recorded as the newest
		// again. The offered one is not, so a repeat commit adds no row its action was not charged for.
		let observation = match stored {
			Some(record) => serde_json::from_slice::<ActionResult>(&record)?
				.observation
				.map(|observation| Ok::<_, Error>((observation.invocation, serde_json::to_vec(&observation.inputs)?)))
				.transpose()?,
			None => observation,
		};
		if !present {
			tx.execute(
				"INSERT INTO actions (scope, key, used, created, record, size) VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
				params![scope, key, used, metadata, size as i64],
			)?;

			for (index, (output, digest)) in result.outputs.iter().zip(&digests).enumerate() {
				let path = staged.path(index);
				match digest {
					Some(digest) => {
						let bytes = digest.as_bytes().as_slice();
						let dest = self.blob_path(*digest);
						let indexed = tx
							.query_row("SELECT 1 FROM blobs WHERE digest = ?1", [bytes], |_| Ok(()))
							.optional()?;
						if indexed.is_none() {
							self.install(&path, &dest)?;
							added += output.size;
							tx.execute(
								"INSERT INTO blobs VALUES (?1, 0, ?2)",
								params![bytes, output.size as i64],
							)?;
						}
						tx.execute(
							"INSERT INTO outputs VALUES (?1, ?2, ?3, NULL, ?4)",
							params![scope, key, index as u32, bytes],
						)?;
					}
					None => {
						let data = if output.size == 0 {
							Vec::new()
						} else if let Some(data) = inline.remove(&index) {
							data
						} else {
							fs::read(path)?
						};
						if data.len() as u64 != output.size || output.size >= INLINE {
							return Err(Error::Corrupt("inline output length differs from its record"));
						}
						tx.execute(
							"INSERT INTO outputs VALUES (?1, ?2, ?3, ?4, NULL)",
							params![scope, key, index as u32, data],
						)?;
					}
				}
			}
			tx.execute(
				"UPDATE blobs SET refs = refs + 1 WHERE digest IN (
				   SELECT digest FROM outputs WHERE scope = ?1 AND key = ?2 AND digest IS NOT NULL)",
				params![scope, key],
			)?;
			tx.execute("UPDATE usage SET bytes = bytes + ?1", [added as i64])?;
		}
		if let Some((invocation, inputs)) = observation {
			let invocation = invocation.as_bytes().as_slice();
			tx.execute(
				"DELETE FROM observations WHERE scope = ?1 AND invocation = ?2 AND key = ?3",
				params![scope, invocation, key],
			)?;
			tx.execute(
				"INSERT INTO observations VALUES (?1, ?2, ?3, ?4, ?5)",
				params![scope, invocation, used, key, inputs],
			)?;
			tx.execute(
				"DELETE FROM observations WHERE scope = ?1 AND invocation = ?2 AND used IN (
				   SELECT used FROM observations WHERE scope = ?1 AND invocation = ?2 ORDER BY used DESC LIMIT -1 OFFSET ?3)",
				params![scope, invocation, RECENT_SETS],
			)?;
		}
		tx.commit()?;
		drop(state);
		if present {
			return Ok((CommitOutcome::AlreadyPresent, used));
		}
		self.collect(self.limit)?;
		Ok((CommitOutcome::Stored, used))
	}

	fn install(&self, source: &Path, dest: &Path) -> Result<()> {
		let suffix = dest.parent().expect("digest shard");
		fs::create_dir_all(suffix)?;
		// Replace any unindexed file at this path. Only the staged copy was hashed.
		Ok(move_blob(source, dest)?)
	}

	/// Pin a stored action, returning its lease and its record's JSON for the reply to splice. A miss
	/// counts toward the local miss counter.
	pub fn resolve(self: &Arc<Self>, scope: Scope, key: Digest) -> Result<Option<(Lease, Vec<u8>)>> {
		let found = self.pin(scope, key)?;
		if found.is_none() {
			let mut stats = self.stats.lock().expect("stats lock poisoned");
			stats.local_misses = stats.local_misses.saturating_add(1);
		}
		Ok(found)
	}

	/// Pin a stored action without counting a miss, for uploads and remote peers.
	pub fn pin(self: &Arc<Self>, scope: Scope, key: Digest) -> Result<Option<(Lease, Vec<u8>)>> {
		let name = scope.name();
		let mut state = self.state();
		let bytes = key.as_bytes().as_slice();
		let row = state
			.db
			.prepare_cached("SELECT record, created FROM actions WHERE scope = ?1 AND key = ?2")?
			.query_row(params![name, bytes], |row| {
				Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?))
			})
			.optional()?;
		let Some((record, created)) = row else {
			return Ok(None);
		};
		let summary: Summary = serde_json::from_slice(&record)?;
		let used = state.tick();
		if state.touches.len() >= EVICTION_BATCH as usize {
			state.flush_touches()?;
		}
		state.touches.insert((scope, key), (created, used));
		*self
			.pins
			.lock()
			.expect("pin lock poisoned")
			.entry((scope, key))
			.or_default() += 1;
		drop(state);
		let lease = Lease {
			store: self.clone(),
			scope,
			key,
			created,
			cpu_time: summary.cpu_time,
			outputs: summary.outputs.len(),
		};

		Ok(Some((lease, record)))
	}

	/// Whether any input set is recorded for an invocation.
	pub fn observed(&self, scope: Scope, invocation: Digest) -> Result<bool> {
		Ok(self.state().db.query_row(
			"SELECT EXISTS(SELECT 1 FROM observations WHERE scope = ?1 AND invocation = ?2)",
			params![scope.name(), invocation.as_bytes().as_slice()],
			|row| row.get(0),
		)?)
	}

	/// Read one consistent snapshot, newest first.
	pub fn input_sets(&self, scope: Scope, invocation: Digest) -> Result<Vec<Vec<u8>>> {
		let state = self.state();
		let mut stmt = state.db.prepare_cached(
			"SELECT inputs FROM observations WHERE scope = ?1 AND invocation = ?2 ORDER BY used DESC LIMIT ?3",
		)?;
		Ok(stmt
			.query_map(
				params![scope.name(), invocation.as_bytes().as_slice(), RECENT_SETS],
				|row| row.get(0),
			)?
			.collect::<rusqlite::Result<_>>()?)
	}

	/// Omission is only a hint. Commit rechecks ownership and damage after any intervening GC.
	pub fn reusable(&self, scope: Scope, digest: Digest, size: u64) -> Result<bool> {
		let state = self.state();
		if !state
			.db
			.prepare_cached(
				"SELECT 1 FROM outputs JOIN blobs USING(digest) WHERE scope = ?1 AND digest = ?2 AND blobs.size = ?3 LIMIT 1",
			)?
			.exists(params![scope.name(), digest.as_bytes().as_slice(), size as i64])?
		{
			return Ok(false);
		}
		if state.unverified.contains_key(&digest) {
			return Ok(self.verify(state, digest, size)?.1.is_some());
		}
		drop(state);
		Ok(open_blob(&self.blob_path(digest), size)?.is_some())
	}

	/// The digests among `digests` that no action in `scope` references, so an upload must send them.
	pub fn missing(&self, scope: Scope, digests: &[Digest]) -> Result<Vec<Digest>> {
		let state = self.state();
		let mut query = state
			.db
			.prepare("SELECT 1 FROM outputs WHERE scope = ?1 AND digest = ?2 LIMIT 1")?;
		let scope = scope.name();
		let mut missing = Vec::new();
		for digest in digests {
			if !query.exists(params![scope, digest.as_bytes().as_slice()])? {
				missing.push(*digest);
			}
		}
		Ok(missing)
	}

	/// Count an action fetched from the remote cache.
	pub fn remote_hit(&self) {
		let mut stats = self.stats.lock().expect("stats lock poisoned");
		stats.remote_hits = stats.remote_hits.saturating_add(1);
	}

	pub fn counters(&self) -> crate::Counters {
		self.stats.lock().expect("stats lock poisoned").clone()
	}

	pub fn stats(&self) -> Result<Stats> {
		let state = self.state();
		let counters = self.counters();
		let mut stats = Stats {
			local_hits: counters.local_hits,
			local_misses: counters.local_misses,
			remote_hits: counters.remote_hits,
			compile_cpu_ns_saved: counters.compile_cpu_ns_saved,
			damaged_blobs: counters.damaged_blobs,
			..Stats::default()
		};
		stats.actions = state
			.db
			.query_row("SELECT COUNT(*) FROM actions", [], |row| db_size(row, 0))?;
		stats.blobs = state
			.db
			.query_row("SELECT COUNT(*) FROM blobs", [], |row| db_size(row, 0))?;
		stats.bytes = total(&state.db)?;
		Ok(stats)
	}

	pub fn gc(&self, retain: u64) -> Result<Gc> {
		let gc = self.collect(retain)?;
		let pages: u64 = self
			.state()
			.db
			.pragma_query_value(None, "freelist_count", |row| db_size(row, 0))?;
		for _ in 0..pages.div_ceil(256) {
			let state = self.state();
			let mut vacuum = state.db.prepare("PRAGMA incremental_vacuum(256)")?;
			let mut pages = vacuum.query([])?;
			while pages.next()?.is_some() {}
		}
		// Only one connection checkpoints at a time, and SQLite skips a checkpoint that finds another running
		// rather than waiting, so the checkpointer runs this one too. It holds SQLite's writer lock, which a
		// transaction that has read gets no busy wait for, so the index lock keeps this connection out.
		let _state = self.state();
		let (reply, done) = std::sync::mpsc::sync_channel(1);
		self.checkpoint
			.send(Checkpoint::Truncate(reply))
			.map_err(|_| Error::Corrupt("index checkpointer stopped"))?;
		done.recv()
			.map_err(|_| Error::Corrupt("index checkpointer stopped"))??;
		Ok(gc)
	}

	fn collect(&self, retain: u64) -> Result<Gc> {
		let mut gc = Gc::default();
		loop {
			let batch = self.collect_batch(&mut self.state(), retain)?;
			gc.actions_removed += batch.actions_removed;
			gc.blobs_removed += batch.blobs_removed;
			gc.bytes_remaining = batch.bytes_remaining;
			if batch.actions_removed < EVICTION_BATCH || gc.bytes_remaining <= retain {
				return Ok(gc);
			}
		}
	}

	fn collect_batch(&self, state: &mut State, retain: u64) -> Result<Gc> {
		let mut gc = Gc {
			bytes_remaining: total(&state.db)?,
			..Gc::default()
		};
		if gc.bytes_remaining <= retain {
			return Ok(gc);
		}
		state.flush_touches()?;
		let tx = state.db.transaction()?;
		let mut dead = Vec::new();
		let mut after = 0;
		while gc.bytes_remaining > retain && gc.actions_removed < EVICTION_BATCH {
			let mut stmt = tx.prepare("SELECT scope, key, used, size FROM actions WHERE used > ?1 ORDER BY used")?;
			let mut rows = stmt.query([after])?;
			let mut victim = None;
			while let Some(row) = rows.next()? {
				let name: String = row.get(0)?;
				let key: Vec<u8> = row.get(1)?;
				after = row.get(2)?;
				let digest = decode_digest(&key)?;
				if !self
					.pins
					.lock()
					.expect("pin lock poisoned")
					.keys()
					.any(|(scope, pinned)| *pinned == digest && scope.name() == name)
				{
					victim = Some((name, key, db_size(row, 3)?));
					break;
				}
			}
			drop(rows);
			drop(stmt);
			let Some((name, key, inline)) = victim else { break };
			remove_action(&tx, &name, &key)?;
			let (blobs, blob_bytes) = drop_unreferenced(&tx)?;
			dead.extend(blobs);
			let freed = inline + blob_bytes;
			tx.execute("UPDATE usage SET bytes = bytes - ?1", [freed as i64])?;
			gc.actions_removed += 1;
			gc.bytes_remaining -= freed;
		}
		tx.commit()?;

		// Commit the removal before unlinking. Hold the lock so a
		// commit cannot root one of these paths again between those two steps.
		for digest in &dead {
			state.unverified.remove(digest);
			discard(&self.blob_path(*digest))?;
		}
		gc.blobs_removed = dead.len() as u64;
		Ok(gc)
	}
}

impl State {
	// Never promote a replacement with the old action's buffered touch.
	fn flush_touches(&mut self) -> Result<()> {
		if self.touches.is_empty() {
			return Ok(());
		}
		let tx = self.db.transaction()?;
		let mut update =
			tx.prepare_cached("UPDATE actions SET used = ?4 WHERE scope = ?1 AND key = ?2 AND created = ?3")?;
		for ((scope, key), (created, used)) in &self.touches {
			update.execute(params![scope.name(), key.as_bytes().as_slice(), created, used])?;
		}
		drop(update);
		tx.commit()?;
		self.touches.clear();
		Ok(())
	}

	fn tick(&mut self) -> i64 {
		self.clock += 1;
		self.clock
	}
}

impl Staged {
	pub fn path(&self, index: usize) -> PathBuf {
		self.dir.path().join(index.to_string())
	}
}

#[cfg(windows)]
impl Drop for Staged {
	fn drop(&mut self) {
		if let Ok(files) = fs::read_dir(self.dir.path()) {
			for file in files.flatten() {
				let _ = make_deletable(&file.path());
			}
		}
	}
}

impl Lease {
	pub fn output(&self, index: usize) -> Result<Delivery> {
		if index >= self.outputs {
			return Err(Error::Invalid("unknown output"));
		}
		let state = self.store.state();
		let row = state
			.db
			.prepare_cached(
				"SELECT outputs.data, outputs.digest, blobs.size FROM outputs
				   JOIN actions ON actions.scope = outputs.scope AND actions.key = outputs.key
				   LEFT JOIN blobs ON blobs.digest = outputs.digest
				   WHERE outputs.scope = ?1 AND outputs.key = ?2 AND outputs.ordinal = ?3 AND actions.created = ?4",
			)?
			.query_row(
				params![
					self.scope.name(),
					self.key.as_bytes().as_slice(),
					index as u32,
					self.created
				],
				|row| {
					Ok((
						row.get::<_, Option<Vec<u8>>>(0)?,
						row.get::<_, Option<Vec<u8>>>(1)?,
						row.get::<_, Option<i64>>(2)?,
					))
				},
			)
			.optional()?;
		match row.ok_or(Error::Corrupt("leased action was invalidated or replaced"))? {
			(Some(data), None, None) => Ok(Delivery::Inline(data)),
			(None, Some(digest), Some(size)) => {
				let digest = decode_digest(&digest)?;
				let path = self.store.blob_path(digest);
				let size = u64::try_from(size).map_err(|_| Error::Corrupt("negative blob size"))?;
				// Recheck the generation after opening: damage invalidation can
				// remove even a pinned action and a concurrent upload can repair it.
				let (mut state, file) = if state.unverified.contains_key(&digest) {
					self.store.verify(state, digest, size)?
				} else {
					drop(state);
					let file = open_blob(&path, size)?;
					(self.store.state(), file)
				};
				if !state
					.db
					.prepare_cached("SELECT 1 FROM actions WHERE scope = ?1 AND key = ?2 AND created = ?3")?
					.exists(params![self.scope.name(), self.key.as_bytes().as_slice(), self.created])?
				{
					return Err(Error::Corrupt("leased action was invalidated or replaced"));
				}
				let Some(file) = file else {
					self.store.invalidate(&mut state, &[digest])?;
					return Err(Error::Corrupt("damaged blob"));
				};
				drop(state);
				#[cfg(windows)]
				drop(file);
				Ok(Delivery::Blob {
					#[cfg(unix)]
					file,
					#[cfg(windows)]
					path,
				})
			}
			_ => Err(Error::Corrupt("invalid output payload")),
		}
	}

	/// The scope the leased action belongs to.
	pub fn scope(&self) -> Scope {
		self.scope
	}

	/// Each output's blob digest in output order, or `None` for an inline output.
	pub fn digests(&self) -> Result<Vec<Option<Digest>>> {
		let state = self.store.state();
		let mut query = state.db.prepare(
			"SELECT outputs.digest FROM outputs
			   JOIN actions ON actions.scope = outputs.scope AND actions.key = outputs.key
			   WHERE outputs.scope = ?1 AND outputs.key = ?2 AND actions.created = ?3 ORDER BY outputs.ordinal",
		)?;
		let digests = query
			.query_map(
				params![self.scope.name(), self.key.as_bytes().as_slice(), self.created],
				|row| row.get::<_, Option<Vec<u8>>>(0),
			)?
			.map(|digest| digest?.map(|digest| decode_digest(&digest)).transpose())
			.collect::<Result<Vec<_>>>()?;
		if digests.len() != self.outputs {
			return Err(Error::Corrupt("leased action was invalidated or replaced"));
		}
		Ok(digests)
	}

	pub fn used(&self) {
		let mut stats = self.store.stats.lock().expect("stats lock poisoned");
		stats.local_hits = stats.local_hits.saturating_add(1);
		let ns = self.cpu_time.as_nanos().min(u128::from(u64::MAX)) as u64;
		stats.compile_cpu_ns_saved = stats.compile_cpu_ns_saved.saturating_add(ns);
	}
}

impl Drop for Lease {
	fn drop(&mut self) {
		let mut pins = self.store.pins.lock().expect("pin lock poisoned");
		let key = (self.scope, self.key);
		let count = pins.get_mut(&key).expect("active lease has a pin");
		*count -= 1;
		if *count == 0 {
			pins.remove(&key);
		}
	}
}

fn total(db: &Connection) -> Result<u64> {
	Ok(db.query_row("SELECT bytes FROM usage", [], |row| db_size(row, 0))?)
}

fn db_size(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<u64> {
	let value = row.get::<_, i64>(index)?;
	u64::try_from(value).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(index, value))
}

fn decode_digest(bytes: &[u8]) -> Result<Digest> {
	Digest::from_slice(bytes).map_err(|_| Error::Corrupt("invalid indexed digest"))
}

/// Decrement each blob the action uses once, then delete the action and its outputs and observations.
fn remove_action(tx: &rusqlite::Transaction<'_>, scope: &str, key: &[u8]) -> Result<()> {
	tx.execute(
		"UPDATE blobs SET refs = refs - 1 WHERE digest IN (
		   SELECT digest FROM outputs WHERE scope = ?1 AND key = ?2 AND digest IS NOT NULL)",
		params![scope, key],
	)?;
	tx.execute("DELETE FROM actions WHERE scope = ?1 AND key = ?2", params![scope, key])?;
	Ok(())
}

/// Unindex blobs no action references, returning their digests and total size.
fn drop_unreferenced(tx: &rusqlite::Transaction<'_>) -> Result<(Vec<Digest>, u64)> {
	let mut dead = Vec::new();
	let mut bytes = 0;
	let mut stmt = tx.prepare("SELECT digest, size FROM blobs WHERE refs = 0")?;
	let mut rows = stmt.query([])?;
	while let Some(row) = rows.next()? {
		dead.push(decode_digest(&row.get::<_, Vec<u8>>(0)?)?);
		bytes += db_size(row, 1)?;
	}
	drop(rows);
	drop(stmt);
	tx.execute("DELETE FROM blobs WHERE refs = 0", [])?;
	Ok((dead, bytes))
}

/// Open a blob without following links and check the descriptor, so the checked file is the one served.
/// `None` means the blob is missing or damaged: not a sealed regular file of the recorded size.
fn open_blob(path: &Path, size: u64) -> io::Result<Option<File>> {
	let mut options = OpenOptions::new();
	options.read(true);
	#[cfg(unix)]
	{
		use std::os::unix::fs::OpenOptionsExt;
		options.custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32);
	}
	#[cfg(windows)]
	{
		use std::os::windows::fs::OpenOptionsExt;
		options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
	}
	let file = match options.open(path) {
		Ok(file) => file,
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
		#[cfg(unix)]
		Err(error) if error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error()) => return Ok(None),
		// A blob whose permissions changed can refuse the daemon. That is damage unless it still looks sealed.
		Err(error) if error.kind() == io::ErrorKind::PermissionDenied && !sealed(&path.symlink_metadata()?, size) => {
			return Ok(None);
		}
		Err(error) => return Err(error),
	};
	Ok(sealed(&file.metadata()?, size).then_some(file))
}

/// Whether metadata describes a sealed regular file of the recorded size.
fn sealed(metadata: &fs::Metadata, size: u64) -> bool {
	#[cfg(unix)]
	let mode = {
		use std::os::unix::fs::MetadataExt;
		metadata.mode() & 0o7777 == SEALED
	};
	#[cfg(windows)]
	let mode = metadata.permissions().readonly();
	metadata.is_file() && mode && metadata.len() == size
}

enum Checkpoint {
	/// The log passed [`CHECKPOINT_PAGES`]: copy what no reader still needs, waiting for nobody.
	Due,
	/// Copy the whole log and empty its file, waiting out writers and older readers.
	Truncate(std::sync::mpsc::SyncSender<Result<()>>),
}

/// Start a thread that checkpoints the index's log on its own connection whenever asked, until every
/// sender is dropped.
fn checkpointer(index: &Path) -> Result<std::sync::mpsc::SyncSender<Checkpoint>> {
	let db = Connection::open(index)?;
	db.busy_timeout(CHECKPOINT_WAIT)?;
	let (send, requests) = std::sync::mpsc::sync_channel(1);
	std::thread::Builder::new()
		.name("vangod-checkpoint".into())
		.spawn(move || {
			while let Ok(request) = requests.recv() {
				match request {
					Checkpoint::Due => {
						if let Err(error) = db.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(())) {
							eprintln!("vangod: checkpointing the cache index: {error}");
						}
					}
					Checkpoint::Truncate(reply) => {
						// The first column reports a checkpoint that could not finish.
						let busy = db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get::<_, bool>(0));
						let _ = reply.send(match busy {
							Ok(false) => Ok(()),
							Ok(true) => Err(Error::Busy),
							Err(error) => Err(error.into()),
						});
					}
				}
			}
		})?;
	Ok(send)
}

/// Refuse a cache below a directory another account could rename or replace, since the store opens its
/// files by path: every ancestor belongs to root or this user, and none lets others replace its child.
/// A user namespace, such as the one Vango runs tests in, reports root's directories as unmapped, just
/// like another host account's, so there this cannot refuse a directory that account owns.
#[cfg(unix)]
fn anchored(root: &Path) -> Result<()> {
	use std::os::unix::fs::MetadataExt;
	let user = rustix::process::geteuid().as_raw();
	for ancestor in root.ancestors().skip(1) {
		let metadata = ancestor.symlink_metadata()?;
		let shared = metadata.mode() & 0o022 != 0 && metadata.mode() & 0o1000 == 0;
		let owned = [0, user].contains(&metadata.uid());
		#[cfg(target_os = "linux")]
		let owned = owned || crate::ipc::Owners::current()?.trusted(metadata.uid());
		if !owned || shared {
			return Err(Error::Invalid(
				"cache directory must not be below a directory another account can change",
			));
		}
	}
	Ok(())
}

/// Create the cache directory or check an existing one, returning whether this call created it.
fn private_dir(path: &Path) -> Result<bool> {
	if let Some(parent) = path.parent() {
		fs::create_dir_all(parent)?;
	}
	#[cfg(unix)]
	{
		use std::os::unix::fs::{DirBuilderExt, MetadataExt};
		let created = match fs::DirBuilder::new().mode(0o700).create(path) {
			Ok(()) => true,
			Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
			Err(error) => return Err(error.into()),
		};
		let status = path.symlink_metadata()?;
		if !status.is_dir() || status.mode() & 0o077 != 0 || status.uid() != rustix::process::geteuid().as_raw() {
			return Err(Error::Invalid("cache directory must be private and daemon-owned"));
		}
		Ok(created)
	}
	#[cfg(windows)]
	windows::protected_dir(path)
}

fn remove_staging(path: &Path) -> Result<()> {
	if !path.exists() {
		return Ok(());
	}
	#[cfg(windows)]
	for stage in fs::read_dir(path)? {
		for file in fs::read_dir(stage?.path())? {
			let file = file?.path();
			make_deletable(&file)?;
		}
	}
	fs::remove_dir_all(path)?;
	Ok(())
}

/// Remove a file or directory tree under the CAS. A missing path is already gone.
fn discard(path: &Path) -> Result<()> {
	let metadata = match path.symlink_metadata() {
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
		metadata => metadata?,
	};
	if metadata.is_dir() {
		fs::remove_dir_all(path)?;
	} else {
		#[cfg(windows)]
		make_deletable(path)?;
		fs::remove_file(path)?;
	}
	Ok(())
}

#[cfg(windows)]
#[allow(
	clippy::permissions_set_readonly_false,
	reason = "Windows clears the read-only attribute without changing the ACL"
)]
fn make_deletable(path: &Path) -> io::Result<()> {
	let mut permissions = path.metadata()?.permissions();
	permissions.set_readonly(false);
	fs::set_permissions(path, permissions)
}

#[cfg(unix)]
fn sync_dir(path: &Path) -> io::Result<()> {
	File::open(path)?.sync_all()
}

#[cfg(windows)]
fn sync_dir(_path: &Path) -> io::Result<()> {
	Ok(())
}

#[cfg(unix)]
fn move_blob(source: &Path, dest: &Path) -> io::Result<()> {
	fs::rename(source, dest)
}

#[cfg(windows)]
fn move_blob(source: &Path, dest: &Path) -> io::Result<()> {
	use std::os::windows::ffi::OsStrExt;
	use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};

	// Windows refuses to replace a read-only file.
	match make_deletable(dest) {
		Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
		_ => {}
	}
	let source: Vec<_> = source.as_os_str().encode_wide().chain([0]).collect();
	let dest: Vec<_> = dest.as_os_str().encode_wide().chain([0]).collect();
	// Both names are NUL-terminated for the duration of the call.
	if unsafe { MoveFileExW(source.as_ptr(), dest.as_ptr(), MOVEFILE_REPLACE_EXISTING) } == 0 {
		return Err(io::Error::last_os_error());
	}
	Ok(())
}
