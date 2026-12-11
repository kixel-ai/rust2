use std::{collections::BTreeMap, sync::Arc, time::Duration};

use tempfile::TempDir;
use tokio::{io::AsyncWriteExt, sync::Semaphore, time::Instant};

use super::{BUFFERS_PER_SOCKET, CLAIMS_PER_SOCKET, CONNECTIONS_PER_SOCKET, Daemon, SLOTS};
use crate::{
	ActionResult, Artifact, Claim, Client, CommitOutcome, Endpoint, Error, InputSet, Mode, Namespace, Observation,
	Output, Payload, Submission,
	ipc::{Listener, Stream},
	model::{CachedOutput, FRAME, INLINE},
	protocol::{CLAIM, IDLE, Offer, QUEUE, Reply, Request, reply, send},
	store::Store,
};

#[cfg(target_os = "linux")]
mod system;

const BUDGET: u64 = 64 * 1024 * 1024;

struct Fixture {
	_root: TempDir,
	endpoints: Vec<Endpoint>,
	slots: Arc<Semaphore>,
}

impl Fixture {
	/// A client of one of the daemon's sockets, each of which stands in for a role's.
	fn client(&self, socket: usize) -> Client {
		Client::new(self.endpoints[socket].clone(), Namespace::Local)
	}
}

/// Serve an owner-only daemon on `sockets` sockets in this runtime, so tests can pause its clock.
fn serve(sockets: usize) -> Fixture {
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
	let daemon = Daemon::new(store, BUDGET, listeners);
	let slots = daemon.server.slots.clone();
	tokio::spawn(daemon.serve());
	Fixture {
		_root: root,
		endpoints,
		slots,
	}
}

fn action(key: &str, observation: Option<Observation>) -> Submission {
	Submission {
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

/// An action whose metadata fills most of a message.
fn large(key: &str) -> Submission {
	let name = "n".repeat(FRAME - 64 * 1024);
	let observation = Observation {
		invocation: blake3::hash(key.as_bytes()),
		inputs: InputSet(BTreeMap::from([(name, blake3::hash(b"input"))])),
	};
	action(key, Some(observation))
}

/// Open a raw connection to one of the daemon's sockets.
async fn connect(fixture: &Fixture, socket: usize) -> Stream {
	fixture.endpoints[socket].connect().await.unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_full_pool_replies_busy_after_its_bounded_wait() {
	let fixture = serve(1);
	let client = fixture.client(0);
	let held = fixture.slots.clone().acquire_many_owned(SLOTS as u32).await.unwrap();
	let started = Instant::now();
	assert!(matches!(client.lookup(blake3::hash(b"absent")).await, Err(Error::Busy)));
	assert!(started.elapsed() >= QUEUE);
	drop(held);
	assert!(client.lookup(blake3::hash(b"absent")).await.unwrap().is_none());
}

#[tokio::test(start_paused = true)]
async fn peers_hold_no_pool_slot_while_the_daemon_waits_on_them() {
	let fixture = serve(2);
	let slow = fixture.client(0);
	let leased = action("leased", None);
	let key = leased.key;
	slow.commit(leased).await.unwrap();
	// On one role's socket, more peers than the pool has slots stall in each wait on a peer: reading a
	// request, a lease between reads, and an upload.
	let mut stalled = Vec::new();
	for _ in 0..=SLOTS {
		let mut request = connect(&fixture, 0).await;
		request.write_all(&[1, 0]).await.unwrap();
		stalled.push(request);
	}
	let mut leases = Vec::new();
	for _ in 0..=SLOTS {
		leases.push(slow.lookup(key).await.unwrap().unwrap());
	}
	for index in 0..=SLOTS {
		let mut upload = connect(&fixture, 0).await;
		let offer = Offer {
			result: ActionResult {
				key: blake3::hash(format!("upload {index}").as_bytes()),
				observation: None,
				cpu_time: Duration::ZERO,
				outputs: vec![CachedOutput {
					artifact: Artifact::File("lib".into()),
					mode: Mode::READ_ONLY,
					size: 2 * INLINE,
				}],
			},
		};
		let namespace = Namespace::Local;
		send(&mut upload, &Request::Commit { namespace, offer }).await.unwrap();
		assert!(matches!(reply(&mut upload).await.unwrap(), Reply::Ready));
		upload.write_all(&[7; 1024]).await.unwrap();
		stalled.push(upload);
	}
	// Another role's requests still run at once.
	let other = fixture.client(1);
	let started = Instant::now();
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
	assert!(started.elapsed() < QUEUE);
	drop((stalled, leases));
}

#[tokio::test(start_paused = true)]
async fn a_socket_buffers_at_most_its_budget_for_at_most_one_message_deadline() {
	let fixture = serve(2);
	// Peers that declare full-size messages and trickle their bodies spend their socket's whole budget.
	let mut flood = Vec::new();
	for _ in 0..BUFFERS_PER_SOCKET / FRAME {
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
	assert!(matches!(
		flooded.lookup(blake3::hash(b"absent")).await,
		Err(Error::Busy)
	));
	// Another socket's budget is its own.
	assert_eq!(
		fixture.client(1).commit(large("other socket")).await.unwrap(),
		CommitOutcome::Stored
	);
	// Each message must arrive whole within its deadline, however steadily its bytes trickle in.
	tokio::time::sleep(IDLE + Duration::from_secs(1)).await;
	assert!(flooded.lookup(blake3::hash(b"absent")).await.unwrap().is_none());
	assert_eq!(flooded.commit(large("flooded")).await.unwrap(), CommitOutcome::Stored);
	for peer in flood {
		peer.await.unwrap();
	}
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
