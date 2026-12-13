use std::{
	fs,
	io::{BufRead, BufReader},
	path::{Path, PathBuf},
	process::{Child, Command, Stdio},
	time::Duration,
};

use tempfile::TempDir;
use vango_cache::{
	Artifact, Claim, Client, CommitOutcome, DiagnosticOutcome, DiagnosticPolicy, Digest, Endpoint, Error, InputSet,
	Mode, Namespace, Observation, Output, Payload, Stats, Submission,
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
				// Its log lines would otherwise land inside libtest's `test <name> ... ok` lines.
				.stderr(Stdio::null())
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

	fn assert_refused(&self, directory: &Path) {
		let mut instance = Instance {
			child: self
				.command()
				.args(["serve", "--directory"])
				.arg(directory)
				.stdout(Stdio::piped())
				.stderr(Stdio::null())
				.spawn()
				.unwrap(),
		};
		let mut output = String::new();
		BufReader::new(instance.child.stdout.take().unwrap())
			.read_line(&mut output)
			.unwrap();
		assert!(output.is_empty(), "daemon opened {}", directory.display());
		assert!(!instance.child.wait().unwrap().success());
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

fn artifact(name: &str, mode: Mode, data: Vec<u8>) -> Output {
	Output {
		artifact: Artifact::File(name.into()),
		payload: Payload::Bytes { data, mode },
	}
}

fn action(key: Digest, outputs: Vec<Output>) -> Submission {
	Submission {
		local_only: false,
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
async fn live_restores_leave_lookups_unblocked() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let key = hash("parallel");
	client.commit(action(key, vec![])).await.unwrap();
	// More idle leases than the daemon has store work slots, which a lease never holds.
	let mut leases = Vec::new();
	for _ in 0..16 {
		leases.push(client.lookup(key).await.unwrap().unwrap());
	}
	client.lookup(key).await.unwrap().unwrap().finish(true).await.unwrap();
	for lease in leases {
		lease.finish(false).await.unwrap();
	}
}

#[cfg(target_os = "linux")]
#[test]
fn system_groups_follow_the_global_system_flag() {
	let fixture = Fixture::new();
	let vangod = || {
		let mut command = Command::new(env!("CARGO_BIN_EXE_vangod"));
		command.stdout(Stdio::null());
		command
	};
	// The README's order parses, so an unprivileged run reaches the daemon's own root check.
	let output = vangod()
		.args([
			"--system",
			"serve",
			"--group",
			"nix-public=30001",
			"--group",
			"ci-public=30002",
		])
		.arg("--directory")
		.arg(fixture.directory())
		.output()
		.unwrap();
	assert!(!output.status.success());
	assert_eq!(
		String::from_utf8_lossy(&output.stderr).trim(),
		"vangod: invalid cache request: system daemon must run as root"
	);
	let output = vangod()
		.arg("--socket")
		.arg(fixture.endpoint.path())
		.args(["serve", "--group", "agent=30001", "--directory"])
		.arg(fixture.directory())
		.output()
		.unwrap();
	assert!(!output.status.success());
	assert_eq!(
		String::from_utf8_lossy(&output.stderr).trim(),
		"vangod: invalid cache request: --group requires --system"
	);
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
	fixture.assert_refused(&fixture.directory());
	assert_eq!(fs::read(file).unwrap(), b"unrelated");
}

#[cfg(unix)]
#[test]
fn a_store_below_a_directory_others_can_change_is_refused() {
	use std::os::unix::fs::PermissionsExt;
	let fixture = Fixture::new();
	// Another account could rename the cache away and plant a replacement.
	let shared = fixture.root.path().join("shared");
	fs::create_dir(&shared).unwrap();
	fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
	fixture.assert_refused(&shared.join("cache"));
}

#[cfg(windows)]
#[test]
fn windows_opens_only_a_store_it_protected() {
	let fixture = Fixture::new();
	let icacls = |change: &[&str]| {
		let status = Command::new("icacls")
			.arg(fixture.directory())
			.args(change)
			.status()
			.unwrap();
		assert!(status.success());
	};
	// Provisioned by someone else, even with a protected ACL naming only SYSTEM, Administrators, and the user.
	fs::create_dir(fixture.directory()).unwrap();
	let user = format!("{}:(OI)(CI)F", std::env::var("USERNAME").unwrap());
	icacls(&[
		"/inheritance:r",
		"/grant:r",
		"*S-1-5-18:(OI)(CI)F",
		"*S-1-5-32-544:(OI)(CI)F",
		&user,
	]);
	fixture.assert_refused(&fixture.directory());
	fs::remove_dir(fixture.directory()).unwrap();
	drop(fixture.start(CACHE_BYTES));
	// Everyone.
	icacls(&["/grant", "*S-1-1-0:(R)"]);
	fixture.assert_refused(&fixture.directory());
	icacls(&["/remove:g", "*S-1-1-0"]);
	drop(fixture.start(CACHE_BYTES));
}

#[tokio::test]
async fn explicit_gc_reclaims_inline_index_space() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	for index in 0_u8..129 {
		let inline = artifact("stdout", Mode::WRITABLE, vec![index; 48 * 1024]);
		client.commit(action(hash([index]), vec![inline])).await.unwrap();
	}
	// The log holds whatever a checkpoint has yet to copy into the database.
	let index = || {
		["index.sqlite", "index.sqlite-wal"]
			.map(|name| fs::metadata(fixture.directory().join(name)).map_or(0, |metadata| metadata.len()))
			.iter()
			.sum::<u64>()
	};
	let before = index();
	assert!(before > 1024 * 1024);
	let gc = client.gc(Some(0)).await.unwrap();
	assert_eq!(gc.actions_removed, 129);
	assert_eq!(gc.bytes_remaining, 0);
	assert!(index() < before / 2);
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
			artifact("lib.rlib", Mode::READ_ONLY, bytes.clone()),
			artifact("lib-second.rlib", Mode::WRITABLE, bytes.clone()),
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
	assert_ne!(method.unwrap(), vango_cache::RestoreMethod::Hardlink);
	assert_eq!(fs::read(fixture.root.path().join("restored")).unwrap(), bytes);
	assert_eq!(client.stats().await.unwrap().blobs, 1);

	let gc = client.gc(Some(0)).await.unwrap();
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
	let gc = client.gc(Some(0)).await.unwrap();
	assert_eq!((gc.actions_removed, gc.blobs_removed, gc.bytes_remaining), (1, 1, 0));
	assert!(!cas_path(&fixture.directory(), digest).exists());

	let empty = client
		.commit(action(
			hash("dup"),
			vec![
				artifact("duplicate", Mode::WRITABLE, vec![]),
				artifact("duplicate", Mode::READ_ONLY, vec![1]),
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
		.commit(action(key, vec![artifact("lib", Mode::WRITABLE, data.clone())]))
		.await
		.unwrap();
	drop(daemon); // Kill without giving SQLite or the server an orderly shutdown.

	let orphan = cas_path(&fixture.directory(), hash("unrooted"));
	fs::create_dir_all(orphan.parent().unwrap()).unwrap();
	fs::write(&orphan, "unrooted").unwrap();
	// Foreign entries at every CAS level, such as a file manager's metadata.
	let strays = [
		fixture.directory().join("cas/.DS_Store"),
		orphan.parent().unwrap().join(".DS_Store"),
		orphan.with_file_name("not-a-digest"),
	];
	for stray in &strays {
		fs::write(stray, "stray").unwrap();
	}
	let abandoned = fixture.directory().join("staging/abandoned");
	fs::create_dir(&abandoned).unwrap();
	fs::write(abandoned.join("0"), "interrupted upload").unwrap();

	let _daemon = fixture.start(CACHE_BYTES);
	assert!(!orphan.exists());
	assert!(strays.iter().all(|stray| !stray.exists()));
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
	// A proc macro's own stderr output passes through rustc's JSON stream.
	let diagnostics = b"note: printed by a proc macro\n{\"$message_type\":\"diagnostic\",\"level\":\"warning\",\"message\":\"unused\"}\n";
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
		payload: Payload::Bytes {
			data: diagnostics.to_vec(),
			mode: Mode::WRITABLE,
		},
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
		// The owner reaches every namespace, each holding only its own actions.
		assert!(agent.lookup(key).await.unwrap().is_none());
	}
	assert!(agent.input_sets(invocation).await.unwrap().is_empty());
	let recent = client.input_sets(invocation).await.unwrap();
	assert_eq!(recent, sets.into_iter().rev().take(4).collect::<Vec<_>>());
}

#[tokio::test]
async fn recommitting_a_cached_action_records_its_trimmed_observation_again() {
	let fixture = Fixture::new();
	let daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let invocation = hash("trimmed");
	let submission = |invocation: Digest, input: u8| {
		let inputs = InputSet([("src/lib.rs".to_owned(), hash([input]))].into());
		let observation = Observation {
			invocation,
			inputs: inputs.clone(),
		};
		let submission = Submission {
			observation: Some(observation),
			..action(hash([input]), vec![])
		};
		(submission, inputs)
	};
	let (main, inputs) = submission(invocation, 0);
	client.commit(main).await.unwrap();
	// Four newer input sets of the same invocation trim main's observation, but not its action.
	for input in 1..=4 {
		client.commit(submission(invocation, input).0).await.unwrap();
	}
	assert!(!client.input_sets(invocation).await.unwrap().contains(&inputs));
	// A recommit restores the stored observation, never one it offers under another invocation.
	let other = hash("another invocation");
	let (recommit, _) = submission(other, 0);
	assert_eq!(client.commit(recommit).await.unwrap(), CommitOutcome::AlreadyPresent);
	assert_eq!(client.input_sets(invocation).await.unwrap()[0], inputs);
	assert!(client.input_sets(other).await.unwrap().is_empty());
	// After a restart, the next commit's tick still follows the restored observation's.
	drop(daemon);
	let _daemon = fixture.start(CACHE_BYTES);
	let (next, newest) = submission(invocation, 5);
	assert_eq!(client.commit(next).await.unwrap(), CommitOutcome::Stored);
	assert_eq!(client.input_sets(invocation).await.unwrap()[..2], [newest, inputs]);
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
					payload: Payload::File(fixture.root.path().join("bulk")),
				}],
			))
			.await
			.unwrap();
		assert_eq!(client.gc(Some(0)).await.unwrap().bytes_remaining, 0);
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
				let submitted = action(digest, vec![artifact("output", Mode::READ_ONLY, vec![blob; INLINE])]);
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
				let collected = client.gc(Some(bytes.saturating_sub(1))).await.unwrap();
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
	assert_eq!(client.gc(Some(0)).await.unwrap().bytes_remaining, 0);
}

