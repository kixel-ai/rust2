use std::{collections::BTreeMap, sync::Arc, time::Duration};

use tempfile::TempDir;
use tokio::{
	io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
	sync::{Semaphore, watch},
	task::JoinSet,
	time::Instant,
};

use super::{BUFFERS_PER_SOCKET, CLAIMS_PER_SOCKET, CONNECTIONS_PER_SOCKET, Daemon, SLOTS, UPLOADS_PER_SOCKET};
use crate::{
	ActionResult, Artifact, Claim, Client, CommitOutcome, Digest, Endpoint, Error, InputSet, Mode, Namespace,
	Observation, Output, Payload, Submission,
	ipc::{Listener, Stream},
	model::{CachedOutput, FRAME, INLINE, RECENT_SETS},
	protocol::{CHUNK, CLAIM, IDLE, Offer, QUEUE, Reply, Request, failure, receive_started, reply, send},
	store::Store,
};

#[cfg(target_os = "linux")]
mod system;

const BUDGET: u64 = 64 * 1024 * 1024;

struct Fixture {
	server: Arc<super::Server>,
	_root: TempDir,
	endpoints: Vec<Endpoint>,
	slots: Arc<Semaphore>,
	/// The remote link's restore slots, when the daemon has a remote.
	restores: Option<Arc<Semaphore>>,
}

impl Fixture {
	/// A client of one of the daemon's sockets, each of which stands in for a role's.
	fn client(&self, socket: usize) -> Client {
		Client::new(self.endpoints[socket].clone(), Namespace::Local)
	}
}

/// Serve an owner-only daemon on `sockets` sockets in this runtime, so tests can pause its clock.
fn serve(sockets: usize) -> Fixture {
	serve_with(sockets, None)
}

/// Serve an owner-only daemon on `sockets` sockets, sharing `remote` if given.
fn serve_with(sockets: usize, remote: Option<crate::Remote>) -> Fixture {
	let root = tempfile::tempdir().unwrap();
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
	}
	let endpoints: Vec<_> = (0..sockets)
		.map(|socket| {
			#[cfg(unix)]
			return Endpoint::at(root.path().join(format!("vango-{socket}.sock"))).unwrap();
			#[cfg(windows)]
			Endpoint::at(format!(
				r"\\.\pipe\vango-unit-{}-{}-{socket}",
				std::process::id(),
				root.path().file_name().unwrap().to_string_lossy()
			))
			.unwrap()
		})
		.collect();
	let store = Arc::new(Store::open(&root.path().join("cache"), BUDGET).unwrap());
	let listeners = endpoints
		.iter()
		.map(|endpoint| Listener::local(endpoint).unwrap())
		.collect();
	let mut daemon = Daemon::new(store, BUDGET, listeners);
	Arc::get_mut(&mut daemon.server).unwrap().link = remote.map(|remote| Arc::new(super::Link::new(remote)));
	let slots = daemon.server.slots.clone();
	let restores = daemon.server.link.as_ref().map(|link| link.restores.clone());
	let server = daemon.server.clone();
	tokio::spawn(daemon.serve());
	Fixture {
		server,
		_root: root,
		endpoints,
		slots,
		restores,
	}
}

#[derive(Default)]
pub(super) struct Waits {
	pub(super) requests: watch::Sender<usize>,
	pub(super) leases: watch::Sender<usize>,
	pub(super) uploads: watch::Sender<usize>,
}

#[test]
fn reopened_agent_results_are_per_uid_and_ignore_legacy_imports() {
	use crate::store::Scope;
	let root = tempfile::tempdir().unwrap();
	let path = root.path().join("store");
	let scope = |uid| Scope {
		namespace: Namespace::Agent,
		uid,
		local_only: false,
	};
	let key = blake3::hash(b"key");
	let record = serde_json::to_vec(&ActionResult {
		key,
		observation: Some(Observation {
			invocation: key,
			inputs: InputSet(BTreeMap::new()),
		}),
		cpu_time: Duration::ZERO,
		outputs: vec![],
	})
	.unwrap();
	{
		let store = Store::open(&path, BUDGET).unwrap();
		store.commit(scope(1), store.begin(&record).unwrap()).unwrap();
	}
	{
		let db = rusqlite::Connection::open(path.join("index.sqlite")).unwrap();
		db.execute_batch("PRAGMA defer_foreign_keys=ON; BEGIN; UPDATE actions SET scope='agent/1'; UPDATE observations SET scope='agent/1'; COMMIT;").unwrap();
	}
	let store = Arc::new(Store::open(&path, BUDGET).unwrap());
	for uid in [1, 2] {
		assert!(!store.observed(scope(uid), key).unwrap());
		assert!(store.resolve(scope(uid), key).unwrap().is_none());
		assert_eq!(
			store.commit(scope(uid), store.begin(&record).unwrap()).unwrap(),
			CommitOutcome::Stored
		);
	}
	drop(store);
	let store = Arc::new(Store::open(&path, BUDGET).unwrap());
	for uid in [1, 2] {
		assert!(store.observed(scope(uid), key).unwrap());
		assert!(store.resolve(scope(uid), key).unwrap().is_some());
	}
}

