use std::{collections::BTreeMap, path::PathBuf, time::Duration};

use tempfile::TempDir;

use super::*;
use crate::{
	Artifact, CachedOutput, Client, CommitOutcome, Endpoint, InputSet, Mode, Observation, Output, Payload, Submission,
	daemon::{Daemon, Socket},
	ipc::Listener,
	remote::{Fault, Publication, RemoteCas, RemoteHit, hub::Client as HubClient},
	store::Store,
};

const BUDGET: u64 = 64 * 1024 * 1024;

struct Fixture {
	root: TempDir,
	local: Client,
	service: Arc<Service>,
	url: String,
}

impl Fixture {
	/// A daemon serving a local socket and a hub whose tokens are each grant's name.
	async fn new(tokens: &[(&str, Grants)]) -> Self {
		let root = tempfile::tempdir().unwrap();
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;
			std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
		}
		#[cfg(unix)]
		let endpoint = Endpoint::at(root.path().join("vango.sock")).unwrap();
		#[cfg(windows)]
		let endpoint = Endpoint::at(format!(
			r"\\.\pipe\vango-hub-{}-{}",
			std::process::id(),
			root.path().file_name().unwrap().to_string_lossy()
		))
		.unwrap();
		let store = Arc::new(Store::open(&root.path().join("cache"), BUDGET).unwrap());
		let daemon = Daemon::new(store, BUDGET, vec![Listener::local(&endpoint).unwrap()]);
		let socket = Arc::new(Socket {
			connections: Arc::new(tokio::sync::Semaphore::new(CONNECTIONS)),
			claims: Arc::new(tokio::sync::Semaphore::new(0)),
			uploads: Arc::new(tokio::sync::Semaphore::new(0)),
			buffers: Arc::new(tokio::sync::Semaphore::new(TRANSFERS)),
			staged: std::sync::atomic::AtomicU64::new(0),
			staging: BUDGET / 2,
		});
		let hub = Hub {
			listen: "127.0.0.1:0".parse().unwrap(),
			tls: None,
			tokens: Some(
				watch::channel(
					tokens
						.iter()
						.map(|(token, grants)| (blake3::hash(token.as_bytes()), grants.clone()))
						.collect(),
				)
				.1,
			),
			oidc: None,
		};
		let (service, listener) = Service::new(daemon.server.clone(), socket, Bound::new(hub).unwrap());
		let service = Arc::new(service);
		let listener = TcpListener::from_std(listener).unwrap();
		let url = format!("http://{}", listener.local_addr().unwrap());
		tokio::spawn(service.clone().listen(listener));
		tokio::spawn(daemon.serve());
		for (token, _) in tokens {
			std::fs::write(root.path().join(token), token).unwrap();
		}
		Self {
			local: Client::new(endpoint, Namespace::Local),
			root,
			service,
			url,
		}
	}

	fn hub(&self, token: &str) -> HubClient {
		HubClient::new(&self.url, self.root.path().join(token), None, None).unwrap()
	}

	fn path(&self, name: &str) -> PathBuf {
		self.root.path().join(name)
	}
}

fn grants(read: &[Namespace], write: &[Namespace]) -> Grants {
	Grants {
		read: read.iter().copied().collect(),
		write: write.iter().copied().collect(),
	}
}

fn submission(key: Digest, blob: &[u8], observation: Option<Observation>) -> Submission {
	Submission {
		local_only: false,
		key,
		observation,
		cpu_time: Duration::from_millis(9),
		outputs: vec![
			Output {
				artifact: Artifact::Stdout,
				payload: Payload::Bytes {
					data: b"compiled".to_vec(),
					mode: Mode::WRITABLE,
				},
			},
			Output {
				artifact: Artifact::File("lib.rlib".into()),
				payload: Payload::Bytes {
					data: blob.to_vec(),
					mode: Mode::READ_ONLY,
				},
			},
		],
	}
}

/// A publication of one inline output and one blob, read from a file.
fn publication(fixture: &Fixture, key: Digest, blob: &[u8]) -> Publication {
	let path = fixture.path(&format!("blob-{key}"));
	std::fs::write(&path, blob).unwrap();
	Publication {
		manifest: Manifest {
			result: ActionResult {
				key,
				observation: None,
				cpu_time: Duration::ZERO,
				outputs: vec![
					CachedOutput {
						artifact: Artifact::Stdout,
						mode: Mode::WRITABLE,
						size: 2,
					},
					CachedOutput {
						artifact: Artifact::File("lib.rlib".into()),
						mode: Mode::READ_ONLY,
						size: blob.len() as u64,
					},
				],
			},
			blobs: vec![blake3::hash(blob)],
		},
		inline: vec![b"ok".to_vec()],
		blobs: vec![std::fs::File::open(path).unwrap()],
	}
}