/// Make a blob writable and overwrite it in place, as a buggy or hostile local process could.
fn damage(blob: &Path) {
	let mut permissions = fs::metadata(blob).unwrap().permissions();
	#[expect(clippy::permissions_set_readonly_false, reason = "the test damages its own cache")]
	permissions.set_readonly(false);
	fs::set_permissions(blob, permissions).unwrap();
	fs::write(blob, b"damaged").unwrap();
}

/// Actions `a` and `b` share blobs `damaged` and `shared`. Action `c` uses only `shared`.
async fn commit_sharing_actions(client: &Client) -> (Digest, Digest) {
	let damaged = vec![1; INLINE];
	let shared = vec![2; INLINE];
	for key in ["a", "b"] {
		let outputs = vec![
			artifact("damaged", Mode::READ_ONLY, damaged.clone()),
			artifact("shared", Mode::READ_ONLY, shared.clone()),
		];
		client.commit(action(hash(key), outputs)).await.unwrap();
	}
	let outputs = vec![artifact("shared", Mode::READ_ONLY, shared.clone())];
	client.commit(action(hash("c"), outputs)).await.unwrap();
	(hash(&damaged), hash(&shared))
}

/// After `a` and `b` are invalidated, `c` keeps the shared blob and the byte count is exact.
async fn assert_only_c_remains(fixture: &Fixture, client: &Client, shared: Digest) {
	assert!(client.lookup(hash("a")).await.unwrap().is_none());
	assert!(client.lookup(hash("b")).await.unwrap().is_none());
	let mut hit = client.lookup(hash("c")).await.unwrap().unwrap();
	let destination = fixture.root.path().join("c");
	hit.restore(0, destination.clone()).await.unwrap();
	hit.finish(true).await.unwrap();
	assert_eq!(fs::read(destination).unwrap(), vec![2; INLINE]);
	let stats = client.stats().await.unwrap();
	assert_eq!((stats.actions, stats.blobs, stats.damaged_blobs), (1, 1, 1));
	let gc = client.gc(Some(0)).await.unwrap();
	assert_eq!((gc.actions_removed, gc.blobs_removed, gc.bytes_remaining), (1, 1, 0));
	assert!(!cas_path(&fixture.directory(), shared).exists());
}

