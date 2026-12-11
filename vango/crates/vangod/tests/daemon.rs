use std::{
	fs,
	io::{BufRead, BufReader},
	path::{Path, PathBuf},
	process::{Child, Command, Stdio},
	time::Duration,
};

use tempfile::TempDir;
use vango_cache::{
	Artifact, Claim, Client, CommitOutcome, DiagnosticOutcome, DiagnosticPolicy, Digest, Endpoint, InputSet, Mode,
	Namespace, Observation, Output, Payload, Stats, Submission,
};

const INLINE: usize = 128 * 1024;
const CACHE_BYTES: u64 = 512 * 1024 * 1024;

struct Instance {
	child: Child,
}

struct Fixture {
	root: TempDir,
	endpoint: Endpoint,
}

impl Fixture {
	fn new() -> Self {
		let mut builder = tempfile::Builder::new();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			builder.permissions(fs::Permissions::from_mode(0o700));
		}
		let root = builder.prefix("vango").tempdir().unwrap();
		#[cfg(unix)]
		let socket = root.path().join("vango.sock");
		#[cfg(windows)]
		let socket = PathBuf::from(format!(
			r"\\.\pipe\vango-test-{}-{}",
			std::process::id(),
			root.path().file_name().unwrap().to_string_lossy()
		));
		Self {
			root,
			endpoint: Endpoint::at(socket).unwrap(),
		}
	}

	fn directory(&self) -> PathBuf {
		self.root.path().join("cache")
	}

	fn command(&self) -> Command {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vangod"));
		command.arg("--socket").arg(self.endpoint.path());
		command
	}

	fn start(&self, budget: u64) -> Instance {
		let mut instance = Instance {
			child: self
				.command()
				.args(["serve", "--directory"])
				.arg(self.directory())
				.arg("--max-bytes")
				.arg(budget.to_string())
				.stdout(Stdio::piped())
				.spawn()
				.unwrap(),
		};
		let mut ready = String::new();
		BufReader::new(instance.child.stdout.take().unwrap())
			.read_line(&mut ready)
			.unwrap();
		assert_eq!(ready.trim(), "ready");
		instance
	}

	fn client(&self) -> Client {
		Client::new(self.endpoint.clone(), Namespace::Local)
	}
}

impl Drop for Instance {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

fn hash(bytes: impl AsRef<[u8]>) -> Digest {
	vango_cache::Hasher::new().update(bytes.as_ref()).finalize()
}

fn artifact(name: &str, mode: Mode, bytes: Vec<u8>) -> Output {
	Output {
		artifact: Artifact::File(name.into()),
		mode,
		payload: Payload::Bytes(bytes),
	}
}

fn action(key: Digest, outputs: Vec<Output>) -> Submission {
	Submission {
		key,
		observation: None,
		cpu_time: Duration::from_millis(13),
		outputs,
	}
}

fn cas_path(cache: &Path, digest: Digest) -> PathBuf {
	let hex = digest.to_hex();
	cache.join("cas").join(&hex[..2]).join(&hex[2..4]).join(hex.as_str())
}

#[tokio::test]
async fn parallel_lookups_wait_for_live_restores() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let key = hash("parallel");
	client.commit(action(key, vec![])).await.unwrap();
	let mut leases = Vec::new();
	for _ in 0..8 {
		leases.push(client.lookup(key).await.unwrap().unwrap());
	}
	let mut pending = std::pin::pin!(client.lookup(key));
	assert!(
		tokio::time::timeout(Duration::from_millis(100), &mut pending)
			.await
			.is_err()
	);
	leases.pop().unwrap().finish(false).await.unwrap();
	assert!(pending.await.unwrap().is_some());
}

#[test]
fn opening_an_unrelated_directory_preserves_its_staging_files() {
	let fixture = Fixture::new();
	let unrelated = fixture.directory().join("staging/data");
	fs::create_dir_all(&unrelated).unwrap();
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		fs::set_permissions(fixture.directory(), fs::Permissions::from_mode(0o700)).unwrap();
	}
	let file = unrelated.join("keep");
	fs::write(&file, b"unrelated").unwrap();
	let result = fixture
		.command()
		.args(["serve", "--directory"])
		.arg(fixture.directory())
		.stdout(Stdio::piped())
		.stderr(Stdio::null())
		.spawn()
		.unwrap();
	let mut instance = Instance { child: result };
	let mut output = String::new();
	BufReader::new(instance.child.stdout.take().unwrap())
		.read_line(&mut output)
		.unwrap();
	assert_eq!(fs::read(file).unwrap(), b"unrelated");
	assert!(output.is_empty(), "daemon accepted an unrelated directory");
	assert!(!instance.child.wait().unwrap().success());
}

