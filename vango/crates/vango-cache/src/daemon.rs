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

use serde::de::DeserializeOwned;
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
	protocol::{
		CHUNK, CLAIM, Offer, QUEUE, Reply, Request, Restore, frame, read_bytes, receive_charged, send, write_whole,
	},
	store::{Delivery, Lease, Scope, Store},
};

/// Store work slots, shared by every role in arrival order.
const SLOTS: usize = 8;
const CONNECTIONS_PER_SOCKET: usize = 32;
const CLAIMS_PER_SOCKET: usize = 256;
/// Bytes a socket's peers may hold in daemon memory at once: their requests, the replies that carry
/// records, leased records, and upload buffers. Eight sockets hold at most 32 MiB.
const BUFFERS_PER_SOCKET: usize = 4 * 1024 * 1024;
// The largest hit, a full-size record held twice by its lease and once more in its reply, fits an idle
// socket's budget beside its small request.
const _: () = assert!(BUFFERS_PER_SOCKET > 3 * FRAME);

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
	slots: Arc<Semaphore>,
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
/// Whatever the daemon buffers for the socket's peers draws on the socket's own budget, so a slow or
/// flooding peer spends only its own socket's capacity.
struct Socket {
	connections: Arc<Semaphore>,
	claims: Arc<Semaphore>,
	buffers: Arc<Semaphore>,
}

