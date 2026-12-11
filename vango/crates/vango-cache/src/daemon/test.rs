use std::{sync::Arc, time::Duration};

use tempfile::TempDir;

use super::{CLAIMS_PER_SOCKET, CONNECTIONS_PER_SOCKET, Daemon, REQUESTS};
use crate::{
	Artifact, Claim, Client, CommitOutcome, Endpoint, Error, InputSet, Mode, Namespace, Observation, Output, Payload,
	Submission,
	ipc::Listener,
	model::INLINE,
	protocol::{CLAIM, QUEUE},
	store::Store,
};

#[cfg(target_os = "linux")]
mod system;

const BUDGET: u64 = 64 * 1024 * 1024;

struct Fixture {
	_root: TempDir,
	client: Client,
}

/// Serve an owner-only daemon in this runtime, so tests can pause its clock.
fn serve() -> Fixture {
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
		r"\\.\pipe\vango-unit-{}-{}",
		std::process::id(),
		root.path().file_name().unwrap().to_string_lossy()
	))
	.unwrap();
	let store = Arc::new(Store::open(&root.path().join("cache"), BUDGET).unwrap());
	let listener = Listener::local(&endpoint).unwrap();
	tokio::spawn(Daemon::new(store, BUDGET, vec![listener]).serve());
	Fixture {
		_root: root,
		client: Client::new(endpoint, Namespace::Local),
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

#[tokio::test(start_paused = true)]
async fn full_restore_pool_replies_busy_after_its_bounded_wait() {
	let fixture = serve();
	let client = &fixture.client;
	let submission = action("busy", None);
	let key = submission.key;
	client.commit(submission).await.unwrap();
	let mut leases = Vec::new();
	for _ in 0..REQUESTS {
		leases.push(client.lookup(key).await.unwrap().unwrap());
	}
	let started = tokio::time::Instant::now();
	assert!(matches!(client.lookup(key).await, Err(Error::Busy)));
	assert!(started.elapsed() >= QUEUE);
	leases.pop().unwrap().finish(false).await.unwrap();
	client.lookup(key).await.unwrap().unwrap().finish(false).await.unwrap();
}

#[tokio::test]
async fn parked_claims_leave_the_connection_cap_and_request_pool() {
	let fixture = serve();
	let client = &fixture.client;
	let invocation = blake3::hash(b"cold dependency");
	let Claim::Produce(producer) = client.claim(invocation).await.unwrap() else {
		panic!("first claim must produce");
	};
	let mut waiters = Vec::new();
	for _ in 0..CONNECTIONS_PER_SOCKET + REQUESTS {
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
	let fixture = serve();
	let client = &fixture.client;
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
	let fixture = serve();
	let client = &fixture.client;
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