#[tokio::test]
async fn explicit_gc_reclaims_inline_index_space() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	for index in 0_u8..129 {
		let inline = artifact("stdout", Mode::Writable, vec![index; 48 * 1024]);
		client.commit(action(hash([index]), vec![inline])).await.unwrap();
	}
	let index = fixture.directory().join("index.sqlite");
	let before = fs::metadata(&index).unwrap().len();
	assert!(before > 1024 * 1024);
	let gc = client.gc(0).await.unwrap();
	assert_eq!(gc.actions_removed, 129);
	assert_eq!(gc.bytes_remaining, 0);
	assert!(fs::metadata(index).unwrap().len() < before / 2);
}

#[tokio::test]
async fn lease_keeps_shared_blobs_and_hides_uncommitted_outputs() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let bytes = vec![0xab; INLINE];
	let digest = hash(&bytes);
	let a = hash("old");
	let b = hash("new");
	let outputs = || {
		vec![
			artifact("lib.rlib", Mode::Immutable, bytes.clone()),
			artifact("lib-second.rlib", Mode::Writable, bytes.clone()),
		]
	};
	assert_eq!(
		client.commit(action(a, outputs())).await.unwrap(),
		CommitOutcome::Stored
	);
	let mut first = client.lookup(a).await.unwrap().unwrap();

	let upload = client.commit(action(b, outputs()));
	let restore = first.restore(0, fixture.root.path().join("restored"));
	let (_, method) = tokio::join!(upload, restore);
	let method = method.unwrap();
	assert_eq!(fs::read(fixture.root.path().join("restored")).unwrap(), bytes);
	#[cfg(unix)]
	if method == vango_cache::RestoreMethod::Hardlink {
		use std::os::unix::fs::MetadataExt;
		assert_eq!(
			fs::metadata(fixture.root.path().join("restored")).unwrap().ino(),
			fs::metadata(cas_path(&fixture.directory(), digest)).unwrap().ino()
		);
	}
	#[cfg(windows)]
	assert_ne!(method, vango_cache::RestoreMethod::Hardlink);
	assert_eq!(client.stats().await.unwrap().blobs, 1);

	let gc = client.gc(0).await.unwrap();
	assert_eq!((gc.actions_removed, gc.blobs_removed), (1, 0));
	assert!(client.lookup(b).await.unwrap().is_none());
	let received = first
		.read(1, |file| {
			let mut data = Vec::new();
			file.read_to_end(&mut data)?;
			Ok(data)
		})
		.await
		.unwrap();
	assert_eq!(received, bytes);
	first.finish(true).await.unwrap();
	let stats = client.stats().await.unwrap();
	assert_eq!(
		(stats.local_hits, stats.remote_hits, stats.compile_cpu_ns_saved),
		(1, 0, 13_000_000)
	);
	let gc = client.gc(0).await.unwrap();
	assert_eq!((gc.actions_removed, gc.blobs_removed, gc.bytes_remaining), (1, 1, 0));
	assert!(!cas_path(&fixture.directory(), digest).exists());

	let empty = client
		.commit(action(
			hash("dup"),
			vec![
				artifact("duplicate", Mode::Writable, vec![]),
				artifact("duplicate", Mode::Immutable, vec![1]),
			],
		))
		.await;
	assert!(empty.is_err());
	assert!(client.lookup(hash("dup")).await.unwrap().is_none());
}

#[tokio::test]
async fn daemon_restart_recovers_roots_and_discards_abandoned_files() {
	let fixture = Fixture::new();
	let daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let key = hash("persisted");
	let data = vec![9; INLINE];
	client
		.commit(action(key, vec![artifact("lib", Mode::Writable, data.clone())]))
		.await
		.unwrap();
	drop(daemon); // Kill without giving SQLite or the server an orderly shutdown.

	let orphan = cas_path(&fixture.directory(), hash("unrooted"));
	fs::create_dir_all(orphan.parent().unwrap()).unwrap();
	fs::write(&orphan, "unrooted").unwrap();
	let abandoned = fixture.directory().join("staging/abandoned");
	fs::create_dir(&abandoned).unwrap();
	fs::write(abandoned.join("0"), "interrupted upload").unwrap();

	let _daemon = fixture.start(CACHE_BYTES);
	assert!(!orphan.exists());
	assert!(!abandoned.exists());
	let mut hit = client.lookup(key).await.unwrap().unwrap();
	let destination = fixture.root.path().join("restore");
	fs::write(&destination, b"replace this").unwrap();
	hit.restore(0, destination.clone()).await.unwrap();
	hit.finish(true).await.unwrap();
	assert_eq!(fs::read(destination).unwrap(), data);
	assert_eq!(client.stats().await.unwrap().actions, 1);

	let status = fixture.command().arg("status").output().unwrap();
	assert!(status.status.success());
	let stats = fixture.command().args(["stats", "--json"]).output().unwrap();
	let json: Stats = serde_json::from_slice(&stats.stdout).unwrap();
	assert_eq!(json.local_hits, 1);
	let gc = fixture.command().args(["gc", "--retain-bytes", "0"]).output().unwrap();
	assert!(gc.status.success());
	assert!(client.lookup(key).await.unwrap().is_none());
}