fn action(key: &str, observation: Option<Observation>) -> Submission {
	Submission {
		local_only: false,
		key: blake3::hash(key.as_bytes()),
		observation,
		cpu_time: Duration::ZERO,
		outputs: vec![Output {
			artifact: Artifact::File("lib".into()),
			payload: Payload::Bytes {
				data: vec![7; INLINE as usize],
				mode: Mode::READ_ONLY,
			},
		}],
	}
}

/// An action whose observed inputs fill all but 1 KiB of its record's message.
fn large(key: &str, invocation: Digest) -> Submission {
	let name = format!("{key}{}", "n".repeat(FRAME - 1024 - key.len()));
	let inputs = InputSet(BTreeMap::from([(name, blake3::hash(b"input"))]));
	action(key, Some(Observation { invocation, inputs }))
}

/// Open a raw connection to one of the daemon's sockets.
async fn connect(fixture: &Fixture, socket: usize) -> Stream {
	fixture.endpoints[socket].connect().await.unwrap()
}

/// Write `len` upload bytes a chunk at a time, so each write waits for the daemon to take the one before
/// it, even through a Windows pipe that accepts a whole large write at once.
async fn upload_bytes(stream: &mut (impl AsyncWrite + Unpin), len: usize) {
	let chunk = vec![7; CHUNK];
	for start in (0..len).step_by(CHUNK) {
		stream.write_all(&chunk[..CHUNK.min(len - start)]).await.unwrap();
	}
}

/// The reply that ends a stalled upload, which the daemon sends once it gives up on the peer.
async fn ended(stream: &mut (impl AsyncRead + Unpin)) -> crate::Result<Reply> {
	let first = tokio::time::timeout(2 * IDLE, stream.read_u8()).await.unwrap().unwrap();
	failure(receive_started(stream, first).await.unwrap())
}

/// Open a raw commit of one output of `size` bytes and return its reply to the offer.
async fn offer(fixture: &Fixture, socket: usize, key: &str, size: u64) -> (Stream, crate::Result<Reply>) {
	offer_digest(
		fixture,
		socket,
		key,
		size,
		blake3::hash(key.as_bytes()),
		Namespace::Local,
	)
	.await
}

async fn offer_digest(
	fixture: &Fixture,
	socket: usize,
	key: &str,
	size: u64,
	hint: Digest,
	namespace: Namespace,
) -> (Stream, crate::Result<Reply>) {
	let mut stream = connect(fixture, socket).await;
	let offer = Offer {
		result: ActionResult {
			key: blake3::hash(key.as_bytes()),
			observation: None,
			cpu_time: Duration::ZERO,
			outputs: vec![CachedOutput {
				artifact: Artifact::File("lib".into()),
				mode: Mode::READ_ONLY,
				size,
			}],
		},
	};
	send(
		&mut stream,
		&Request::Commit {
			namespace,
			offer,
			local_only: false,
		},
	)
	.await
	.unwrap();
	let mut response = reply(&mut stream).await;
	if size >= INLINE && matches!(response, Ok(Reply::Ready)) {
		stream.write_all(hint.as_bytes()).await.unwrap();
		response = reply(&mut stream).await;
	}
	(stream, response)
}

#[tokio::test(start_paused = true)]
async fn a_full_pool_replies_busy_after_its_bounded_wait() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let held = fixture.slots.clone().acquire_many_owned(SLOTS as u32).await.unwrap();
	// A scraper never queues behind SQLite work, even when inventory cannot run.
	assert_eq!(client.counters().await.unwrap().local_misses, 0);
	assert!(matches!(client.stats().await, Err(Error::Busy)));
	let started = Instant::now();
	assert!(matches!(client.lookup(blake3::hash(b"absent")).await, Err(Error::Busy)));
	assert!(started.elapsed() >= QUEUE);
	drop(held);
	assert!(client.lookup(blake3::hash(b"absent")).await.unwrap().is_none());
}

