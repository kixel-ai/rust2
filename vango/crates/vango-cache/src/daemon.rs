use std::{
	collections::HashMap,
	fs::OpenOptions,
	io,
	path::{Path, PathBuf},
	sync::{
		Arc, Mutex,
		atomic::{AtomicU64, Ordering},
	},
};

use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	sync::{AcquireError, OwnedSemaphorePermit, Semaphore, watch},
	task::{JoinSet, spawn_blocking},
	time::{Instant, timeout, timeout_at},
};

#[cfg(target_os = "linux")]
use crate::ipc::{Role, SystemSocket};
use crate::{
	ActionResult, CommitOutcome, Digest, Endpoint, Error, Remote, Result, Status, Uploads,
	ipc::{Access, Listener, Stream},
	model::{FRAME, INLINE, RECENT_SETS},
	protocol::{
		CHUNK, CLAIM, IDLE, InputQuery, Offer, QUEUE, REPLY_FRAME, Reply, Request, Restore, frame, idle,
		receive_buffered, send, write_whole,
	},
	remote::{Fault, Gate, Link, Manifest, Outcome, Publication, RemoteCas, RemoteHit, UPLOADERS},
	store::{Delivery, Lease, Scope, Store},
};

pub(crate) mod hub;

/// Store work slots, shared by every role in arrival order.
const SLOTS: usize = 8;
/// Slots that finishing a streamed upload never takes, so a lookup a build waits on never queues behind
/// a wave of detached uploads.
const LOOKUP_SLOTS: usize = 2;
/// Requests each socket serves at once. A client that keeps more open waits for one to finish.
pub const CONNECTIONS_PER_SOCKET: usize = 32;
const CLAIMS_PER_SOCKET: usize = 256;
/// Uploads each socket streams at once, apart from its connections, so lookups never wait for uploads
/// to be accepted. One past the cap is refused `Busy`, as a claim is.
const UPLOADS_PER_SOCKET: usize = 256;
/// Buffer permits per socket. A request over `SMALL`, a lookup, an input set, or an output read takes one
/// before the daemon reads or fetches its data. An input query holds at most `RECENT_SETS` records
/// of 1 MiB each. Release the permit once the last message is sent.
pub(crate) const BUFFERS_PER_SOCKET: usize = 4;
/// The least an upload must move per `IDLE`, however large it is.
const PROGRESS: u64 = 1024 * 1024;

/// Where the daemon listens, how much disk space its CAS retains, and which remote cache it shares.
pub struct Config {
	pub directory: PathBuf,
	pub byte_budget: u64,
	/// Also serve the store to other daemons over HTTP/2.
	pub hub: Option<hub::Hub>,
	/// Fetch misses from, and upload commits to, this remote cache.
	pub remote: Option<Remote>,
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
			hub: None,
			remote: None,
			listen: Listen::Local(endpoint),
		}
	}

	/// Serve Linux clients over fixed system sockets guarded by the supplied groups.
	#[cfg(target_os = "linux")]
	pub fn system(directory: PathBuf, byte_budget: u64, sockets: Vec<SystemSocket>) -> Self {
		Self {
			directory,
			byte_budget,
			hub: None,
			remote: None,
			listen: Listen::System(sockets),
		}
	}
}

/// A bound daemon with exclusive ownership of its store.
pub struct Daemon {
	listeners: Vec<Listener>,
	hub: Option<hub::Bound>,
	server: Arc<Server>,
}

struct Server {
	store: Arc<Store>,
	slots: Arc<Semaphore>,
	/// Slots finishing an upload may take, all but `LOOKUP_SLOTS`.
	committing: Arc<Semaphore>,
	byte_budget: u64,
	flights: Flights<Digest>,
	imports: Flights<i64>,
	/// Commits whose offer the daemon has accepted and not yet settled, which `flush` waits out.
	commits: watch::Sender<usize>,
	link: Option<Arc<Link>>,
	#[cfg(test)]
	waits: test::Waits,
}

/// Counts an operation until it settles.
struct InFlight<'a>(&'a watch::Sender<usize>);