/// An accepted connection and its socket's buffer budget.
struct Peer {
	stream: Stream,
	buffers: Arc<Semaphore>,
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
				slots: Arc::new(Semaphore::new(SLOTS)),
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
				buffers: Arc::new(Semaphore::new(BUFFERS_PER_SOCKET)),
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
							let (stream, access) = accepted?;
							let connection = connection.take().expect("accept waits for a connection permit");
							let server = server.clone();
							let socket = socket.clone();
							sessions.spawn(async move {
								let mut peer = Peer {
									stream,
									buffers: socket.buffers.clone(),
								};
								if let Err(error) = server.handle(&mut peer, access, connection, &socket.claims).await {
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
									let _ = send(&mut peer.stream, &reply).await;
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
		peer: &mut Peer,
		access: Access,
		connection: OwnedSemaphorePermit,
		claims: &Arc<Semaphore>,
	) -> Result<()> {
		// The request's charge also covers what it parses into, such as a commit's offer, until it ends.
		let (request, held) = peer.receive(None).await?;
		match request {
			Request::Status => {
				access.admin()?;
				peer.send(Reply::Ready).await
			}
			Request::Stats => {
				access.admin()?;
				let store = self.store.clone();
				let stats = self.work(move || store.stats()).await?;
				peer.send(Reply::Stats(stats)).await
			}
			Request::Gc { retain } => {
				access.admin()?;
				peer.send(Reply::Waiting).await?;
				let store = self.store.clone();
				let retain = retain.unwrap_or(self.byte_budget);
				let result = spawn_blocking(move || store.gc(retain)).await??;
				peer.send(Reply::Gc(result)).await
			}
			Request::Get { namespace, key } => {
				let scope = access.scope(namespace, false)?;
				let store = self.store.clone();
				match self.work(move || store.resolve(scope, key)).await? {
					Some(lease) => self.restore(peer, lease).await,
					None => peer.send(Reply::Miss).await,
				}
			}
			Request::Inputs { namespace, invocation } => {
				let scope = access.scope(namespace, false)?;
				let store = self.store.clone();
				let sets = self.work(move || store.input_sets(scope, invocation)).await?;
				let mut replies = Vec::new();
				for set in sets {
					replies.extend(frame(&Reply::InputSet(set))?);
				}
				replies.extend(frame(&Reply::Ready)?);
				peer.write(&replies).await
			}
			Request::Commit { namespace, offer } => {
				let scope = access.scope(namespace, true)?;
				self.commit(peer, scope, offer).await
			}
			Request::Claim { namespace, invocation } => {
				let scope = access.scope(namespace, true)?;
				let _claim = claims.clone().try_acquire_owned().map_err(|_| Error::Busy)?;
				drop((connection, held));
				self.claim(peer, scope, invocation).await
			}
		}
	}

	/// Run the daemon's own blocking store work on a shared pool slot. Nothing that waits on a peer holds
	/// one, and the slot frees with the work itself even if its caller has stopped waiting.
	async fn work<T: Send + 'static>(&self, work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
		let slot = timeout(QUEUE, self.slots.clone().acquire_owned())
			.await
			.map_err(|_| Error::Busy)?
			.map_err(|_| Error::Corrupt("store work pool closed"))?;
		spawn_blocking(move || {
			let _slot = slot;
			work()
		})
		.await?
	}

	async fn restore(&self, peer: &mut Peer, lease: Lease) -> Result<()> {
		let _lease = peer.charge(lease.held())?;
		let hit = frame(&Reply::Hit(lease.result.clone()))?;
		peer.write(&hit).await?;
		let lease = Arc::new(lease);
		loop {
			let (message, _) = peer.receive(None).await?;
			match message {
				Restore::KeepAlive => {}
				Restore::Finish { used } => {
					if used {
						lease.used();
					}
					drop(lease);
					return peer.send(Reply::Ready).await;
				}
				Restore::Read { index } => {
					let lease = lease.clone();
					match self.work(move || lease.output(index)).await? {
						Delivery::Inline(bytes) => {
							let _bytes = peer.charge(bytes.len())?;
							peer.send(Reply::Inline).await?;
							write_whole(&mut peer.stream, &bytes).await?;
						}
						#[cfg(unix)]
						Delivery::Blob { file } => {
							peer.send(Reply::Blob).await?;
							crate::ipc::send_file(&peer.stream, &file).await?;
						}
						#[cfg(windows)]
						Delivery::Blob { path } => peer.send(Reply::Blob(path)).await?,
					}
				}
			}
		}
	}

	async fn claim(&self, peer: &mut Peer, scope: Scope, invocation: Digest) -> Result<()> {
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
				peer.send(Reply::Waiting).await?;
				// The producer's claim lapses at its deadline, so an abandoned or hung claim publishes nothing
				// and the waiter compiles locally.
				let key = tokio::select! {
					_ = peer.stream.read_u8() => return Ok(()),
					_ = published.changed() => *published.borrow(),
				};
				peer.send(Reply::Published(key)).await
			}
			Ok(producer) => {
				peer.send(Reply::Produce).await?;
				// The producer compiles while holding only its claim. Dropping it at the deadline, even
				// mid-upload, wakes the waiters.
				let publish = async {
					let first = peer.stream.read_u8().await?;
					let (offer, _offer): (Offer, _) = peer.receive(Some(first)).await?;
					if offer.result.observation.as_ref().map(|item| item.invocation) != Some(invocation) {
						return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
					}
					let key = offer.result.key;
					self.commit(peer, scope, offer).await?;
					producer.result.send_replace(Some(key));
					Ok(())
				};
				timeout(CLAIM, publish).await.unwrap_or(Ok(()))
			}
		}
	}

	async fn commit(&self, peer: &mut Peer, scope: Scope, offer: Offer) -> Result<()> {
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
		// Concurrent uploads from every socket share the staging budget, and a full one replies `Busy`.
		self.staged_bytes
			.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
				current.checked_add(bytes).filter(|total| *total <= self.byte_budget)
			})
			.map_err(|_| Error::Busy)?;
		let _budget = UploadBudget {
			total: &self.staged_bytes,
			bytes,
		};
		let _buffer = peer.charge(CHUNK)?;
		let mut staged = self.store.begin()?;

		peer.send(Reply::Ready).await?;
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
				read_bytes(&mut peer.stream, &mut buffer[..count]).await?;
				file.write_all(&buffer[..count]).await?;
				if let Some(hash) = &mut hash {
					hash.update(&buffer[..count]);
				}
				remaining -= count as u64;
			}
			file.flush().await?;
			if large {
				let file = file.into_std().await;
				self.work(move || Ok(seal(file)?)).await?;
			}
			staged.digests.push(hash.map(|hash| hash.finalize()));
		}
		let ((), _) = peer.receive(None).await?;
		let store = self.store.clone();
		let outcome = self.work(move || store.commit(scope, offer, staged)).await?;
		peer.send(Reply::Committed(outcome)).await
	}
}

impl Peer {
	/// Hold bytes against the socket's budget, or reply `Busy` once its peers have spent it.
	fn charge(&self, bytes: usize) -> Result<OwnedSemaphorePermit> {
		charge(&self.buffers, bytes)
	}

	/// Read one whole message, charged until the caller drops the returned permit.
	async fn receive<T: DeserializeOwned>(&mut self, first: Option<u8>) -> Result<(T, OwnedSemaphorePermit)> {
		let buffers = &self.buffers;
		receive_charged(&mut self.stream, first, |size| charge(buffers, size)).await
	}

	/// Write a small control reply. It is not charged, so a reply after finished work never turns `Busy`.
	async fn send(&mut self, reply: Reply) -> Result<()> {
		send(&mut self.stream, &reply).await
	}

	/// Write bytes that can reach a full message, charged while the peer reads them.
	async fn write(&mut self, bytes: &[u8]) -> Result<()> {
		let _bytes = self.charge(bytes.len())?;
		write_whole(&mut self.stream, bytes).await
	}
}

fn charge(buffers: &Arc<Semaphore>, bytes: usize) -> Result<OwnedSemaphorePermit> {
	let bytes = u32::try_from(bytes).map_err(|_| Error::Busy)?;
	buffers.clone().try_acquire_many_owned(bytes).map_err(|_| Error::Busy)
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