#[tokio::test]
async fn peers_hold_no_pool_slot_while_the_daemon_waits_on_them() {
	let fixture = serve(2);
	let slow = fixture.client(0);
	let leased = action("leased", None);
	let key = leased.key;
	slow.commit(leased).await.unwrap();

	// One peer per wait suffices because even one missing permit fails the check.
	let waits = &fixture.server.waits;
	let check = async |state: &watch::Sender<usize>| {
		state.subscribe().wait_for(|count| *count == 1).await.unwrap();
		assert_eq!(fixture.slots.available_permits(), SLOTS);
	};

	let mut request = connect(&fixture, 0).await;
	let frame = crate::protocol::frame(&Request::Status, FRAME).unwrap();
	request.write_all(&frame[..2]).await.unwrap();
	check(&waits.requests).await;

	let mut lease = slow.lookup(key).await.unwrap().unwrap();
	lease
		.read(0, |data| std::io::copy(data, &mut std::io::sink()))
		.await
		.unwrap();
	let held = fixture.slots.clone().acquire_owned().await.unwrap();
	waits.leases.subscribe().wait_for(|count| *count == 1).await.unwrap();
	assert_eq!(fixture.slots.available_permits(), SLOTS - 1);
	drop(held);
	assert_eq!(fixture.slots.available_permits(), SLOTS);

	let (mut upload, ready) = offer(&fixture, 0, "upload", 2 * INLINE).await;
	assert!(matches!(ready.unwrap(), Reply::Ready));
	upload.write_all(&[7]).await.unwrap();
	check(&waits.uploads).await;

	// Another role's requests complete while the stalled peers remain active.
	let other = fixture.client(1);
	let observation = Observation {
		invocation: blake3::hash(b"other"),
		inputs: InputSet::default(),
	};
	assert_eq!(
		other.commit(action("other", Some(observation))).await.unwrap(),
		CommitOutcome::Stored
	);
	assert_eq!(other.input_sets(blake3::hash(b"other")).await.unwrap().len(), 1);
	let mut hit = other.lookup(blake3::hash(b"other")).await.unwrap().unwrap();
	hit.read(0, |data| std::io::copy(data, &mut std::io::sink()))
		.await
		.unwrap();
	hit.finish(true).await.unwrap();
	// Resume each original connection to rule out a timeout or disconnect during the other role's work.
	assert_eq!(fixture.slots.available_permits(), SLOTS);
	request.write_all(&frame[2..]).await.unwrap();
	assert!(matches!(reply(&mut request).await.unwrap(), Reply::Status(_)));
	lease.finish(true).await.unwrap();
	upload_bytes(&mut upload, 2 * INLINE as usize - 1).await;
	send(&mut upload, &()).await.unwrap();
	assert!(matches!(
		reply(&mut upload).await.unwrap(),
		Reply::Committed(CommitOutcome::Stored)
	));
}

#[tokio::test(start_paused = true)]
async fn a_socket_holds_its_buffers_for_at_most_one_message_deadline() {
	let fixture = serve(2);
	// Peers that declare full-size messages and trickle their bodies hold every buffer of their socket.
	let mut flood = Vec::new();
	for _ in 0..BUFFERS_PER_SOCKET {
		let mut stream = connect(&fixture, 0).await;
		stream.write_all(&(FRAME as u32).to_le_bytes()).await.unwrap();
		flood.push(tokio::spawn(async move {
			while stream.write_all(b" ").await.is_ok() {
				tokio::time::sleep(IDLE / 2).await;
			}
		}));
	}
	// The paused clock moves only once the daemon has read every header it was sent.
	tokio::time::sleep(Duration::from_millis(1)).await;
	let flooded = fixture.client(0);
	let started = Instant::now();
	assert!(matches!(
		flooded.lookup(blake3::hash(b"absent")).await,
		Err(Error::Busy)
	));
	assert!(started.elapsed() >= QUEUE);
	// Another socket's buffers are its own.
	let other = large("other socket", blake3::hash(b"other socket"));
	assert_eq!(fixture.client(1).commit(other).await.unwrap(), CommitOutcome::Stored);
	// Each message must arrive whole within its deadline, however steadily its bytes trickle in.
	tokio::time::sleep(IDLE).await;
	assert!(flooded.lookup(blake3::hash(b"absent")).await.unwrap().is_none());
	let own = large("flooded", blake3::hash(b"flooded"));
	assert_eq!(flooded.commit(own).await.unwrap(), CommitOutcome::Stored);
	for peer in flood {
		peer.await.unwrap();
	}
}

#[tokio::test(start_paused = true)]
async fn every_connection_on_a_socket_holds_a_full_size_lease() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let leased = large("leased", blake3::hash(b"leased"));
	let key = leased.key;
	client.commit(leased).await.unwrap();
	// A burst of hits shares the socket's few buffers in turn, and the leases hold none of them.
	let started = Instant::now();
	let mut burst = JoinSet::new();
	for _ in 0..CONNECTIONS_PER_SOCKET {
		let client = client.clone();
		burst.spawn(async move { client.lookup(key).await.unwrap().unwrap() });
	}
	let hits = burst.join_all().await;
	assert!(started.elapsed() < QUEUE);
	for mut hit in hits {
		assert_eq!(hit.result().key, key);
		hit.read(0, |data| std::io::copy(data, &mut std::io::sink()))
			.await
			.unwrap();
		hit.finish(true).await.unwrap();
	}
}

#[tokio::test]
async fn the_newest_full_size_input_sets_stream_on_an_idle_socket() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let invocation = blake3::hash(b"shared invocation");
	let mut committed = Vec::new();
	for index in 0..=RECENT_SETS {
		let action = large(&format!("set {index}"), invocation);
		committed.push(action.observation.clone().unwrap().inputs);
		assert_eq!(client.commit(action).await.unwrap(), CommitOutcome::Stored);
	}
	let newest: Vec<_> = committed.into_iter().rev().take(RECENT_SETS as usize).collect();
	assert_eq!(client.input_sets(invocation).await.unwrap(), newest);
}