impl<'a> InFlight<'a> {
	fn new(commits: &'a watch::Sender<usize>) -> Self {
		commits.send_modify(|count| *count += 1);
		Self(commits)
	}
}

impl Drop for InFlight<'_> {
	fn drop(&mut self) {
		self.0.send_modify(|count| *count -= 1);
	}
}

type FlightKey = (Scope, Digest);
type Flights<T> = Mutex<HashMap<FlightKey, watch::Receiver<Option<T>>>>;

struct Producer<'a, T> {
	flights: &'a Flights<T>,
	key: FlightKey,
	result: watch::Sender<Option<T>>,
}

fn elect<T>(flights: &Flights<T>, key: FlightKey) -> std::result::Result<Producer<'_, T>, watch::Receiver<Option<T>>> {
	use std::collections::hash_map::Entry;
	let mut map = flights.lock().expect("flight map lock poisoned");
	match map.entry(key) {
		Entry::Occupied(entry) => Err(entry.get().clone()),
		Entry::Vacant(entry) => {
			let (result, wait) = watch::channel(None);
			entry.insert(wait);
			Ok(Producer { flights, key, result })
		}
	}
}

/// A socket's own limits, so a slow or flooding peer spends only its own socket's capacity. A socket
/// accepts only while under its connection cap. Parked dedup claims and streaming uploads move to
/// separate caps, so neither can stop the socket from accepting other requests.
struct Socket {
	connections: Arc<Semaphore>,
	claims: Arc<Semaphore>,
	uploads: Arc<Semaphore>,
	/// Permits for the large buffers the daemon holds for this socket's peers.
	buffers: Arc<Semaphore>,
	/// Upload bytes staged for this socket's peers, at most `staging`.
	staged: AtomicU64,
	staging: u64,
}

/// An accepted connection and its socket.
struct Peer {
	stream: Stream,
	socket: Arc<Socket>,
}

/// The bytes one commit has staged, returned to its socket's staging budget when the commit ends.
struct Staging {
	socket: Arc<Socket>,
	bytes: u64,
}

