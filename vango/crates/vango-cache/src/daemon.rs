use std::{
	collections::HashMap,
	fs::File,
	io,
	path::PathBuf,
	sync::{
		Arc, Mutex,
		atomic::{AtomicU64, Ordering},
	},
};

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	sync::{OwnedSemaphorePermit, Semaphore, watch},
	task::{JoinSet, spawn_blocking},
	time::timeout,
};

#[cfg(target_os = "linux")]
use crate::ipc::{Role, SystemSocket};
use crate::{
	Digest, Endpoint, Error, Result,
	ipc::{Access, Listener, Stream},
	model::{FRAME, INLINE},
	protocol::{CHUNK, IDLE, Offer, Reply, Request, Restore, idle, read_bytes, receive, send, write_bytes},
	store::{Delivery, Lease, Scope, Store},
};

const REQUESTS: usize = 8;
const CONNECTIONS_PER_SOCKET: usize = 32;

/// Where the daemon listens and how much disk space its CAS retains.
pub struct Config {
	pub directory: PathBuf,
	pub byte_budget: u64,
	listen: Listen,
}

enum Listen {
	Local(Endpoint),
	#[cfg(target_os = "linux")]
	System(Vec<SystemSocket>),
}

impl Config {
	/// Serve an owner-only local cache.
	pub fn local(directory: PathBuf, byte_budget: u64, endpoint: Endpoint) -> Self {
		Self {
			directory,
			byte_budget,
			listen: Listen::Local(endpoint),
		}
	}

	/// Serve Linux clients over fixed system sockets guarded by the supplied groups.
	#[cfg(target_os = "linux")]
	pub fn system(directory: PathBuf, byte_budget: u64, sockets: Vec<SystemSocket>) -> Self {
		Self {
			directory,
			byte_budget,
			listen: Listen::System(sockets),
		}
	}
}

/// A bound daemon with exclusive ownership of its store.
pub struct Daemon {
	listeners: Vec<Listener>,
	server: Arc<Server>,
}

struct Server {
	store: Arc<Store>,
	requests: Arc<Semaphore>,
	restores: Arc<Semaphore>,
	byte_budget: u64,
	staged_bytes: AtomicU64,
	flights: Arc<Mutex<Flights>>,
}

type FlightKey = (Scope, Digest);
type Published = watch::Receiver<Option<Digest>>;
type Flights = HashMap<FlightKey, Published>;

struct Producer {
	flights: Arc<Mutex<Flights>>,
	key: FlightKey,
	result: watch::Sender<Option<Digest>>,
}

struct UploadBudget<'a> {
	total: &'a AtomicU64,
	bytes: u64,
}

impl Daemon {
	/// Recover the store and bind the configured local endpoints.
	pub fn bind(config: Config) -> Result<Self> {
		let store = Arc::new(Store::open(&config.directory, config.byte_budget)?);
		let listeners = match config.listen {
			Listen::Local(endpoint) => vec![Listener::local(&endpoint)?],
			#[cfg(target_os = "linux")]
			Listen::System(sockets) => system_listeners(std::path::Path::new("/run/vango"), sockets)?,
		};
		Ok(Self::new(store, config.byte_budget, listeners))
	}

	fn new(store: Arc<Store>, byte_budget: u64, listeners: Vec<Listener>) -> Self {
		Self {
			listeners,
			server: Arc::new(Server {
				store,
				requests: Arc::new(Semaphore::new(REQUESTS)),
				restores: Arc::new(Semaphore::new(REQUESTS)),
				byte_budget,
				staged_bytes: AtomicU64::new(0),
				flights: Arc::new(Mutex::new(HashMap::new())),
			}),
		}
	}

