use std::time::Duration;

use super::*;
use crate::{Artifact, CachedOutput, Mode};

fn output(name: &str, size: u64) -> CachedOutput {
	CachedOutput {
		artifact: Artifact::File(name.into()),
		mode: Mode::WRITABLE,
		size,
	}
}

fn manifest(key: Digest) -> (Manifest, Vec<Vec<u8>>) {
	let manifest = Manifest {
		result: ActionResult {
			key,
			observation: None,
			cpu_time: Duration::from_millis(3),
			outputs: vec![
				output("a", 3),
				output("big", INLINE),
				output("empty", 0),
				output("b", 2),
			],
		},
		blobs: vec![blake3::hash(b"big")],
	};
	(manifest, vec![b"abc".to_vec(), Vec::new(), b"de".to_vec()])
}

#[test]
fn manifests_round_trip_with_their_inline_outputs() {
	let key = blake3::hash(b"key");
	let (manifest, inline) = manifest(key);
	let mut wire = Vec::new();
	manifest.write(&inline, &mut wire).unwrap();
	let (read, read_inline) = Manifest::read(key, &mut wire.as_slice()).unwrap();
	assert_eq!(read.result, manifest.result);
	assert_eq!(read.blobs, manifest.blobs);
	assert_eq!(read_inline, inline);
	assert_eq!(read.blob(0), Some((1, manifest.blobs[0], INLINE)));
	assert_eq!(read.blob(1), None);
}

#[test]
fn manifests_are_checked_against_their_key_and_blobs() {
	let key = blake3::hash(b"key");
	let (manifest, inline) = manifest(key);
	let mut wire = Vec::new();
	manifest.write(&inline, &mut wire).unwrap();
	assert!(Manifest::read(blake3::hash(b"other"), &mut wire.as_slice()).is_err());

	let mut extra = manifest.clone();
	extra.blobs.push(blake3::hash(b"extra"));
	assert!(extra.validate(key).is_err());
	let mut duplicate = manifest.clone();
	duplicate.result.outputs.push(output("a", 1));
	assert!(duplicate.validate(key).is_err());
	let mut oversized = manifest;
	oversized.result.outputs = (0..=INLINE_TOTAL / (INLINE - 1))
		.map(|index| output(&index.to_string(), INLINE - 1))
		.collect();
	oversized.blobs.clear();
	assert!(oversized.validate(key).is_err());
}

#[test]
fn a_truncated_manifest_fails() {
	let key = blake3::hash(b"key");
	let (manifest, inline) = manifest(key);
	let mut wire = Vec::new();
	manifest.write(&inline, &mut wire).unwrap();
	wire.pop();
	assert!(Manifest::read(key, &mut wire.as_slice()).is_err());
}

fn link() -> Arc<Link> {
	let remote = Remote::hub(
		"http://127.0.0.1:9",
		std::env::temp_dir().join("unused-token"),
		None,
		None,
	)
	.unwrap();
	Arc::new(Link::new(remote))
}

fn scope(namespace: Namespace) -> Scope {
	Scope {
		namespace,
		uid: 0,
		local_only: false,
	}
}

#[tokio::test]
async fn flush_waits_for_every_queued_upload() {
	let link = link();
	let key = blake3::hash(b"key");
	link.enqueue(scope(Namespace::Public), key);
	link.enqueue(scope(Namespace::Private), key);
	let flush = tokio::spawn({
		let link = link.clone();
		async move { link.flush().await }
	});
	let (first, _) = link.next().await;
	link.finish(first, Outcome::Committed(CommitOutcome::Stored));
	tokio::task::yield_now().await;
	assert!(!flush.is_finished());
	let (second, _) = link.next().await;
	link.finish(second, Outcome::Denied);
	let uploads = flush.await.unwrap();
	assert_eq!((uploads.stored, uploads.denied, uploads.failed), (1, 1, 0));
	// A denied namespace's later commits are counted without another attempt.
	link.enqueue(scope(Namespace::Private), key);
	assert_eq!(link.status().queued, 0);
	assert_eq!(link.flush().await.denied, 2);
}

#[tokio::test(start_paused = true)]
async fn one_connection_failure_opens_the_breaker_until_a_probe_succeeds() {
	let link = link();
	assert!(matches!(link.gate(), Gate::Open));
	link.note(&Fault::Throttled(Duration::from_secs(2)));
	assert_eq!(link.status().health, Health::Throttled);
	tokio::time::advance(Duration::from_secs(2)).await;
	assert!(matches!(link.gate(), Gate::Open));
	link.note(&Fault::Unreachable("refused".into()));
	assert!(matches!(link.gate(), Gate::Closed));
	assert_eq!(link.status().health, Health::Unreachable);
	// A throttle reply cannot reopen it.
	link.note(&Fault::Throttled(Duration::from_secs(1)));
	assert!(matches!(link.gate(), Gate::Closed));
}