/// An upload's output bytes as they arrive, each `PROGRESS` of which must arrive within `IDLE`, so a
/// trickling peer ends however large its upload.
struct Upload<'a> {
	peer: &'a mut Peer,
	buffer: Vec<u8>,
	deadline: Instant,
	window: u64,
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
			Listen::System(sockets) => system_listeners(Path::new("/run/vango"), sockets)?,
		};
		let mut daemon = Self::new(store, config.byte_budget, listeners);
		daemon.hub = config.hub.map(hub::Bound::new).transpose()?;
		if let Some(remote) = config.remote {
			Arc::get_mut(&mut daemon.server)
				.expect("a new daemon's server is unshared")
				.link = Some(Arc::new(Link::new(remote)));
		}
		Ok(daemon)
	}

	fn new(store: Arc<Store>, byte_budget: u64, listeners: Vec<Listener>) -> Self {
		Self {
			listeners,
			hub: None,
			server: Arc::new(Server {
				store,
				slots: Arc::new(Semaphore::new(SLOTS)),
				committing: Arc::new(Semaphore::new(SLOTS - LOOKUP_SLOTS)),
				byte_budget,
				flights: Mutex::default(),
				commits: watch::Sender::new(0),
				imports: Mutex::default(),
				link: None,
				#[cfg(test)]
				waits: test::Waits::default(),
			}),
		}
	}

	/// The address the hub listens on, if it serves one.
	pub fn hub_addr(&self) -> Option<std::net::SocketAddr> {
		self.hub.as_ref().and_then(|hub| hub.listener.local_addr().ok())
	}

	/// Serve until a listener fails or the caller cancels the future.
	pub async fn serve(self) -> Result<()> {
		let mut tasks = JoinSet::new();
		let server = self.server.clone();
		tasks.spawn(async move {
			loop {
				tokio::time::sleep(std::time::Duration::from_secs(1)).await;
				let store = server.store.clone();
				if let Err(error) = server.work_committed(move || store.flush_touches()).await {
					// A failed transaction leaves the batch intact for the next tick.
					eprintln!("vangod: flushing cache hit times: {error}");
				}
			}
		});
		// Each socket that can commit, the hub included, stages its own share of the cache, so no
		// socket's uploads can fill another's.
		let writers =
			self.listeners.iter().filter(|listener| listener.writer()).count() as u64 + u64::from(self.hub.is_some());
		if let Some(hub) = self.hub {
			let socket = Arc::new(Socket {
				connections: Arc::new(Semaphore::new(hub::CONNECTIONS)),
				claims: Arc::new(Semaphore::new(0)),
				uploads: Arc::new(Semaphore::new(0)),
				buffers: Arc::new(Semaphore::new(hub::TRANSFERS)),
				staged: AtomicU64::new(0),
				staging: self.server.byte_budget / writers,
			});
			let (service, listener) = hub::Service::new(self.server.clone(), socket, hub);
			let listener = tokio::net::TcpListener::from_std(listener)?;
			tasks.spawn(Arc::new(service).listen(listener));
		}
		if let Some(link) = &self.server.link {
			for _ in 0..UPLOADERS {
				let server = self.server.clone();
				let link = link.clone();
				tasks.spawn(async move { server.upload(link).await });
			}
		}
		for mut listener in self.listeners {
			let server = self.server.clone();
			let socket = Arc::new(Socket {
				connections: Arc::new(Semaphore::new(CONNECTIONS_PER_SOCKET)),
				claims: Arc::new(Semaphore::new(CLAIMS_PER_SOCKET)),
				uploads: Arc::new(Semaphore::new(UPLOADS_PER_SOCKET)),
				buffers: Arc::new(Semaphore::new(BUFFERS_PER_SOCKET)),
				staged: AtomicU64::new(0),
				staging: if listener.writer() {
					server.byte_budget / writers
				} else {
					0
				},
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
								let mut peer = Peer { stream, socket };
								if let Err(error) = server.handle(&mut peer, access, connection).await {
									let reply = match error {
										Error::Io(ref error) if error.kind() == io::ErrorKind::PermissionDenied => {
											Reply::Refused("cache scope denied".into())
										}
										Error::Io(ref error) if matches!(
											error.kind(), io::ErrorKind::UnexpectedEof | io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
										) => return,
										Error::Invalid(reason) => Reply::Refused(reason.into()),
										Error::Refused(reason) => Reply::Refused(reason),
										Error::Omitted | Error::Busy => Reply::Busy,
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
fn system_listeners(root: &Path, mut sockets: Vec<SystemSocket>) -> Result<Vec<Listener>> {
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
	async fn handle(&self, peer: &mut Peer, access: Access, connection: OwnedSemaphorePermit) -> Result<()> {
		let (request, buffer) = {
			#[cfg(test)]
			let _receiving = InFlight::new(&self.waits.requests);
			peer.receive(None).await?
		};
		// Only a commit keeps what its request parsed into, until it has spilled its offer.
		let buffer = buffer.filter(|_| matches!(request, Request::Commit { .. }));
		match request {
			Request::Status => {
				access.admin()?;
				let status = Status {
					remote: self.link.as_ref().map(|link| link.status()),
				};
				peer.send(Reply::Status(status)).await
			}
			Request::Flush => {
				access.admin()?;
				peer.send(Reply::Waiting).await?;
				// A producer that returned to its build before streaming its outputs, as `vango-shim` does,
				// holds an accepted commit, which then queues its remote upload.
				let mut commits = self.commits.subscribe();
				// The sender lives as long as this server.
				let _ = commits.wait_for(|count| *count == 0).await;
				let uploads = match &self.link {
					Some(link) => link.flush().await,
					None => Uploads::default(),
				};
				peer.send(Reply::Flushed(uploads)).await
			}
			Request::Counters => {
				access.admin()?;
				peer.send(Reply::Counters(self.store.counters())).await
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
			Request::Get {
				namespace,
				key,
				provenance,
				local_only,
			} => {
				let scope = Scope {
					local_only,
					..access.scope(namespace, false)?
				};
				let held = peer.socket.buffer().await?;
				let store = self.store.clone();
				let found = self.work(move || store.resolve(scope, key)).await?;
				let (held, found, imported) = match found {
					Some(found) => (held, Some(found), None),
					None if !scope.remote() => return peer.send(Reply::Miss).await,
					None => {
						// A remote fetch waits on the network, so it holds none of this socket's buffers.
						drop(held);
						let Some(tick) = self.import(scope, key).await else {
							return peer.send(Reply::Miss).await;
						};
						let held = peer.socket.buffer().await?;
						let store = self.store.clone();
						(held, self.work(move || store.pin(scope, key)).await?, Some(tick))
					}
				};
				let Some((lease, record)) = found else {
					return peer.send(Reply::Miss).await;
				};
				let record = raw(record)?;
				peer.send(if provenance {
					// A concurrent commit can win during the fetch, or replace an evicted import.
					let source = if imported == Some(lease.created) {
						crate::Source::Remote
					} else {
						crate::Source::Local
					};
					Reply::Located(source, record)
				} else {
					Reply::Hit(record)
				})
				.await?;
				drop(held);
				self.restore(peer, lease).await
			}
			Request::Inputs {
				query,
				namespace,
				invocation,
				local_only,
			} => {
				let scope = Scope {
					local_only,
					..access.scope(namespace, false)?
				};
				let mut sent = 0;
				if !matches!(query, InputQuery::Remote(_)) {
					// A cold lookup must still make progress when slow peers hold every buffer.
					let held = match peer.socket.buffers.clone().try_acquire_owned() {
						Ok(permit) => Some(permit),
						Err(_) => {
							let store = self.store.clone();
							if self.work(move || store.observed(scope, invocation)).await? {
								Some(peer.socket.buffer().await?)
							} else {
								None
							}
						}
					};
					if let Some(_held) = held {
						let store = self.store.clone();
						for inputs in self.work(move || store.input_sets(scope, invocation)).await? {
							peer.send(Reply::InputSet(raw(inputs)?)).await?;
							sent += 1;
						}
					}
				}
				let Some(link) = self
					.link
					.as_ref()
					.filter(|link| sent < RECENT_SETS && link.can_read(scope))
				else {
					return peer.send(Reply::Ready).await;
				};
				let mut seen = match query {
					InputQuery::Local => return peer.send(Reply::RemoteAvailable).await,
					InputQuery::Automatic if sent != 0 => return peer.send(Reply::Ready).await,
					InputQuery::Automatic => Vec::new(),
					InputQuery::Remote(seen) => seen,
				};
				if seen.len() >= RECENT_SETS as usize || !matches!(link.gate(), Gate::Open) {
					return peer.send(Reply::Ready).await;
				}
				let sets = match link.remote.get_input_sets(namespace, invocation).await {
					Ok(sets) => sets,
					Err(fault) => {
						link.read_failed(namespace, &fault);
						return peer.send(Reply::Ready).await;
					}
				};
				for set in sets.into_iter().take(RECENT_SETS as usize) {
					let json = serde_json::to_string(&set)?;
					let digest = blake3::hash(json.as_bytes());
					if seen.contains(&digest) {
						continue;
					}
					peer.send(Reply::InputSet(RawValue::from_string(json)?)).await?;
					seen.push(digest);
					if seen.len() == RECENT_SETS as usize {
						break;
					}
				}
				peer.send(Reply::Ready).await
			}
			Request::Commit {
				namespace,
				offer,
				local_only,
			} => {
				let scope = Scope {
					local_only,
					..access.scope(namespace, true)?
				};
				let _upload = peer
					.socket
					.uploads
					.clone()
					.try_acquire_owned()
					.map_err(|_| Error::Busy)?;
				drop(connection);
				self.commit(peer, scope, offer, buffer).await
			}
			Request::Claim { namespace, invocation } => {
				let scope = access.scope(namespace, true)?;
				let _claim = peer
					.socket
					.claims
					.clone()
					.try_acquire_owned()
					.map_err(|_| Error::Busy)?;
				drop(connection);
				self.claim(peer, scope, invocation).await
			}
		}
	}

	/// Run the daemon's own blocking store work on a shared pool slot, or reply `Busy` once the pool has
	/// stayed full for `QUEUE`. Nothing that waits on a peer holds a slot, and the slot frees with the work
	/// itself even if its caller has stopped waiting.
	async fn work<T: Send + 'static>(&self, work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
		let slot = timeout(QUEUE, self.slots.clone().acquire_owned())
			.await
			.map_err(|_| Error::Busy)?;
		run((Ok(()), slot), work).await
	}

	/// Run the store work that finishes an upload its peer has already streamed. It waits in arrival
	/// order for as long as the pool stays full, so a streamed upload never ends `Busy`.
	async fn work_committed<T: Send + 'static>(&self, work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
		let committing = self.committing.clone().acquire_owned().await;
		run((committing, self.slots.clone().acquire_owned().await), work).await
	}

	async fn restore(&self, peer: &mut Peer, lease: Lease) -> Result<()> {
		let lease = Arc::new(lease);
		loop {
			let (message, _) = {
				#[cfg(test)]
				let _waiting = InFlight::new(&self.waits.leases);
				peer.receive(None).await?
			};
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
					let held = peer.socket.buffer().await?;
					let lease = lease.clone();
					match self.work(move || lease.output(index)).await? {
						Delivery::Inline(bytes) => {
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
					drop(held);
				}
			}
		}
	}

	async fn claim(&self, peer: &mut Peer, scope: Scope, invocation: Digest) -> Result<()> {
		let key = (scope, invocation);
		match elect(&self.flights, key) {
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
				// mid-upload or waiting to commit, wakes the waiters.
				let publish = async {
					let first = peer.stream.read_u8().await?;
					let (offer, buffer): (Offer, _) = peer.receive(Some(first)).await?;
					if offer.result.observation.as_ref().map(|item| item.invocation) != Some(invocation) {
						return Err(Error::Invalid("claimed invocation must publish its observed inputs"));
					}
					let key = offer.result.key;
					self.commit(peer, scope, offer, buffer).await?;
					producer.result.send_replace(Some(key));
					Ok(())
				};
				timeout(CLAIM, publish).await.unwrap_or(Ok(()))
			}
		}
	}

	async fn commit(
		&self,
		peer: &mut Peer,
		scope: Scope,
		offer: Offer,
		buffer: Option<OwnedSemaphorePermit>,
	) -> Result<()> {
		let size = offer.validate()?;
		let record = serde_json::to_vec(&offer.result)?;
		if record.len() > FRAME {
			return Err(Error::Invalid("action result exceeds the metadata limit"));
		}
		let declared = size
			.checked_add(record.len() as u64)
			.ok_or(Error::Invalid("action size overflow"))?;
		if declared > self.byte_budget {
			return Err(Error::Invalid("action exceeds the cache budget"));
		}
		if declared > peer.socket.staging {
			return Err(Error::Busy);
		}
		// The upload keeps only each output's size: 8 bytes for each of the offer's outputs.
		let sizes: Vec<u64> = offer.result.outputs.iter().map(|output| output.size).collect();
		let key = offer.result.key;
		drop(offer);
		let mut staging = Staging {
			socket: peer.socket.clone(),
			bytes: 0,
		};
		staging.charge(record.len() as u64)?;
		let store = self.store.clone();
		let mut staged = self.work(move || store.begin(&record)).await?;
		drop(buffer);

		let _in_flight = InFlight::new(&self.commits);
		peer.send(Reply::Ready).await?;
		let mut upload = Upload {
			peer,
			buffer: vec![0; CHUNK],
			deadline: Instant::now() + IDLE,
			window: 0,
		};
		for (index, &size) in sizes.iter().enumerate() {
			if size == 0 {
				continue;
			}
			// A digest is only a hint. Hash every received blob ourselves and
			// let commit recheck this scope for every skipped blob.
			let mut hash = if size >= INLINE {
				let digest = upload.digest().await?;
				let start = Instant::now();
				let store = self.store.clone();
				let omit = self.work_committed(move || store.reusable(scope, digest, size)).await?;
				// The peer cannot make progress while queued for the index.
				upload.deadline += start.elapsed();
				upload.peer.send(if omit { Reply::Omit } else { Reply::Ready }).await?;
				if omit {
					upload.progress(size);
					staged.digests.push(digest);
					continue;
				}
				Some(blake3::Hasher::new())
			} else {
				None
			};
			let file = tokio::fs::File::create(staged.path(index)).await?;
			let mut file = tokio::io::BufWriter::with_capacity(size.min(4 * CHUNK as u64) as usize, file);
			let mut remaining = size;
			while remaining > 0 {
				let bytes = {
					#[cfg(test)]
					let _waiting = (remaining < size).then(|| InFlight::new(&self.waits.uploads));
					upload.read(remaining).await?
				};
				remaining -= bytes.len() as u64;
				if staging.charge(bytes.len() as u64).is_err() {
					// Free this upload's staged files and share first, so concurrent uploads that fit still
					// commit. Then read the rest, so the peer gets `Busy` as a reply rather than a broken pipe.
					file.flush().await?;
					drop(file);
					spawn_blocking(move || drop(staged)).await?;
					drop(staging);
					// The next blob waits for our reply before sending its bytes.
					let tail = &sizes[index + 1..];
					let inline = tail.iter().take_while(|&&size| size < INLINE).sum::<u64>();
					upload.discard(remaining + inline).await?;
					if tail.iter().any(|&size| size >= INLINE) {
						upload.digest().await?;
					} else {
						let ((), _) = upload.peer.receive(None).await?;
					}
					return Err(Error::Busy);
				}
				file.write_all(bytes).await?;
				if let Some(hash) = &mut hash {
					hash.update(bytes);
				}
			}
			file.flush().await?;
			if let Some(hash) = hash {
				staged.digests.push(hash.finalize());
			}
		}
		let ((), _) = upload.peer.receive(None).await?;
		let store = self.store.clone();
		let outcome = self
			.work_committed(move || {
				// Seal each blob before taking the index lock.
				for (index, size) in sizes.into_iter().enumerate() {
					if size >= INLINE && staged.path(index).try_exists()? {
						seal(&staged.path(index))?;
					}
				}
				store.commit(scope, staged)
			})
			.await?;
		drop(staging);
		if scope.remote()
			&& let (Some(link), CommitOutcome::Stored) = (&self.link, outcome)
		{
			link.enqueue(scope, key);
		}
		upload.peer.send(Reply::Committed(outcome)).await
	}

	/// Fetch a local miss from the remote into the store, returning its commit tick. Any remote
	/// failure is a miss.
	///
	/// A fetch waits for a restore slot in arrival order however long the remote keeps them busy, so a
	/// daemon shared by several builds restores everything its remote holds rather than answering the
	/// overflow as misses that each compile locally.
	async fn import(&self, scope: Scope, key: Digest) -> Option<i64> {
		let link = self.link.as_ref()?;
		match elect(&self.imports, (scope, key)) {
			Ok(producer) => {
				let result = self.import_once(link, scope, key).await;
				producer.result.send_replace(result);
				result
			}
			Err(mut receiver) => {
				receiver.changed().await.ok()?;
				*receiver.borrow_and_update()
			}
		}
	}

	async fn import_once(&self, link: &Arc<Link>, scope: Scope, key: Digest) -> Option<i64> {
		if !link.can_read(scope) || !matches!(link.gate(), Gate::Open) {
			return None;
		}
		let restore = link.restores.clone().acquire_owned().await.ok()?;
		// A queued fetch may have learned the namespace is denied or tripped the breaker.
		if !link.can_read(scope) || !matches!(link.gate(), Gate::Open) {
			return None;
		}
		let fetched = match link.remote.get_action(scope.namespace, key).await {
			Ok(Some(hit)) => {
				let fetched = self.fetch(link, scope, &hit).await;
				if let Some(lease) = hit.lease {
					// Bound outstanding deletes by the restore pool without delaying the hit.
					let link = link.clone();
					tokio::spawn(async move {
						let _permit = restore;
						link.remote.release(scope.namespace, lease).await;
					});
				}
				fetched
			}
			Ok(None) => Ok(None),
			Err(fault) => Err(fault),
		};
		match fetched {
			Ok(fetched) => fetched,
			// The remote collected or expired it since the lookup.
			Err(Fault::Gone) => None,
			Err(fault) => {
				link.read_failed(scope.namespace, &fault);
				if !matches!(fault, Fault::Denied) {
					eprintln!("vangod: remote lookup failed: {fault}");
				}
				None
			}
		}
	}

	/// Stage a remote hit's outputs, fetching only blobs this scope lacks, and commit it.
	async fn fetch(&self, link: &Link, scope: Scope, hit: &RemoteHit) -> std::result::Result<Option<i64>, Fault> {
		let manifest = &hit.manifest;
		let record = serde_json::to_vec(&manifest.result).map_err(Error::from)?;
		let inline = hit.inline.clone();
		let sizes: Vec<u64> = manifest.result.outputs.iter().map(|output| output.size).collect();
		let blobs = manifest.blobs.clone();
		let store = self.store.clone();
		let (mut staged, missing) = self
			.work(move || {
				let staged = store.begin(&record)?;
				let inline_ordinals = sizes.iter().enumerate().filter(|(_, size)| **size < INLINE);
				for ((ordinal, _), bytes) in inline_ordinals.zip(&inline) {
					if !bytes.is_empty() {
						std::fs::write(staged.path(ordinal), bytes)?;
					}
				}
				Ok((staged, store.missing(scope, &blobs)?))
			})
			.await?;
		staged.digests.clone_from(&manifest.blobs);
		let fetched: Vec<_> = manifest
			.blob_ordinals()
			.enumerate()
			.filter(|(blob, _)| missing.contains(&manifest.blobs[*blob]))
			.map(|(blob, ordinal)| (blob, staged.path(ordinal)))
			.collect();
		let blobs = &fetched;
		let fetch = |lane: usize| async move {
			for (blob, path) in blobs.iter().skip(lane).step_by(2) {
				link.remote.get_blob(scope.namespace, hit, *blob, path).await?;
			}
			Ok::<_, Fault>(())
		};
		let (left, right) = tokio::join!(fetch(0), fetch(1));
		left?;
		right?;
		let store = self.store.clone();
		let committed = self
			.work_committed(move || {
				for (_, path) in &fetched {
					seal(path)?;
				}
				store.commit_tracked(scope, staged)
			})
			.await;
		match committed {
			// A blob this scope held was collected since: a miss this time.
			Err(Error::Omitted) => Ok(None),
			committed => {
				let (outcome, tick) = committed?;
				if outcome == CommitOutcome::Stored {
					self.store.remote_hit();
				}
				Ok(Some(tick))
			}
		}
	}

	/// Upload queued commits to the remote, one at a time per worker, until the daemon stops.
	async fn upload(self: Arc<Self>, link: Arc<Link>) -> Result<()> {
		loop {
			let (scope, key) = link.next().await;
			let outcome = match self.prepare(scope, key).await {
				Ok(Some((upload, _lease))) => link.publish(scope.namespace, &upload).await,
				// Collected before its upload started.
				Ok(None) => Outcome::Failed,
				Err(error) => {
					eprintln!("vangod: could not read an action to upload: {error}");
					Outcome::Failed
				}
			};
			link.finish(scope, outcome);
		}
	}

	/// Pin a committed action and open its outputs for upload.
	async fn prepare(&self, scope: Scope, key: Digest) -> Result<Option<(Publication, Lease)>> {
		let store = self.store.clone();
		self.work_committed(move || {
			let Some((lease, record)) = store.pin(scope, key)? else {
				return Ok(None);
			};
			let result: ActionResult = serde_json::from_slice(&record)?;
			let digests = lease.digests()?;
			let mut inline = Vec::new();
			let mut blobs = Vec::new();
			for ordinal in 0..digests.len() {
				match lease.output(ordinal)? {
					Delivery::Inline(bytes) => inline.push(bytes),
					#[cfg(unix)]
					Delivery::Blob { file } => blobs.push(file),
					#[cfg(windows)]
					Delivery::Blob { path } => blobs.push(std::fs::File::open(path)?),
				}
			}
			let manifest = Manifest {
				result,
				blobs: digests.into_iter().flatten().collect(),
			};
			Ok(Some((
				Publication {
					manifest,
					inline,
					blobs,
				},
				lease,
			)))
		})
		.await
	}
}

/// Run store work holding its permits, which free with the work itself.
async fn run<T: Send + 'static, P: Send + 'static>(
	(reserve, slot): (
		std::result::Result<P, AcquireError>,
		std::result::Result<OwnedSemaphorePermit, AcquireError>,
	),
	work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
	let closed = |_| Error::Corrupt("store work pool closed");
	let permits = (reserve.map_err(closed)?, slot.map_err(closed)?);
	spawn_blocking(move || {
		let _permits = permits;
		work()
	})
	.await?
}

/// Splice stored JSON into a reply without parsing it into its type.
fn raw(json: Vec<u8>) -> Result<Box<RawValue>> {
	let json = String::from_utf8(json).map_err(|_| Error::Corrupt("stored JSON is not UTF-8"))?;
	Ok(RawValue::from_string(json)?)
}

impl Socket {
	/// Take one of the socket's buffer permits, or reply `Busy` once its peers have held them all for
	/// `QUEUE`.
	async fn buffer(&self) -> Result<OwnedSemaphorePermit> {
		timeout(QUEUE, self.buffers.clone().acquire_owned())
			.await
			.map_err(|_| Error::Busy)?
			.map_err(|_| Error::Corrupt("socket buffers closed"))
	}
}

impl Peer {
	/// Read one whole message, holding a buffer permit for a large one until the caller drops it.
	async fn receive<T: DeserializeOwned>(&mut self, first: Option<u8>) -> Result<(T, Option<OwnedSemaphorePermit>)> {
		receive_buffered(&mut self.stream, first, Some(&self.socket.buffers)).await
	}

	/// Write a reply. One that carries stored JSON is covered by a buffer permit its caller holds.
	async fn send(&mut self, reply: Reply) -> Result<()> {
		write_whole(&mut self.stream, &frame(&reply, REPLY_FRAME)?).await
	}
}

impl Staging {
	/// Charge bytes as they arrive, or `Busy` once the socket's uploads have staged its whole share.
	fn charge(&mut self, bytes: u64) -> Result<()> {
		let socket = &self.socket;
		socket
			.staged
			.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |staged| {
				staged.checked_add(bytes).filter(|total| *total <= socket.staging)
			})
			.map_err(|_| Error::Busy)?;
		self.bytes += bytes;
		Ok(())
	}
}

impl Drop for Staging {
	fn drop(&mut self) {
		self.socket.staged.fetch_sub(self.bytes, Ordering::Relaxed);
	}
}

impl Upload<'_> {
	/// Read up to `limit` bytes, as many as have arrived.
	async fn read(&mut self, limit: u64) -> Result<&[u8]> {
		let want = limit.min(self.buffer.len() as u64) as usize;
		let count = timeout_at(self.deadline, self.peer.stream.read(&mut self.buffer[..want]))
			.await
			.map_err(|_| idle())??;
		if count == 0 {
			return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
		}
		self.progress(count as u64);
		Ok(&self.buffer[..count])
	}

	async fn digest(&mut self) -> Result<Digest> {
		let mut bytes = [0; 32];
		timeout_at(self.deadline, self.peer.stream.read_exact(&mut bytes))
			.await
			.map_err(|_| idle())??;
		Ok(bytes.into())
	}

	fn progress(&mut self, bytes: u64) {
		self.window += bytes;
		if self.window >= PROGRESS {
			self.window = 0;
			self.deadline = Instant::now() + IDLE;
		}
	}

	async fn discard(&mut self, mut remaining: u64) -> Result<()> {
		while remaining > 0 {
			remaining -= self.read(remaining).await?.len() as u64;
		}
		Ok(())
	}
}

impl<T> Drop for Producer<'_, T> {
	fn drop(&mut self) {
		self.flights.lock().expect("flight map lock poisoned").remove(&self.key);
	}
}

fn seal(path: &Path) -> io::Result<()> {
	// Windows sets attributes only through a handle opened for writing.
	let file = OpenOptions::new().write(true).open(path)?;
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
	Ok(())
}

#[cfg(test)]
mod test;