#[tokio::test]
async fn a_damaged_blob_invalidates_every_action_using_it() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let (damaged, shared) = commit_sharing_actions(&client).await;
	damage(&cas_path(&fixture.directory(), damaged));
	let mut hit = client.lookup(hash("a")).await.unwrap().unwrap();
	let read = hit.read(0, |_| Ok(())).await;
	assert!(matches!(read, Err(Error::Corrupt(_))), "{read:?}");
	drop(hit);
	assert_only_c_remains(&fixture, &client, shared).await;
	// A fresh commit repairs the blob, and neither invalidated action comes back with it.
	let outputs = vec![artifact("repaired", Mode::READ_ONLY, vec![1; INLINE])];
	client.commit(action(hash("d"), outputs)).await.unwrap();
	assert!(client.lookup(hash("a")).await.unwrap().is_none());
}

#[cfg(unix)]
#[tokio::test]
async fn a_blob_with_any_other_mode_is_damaged() {
	use std::os::unix::fs::PermissionsExt;
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let (damaged, shared) = commit_sharing_actions(&client).await;
	// Still read-only and the same size, but not the sealed mode.
	fs::set_permissions(
		cas_path(&fixture.directory(), damaged),
		fs::Permissions::from_mode(0o400),
	)
	.unwrap();
	let mut hit = client.lookup(hash("b")).await.unwrap().unwrap();
	assert!(matches!(hit.read(0, |_| Ok(())).await, Err(Error::Corrupt(_))));
	drop(hit);
	assert_only_c_remains(&fixture, &client, shared).await;
}