	/// Serve until a listener fails or the caller cancels the future.
	pub async fn serve(self) -> Result<()> {
		let mut tasks = JoinSet::new();
		for mut listener in self.listeners {
			let server = self.server.clone();
			tasks.spawn(async move {
				let mut sessions = JoinSet::new();
				loop {
					tokio::select! {
						biased;
						Some(done) = sessions.join_next() => done?,
						accepted = listener.accept(), if sessions.len() < CONNECTIONS_PER_SOCKET => {
							let (mut stream, access) = accepted?;
							let server = server.clone();
							sessions.spawn(async move {
								if let Err(error) = server.handle(&mut stream, access).await {
									let reason = match error {
										Error::Io(ref error) if error.kind() == io::ErrorKind::PermissionDenied => "cache scope denied",
										Error::Invalid(reason) => reason,
										Error::Io(ref error) if matches!(
											error.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
										) => return,
										Error::Refused(ref reason) => reason.as_str(),
										_ => {
											eprintln!("vangod: {error}");
											"daemon could not complete cache operation"
										}
									};
									let _ = send(&mut stream, &Reply::Refused(reason.into())).await;
								}
							});
						}
					}
				}
			});
		}
		tasks.join_next().await.ok_or(Error::Invalid("no cache listeners"))??
	}
}

#[cfg(target_os = "linux")]
fn system_listeners(root: &std::path::Path, mut sockets: Vec<SystemSocket>) -> Result<Vec<Listener>> {
	if rustix::process::geteuid() != rustix::process::Uid::ROOT {
		return Err(Error::Invalid("system daemon must run as root"));
	}
	if sockets
		.iter()
		.any(|socket| socket.role == Role::Admin || socket.group == 0)
	{
		return Err(Error::Invalid("system roles require explicit non-root groups"));
	}
	sockets.sort_by_key(|socket| socket.role);
	if sockets.windows(2).any(|pair| pair[0].role == pair[1].role) {
		return Err(Error::Invalid("system role configured twice"));
	}
	// Each group grants one role. Deployment controls group membership.
	let mut groups = std::collections::BTreeSet::new();
	if sockets.iter().any(|socket| !groups.insert(socket.group)) {
		return Err(Error::Invalid("system socket groups must be distinct"));
	}
	sockets.push(SystemSocket {
		role: Role::Admin,
		group: 0,
	});
	sockets
		.into_iter()
		.map(|socket| Listener::system(root, socket))
		.collect()
}

impl Server {
	async fn slot(&self) -> Result<OwnedSemaphorePermit> {
		timeout(IDLE, self.requests.clone().acquire_owned())
			.await
			.map_err(|_| idle())?
			.map_err(|_| Error::Corrupt("request queue closed"))
	}

	async fn handle(&self, stream: &mut Stream, access: Access) -> Result<()> {
		let slot = self.slot().await?;
		match receive(stream).await? {
			Request::Status => {
				access.admin()?;
				send(stream, &Reply::Ready).await
			}
			Request::Stats => {
				access.admin()?;
				let store = self.store.clone();
				let stats = spawn_blocking(move || store.stats()).await??;
				send(stream, &Reply::Stats(stats)).await
			}
			Request::Gc { retain } => {
				access.admin()?;
				send(stream, &Reply::Waiting).await?;
				drop(slot);
				let store = self.store.clone();
				let result = spawn_blocking(move || store.gc(retain)).await??;
				send(stream, &Reply::Gc(result)).await
			}
			Request::Get { namespace, key } => {
				let scope = access.scope(namespace, false)?;
				drop(slot);
				let _restore = match self.restores.clone().try_acquire_owned() {
					Ok(permit) => permit,
					Err(_) => {
						send(stream, &Reply::Waiting).await?;
						tokio::select! {
							_ = stream.read_u8() => return Ok(()),
							permit = self.restores.clone().acquire_owned() => {
								permit.map_err(|_| Error::Corrupt("restore queue closed"))?
							}
						}
					}
				};
				let store = self.store.clone();
				let lease = spawn_blocking(move || store.resolve(scope, key)).await??;
				match lease {
					Some(lease) => Self::restore(stream, lease).await,
					None => send(stream, &Reply::Miss).await,
				}
			}
			Request::Inputs { namespace, invocation } => {
				let scope = access.scope(namespace, false)?;
				let store = self.store.clone();
				let sets = spawn_blocking(move || store.input_sets(scope, invocation)).await??;
				for set in sets {
					send(stream, &Reply::InputSet(set)).await?;
				}
				send(stream, &Reply::Ready).await
			}
			Request::Commit { namespace, offer } => {
				let scope = access.scope(namespace, true)?;
				self.commit(stream, scope, offer).await
			}
			Request::Claim { namespace, invocation } => {
				let scope = access.scope(namespace, true)?;
				drop(slot);
				self.claim(stream, scope, invocation).await
			}
		}
	}

