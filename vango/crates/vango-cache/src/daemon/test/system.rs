use std::{
	collections::BTreeSet,
	fs,
	os::unix::{
		fs::{MetadataExt, PermissionsExt},
		process::CommandExt,
	},
	path::{Path, PathBuf},
	process::Command,
	sync::Arc,
	time::Duration,
};

use tokio::task::spawn_blocking;

use super::super::{Daemon, system_listeners};
use crate::{
	Artifact, Client, Endpoint, Error, Mode, Namespace, Output, Payload, Submission,
	ipc::{Role, SystemSocket},
	model::INLINE,
	store::Store,
};

const PUBLIC: u32 = 61210;
const PRIVATE: u32 = 61211;
const AGENT: u32 = 61212;
const NIX: u32 = 61213;
const SIZE: u64 = 8 * 1024 * 1024;

fn submission() -> Submission {
	Submission {
		local_only: false,
		key: blake3::hash(b"same invocation across scopes"),
		observation: None,
		cpu_time: Duration::ZERO,
		outputs: vec![Output {
			artifact: Artifact::File("library".into()),
			payload: Payload::Bytes {
				data: vec![5; INLINE as usize],
				mode: Mode::READ_ONLY,
			},
		}],
	}
}

fn client(root: &Path, role: Role, namespace: Namespace) -> Client {
	Client::new(Endpoint::system_at(root, role), namespace)
}

/// A root-owned socket directory under a traversable root-owned temporary directory.
fn sockets() -> (tempfile::TempDir, PathBuf) {
	let root = tempfile::tempdir().unwrap();
	fs::set_permissions(root.path(), fs::Permissions::from_mode(0o755)).unwrap();
	let sockets = root.path().join("run");
	fs::create_dir(&sockets).unwrap();
	fs::set_permissions(&sockets, fs::Permissions::from_mode(0o700)).unwrap();
	(root, sockets)
}

fn copy_self(root: &Path) -> PathBuf {
	let executable = root.join("peer");
	fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
	fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
	executable
}

#[tokio::test]
#[ignore = "requires root to run real UID and GID-separated socket clients"]
async fn system_sockets_enforce_peer_roles() {
	assert_eq!(rustix::process::geteuid().as_raw(), 0);
	let (root, sockets) = sockets();
	let listeners = system_listeners(
		&sockets,
		vec![
			SystemSocket {
				role: Role::CiPublic,
				group: PUBLIC,
			},
			SystemSocket {
				role: Role::CiPrivate,
				group: PRIVATE,
			},
			SystemSocket {
				role: Role::Agent,
				group: AGENT,
			},
			SystemSocket {
				role: Role::NixPublic,
				group: NIX,
			},
		],
	)
	.unwrap();
	let store = Arc::new(Store::open(&root.path().join("cas"), SIZE).unwrap());
	let task = tokio::spawn(Daemon::new(store, SIZE, listeners).serve());
	let executable = copy_self(root.path());
	for (group, uid) in [
		(PRIVATE, PRIVATE),
		(PUBLIC, PUBLIC),
		(NIX, NIX),
		(AGENT, AGENT),
		(AGENT, AGENT + 10),
	] {
		let executable = executable.clone();
		let sockets = sockets.clone();
		spawn_blocking(move || {
			let result = Command::new(executable)
				.args([
					"--exact",
					"daemon::test::system::system_peer",
					"--ignored",
					"--nocapture",
				])
				.env("VANGO_TEST_SOCKETS", sockets)
				.uid(uid)
				.gid(group)
				.output()
				.unwrap();
			assert!(
				result.status.success(),
				"{}{}",
				String::from_utf8_lossy(&result.stdout),
				String::from_utf8_lossy(&result.stderr)
			);
		})
		.await
		.unwrap();
	}
	task.abort();
}

#[tokio::test]
#[ignore = "child process for the system socket test"]
async fn system_peer() {
	let root = std::env::var_os("VANGO_TEST_SOCKETS").map(PathBuf::from).unwrap();
	let uid = rustix::process::geteuid().as_raw();
	let key = submission().key;
	match uid {
		PRIVATE => {
			let ci = client(&root, Role::CiPrivate, Namespace::Private);
			ci.commit(submission()).await.unwrap();
		}
		PUBLIC => {
			let ci = client(&root, Role::CiPublic, Namespace::Public);
			assert!(matches!(ci.counters().await, Err(Error::Refused(_))));
			assert!(
				client(&root, Role::CiPublic, Namespace::Private)
					.lookup(key)
					.await
					.is_err()
			);
			assert!(
				client(&root, Role::CiPrivate, Namespace::Private)
					.lookup(key)
					.await
					.is_err()
			);
			assert!(
				client(&root, Role::CiPublic, Namespace::Private)
					.commit(submission())
					.await
					.is_err()
			);
			assert!(ci.lookup(key).await.unwrap().is_none());
			ci.commit(submission()).await.unwrap();
		}
		NIX => {
			let nix = client(&root, Role::NixPublic, Namespace::Public);
			let mut hit = nix.lookup(key).await.unwrap().unwrap();
			let first = hit
				.read(0, |reader| {
					let mut first = [0];
					reader.read_exact(&mut first)?;
					Ok(first[0])
				})
				.await
				.unwrap();
			assert_eq!(first, 5);
			hit.finish(true).await.unwrap();
			assert!(nix.commit(submission()).await.is_err());
			assert!(
				client(&root, Role::NixPublic, Namespace::Private)
					.lookup(key)
					.await
					.is_err()
			);
		}
		AGENT => {
			let agent = client(&root, Role::Agent, Namespace::Agent);
			agent.commit(submission()).await.unwrap();
			assert!(
				client(&root, Role::Agent, Namespace::Public)
					.commit(submission())
					.await
					.is_err()
			);
			assert!(
				client(&root, Role::Agent, Namespace::Private)
					.lookup(key)
					.await
					.is_err()
			);
		}
		_ => assert!(
			client(&root, Role::Agent, Namespace::Agent)
				.lookup(key)
				.await
				.unwrap()
				.is_none()
		),
	}
}