#[tokio::test]
async fn restart_checks_same_size_damage_before_read_or_dedup() {
	for dedup in [false, true] {
		let fixture = Fixture::new();
		let daemon = fixture.start(CACHE_BYTES);
		let client = fixture.client();
		let (damaged, shared) = commit_sharing_actions(&client).await;
		drop(daemon);
		let blob = cas_path(&fixture.directory(), damaged);
		let sealed = fs::metadata(&blob).unwrap().permissions();
		damage(&blob);
		fs::write(&blob, vec![0; INLINE]).unwrap();
		fs::set_permissions(&blob, sealed).unwrap();

		let _daemon = fixture.start(CACHE_BYTES);
		assert_eq!(client.stats().await.unwrap().actions, 3);
		if dedup {
			let outputs = vec![artifact("duplicate", Mode::READ_ONLY, vec![1; INLINE])];
			client.commit(action(hash("d"), outputs)).await.unwrap();
			assert_eq!(fs::read(&blob).unwrap(), vec![1; INLINE]);
			assert!(client.lookup(hash("d")).await.unwrap().is_some());
			assert!(client.lookup(hash("a")).await.unwrap().is_none());
			assert!(client.lookup(hash("b")).await.unwrap().is_none());
			assert!(client.lookup(hash("c")).await.unwrap().is_some());
			assert_eq!(client.stats().await.unwrap().damaged_blobs, 1);
		} else {
			let mut hit = client.lookup(hash("a")).await.unwrap().unwrap();
			let result = hit.read(0, |_| Ok(())).await;
			assert!(matches!(result, Err(Error::Corrupt(_))), "{result:?}");
			drop(hit);
			assert_only_c_remains(&fixture, &client, shared).await;
		}
	}
}

