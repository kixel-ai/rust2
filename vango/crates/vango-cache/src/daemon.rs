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
	protocol::{CHUNK, CLAIM, Offer, QUEUE, Reply, Request, Restore, read_bytes, receive, send, write_bytes},
	store::{Delivery, Lease, Scope, Store},
};

const REQUESTS: usize = 8;
const CONNECTIONS_PER_SOCKET: usize = 32;
const CLAIMS_PER_SOCKET: usize = 256;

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

/// A socket's own limits. A socket accepts only while under its connection cap. Parked dedup claims
/// move to a separate claim cap, so claims can never stop the socket from accepting other requests.
struct Socket {
	connections: Arc<Semaphore>,
	claims: Arc<Semaphore>,
}

impl Daemon {
	/// Recover the store and bind the configured local endpoints.
	pub fn bind(config: Config) -> Result<Self> {
		#[cfg(unix)]
		raise_file_limit()?;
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
			let socket = Arc::new(Socket {
				connections: Arc::new(Semaphore::new(CONNECTIONS_PER_SOCKET)),
				claims: Arc::new(Semaphore::new(CLAIMS_PER_SOCKET)),
			});
			tasks.spawn(async move {
				let mut sessions = JoinSet::new();
				let mut connection = None;
				loop {
					tokio::select! {
						biased;
						Some(done) = sessions.join_next() => done?,
						// Only this loop takes connection permits, and a session that parks a claim returns its own.
						permit = socket.connections.clone().acquire_owned(), if connection.is_none() => {
							connection = Some(permit.map_err(|_| Error::Corrupt("connection limit closed"))?);
						}
						accepted = listener.accept(), if connection.is_some() => {
							let (mut stream, access) = accepted?;
							let connection = connection.take().expect("accept waits for a connection permit");
							let server = server.clone();
							let socket = socket.clone();
							sessions.spawn(async move {
								if let Err(error) = server.handle(&mut stream, access, connection, &socket.claims).await {
									let reply = match error {
										Error::Io(ref error) if error.kind() == io::ErrorKind::PermissionDenied => {
											Reply::Refused("cache scope denied".into())
										}
										Error::Io(ref error) if matches!(
											error.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
										) => return,
										Error::Invalid(reason) => Reply::Refused(reason.into()),
										Error::Refused(reason) => Reply::Refused(reason),
										Error::Busy => Reply::Busy,
										Error::Corrupt(reason) => {
											eprintln!("vangod: {reason}");
											Reply::Corrupt
										}
										error => {
											eprintln!("vangod: {error}");
											Reply::Refused("daemon could not complete cache operation".into())
										}
									};
									let _ = send(&mut stream, &reply).await;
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

/// Every socket's connection and claim caps fit under the descriptor limit, which services often
/// start at 1024.
#[cfg(unix)]
fn raise_file_limit() -> Result<()> {
	use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
	const FILES: u64 = 8192;
	let limit = getrlimit(Resource::Nofile);
	let wanted = limit.maximum.map_or(FILES, |maximum| maximum.min(FILES));
	if limit.current.is_some_and(|current| current < wanted) {
		setrlimit(
			Resource::Nofile,
			Rlimit {
				current: Some(wanted),
				maximum: limit.maximum,
			},
		)
		.map_err(io::Error::from)?;
	}
	Ok(())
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
	async fn handle(
		&self,
		stream: &mut Stream,
		access: Access,
		connection: OwnedSemaphorePermit,
		claims: &Arc<Semaphore>,
	) -> Result<()> {
		// A request can carry a 1 MiB offer, so read it only once a pool slot frees.
		let slot = queue(&self.requests).await?;
		match receive(stream).await? {
			Request::Status => {
				drop(slot);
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
				drop(slot);
				access.admin()?;
				send(stream, &Reply::Waiting).await?;
				let store = self.store.clone();
				let retain = retain.unwrap_or(self.byte_budget);
				let result = spawn_blocking(move || store.gc(retain)).await??;
				send(stream, &Reply::Gc(result)).await
			}
			Request::Get { namespace, key } => {
				let scope = access.scope(namespace, false)?;
				let store = self.store.clone();
				let lease = spawn_blocking(move || store.resolve(scope, key)).await??;
				drop(slot);
				match lease {
					// Only a hit needs one of the restore slots.
					Some(lease) => {
						let _restore = queue(&self.restores).await?;
						Self::restore(stream, lease).await
					}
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
				drop(slot);
				let scope = access.scope(namespace, true)?;
				let _claim = claims.clone().try_acquire_owned().map_err(|_| Error::Busy)?;
				drop(connection);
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
						#[cfg(unix)]
						Delivery::Blob { file } => {
							send(stream, &Reply::Blob).await?;
							crate::ipc::send_file(stream, &file).await?;
						}
						#[cfg(windows)]
						Delivery::Blob { path } => send(stream, &Reply::Blob(path)).await?,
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
				// The producer's claim lapses at its deadline, so an abandoned or hung claim publishes nothing
				// and the waiter compiles locally.
				let key = tokio::select! {
					_ = stream.read_u8() => return Ok(()),
					_ = published.changed() => *published.borrow(),
				};
				send(stream, &Reply::Published(key)).await
			}
			Ok(producer) => {
				send(stream, &Reply::Produce).await?;
				// The producer compiles while holding only its claim. Dropping it at the deadline, even
				// mid-upload, wakes the waiters.
				let publish = async {
					let first = stream.read_u8().await?;
					let _slot = queue(&self.requests).await?;
					let offer: Offer = crate::protocol::receive_started(stream, first).await?;
					if offer.result.observation.as_ref().map(|item| item.invocation) != Some(invocation) {
						return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
					}
					let key = offer.result.key;
					self.commit(stream, scope, offer).await?;
					producer.result.send_replace(Some(key));
					Ok(())
				};
				timeout(CLAIM, publish).await.unwrap_or(Ok(()))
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
		if bytes > self.byte_budget {
			return Err(Error::Invalid("action exceeds the cache budget"));
		}
		// Concurrent uploads share the budget. A full budget is transient.
		self.staged_bytes
			.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
				current.checked_add(bytes).filter(|total| *total <= self.byte_budget)
			})
			.map_err(|_| Error::Busy)?;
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

/// Wait a bounded time for a slot in a pool shared by every role, in arrival order.
async fn queue(pool: &Arc<Semaphore>) -> Result<OwnedSemaphorePermit> {
	timeout(QUEUE, pool.clone().acquire_owned())
		.await
		.map_err(|_| Error::Busy)?
		.map_err(|_| Error::Corrupt("request queue closed"))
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

#[cfg(test)]
mod test;