#[tokio::test(start_paused = true)]
async fn a_writer_socket_stages_only_what_arrives_within_its_share() {
	let fixture = serve(2);
	let share = BUDGET / 2;
	let small = |key: &str| action(key, None);
	let (_, refused) = offer(&fixture, 0, "over budget", BUDGET).await;
	assert!(matches!(refused, Err(Error::Refused(_))));
	let (_, busy) = offer(&fixture, 0, "over share", share).await;
	assert!(matches!(busy, Err(Error::Busy)));

	// One peer declares its socket's whole share and sends nothing, and another trickles a byte per
	// `IDLE / 2`. Neither holds what it has not sent, and both end after `IDLE`.
	let started = Instant::now();
	let mut stalled = JoinSet::new();
	for trickle in [false, true] {
		let (upload, ready) = offer(&fixture, 0, &format!("declared {trickle}"), share - 4096).await;
		assert!(matches!(ready.unwrap(), Reply::Ready));
		let (mut read, mut write) = tokio::io::split(upload);
		let trickler = tokio::spawn(async move {
			while trickle && write.write_all(&[7]).await.is_ok() {
				tokio::time::sleep(IDLE / 2).await;
			}
			write
		});
		stalled.spawn(async move {
			assert!(matches!(ended(&mut read).await, Err(Error::Refused(_))));
			drop(trickler.await.unwrap());
		});
	}
	assert_eq!(
		fixture.client(0).commit(small("beside")).await.unwrap(),
		CommitOutcome::Stored
	);
	assert_eq!(
		fixture.client(1).commit(small("other")).await.unwrap(),
		CommitOutcome::Stored
	);
	stalled.join_all().await;
	assert!(started.elapsed() >= IDLE);

	// A peer that has sent nearly its socket's share stalls. Its bytes stay staged until the daemon ends
	// it, and only its own socket's commits are `Busy` meanwhile.
	let (mut upload, ready) = offer(&fixture, 0, "filled", share - 64 * 1024).await;
	assert!(matches!(ready.unwrap(), Reply::Ready));
	let filling = tokio::spawn(async move {
		upload_bytes(&mut upload, (share - 64 * 1024 - 1) as usize).await;
		ended(&mut upload).await
	});
	// The paused clock moves only once the daemon has staged every byte it was sent.
	tokio::time::sleep(Duration::from_millis(1)).await;
	// A commit that overflows the share mid-upload still reads to its end, so it gets `Busy` as a reply.
	let mut crowded = small("crowded");
	crowded.outputs[0].payload = Payload::Bytes {
		data: vec![7; FRAME],
		mode: Mode::READ_ONLY,
	};
	assert!(matches!(fixture.client(0).commit(crowded).await, Err(Error::Busy)));
	assert_eq!(
		fixture.client(1).commit(small("spared")).await.unwrap(),
		CommitOutcome::Stored
	);
	assert!(matches!(filling.await.unwrap(), Err(Error::Refused(_))));
	assert_eq!(
		fixture.client(0).commit(small("freed")).await.unwrap(),
		CommitOutcome::Stored
	);
}

#[tokio::test(start_paused = true)]
async fn an_overflowing_upload_frees_its_share_for_uploads_that_fit() {
	const MIB: usize = 1024 * 1024;
	let fixture = serve(2);
	let share = (BUDGET / 2) as usize;
	// Two uploads on one socket each fit its share alone, but not together.
	let (mut fits, ready) = offer(&fixture, 0, "fits", (share / 2 + 4 * MIB) as u64).await;
	assert!(matches!(ready.unwrap(), Reply::Ready));
	let (mut overflows, ready) = offer(&fixture, 0, "overflows", (share / 2 + 4 * MIB) as u64).await;
	assert!(matches!(ready.unwrap(), Reply::Ready));
	// The second overflows the share and drains the rest of its upload, which its peer has not sent yet.
	upload_bytes(&mut fits, share / 2).await;
	upload_bytes(&mut overflows, share / 2 + MIB).await;
	upload_bytes(&mut fits, 4 * MIB).await;
	send(&mut fits, &()).await.unwrap();
	assert_eq!(
		crate::client::committed(&mut fits).await.unwrap(),
		CommitOutcome::Stored
	);
	upload_bytes(&mut overflows, 3 * MIB).await;
	send(&mut overflows, &()).await.unwrap();
	assert!(matches!(reply(&mut overflows).await, Err(Error::Busy)));
}