#[tokio::test]
async fn restart_reports_damaged_blobs_instead_of_refusing_to_boot() {
	let fixture = Fixture::new();
	let daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let (damaged, shared) = commit_sharing_actions(&client).await;
	drop(daemon);
	// On Unix, a blob that lost owner read refuses the daemon's open, which is damage too.
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		fs::set_permissions(
			cas_path(&fixture.directory(), damaged),
			fs::Permissions::from_mode(0o000),
		)
		.unwrap();
	}
	#[cfg(windows)]
	damage(&cas_path(&fixture.directory(), damaged));
	let _daemon = fixture.start(CACHE_BYTES);
	assert!(!cas_path(&fixture.directory(), damaged).exists());
	assert_only_c_remains(&fixture, &client, shared).await;
}

#[tokio::test]
async fn commit_replaces_an_unindexed_file_at_the_blob_path() {
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let data = vec![3; INLINE];
	let blob = cas_path(&fixture.directory(), hash(&data));
	fs::create_dir_all(blob.parent().unwrap()).unwrap();
	// A same-size, sealed impostor, as an interrupted commit or a local process could leave.
	fs::write(&blob, vec![4; INLINE]).unwrap();
	let mut permissions = fs::metadata(&blob).unwrap().permissions();
	permissions.set_readonly(true);
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		permissions = fs::Permissions::from_mode(0o444);
	}
	fs::set_permissions(&blob, permissions).unwrap();
	let outputs = vec![artifact("lib", Mode::READ_ONLY, data.clone())];
	client.commit(action(hash("impostor"), outputs)).await.unwrap();
	let mut hit = client.lookup(hash("impostor")).await.unwrap().unwrap();
	let read = hit
		.read(0, |file| {
			let mut read = Vec::new();
			file.read_to_end(&mut read)?;
			Ok(read)
		})
		.await
		.unwrap();
	hit.finish(true).await.unwrap();
	assert_eq!(read, data);
}

#[cfg(unix)]
#[tokio::test]
async fn restores_apply_the_producers_mode_without_sharing_an_owned_inode() {
	use std::os::unix::fs::{MetadataExt, PermissionsExt};
	let fixture = Fixture::new();
	let _daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	let produced = fixture.root.path().join("produced");
	fs::write(&produced, vec![6; INLINE]).unwrap();
	fs::set_permissions(&produced, fs::Permissions::from_mode(0o750)).unwrap();
	let outputs = vec![
		Output {
			artifact: Artifact::File("tool".into()),
			payload: Payload::File(produced),
		},
		artifact("sealed", Mode::READ_ONLY, vec![8; INLINE]),
	];
	client.commit(action(hash("modes"), outputs)).await.unwrap();
	let mut hit = client.lookup(hash("modes")).await.unwrap().unwrap();
	assert_eq!(hit.result().outputs[0].mode, Mode::new(0o750).unwrap());
	for (index, mode) in [(0, 0o750), (1, 0o444)] {
		let destination = fixture.root.path().join(format!("restored-{index}"));
		// The daemon runs as this user, who could chmod and rewrite a shared CAS inode.
		assert_ne!(
			hit.restore(index, destination.clone()).await.unwrap(),
			vango_cache::RestoreMethod::Hardlink
		);
		let restored = fs::metadata(&destination).unwrap();
		assert_eq!(restored.mode() & 0o7777, mode);
		let blob = cas_path(&fixture.directory(), hash(fs::read(&destination).unwrap()));
		assert_ne!(restored.ino(), fs::metadata(blob).unwrap().ino());
	}
	hit.finish(true).await.unwrap();
}

#[tokio::test]
async fn counters_reset_when_the_same_store_reopens() {
	let fixture = Fixture::new();
	let daemon = fixture.start(CACHE_BYTES);
	let client = fixture.client();
	assert!(client.lookup(hash("cold")).await.unwrap().is_none());
	let sample = client.counters().await.unwrap();
	assert_eq!(sample.local_misses, 1);
	let output = fixture.command().arg("counters").output().unwrap();
	assert!(output.status.success());
	let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
	assert_eq!(json, serde_json::to_value(&sample).unwrap());
	assert!(json.get("actions").is_none());
	drop(daemon);
	let _daemon = fixture.start(CACHE_BYTES);
	let next = client.counters().await.unwrap();
	assert_ne!(next.reset_id, sample.reset_id);
	assert_eq!(next.local_misses, 0);
}