#[tokio::test]
async fn waiters_validate_the_producers_inputs_and_keep_raw_diagnostics() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let invocation = hash("rustc build dependency");
	let key = hash("rustc build dependency with inputs");
	let dependency = "dep/src/lib.rs";
	let source = b"pub const FLAG: bool = true;";
	let matching_tree = fixture.root.path().join("matching");
	let changed_tree = fixture.root.path().join("changed");
	for (tree, contents) in [
		(&matching_tree, source.as_slice()),
		(&changed_tree, b"pub const FLAG: bool = false;".as_slice()),
	] {
		let file = tree.join(dependency);
		fs::create_dir_all(file.parent().unwrap()).unwrap();
		fs::write(file, contents).unwrap();
	}
	let observation = Observation {
		invocation,
		inputs: InputSet([(dependency.into(), hash(source))].into()),
	};
	let Claim::Produce(producer) = client.claim(invocation).await.unwrap() else {
		panic!("first caller must be elected");
	};
	let diagnostics = b"{\"$message_type\":\"diagnostic\",\"level\":\"warning\",\"message\":\"unused\"}\n";
	let Claim::Wait(one) = client.claim(invocation).await.unwrap() else {
		panic!("expected a waiting claim")
	};
	let Claim::Wait(two) = client.claim(invocation).await.unwrap() else {
		panic!("expected a waiting claim")
	};
	let one = one.wait(move |name| fs::read(matching_tree.join(name)).map(hash));
	let two = two.wait(move |name| fs::read(changed_tree.join(name)).map(hash));
	let metadata = Output {
		artifact: Artifact::Diagnostics,
		mode: Mode::Writable,
		payload: Payload::Bytes(diagnostics.to_vec()),
	};
	let publish = producer.publish(Submission {
		observation: Some(observation.clone()),
		..action(key, vec![metadata])
	});
	let (result, matching, changed) = tokio::join!(publish, one, two);
	assert_eq!(result.unwrap(), CommitOutcome::Stored);
	let mut hit = matching.unwrap().expect("matching inputs must reuse the result");
	assert!(changed.unwrap().is_none());
	let replay = hit
		.read(0, |reader| {
			let mut raw = Vec::new();
			reader.read_to_end(&mut raw)?;
			Ok(raw)
		})
		.await
		.unwrap();
	assert_eq!(&replay, diagnostics);
	assert_eq!(
		DiagnosticPolicy::Warn.evaluate(replay.as_slice()).unwrap(),
		DiagnosticOutcome::Accepted
	);
	assert_eq!(
		DiagnosticPolicy::DenyWarnings.evaluate(replay.as_slice()).unwrap(),
		DiagnosticOutcome::DeniedWarnings
	);
	assert!(DiagnosticPolicy::DenyWarnings.evaluate(&b"{bad JSON}"[..]).is_err());
	hit.finish(true).await.unwrap();
	assert_eq!(client.input_sets(invocation).await.unwrap(), [observation.inputs]);
}