#[tokio::test(start_paused = true)]
async fn a_streamed_upload_waits_out_a_full_pool_to_commit() {
	let fixture = serve(1);
	let (mut upload, ready) = offer(&fixture, 0, "waited", INLINE).await;
	assert!(matches!(ready.unwrap(), Reply::Ready));
	let held = fixture.slots.clone().acquire_many_owned(SLOTS as u32).await.unwrap();
	upload.write_all(&vec![7; INLINE as usize]).await.unwrap();
	send(&mut upload, &()).await.unwrap();
	let started = Instant::now();
	// Past both the daemon's slot wait and the client's idle timeout.
	let release = tokio::spawn(async move {
		tokio::time::sleep(2 * IDLE).await;
		drop(held);
	});
	assert_eq!(
		crate::client::committed(&mut upload).await.unwrap(),
		CommitOutcome::Stored
	);
	assert!(started.elapsed() >= 2 * IDLE);
	release.await.unwrap();
	let client = fixture.client(0);
	let hit = client.lookup(blake3::hash(b"waited")).await.unwrap().unwrap();
	hit.finish(true).await.unwrap();
}

#[tokio::test]
async fn parked_claims_leave_the_connection_cap_and_request_pool() {
	let fixture = serve(1);
	let client = &fixture.client(0);
	let invocation = blake3::hash(b"cold dependency");
	let Claim::Produce(producer) = client.claim(invocation).await.unwrap() else {
		panic!("first claim must produce");
	};
	let mut waiters = Vec::new();
	for _ in 0..CONNECTIONS_PER_SOCKET + SLOTS {
		let Claim::Wait(waiter) = client.claim(invocation).await.unwrap() else {
			panic!("later claims must wait");
		};
		waiters.push(waiter);
	}
	// Lookups, commits, and the producer's own publish still get capacity.
	assert!(client.lookup(blake3::hash(b"absent")).await.unwrap().is_none());
	assert_eq!(
		client.commit(action("unrelated", None)).await.unwrap(),
		CommitOutcome::Stored
	);
	let inputs = InputSet::default();
	let observation = Observation { invocation, inputs };
	assert_eq!(
		producer.publish(action("produced", Some(observation))).await.unwrap(),
		CommitOutcome::Stored
	);
	for waiter in waiters {
		let hit = waiter
			.wait(|_| unreachable!("no inputs to hash"))
			.await
			.unwrap()
			.unwrap();
		hit.finish(true).await.unwrap();
	}
}

#[tokio::test(start_paused = true)]
async fn streaming_uploads_leave_the_connection_cap() {
	let fixture = serve(1);
	let client = &fixture.client(0);
	let mut uploads = Vec::new();
	for index in 0..UPLOADS_PER_SOCKET {
		uploads.push(client.begin(action(&format!("upload {index}"), None)).await.unwrap());
	}
	// Accepted uploads that have yet to stream leave every connection to lookups.
	let lookup = tokio::time::timeout(QUEUE, client.lookup(blake3::hash(b"absent")));
	assert!(lookup.await.expect("a lookup waits for no upload").unwrap().is_none());
	assert!(matches!(
		client.begin(action("one too many", None)).await,
		Err(Error::Busy)
	));
	for upload in uploads {
		assert_eq!(upload.finish().await.unwrap(), CommitOutcome::Stored);
	}
}

#[tokio::test(start_paused = true)]
async fn an_unobserved_invocation_waits_for_no_buffer() {
	let fixture = serve(1);
	// Peers that declare full-size messages and trickle their bodies hold every buffer of the socket.
	let mut flood = JoinSet::new();
	for _ in 0..BUFFERS_PER_SOCKET {
		let mut stream = connect(&fixture, 0).await;
		stream.write_all(&(FRAME as u32).to_le_bytes()).await.unwrap();
		flood.spawn(async move {
			while stream.write_all(b" ").await.is_ok() {
				tokio::time::sleep(IDLE / 2).await;
			}
		});
	}
	// The paused clock moves only once the daemon has read every header it was sent.
	tokio::time::sleep(Duration::from_millis(1)).await;
	let client = fixture.client(0);
	let started = Instant::now();
	assert!(client.input_sets(blake3::hash(b"cold")).await.unwrap().is_empty());
	assert!(started.elapsed() < QUEUE);
	flood.abort_all();
}

#[tokio::test]
async fn claims_past_the_socket_cap_are_busy() {
	let fixture = serve(1);
	let client = &fixture.client(0);
	let invocation = blake3::hash(b"crowded");
	let mut claims = Vec::new();
	for _ in 0..CLAIMS_PER_SOCKET {
		claims.push(client.claim(invocation).await.unwrap());
	}
	assert!(matches!(client.claim(invocation).await, Err(Error::Busy)));
	drop(claims);
}

#[tokio::test(start_paused = true)]
async fn waiters_compile_locally_when_a_claim_lapses() {
	let fixture = serve(1);
	let client = &fixture.client(0);
	let invocation = blake3::hash(b"hung producer");
	let Claim::Produce(producer) = client.claim(invocation).await.unwrap() else {
		panic!("first claim must produce");
	};
	let Claim::Wait(waiter) = client.claim(invocation).await.unwrap() else {
		panic!("second claim must wait");
	};
	let started = tokio::time::Instant::now();
	assert!(
		waiter
			.wait(|_| unreachable!("nothing published"))
			.await
			.unwrap()
			.is_none()
	);
	assert!(started.elapsed() >= CLAIM);
	let observation = Observation {
		invocation,
		inputs: InputSet::default(),
	};
	let late = action("late", Some(observation));
	let key = late.key;
	assert_eq!(producer.publish(late).await.unwrap(), CommitOutcome::Stored);
	client.lookup(key).await.unwrap().unwrap().finish(true).await.unwrap();
	assert!(matches!(client.claim(invocation).await.unwrap(), Claim::Produce(_)));
}