async fn fetch(
	hub: &HubClient,
	namespace: Namespace,
	hit: &RemoteHit,
	dest: &std::path::Path,
) -> std::result::Result<Vec<u8>, Fault> {
	hub.get_blob(namespace, hit, 0, dest).await?;
	Ok(std::fs::read(dest).unwrap())
}

#[tokio::test]
async fn leases_pin_remote_restores_through_collection_until_they_lapse() {
	let fixture = Fixture::new(&[("reader", grants(&[Namespace::Local], &[]))]).await;
	let key = blake3::hash(b"key");
	let blob = vec![3; INLINE as usize * 3];
	let invocation = blake3::hash(b"invocation");
	let inputs = InputSet(BTreeMap::from([("src/lib.rs".into(), blake3::hash(b"source"))]));
	let observation = Observation {
		invocation,
		inputs: inputs.clone(),
	};
	fixture
		.local
		.commit(submission(key, &blob, Some(observation)))
		.await
		.unwrap();

	let hub = fixture.hub("reader");
	assert_eq!(
		hub.get_input_sets(Namespace::Local, invocation).await.unwrap(),
		vec![inputs]
	);
	let hit = hub.get_action(Namespace::Local, key).await.unwrap().unwrap();
	assert_eq!(hit.inline, vec![b"compiled".to_vec()]);
	assert_eq!(hit.manifest.blobs, vec![blake3::hash(&blob)]);

	// The lease keeps the action through a collection that empties everything else.
	let gc = fixture.local.gc(Some(0)).await.unwrap();
	assert_eq!(gc.actions_removed, 0);
	assert_eq!(
		fetch(&hub, Namespace::Local, &hit, &fixture.path("first"))
			.await
			.unwrap(),
		blob
	);

	// Once it lapses, the next collection takes it and the restore is a clean miss.
	fixture.service.expire_leases();
	assert_eq!(fixture.local.gc(Some(0)).await.unwrap().actions_removed, 1);
	assert!(matches!(
		fetch(&hub, Namespace::Local, &hit, &fixture.path("second")).await,
		Err(Fault::Gone)
	));
	assert!(hub.get_action(Namespace::Local, key).await.unwrap().is_none());
}

#[tokio::test]
async fn concurrent_restores_and_collections_never_lose_a_leased_blob() {
	let fixture = Fixture::new(&[("reader", grants(&[Namespace::Local], &[]))]).await;
	let hub = Arc::new(fixture.hub("reader"));
	let mut keys = Vec::new();
	for index in 0..8_u8 {
		let key = blake3::hash(&[index]);
		fixture
			.local
			.commit(submission(key, &vec![index; INLINE as usize + 1], None))
			.await
			.unwrap();
		keys.push(key);
	}
	// Each restore holds its lease from the lookup on, while collections race its reads.
	let mut restores = tokio::task::JoinSet::new();
	for (index, key) in keys.into_iter().enumerate() {
		let hit = hub.get_action(Namespace::Local, key).await.unwrap().unwrap();
		let hub = hub.clone();
		let dest = fixture.path(&format!("restore-{index}"));
		restores.spawn(async move {
			for _ in 0..4 {
				tokio::task::yield_now().await;
				let bytes = fetch(&hub, Namespace::Local, &hit, &dest).await.unwrap();
				assert_eq!(bytes, vec![index as u8; INLINE as usize + 1]);
			}
		});
	}
	let collect = async {
		for _ in 0..8 {
			fixture.local.gc(Some(0)).await.unwrap();
		}
	};
	let (_, ()) = tokio::join!(restores.join_all(), collect);
}

#[tokio::test]
async fn grants_isolate_namespaces() {
	use Namespace::*;
	let fixture = Fixture::new(&[
		("public-ci", grants(&[], &[Public, Agent])),
		("public-reader", grants(&[Public, ReleasePublic], &[])),
		("private-ci", grants(&[], &[Private])),
	])
	.await;
	let blob = vec![5; INLINE as usize];
	let key = blake3::hash(b"public");
	let public_ci = fixture.hub("public-ci");
	assert!(matches!(public_ci.get_action(Agent, key).await, Err(Fault::Denied)));
	assert!(matches!(
		public_ci.put(Agent, &publication(&fixture, key, &blob)).await,
		Err(Fault::Denied)
	));
	assert_eq!(
		public_ci.put(Public, &publication(&fixture, key, &blob)).await.unwrap(),
		CommitOutcome::Stored
	);
	assert_eq!(
		public_ci.put(Public, &publication(&fixture, key, &blob)).await.unwrap(),
		CommitOutcome::AlreadyPresent
	);
	let reader = fixture.hub("public-reader");
	let hit = reader.get_action(Public, key).await.unwrap().unwrap();
	assert_eq!(
		fetch(&reader, Public, &hit, &fixture.path("restored")).await.unwrap(),
		blob
	);
	assert!(matches!(
		reader.put(Public, &publication(&fixture, key, &blob)).await,
		Err(Fault::Denied)
	));
	assert!(matches!(reader.get_action(Private, key).await, Err(Fault::Denied)));
	assert!(matches!(
		fixture.hub("private-ci").get_action(Public, key).await,
		Err(Fault::Denied)
	));
	// An unknown token is a credential failure a rotated token can clear, not a missing grant.
	let stranger = HubClient::new(&fixture.url, fixture.path("public-ci-typo"), None, None).unwrap();
	let path = fixture.path("public-ci-typo");
	std::fs::write(&path, "public-cj").unwrap();
	let stamp = path.metadata().unwrap().modified().unwrap();
	assert!(matches!(
		stranger.get_action(Public, key).await,
		Err(Fault::Unauthenticated)
	));
	// Same length and timestamp, as on a coarse clock.
	std::fs::write(&path, "public-ci").unwrap();
	std::fs::File::options()
		.write(true)
		.open(path)
		.unwrap()
		.set_modified(stamp)
		.unwrap();
	assert!(stranger.get_action(Public, key).await.unwrap().is_some());
}