/// Runs `nix_sandbox_peer` in a real Nix build, whose user namespace maps only the build user, with the
/// daemon's `nix-public` socket mounted at its fixed path as `extra-sandbox-paths`.
#[tokio::test]
#[ignore = "requires root and a sandboxed Nix daemon with a nixbld group"]
async fn nix_sandbox_clients_trust_the_mounted_socket() {
	assert_eq!(rustix::process::geteuid().as_raw(), 0);
	let groups = fs::read_to_string("/etc/group").unwrap();
	let nixbld = groups
		.lines()
		.find_map(|line| line.strip_prefix("nixbld:x:"))
		.and_then(|rest| rest.split(':').next())
		.expect("nixbld group")
		.parse()
		.unwrap();
	let (root, sockets) = sockets();
	let listeners = system_listeners(
		&sockets,
		vec![
			SystemSocket {
				role: Role::CiPublic,
				group: PUBLIC,
			},
			SystemSocket {
				role: Role::NixPublic,
				group: nixbld,
			},
		],
	)
	.unwrap();
	let store = Arc::new(Store::open(&root.path().join("cas"), SIZE).unwrap());
	let task = tokio::spawn(Daemon::new(store, SIZE, listeners).serve());
	client(&sockets, Role::CiPublic, Namespace::Public)
		.commit(submission())
		.await
		.unwrap();

	let executable = copy_self(root.path());
	// The build sees the test binary and its shared libraries, which a dev shell links from the store.
	let ldd = Command::new("ldd").arg(&executable).output().unwrap();
	assert!(ldd.status.success());
	let mut paths: BTreeSet<String> = String::from_utf8(ldd.stdout)
		.unwrap()
		.split_whitespace()
		.filter_map(|word| word.strip_prefix("/nix/store/"))
		.map(|path| format!("/nix/store/{}", path.split('/').next().unwrap()))
		.collect();
	paths.insert(format!(
		"/run/vango/nix-public.sock={}",
		sockets.join("nix-public.sock").display()
	));
	paths.insert(format!("/vango/peer={}", executable.display()));
	let nonce = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.unwrap()
		.as_nanos();
	let expression = format!(
		r#"derivation {{
			name = "vango-nix-sandbox-auth";
			system = builtins.currentSystem;
			builder = "/vango/peer";
			args = [ "--exact" "daemon::test::system::nix_sandbox_peer" "--ignored" "--nocapture" ];
			nonce = "{nonce}";
		}}"#
	);
	let build = spawn_blocking(move || {
		Command::new("nix")
			.args(["build", "--no-link", "-L", "--impure", "--expr", &expression])
			.args(["--option", "sandbox", "true", "--option", "extra-sandbox-paths"])
			.arg(paths.into_iter().collect::<Vec<_>>().join(" "))
			.output()
			.unwrap()
	})
	.await
	.unwrap();
	assert!(
		build.status.success(),
		"{}{}",
		String::from_utf8_lossy(&build.stdout),
		String::from_utf8_lossy(&build.stderr)
	);
	task.abort();
}

#[tokio::test]
#[ignore = "client inside the Nix build for nix_sandbox_clients_trust_the_mounted_socket"]
async fn nix_sandbox_peer() {
	let root = Path::new("/run/vango");
	let socket = root.join(Role::NixPublic.socket());
	// The namespace cannot name the daemon's UID, so a root peer check would refuse it.
	let overflow: u32 = fs::read_to_string("/proc/sys/kernel/overflowuid")
		.unwrap()
		.trim()
		.parse()
		.unwrap();
	assert_eq!(fs::symlink_metadata(&socket).unwrap().uid(), overflow);
	let nix = client(root, Role::NixPublic, Namespace::Public);
	let key = submission().key;
	let mut hit = nix.lookup(key).await.unwrap().unwrap();
	let data = hit
		.read(0, |reader| {
			let mut data = Vec::new();
			reader.read_to_end(&mut data)?;
			Ok(data)
		})
		.await
		.unwrap();
	assert_eq!(data, vec![5; INLINE as usize]);
	hit.finish(true).await.unwrap();
	assert!(matches!(nix.commit(submission()).await, Err(Error::Refused(_))));
	println!("nix sandbox client read the cached blob through the mounted socket");
	fs::write(std::env::var_os("out").unwrap(), b"").unwrap();
}