	async fn restore(stream: &mut Stream, lease: Lease) -> Result<()> {
		send(stream, &Reply::Hit(lease.result.clone())).await?;
		let lease = Arc::new(lease);
		loop {
			match receive(stream).await? {
				Restore::KeepAlive => {}
				Restore::Finish { used } => {
					if used {
						lease.used();
					}
					drop(lease);
					return send(stream, &Reply::Ready).await;
				}
				Restore::Read { index } => {
					let lease = lease.clone();
					let delivery = spawn_blocking(move || lease.output(index)).await??;
					match delivery {
						Delivery::Inline(bytes) => {
							send(stream, &Reply::Inline).await?;
							write_bytes(stream, &bytes).await?;
						}
						Delivery::Blob(path) => {
							#[cfg(unix)]
							{
								let file = File::open(path)?;
								send(stream, &Reply::Blob).await?;
								crate::ipc::send_file(stream, &file).await?;
							}
							#[cfg(windows)]
							send(stream, &Reply::Blob(path)).await?;
						}
					}
				}
			}
		}
	}

	async fn claim(&self, stream: &mut Stream, scope: Scope, invocation: Digest) -> Result<()> {
		let key = (scope, invocation);
		let election = {
			use std::collections::hash_map::Entry;
			let mut flights = self.flights.lock().expect("flight map lock poisoned");
			match flights.entry(key) {
				Entry::Occupied(entry) => Err(entry.get().clone()),
				Entry::Vacant(entry) => {
					let (result, wait) = watch::channel(None);
					entry.insert(wait);
					Ok(Producer {
						flights: self.flights.clone(),
						key,
						result,
					})
				}
			}
		};
		match election {
			Err(mut published) => {
				send(stream, &Reply::Waiting).await?;
				let key = tokio::select! {
					_ = stream.read_u8() => return Ok(()),
					_ = published.changed() => *published.borrow(),
				};
				send(stream, &Reply::Published(key)).await
			}
			Ok(producer) => {
				send(stream, &Reply::Produce).await?;
				// The producer compiles while holding only its connection, with no build timeout.
				let first = stream.read_u8().await?;
				let _slot = self.slot().await?;
				let offer: Offer = crate::protocol::receive_started(stream, first).await?;
				if offer.result.observation.as_ref().map(|item| item.invocation) != Some(invocation) {
					return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
				}
				let key = offer.result.key;
				self.commit(stream, scope, offer).await?;
				producer.result.send_replace(Some(key));
				Ok(())
			}
		}
	}