#[tokio::test]
async fn an_upload_cannot_claim_another_namespaces_blob() {
	use Namespace::*;
	let fixture = Fixture::new(&[
		("public-ci", grants(&[], &[Public])),
		("private-ci", grants(&[], &[Private])),
	])
	.await;
	let secret = vec![9; INLINE as usize];
	let private = fixture.hub("private-ci");
	private
		.put(Private, &publication(&fixture, blake3::hash(b"private"), &secret))
		.await
		.unwrap();
	let public = fixture.hub("public-ci");
	// The public namespace does not hold it, however the store holds it for another.
	let digest = blake3::hash(&secret);
	assert_eq!(public.missing(Public, &[digest]).await.unwrap(), vec![digest]);
	// Naming its digest without sending it cannot publish it into the public namespace.
	let claim = publication(&fixture, blake3::hash(b"steal"), &secret);
	assert!(matches!(
		public.send(Public, &claim, vec![true]).await,
		Err(Fault::Omitted)
	));
	// Declaring another size cannot probe whether the store holds the digest elsewhere.
	let mut probe = publication(&fixture, blake3::hash(b"probe"), &secret);
	probe.manifest.result.outputs[1].size += 1;
	assert!(matches!(
		public.send(Public, &probe, vec![true]).await,
		Err(Fault::Omitted)
	));
	// Sending the bytes proves possession, and the store keeps one copy.
	assert_eq!(public.put(Public, &claim).await.unwrap(), CommitOutcome::Stored);
	assert_eq!(fixture.local.stats().await.unwrap().blobs, 1);
	// A blob whose bytes differ from its digest is refused.
	let mut forged = publication(&fixture, blake3::hash(b"forged"), &secret);
	forged.manifest.blobs = vec![blake3::hash(b"something else")];
	assert!(public.send(Public, &forged, vec![false]).await.is_err());
	assert_eq!(fixture.local.stats().await.unwrap().actions, 2);
}

#[tokio::test]
async fn a_lease_outlives_its_expiry_while_a_read_streams() {
	let fixture = Fixture::new(&[("reader", grants(&[Namespace::Local], &[]))]).await;
	let key = blake3::hash(b"key");
	// Incompressible and larger than the stream's buffers, so its read stays open until drained.
	let mut blob = vec![0; 8 * 1024 * 1024];
	blake3::Hasher::new().update(b"seed").finalize_xof().fill(&mut blob);
	fixture.local.commit(submission(key, &blob, None)).await.unwrap();
	let hub = fixture.hub("reader");
	let hit = hub.get_action(Namespace::Local, key).await.unwrap().unwrap();

	// Start reading the blob without draining it, as a slow link would.
	let http = reqwest::Client::builder().http2_prior_knowledge().build().unwrap();
	let lease = hit.lease.unwrap();
	let reading = http
		.get(format!("{}/v1/local/lease/{lease}/1", fixture.url))
		.bearer_auth("reader")
		.send()
		.await
		.unwrap();
	assert!(reading.status().is_success());
	fixture.service.reap(Instant::now() + 2 * LEASE);
	drop(reading);

	// The restore's next read still finds its lease.
	assert_eq!(
		fetch(&hub, Namespace::Local, &hit, &fixture.path("restored"))
			.await
			.unwrap(),
		blob
	);
}

#[tokio::test(start_paused = true)]
async fn a_pending_connection_expires_without_a_credential() {
	let fixture = Fixture::new(&[("peer", Grants::default())]).await;
	let (server, _peer) = tokio::io::duplex(4096);
	let slots = Arc::new(Semaphore::new(1));
	let slot = Mutex::new(Slot::Pending {
		_permit: slots.clone().try_acquire_owned().unwrap(),
	});
	let start = Instant::now();
	tokio::time::timeout(stream::IDLE * 2, fixture.service.serve(server, slot))
		.await
		.unwrap();
	assert_eq!(start.elapsed(), stream::IDLE);
	assert_eq!(slots.available_permits(), 1);
}