#[tokio::test]
async fn observations_are_recent_per_invocation_and_never_cross_namespaces() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let agent = Client::new(fixture.endpoint.clone(), Namespace::Agent);
	let invocation = hash("observations");
	let mut sets = Vec::new();
	for input in 0_u8..6 {
		let set = InputSet(
			(0..64)
				.map(|file| (format!("dependency/src/module-{file}.rs"), hash([input])))
				.collect(),
		);
		let recorded = Observation {
			invocation,
			inputs: set.clone(),
		};
		let key = hash([input]);
		client
			.commit(Submission {
				observation: Some(recorded),
				..action(key, vec![])
			})
			.await
			.unwrap();
		sets.push(set);
		assert!(agent.lookup(key).await.is_err());
		assert!(agent.commit(action(key, vec![])).await.is_err());
	}
	assert!(agent.input_sets(invocation).await.is_err());
	let recent = client.input_sets(invocation).await.unwrap();
	assert_eq!(recent, sets.into_iter().rev().take(4).collect::<Vec<_>>());
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn daemon_rss_stays_bounded_under_blob_churn() {
	use std::{fs::File, io::Write};

	let fixture = Fixture::new();
	let daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let mut bulk = File::create(fixture.root.path().join("bulk")).unwrap();
	let size = 132 * 1024 * 1024;
	bulk.set_len(size).unwrap();
	for index in 0_u8..3 {
		bulk.write_all(&[index]).unwrap();
		bulk.flush().unwrap();
		client
			.commit(action(
				hash([index]),
				vec![Output {
					artifact: Artifact::File("large.rlib".into()),
					mode: Mode::Writable,
					payload: Payload::File(fixture.root.path().join("bulk")),
				}],
			))
			.await
			.unwrap();
		assert_eq!(client.gc(0).await.unwrap().bytes_remaining, 0);
	}
	let status = fs::read_to_string(format!("/proc/{}/status", daemon.child.id())).unwrap();
	let peak_kib = status
		.lines()
		.find_map(|line| line.strip_prefix("VmHWM:"))
		.unwrap()
		.split_whitespace()
		.next()
		.unwrap()
		.parse::<u64>()
		.unwrap();
	assert!(peak_kib < 256 * 1024, "daemon peaked at {peak_kib} KiB");
}

#[tokio::test]
async fn lru_and_blob_count_match_a_randomized_reference_model() {
	use std::collections::{BTreeSet, HashMap, VecDeque};
	use vango_cache::CacheHit;

	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let mut oldest_first = VecDeque::<(u8, u8)>::new();
	let mut leases = HashMap::<u8, CacheHit>::new();
	let mut seed = 1571_u64;

	for _ in 0..96 {
		seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
		let key = (seed >> 32) as u8 % 19;
		let blob = (seed >> 48) as u8 % 4;
		let digest = hash([key]);
		let earlier = oldest_first.iter().position(|(id, _)| *id == key);
		match (seed >> 56) % 5 {
			0 | 1 => {
				let submitted = action(digest, vec![artifact("output", Mode::Immutable, vec![blob; INLINE])]);
				let committed = client.commit(submitted).await.unwrap();
				if earlier.is_some() {
					assert_eq!(committed, CommitOutcome::AlreadyPresent);
				} else {
					assert_eq!(committed, CommitOutcome::Stored);
					oldest_first.push_back((key, blob));
				}
			}
			2 if leases.len() < 6 && !leases.contains_key(&key) => {
				let hit = client.lookup(digest).await.unwrap();
				assert_eq!(hit.is_some(), earlier.is_some());
				if let Some((mut hit, index)) = hit.zip(earlier) {
					let entry = oldest_first.remove(index).unwrap();
					let expected = entry.1;
					let content = hit
						.read(0, |reader| {
							let mut data = Vec::new();
							reader.read_to_end(&mut data)?;
							Ok(data)
						})
						.await
						.unwrap();
					assert_eq!(content, vec![expected; INLINE]);
					oldest_first.push_back(entry);
					leases.insert(key, hit);
				}
			}
			3 => {
				if let Some(hit) = leases.remove(&key) {
					hit.finish(true).await.unwrap();
				}
			}
			_ => {
				let bytes = client.stats().await.unwrap().bytes;
				let collected = client.gc(bytes.saturating_sub(1)).await.unwrap();
				let victim = oldest_first.iter().position(|(id, _)| !leases.contains_key(id));
				assert_eq!(collected.actions_removed, u64::from(victim.is_some()));
				if let Some(victim) = victim {
					let (removed, _) = oldest_first.remove(victim).unwrap();
					assert!(client.lookup(hash([removed])).await.unwrap().is_none());
				}
			}
		}
		let stats = client.stats().await.unwrap();
		let distinct_blobs = oldest_first.iter().map(|(_, blob)| *blob).collect::<BTreeSet<_>>();
		assert_eq!(stats.actions, oldest_first.len() as u64);
		assert_eq!(stats.blobs, distinct_blobs.len() as u64);
	}
	for (_, hit) in leases {
		hit.finish(true).await.unwrap();
	}
	assert_eq!(client.gc(0).await.unwrap().bytes_remaining, 0);
}