	async fn commit(&self, stream: &mut Stream, scope: Scope, offer: Offer) -> Result<()> {
		let size = offer.validate()?;
		let metadata = serde_json::to_vec(&offer.result)?.len() as u64;
		if metadata > FRAME as u64 {
			return Err(Error::Invalid("action result exceeds the metadata limit"));
		}
		let bytes = size
			.checked_add(metadata)
			.ok_or(Error::Invalid("action size overflow"))?;
		self.staged_bytes
			.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
				current.checked_add(bytes).filter(|total| *total <= self.byte_budget)
			})
			.map_err(|_| Error::Refused("action exceeds available staging budget".into()))?;
		let _budget = UploadBudget {
			total: &self.staged_bytes,
			bytes,
		};
		let mut staged = self.store.begin()?;

		send(stream, &Reply::Ready).await?;
		let mut buffer = vec![0; CHUNK];
		for (index, output) in offer.result.outputs.iter().enumerate() {
			let mut remaining = output.size;
			if remaining == 0 {
				staged.digests.push(None);
				continue;
			}
			let large = remaining >= INLINE;
			let mut hash = large.then(blake3::Hasher::new);
			let mut file = tokio::fs::File::create(staged.path(index)).await?;
			while remaining > 0 {
				let count = remaining.min(buffer.len() as u64) as usize;
				read_bytes(stream, &mut buffer[..count]).await?;
				file.write_all(&buffer[..count]).await?;
				if let Some(hash) = &mut hash {
					hash.update(&buffer[..count]);
				}
				remaining -= count as u64;
			}
			file.flush().await?;
			if large {
				let file = file.into_std().await;
				spawn_blocking(move || seal(file)).await??;
			}
			staged.digests.push(hash.map(|hash| hash.finalize()));
		}
		receive::<()>(stream).await?;
		let store = self.store.clone();
		let outcome = spawn_blocking(move || store.commit(scope, offer, staged)).await??;
		send(stream, &Reply::Committed(outcome)).await
	}
}

impl Drop for Producer {
	fn drop(&mut self) {
		self.flights.lock().expect("flight map lock poisoned").remove(&self.key);
	}
}

impl Drop for UploadBudget<'_> {
	fn drop(&mut self) {
		self.total.fetch_sub(self.bytes, Ordering::Relaxed);
	}
}

fn seal(file: File) -> io::Result<()> {
	#[cfg(unix)]
	{
		use std::{fs::Permissions, os::unix::fs::PermissionsExt};
		file.set_permissions(Permissions::from_mode(0o444))?;
	}
	#[cfg(windows)]
	{
		let mut permissions = file.metadata()?.permissions();
		permissions.set_readonly(true);
		file.set_permissions(permissions)?;
	}
	file.sync_all()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
	use std::{
		fs,
		os::unix::{fs::PermissionsExt, process::CommandExt},
		path::{Path, PathBuf},
		process::Command,
		time::Duration,
	};

	use super::*;
	use crate::{Artifact, Client, Mode, Namespace, Output, Payload, Submission};

	const PUBLIC: u32 = 61210;
	const PRIVATE: u32 = 61211;
	const AGENT: u32 = 61212;
	const NIX: u32 = 61213;
	const SIZE: u64 = 8 * 1024 * 1024;

	fn submission() -> Submission {
		Submission {
			key: blake3::hash(b"same invocation across scopes"),
			observation: None,
			cpu_time: Duration::ZERO,
			outputs: vec![Output {
				artifact: Artifact::File("library".into()),
				mode: Mode::Immutable,
				payload: Payload::Bytes(vec![5; INLINE as usize]),
			}],
		}
	}

	fn client(root: &Path, role: Role, namespace: Namespace) -> Client {
		Client::new(Endpoint::system_at(root, role), namespace)
	}

	#[tokio::test]
	#[ignore = "requires root to run real UID and GID-separated socket clients"]
	async fn system_sockets_enforce_peer_roles() {
		assert_eq!(rustix::process::geteuid().as_raw(), 0);
		let root = tempfile::tempdir().unwrap();
		fs::set_permissions(root.path(), fs::Permissions::from_mode(0o755)).unwrap();
		let sockets = root.path().join("run");
		fs::create_dir(&sockets).unwrap();
		fs::set_permissions(&sockets, fs::Permissions::from_mode(0o700)).unwrap();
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
		let executable = root.path().join("peer");
		fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
		fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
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
					.args(["--exact", "daemon::tests::system_peer", "--ignored", "--nocapture"])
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
}