/// A hub that takes every request and never answers, reporting each action lookup, as the daemon's remote.
async fn stalled_remote() -> (crate::Remote, TempDir, tokio::sync::mpsc::UnboundedReceiver<()>) {
	let (looked_up, lookups) = tokio::sync::mpsc::unbounded_channel();
	let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
	let url = format!("http://{}", listener.local_addr().unwrap());
	tokio::spawn(async move {
		loop {
			let (tcp, _) = listener.accept().await.unwrap();
			let looked_up = looked_up.clone();
			let service = hyper::service::service_fn(move |request: http::Request<hyper::body::Incoming>| {
				if request.uri().path().contains("/ac/") {
					let _ = looked_up.send(());
				}
				std::future::pending::<Result<http::Response<String>, std::convert::Infallible>>()
			});
			tokio::spawn(
				hyper::server::conn::http2::Builder::new(hyper_util::rt::TokioExecutor::new())
					.serve_connection(hyper_util::rt::TokioIo::new(tcp), service),
			);
		}
	});
	let root = tempfile::tempdir().unwrap();
	std::fs::write(root.path().join("token"), "token").unwrap();
	let remote = crate::Remote::hub(&url, root.path().join("token"), None, None).unwrap();
	(remote, root, lookups)
}

#[tokio::test(start_paused = true)]
async fn a_local_miss_waits_for_a_remote_restore_slot_however_long_they_stay_busy() {
	let (remote, _token, mut lookups) = stalled_remote().await;
	let fixture = serve_with(1, Some(remote));
	let restores = fixture.restores.clone().unwrap();
	let held = restores
		.clone()
		.acquire_many_owned(restores.available_permits() as u32)
		.await
		.unwrap();
	let client = fixture.client(0);
	let lookup = tokio::spawn(async move { client.lookup(blake3::hash(b"remote")).await.map(|hit| hit.is_some()) });
	// The paused clock advances only once every task is idle, so a lookup that would answer a miss has.
	tokio::time::sleep(QUEUE * 4).await;
	assert!(!lookup.is_finished(), "a queued remote restore answered a miss");
	// The remote's connect timeout runs on this clock, so let real time pass while the lookup reaches it.
	tokio::time::resume();
	drop(held);
	lookups.recv().await.unwrap();
	lookup.abort();
}

#[tokio::test]
async fn lookups_waiting_on_the_remote_hold_none_of_their_sockets_buffers() {
	let (remote, _token, mut lookups) = stalled_remote().await;
	let fixture = serve_with(1, Some(remote));
	fixture.client(0).commit(action("local", None)).await.unwrap();

	// As many lookups as the socket has buffers miss locally and wait on the remote.
	let mut waiting = JoinSet::new();
	for index in 0..BUFFERS_PER_SOCKET {
		let client = fixture.client(0);
		waiting.spawn(async move {
			client
				.lookup(blake3::hash(&[index as u8]))
				.await
				.map(|hit| hit.is_some())
		});
	}
	for _ in 0..BUFFERS_PER_SOCKET {
		lookups.recv().await.unwrap();
	}
	// A local hit on the same socket is served at once.
	let hit = fixture.client(0).lookup(blake3::hash(b"local")).await.unwrap().unwrap();
	hit.finish(true).await.unwrap();
	waiting.abort_all();
}

#[tokio::test(start_paused = true)]
async fn flush_waits_for_accepted_commits() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let submission = action("returned early", None);
	let key = submission.key;
	let commit = client.begin(submission).await.unwrap();
	let flush = tokio::spawn({
		let client = client.clone();
		async move { client.flush().await }
	});
	// The paused clock advances only once every task is idle, so a flush that could finish has.
	tokio::time::sleep(Duration::from_secs(1)).await;
	assert!(!flush.is_finished(), "flush returned while a commit was in flight");
	assert_eq!(commit.finish().await.unwrap(), CommitOutcome::Stored);
	assert_eq!(flush.await.unwrap().unwrap(), crate::Uploads::default());
	client.lookup(key).await.unwrap().unwrap().finish(true).await.unwrap();
}

