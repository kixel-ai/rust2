use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{cached, fnv, lib};

const TARGET: &str = "wasm32-unknown-unknown";

fn scratch(name: &str) -> PathBuf {
	let dir = std::env::temp_dir().join(format!("rust2-sysroot-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	dir
}

/// A build that writes one crate's metadata, counting its runs.
fn fake(runs: &AtomicUsize) -> impl FnOnce(&Path) -> Result<(), String> + '_ {
	move |staged| {
		runs.fetch_add(1, Ordering::SeqCst);
		let lib = lib(staged, TARGET);
		std::fs::create_dir_all(&lib).unwrap();
		std::fs::write(lib.join("libcore-0.rmeta"), "core").unwrap();
		Ok(())
	}
}

/// A cold cache builds once, a warm one reuses it, and the cache is tagged for backups.
#[test]
fn builds_once_then_reuses() {
	let cache = scratch("warm");
	let runs = AtomicUsize::new(0);
	let dir = cached(&cache, "key", TARGET, fake(&runs)).unwrap();
	assert_eq!(dir, cache.join("key"));
	assert!(lib(&dir, TARGET).join("libcore-0.rmeta").is_file());
	assert!(cache.join("CACHEDIR.TAG").is_file());
	assert_eq!(cached(&cache, "key", TARGET, fake(&runs)).unwrap(), dir);
	assert_eq!(runs.load(Ordering::SeqCst), 1);
	std::fs::remove_dir_all(cache).unwrap();
}

/// Processes racing to make one sysroot build it once, and each sees it whole: every
/// other waits on the builder's lock.
#[test]
fn concurrent_creation_builds_once() {
	let cache = scratch("race");
	let runs = AtomicUsize::new(0);
	let start = std::sync::Barrier::new(8);
	std::thread::scope(|scope| {
		let handles: Vec<_> = (0..8)
			.map(|_| {
				scope.spawn(|| {
					start.wait();
					cached(&cache, "key", TARGET, fake(&runs)).unwrap()
				})
			})
			.collect();
		for handle in handles {
			let dir = handle.join().unwrap();
			assert_eq!(
				std::fs::read(lib(&dir, TARGET).join("libcore-0.rmeta")).unwrap(),
				b"core"
			);
		}
	});
	assert_eq!(runs.load(Ordering::SeqCst), 1);
	std::fs::remove_dir_all(cache).unwrap();
}

/// A failed build leaves nothing behind, and the next run builds again, past what a build
/// that died staged.
#[test]
fn a_failed_build_leaves_nothing() {
	let cache = scratch("failed");
	let err = cached(&cache, "key", TARGET, |staged| {
		std::fs::write(staged.join("partial"), "").unwrap();
		Err("no".to_string())
	})
	.err()
	.unwrap();
	assert_eq!(err, "no");
	assert!(!cache.join("key").exists());
	assert!(!cache.join("key.staging").exists());
	// A build that wrote no std for the target fails too.
	let err = cached(&cache, "key", TARGET, |_| Ok(())).err().unwrap();
	assert!(err.contains("wrote no std"), "{err}");
	std::fs::create_dir_all(cache.join("key.staging/sysroot/stale")).unwrap();
	let runs = AtomicUsize::new(0);
	let dir = cached(&cache, "key", TARGET, fake(&runs)).unwrap();
	assert!(!dir.join("stale").exists());
	std::fs::remove_dir_all(cache).unwrap();
}

/// The key's hash is FNV-1a, the same in every build, with each part's length mixed in so
/// moving a byte between parts changes it.
#[test]
fn the_key_is_stable() {
	assert_eq!(fnv(&[]), 0xcbf2_9ce4_8422_2325);
	assert_ne!(fnv(&[b"ab", b"c"]), fnv(&[b"a", b"bc"]));
	assert_eq!(fnv(&[b"a"]), fnv(&[b"a"]));
}