#[tokio::test]
async fn output_rewritten_after_begin_commits_nothing() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("lib");
	std::fs::write(&path, vec![1; 2 * INLINE as usize]).unwrap();
	let submission = Submission {
		local_only: false,
		key: blake3::hash(b"rewritten"),
		observation: None,
		cpu_time: Duration::ZERO,
		outputs: vec![Output {
			artifact: Artifact::File("lib".into()),
			payload: Payload::File(path.clone()),
		}],
	};
	let key = submission.key;
	let commit = client.begin(submission).await.unwrap();
	// Same length, new bytes, as a tool rewriting the output in place would leave it.
	let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
	std::io::Write::write_all(&mut &file, &vec![2; 2 * INLINE as usize]).unwrap();
	file.set_modified(std::time::SystemTime::now() + Duration::from_secs(60))
		.unwrap();
	assert!(matches!(commit.finish().await, Err(Error::Invalid(_))));
	assert!(client.lookup(key).await.unwrap().is_none());
}

#[tokio::test]
async fn output_touched_back_after_begin_still_commits() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let dir = tempfile::tempdir().unwrap();
	let path = dir.path().join("lib.rmeta");
	std::fs::write(&path, vec![1; 2 * INLINE as usize]).unwrap();
	let submission = Submission {
		local_only: false,
		key: blake3::hash(b"touched"),
		observation: None,
		cpu_time: Duration::ZERO,
		outputs: vec![Output {
			artifact: Artifact::File("lib.rmeta".into()),
			payload: Payload::File(path.clone()),
		}],
	};
	let key = submission.key;
	let commit = client.begin(submission).await.unwrap();
	// Cargo sets a check build's outputs back to the job's start once rustc exits, leaving their bytes.
	std::fs::File::options()
		.write(true)
		.open(&path)
		.unwrap()
		.set_modified(std::time::SystemTime::now() - Duration::from_secs(60))
		.unwrap();
	assert_eq!(commit.finish().await.unwrap(), CommitOutcome::Stored);
	client.lookup(key).await.unwrap().unwrap().finish(true).await.unwrap();
}

#[tokio::test]
async fn a_full_producer_offer_fits_a_located_reply() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let invocation = blake3::hash(b"large");
	let Claim::Produce(producer) = client.claim(invocation).await.unwrap() else {
		panic!()
	};
	let key = blake3::hash(b"large");
	let observation = |len| {
		Some(Observation {
			invocation,
			inputs: InputSet(BTreeMap::from([("n".repeat(len), key)])),
		})
	};
	let offer = Offer {
		result: ActionResult {
			key,
			observation: observation(0),
			cpu_time: Duration::ZERO,
			outputs: vec![],
		},
	};
	let padding = FRAME - serde_json::to_vec(&offer).unwrap().len();
	let submission = Submission {
		local_only: false,
		key,
		observation: observation(padding),
		cpu_time: Duration::ZERO,
		outputs: vec![],
	};
	producer.publish(submission).await.unwrap();
	let hit = client.lookup(key).await.unwrap().unwrap();
	assert_eq!(hit.source, Some(crate::Source::Local));
	hit.finish(true).await.unwrap();
}

#[tokio::test]
async fn a_local_commit_winning_during_fetch_is_a_local_hit() {
	let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
	let root = tempfile::tempdir().unwrap();
	std::fs::write(root.path().join("token"), "token").unwrap();
	let remote = crate::Remote::hub(
		&format!("http://{}", listener.local_addr().unwrap()),
		root.path().join("token"),
		None,
		None,
	)
	.unwrap();
	let fixture = serve_with(1, Some(remote));
	let client = fixture.client(0);
	let key = blake3::hash(b"race");
	tokio::spawn(async move {
		let (tcp, _) = listener.accept().await.unwrap();
		let service = hyper::service::service_fn(move |request: http::Request<hyper::body::Incoming>| {
			let client = client.clone();
			async move {
				use crate::remote::stream::ChannelBody;
				let mut response = http::Response::new(ChannelBody::full(if request.method() == http::Method::PUT {
					serde_json::to_vec(&CommitOutcome::AlreadyPresent).unwrap()
				} else {
					b"[]".to_vec()
				}));
				if request.method() == http::Method::GET && request.uri().path().contains("/ac/") {
					client.commit(action("race", None)).await.unwrap();
					let manifest = super::Manifest {
						result: ActionResult {
							key,
							observation: None,
							cpu_time: Duration::ZERO,
							outputs: vec![],
						},
						blobs: vec![],
					};
					let mut encoder = crate::remote::hub::CODEC.encoder(Vec::new()).unwrap();
					manifest.write(&[], &mut encoder).unwrap();
					response.headers_mut().insert(crate::remote::LEASE_HEADER, 1.into());
					*response.body_mut() = ChannelBody::full(encoder.finish().unwrap());
				}
				Ok::<_, std::convert::Infallible>(response)
			}
		});
		let _ = hyper::server::conn::http2::Builder::new(hyper_util::rt::TokioExecutor::new())
			.serve_connection(hyper_util::rt::TokioIo::new(tcp), service)
			.await;
	});
	let hit = fixture.client(0).lookup(key).await.unwrap().unwrap();
	assert_eq!(hit.result().outputs.len(), 1);
	assert_eq!(hit.source, Some(crate::Source::Local));
	assert_eq!(fixture.client(0).counters().await.unwrap().remote_hits, 0);
	hit.finish(true).await.unwrap();
}

/// Vango runs tests in a user namespace that reports the host root's directories as unmapped.
#[cfg(target_os = "linux")]
#[test]
fn a_store_opens_in_the_test_namespace() {
	const CACHE: &str = "VANGO_TEST_NAMESPACE_CACHE";
	if let Some(cache) = std::env::var_os(CACHE) {
		let owner = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata("/").unwrap());
		assert_ne!(owner, 0, "the namespace maps root");
		Store::open(cache.as_ref(), BUDGET).unwrap();
		return;
	}
	let root = tempfile::tempdir().unwrap();
	let work = root.path().canonicalize().unwrap();
	let mut command = std::process::Command::new(std::env::current_exe().unwrap());
	command
		.args([
			"--exact",
			"daemon::test::a_store_opens_in_the_test_namespace",
			"--nocapture",
		])
		.env(CACHE, work.join("cache"));
	let mounts = crate::Mounts::build(&work, &work).unwrap();
	let (child, _) = mounts.spawn(command, false).unwrap();
	assert!(child.wait().unwrap().0.success());
	assert!(work.join("cache").is_dir());
}

#[cfg(unix)]
#[tokio::test]
async fn commit_streams_more_files_than_the_descriptor_limit() {
	use rustix::process::{Resource, getrlimit, setrlimit};
	// Only lower the limit in a private process, even when run under libtest.
	if std::env::var_os("VANGO_TEST_LOW_NOFILE").is_none() {
		let status = std::process::Command::new(std::env::current_exe().unwrap())
			.arg("commit_streams_more_files_than_the_descriptor_limit")
			.env("VANGO_TEST_LOW_NOFILE", "1")
			.status()
			.unwrap();
		assert!(status.success());
		return;
	}
	let mut limit = getrlimit(Resource::Nofile);
	limit.current = Some(64);
	setrlimit(Resource::Nofile, limit).unwrap();
	let fixture = serve(1);
	let file = tempfile::NamedTempFile::new().unwrap();
	std::fs::write(file.path(), b"object").unwrap();
	let mut submission = action("many", None);
	submission.outputs = (0..128)
		.map(|i| Output {
			artifact: Artifact::File(format!("{i}.o")),
			payload: Payload::File(file.path().to_owned()),
		})
		.collect();
	assert_eq!(
		fixture.client(0).commit(submission).await.unwrap(),
		CommitOutcome::Stored
	);
}

#[tokio::test(start_paused = true)]
async fn collection_sees_unflushed_hits() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let first = action("first", None);
	let second = action("second", None);
	let (hot, cold) = (first.key, second.key);
	client.commit(first).await.unwrap();
	client.commit(second).await.unwrap();
	client.lookup(hot).await.unwrap().unwrap().finish(true).await.unwrap();
	let bytes = client.stats().await.unwrap().bytes;
	assert_eq!(client.gc(Some(bytes - 1)).await.unwrap().actions_removed, 1);
	assert!(client.lookup(cold).await.unwrap().is_none());
	assert!(client.lookup(hot).await.unwrap().is_some());
}

#[tokio::test]
async fn simultaneous_imports_share_one_remote_request_per_scope() {
	let (remote, _token, mut lookups) = stalled_remote().await;
	let fixture = serve_with(1, Some(remote));
	let server = &fixture.server;
	let scope = crate::ipc::Access::Owner.scope(Namespace::Public, false).unwrap();
	let private = super::Scope {
		namespace: Namespace::Private,
		..scope
	};
	let key = blake3::hash(b"shared");
	let restores = fixture.restores.as_ref().unwrap();
	let initial = restores.available_permits();
	// Poll all three imports before allowing the network to progress.
	let check = async {
		lookups.recv().await.unwrap();
		assert_eq!(restores.available_permits(), initial - 2);
	};
	tokio::select! {
	 biased;
	 _ = server.import(scope, key) => panic!("stalled remote answered"),
	 _ = server.import(scope, key) => panic!("stalled remote answered"),
	 _ = server.import(private, key) => panic!("stalled remote answered"),
	 () = check => {},
	}
}

#[tokio::test]
async fn only_a_blob_in_the_upload_scope_can_skip_the_transfer() {
	let fixture = serve(1);
	let client = fixture.client(0);
	client.commit(action("first", None)).await.unwrap();
	let digest = blake3::hash(&vec![7; INLINE as usize]);
	let (_, other) = offer_digest(&fixture, 0, "other", INLINE, digest, Namespace::Public).await;
	assert!(matches!(other.unwrap(), Reply::Ready));
	let (mut stream, shared) = offer_digest(&fixture, 0, "second", INLINE, digest, Namespace::Local).await;
	assert!(matches!(shared.unwrap(), Reply::Omit));
	send(&mut stream, &()).await.unwrap();
	assert_eq!(
		crate::client::committed(&mut stream).await.unwrap(),
		CommitOutcome::Stored
	);
	assert_eq!(client.stats().await.unwrap().blobs, 1);
}
