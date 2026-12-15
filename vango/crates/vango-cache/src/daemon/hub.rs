//! The HTTP/2 hub: a daemon serving its own store to other daemons, so a host's local builds and its
//! remote peers share one copy of every blob.
//!
//! - `GET /v1/health`: reachability, unauthenticated.
//! - `GET /v1/<ns>/ac/<key>`: an action's manifest and inline outputs, pinned under the lease the
//!   `x-vango-lease` header names until it lapses `LEASE` after its last use or is deleted.
//! - `GET /v1/<ns>/lease/<lease>/<ordinal>`: one of a leased action's outputs.
//! - `DELETE /v1/<ns>/lease/<lease>`: release a lease early.
//! - `GET /v1/<ns>/inputs/<invocation>`: the newest input sets observed under an invocation.
//! - `POST /v1/<ns>/missing`: the digests in a JSON list that `<ns>` lacks, for writers.
//! - `PUT /v1/<ns>/ac/<key>`: commit an action: its manifest and inline outputs, then for each blob a
//!   byte that is 1 before its bytes or 0 where the namespace already holds it.
//!
//! Every body is an LZ4 frame stream. Requests carry a bearer token or a GitHub Actions OIDC token.

use std::{
	collections::{BTreeSet, HashMap},
	convert::Infallible,
	io::{self, Read, Write},
	net::SocketAddr,
	sync::{Arc, Mutex},
	time::Duration,
};

use bytes::Bytes;
use http::{HeaderMap, Method, Request, Response, StatusCode, header};
use hyper::body::Incoming;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use serde::Deserialize;
use tokio::{
	net::TcpListener,
	task::spawn_blocking,
	time::{Instant, interval},
};

use super::{Server, Socket, Staging, seal};
use crate::{
	ActionResult, Digest, Error, Namespace, Result,
	model::{FRAME, INLINE},
	remote::{
		LEASE_HEADER, Manifest, copy_exact,
		hub::{CODEC, MISSING_MAX},
		stream::{self, ChannelBody},
	},
	store::{Delivery, Lease, Scope},
};

mod oidc;

/// How long a lease outlives its last use.
pub(super) const LEASE: Duration = Duration::from_secs(60);
const LEASES: usize = 4096;
/// Connections the hub serves at once. Each buffers at most `WINDOW` of unread request bodies.
pub(super) const CONNECTIONS: usize = 32;
/// Streams each connection may open at once.
const STREAMS: u32 = 8;
/// Transfers in flight across all connections: each holds a few 64 KiB chunks and a codec's buffers.
pub(super) const TRANSFERS: usize = 32;
const WINDOW: u32 = 1024 * 1024;

/// Serve the daemon's store over HTTP/2, without TLS, to other daemons on a private network such as a
/// tailnet.
pub struct Hub {
	pub listen: SocketAddr,
	/// Each bearer token's grants, keyed by the token's BLAKE3 digest.
	pub tokens: HashMap<Digest, Grants>,
	/// Also accept GitHub Actions OIDC tokens.
	pub oidc: Option<Oidc>,
}

impl Hub {
	/// Parse a token file: a JSON object mapping each token's BLAKE3 hex digest to its grants, as in
	/// `{"<digest>": {"read": ["public"], "write": ["public"]}}`.
	pub fn tokens(json: &str) -> Result<HashMap<Digest, Grants>> {
		let tokens: HashMap<String, Grants> = serde_json::from_str(json)?;
		tokens
			.into_iter()
			.map(|(digest, grants)| {
				let digest =
					Digest::from_hex(&digest).map_err(|_| Error::Invalid("token digests must be BLAKE3 hex"))?;
				Ok((digest, grants))
			})
			.collect()
	}
}

/// The namespaces a credential may read and write. Writing implies reading.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Grants {
	#[serde(default)]
	pub read: BTreeSet<Namespace>,
	#[serde(default)]
	pub write: BTreeSet<Namespace>,
}

/// GitHub Actions OIDC verification. A token must name the `vango` audience and a listed repository
/// owner. It reads its repository's visibility namespace (`public`, or `private` for private and
/// internal repositories) and the matching release namespace. It writes the visibility namespace only
/// from a `merge_group` run or a `push` to `main` or `release`, so pull requests, tags, and other
/// branches only read.
pub struct Oidc {
	/// The token issuer, whose `/.well-known/jwks` holds its signing keys.
	pub issuer: String,
	/// Repository owners' numeric GitHub IDs, which survive a rename.
	pub owners: Vec<u64>,
	/// Exact OWNER/REPO/.github/workflows/FILE paths permitted to publish on trusted refs.
	pub workflows: Vec<String>,
}

impl Oidc {
	/// GitHub Actions' issuer.
	pub const GITHUB: &str = "https://token.actions.githubusercontent.com";
	/// The audience a token must request.
	pub const AUDIENCE: &str = "vango";
}

/// A hub's bound listener and checked credentials, ready to serve.
pub(super) struct Bound {
	pub listener: std::net::TcpListener,
	tokens: HashMap<Digest, Grants>,
	oidc: Option<oidc::Verifier>,
}

impl Bound {
	pub fn new(hub: Hub) -> Result<Self> {
		if hub.tokens.is_empty() && hub.oidc.is_none() {
			return Err(Error::Invalid("the hub needs bearer tokens or OIDC owners"));
		}
		let listener = std::net::TcpListener::bind(hub.listen)?;
		listener.set_nonblocking(true)?;
		Ok(Self {
			listener,
			tokens: hub.tokens,
			oidc: hub.oidc.map(oidc::Verifier::new).transpose()?,
		})
	}
}

pub(super) struct Service {
	server: Arc<Server>,
	socket: Arc<Socket>,
	tokens: HashMap<Digest, Grants>,
	oidc: Option<oidc::Verifier>,
	leases: Mutex<Leases>,
}

#[derive(Default)]
struct Leases {
	next: u64,
	live: HashMap<u64, Pinned>,
}

struct Pinned {
	lease: Arc<Lease>,
	expires: Instant,
}

/// A refused request's status.
#[derive(Debug)]
enum Reject {
	Status(StatusCode, &'static str),
	Failed(Error),
}

impl From<Error> for Reject {
	fn from(error: Error) -> Self {
		Self::Failed(error)
	}
}

impl From<io::Error> for Reject {
	fn from(error: io::Error) -> Self {
		Self::Failed(error.into())
	}
}

type Reply = std::result::Result<Response<ChannelBody>, Reject>;

impl Service {
	/// Serve a bound hub's credentials, returning the service and its listener.
	pub fn new(server: Arc<Server>, socket: Arc<Socket>, bound: Bound) -> (Self, std::net::TcpListener) {
		let service = Self {
			server,
			socket,
			tokens: bound.tokens,
			oidc: bound.oidc,
			leases: Mutex::new(Leases::default()),
		};
		(service, bound.listener)
	}

	fn leases(&self) -> std::sync::MutexGuard<'_, Leases> {
		self.leases.lock().expect("lease lock poisoned")
	}

	/// Accept connections until the listener fails.
	pub async fn listen(self: Arc<Self>, listener: TcpListener) -> Result<()> {
		let mut reaper = interval(LEASE / 4);
		loop {
			let permit = self
				.socket
				.connections
				.clone()
				.acquire_owned()
				.await
				.map_err(|_| Error::Corrupt("connection limit closed"))?;
			let tcp = loop {
				tokio::select! {
					_ = reaper.tick() => self.reap(Instant::now()),
					accepted = listener.accept() => match accepted {
						Ok((tcp, _)) => break tcp,
						// Such as a peer resetting before accept, or a descriptor shortage that clears.
						Err(error) => eprintln!("vangod: hub accept failed: {error}"),
					},
				}
			};
			// Such as a peer that reset right after connecting, which costs only its own connection.
			if let Err(error) = tcp.set_nodelay(true) {
				eprintln!("vangod: hub connection setup failed: {error}");
				continue;
			}
			let service = self.clone();
			tokio::spawn(async move {
				let _permit = permit;
				let connection = hyper::server::conn::http2::Builder::new(TokioExecutor::new())
					.timer(TokioTimer::new())
					.max_concurrent_streams(STREAMS)
					.initial_stream_window_size(WINDOW / STREAMS)
					.initial_connection_window_size(WINDOW)
					.max_header_list_size(16 * 1024)
					.keep_alive_interval(Duration::from_secs(10))
					.keep_alive_timeout(Duration::from_secs(10))
					.serve_connection(
						TokioIo::new(tcp),
						hyper::service::service_fn(move |request| service.clone().route(request)),
					);
				let _ = connection.await;
			});
		}
	}

	/// Drop leases idle past their expiry. A lease with a read still streaming is not idle: its idle period
	/// starts over, so the restore's next read finds it however long this one takes.
	fn reap(&self, now: Instant) {
		self.leases().live.retain(|_, pinned| {
			if Arc::strong_count(&pinned.lease) > 1 {
				pinned.expires = now + LEASE;
			}
			pinned.expires > now
		});
	}

	#[cfg(test)]
	pub fn expire_leases(&self) {
		self.leases().live.clear();
	}

	async fn route(
		self: Arc<Self>,
		request: Request<Incoming>,
	) -> std::result::Result<Response<ChannelBody>, Infallible> {
		let reply = self.handle(request).await;
		Ok(reply.unwrap_or_else(|reject| {
			let (status, reason) = match reject {
				Reject::Status(status, reason) => (status, reason.to_owned()),
				Reject::Failed(Error::Busy) => (StatusCode::SERVICE_UNAVAILABLE, "hub is busy".into()),
				Reject::Failed(Error::Omitted) => (StatusCode::CONFLICT, Error::Omitted.to_string()),
				Reject::Failed(Error::Invalid(reason)) => (StatusCode::BAD_REQUEST, reason.into()),
				Reject::Failed(error) => {
					eprintln!("vangod: hub request failed: {error}");
					(
						StatusCode::INTERNAL_SERVER_ERROR,
						"hub could not complete the request".into(),
					)
				}
			};
			let mut response = Response::new(ChannelBody::full(reason));
			*response.status_mut() = status;
			if status == StatusCode::SERVICE_UNAVAILABLE {
				response
					.headers_mut()
					.insert(header::RETRY_AFTER, http::HeaderValue::from_static("1"));
			}
			response
		}))
	}

	async fn handle(&self, request: Request<Incoming>) -> Reply {
		let path: Vec<&str> = request.uri().path().split('/').skip(1).collect();
		let method = request.method().clone();
		if method == Method::GET && path == ["v1", "health"] {
			return Ok(Response::new(ChannelBody::full("ok")));
		}
		let grants = self.grants(request.headers()).await?;
		let [version, namespace, rest @ ..] = path.as_slice() else {
			return Err(not_found());
		};
		if *version != "v1" {
			return Err(not_found());
		}
		let namespace: Namespace = namespace.parse().map_err(|_| not_found())?;
		let scope = |write: bool| {
			let granted = grants.write.contains(&namespace) || !write && grants.read.contains(&namespace);
			if !namespace.remote() || !granted {
				return Err(Reject::Status(StatusCode::FORBIDDEN, "namespace not granted"));
			}
			Ok(Scope {
				namespace,
				uid: 0,
				local_only: false,
			})
		};
		match (&method, rest) {
			(&Method::GET, ["ac", key]) => self.get_action(scope(false)?, digest(key)?).await,
			(&Method::PUT, ["ac", key]) => {
				let scope = scope(true)?;
				let encoding = request.headers().get(header::CONTENT_ENCODING);
				if encoding.and_then(|value| value.to_str().ok()) != Some(CODEC.name()) {
					return Err(Reject::Status(StatusCode::UNSUPPORTED_MEDIA_TYPE, "upload must be lz4"));
				}
				self.put_action(scope, digest(key)?, request.into_body()).await
			}
			(&Method::GET, ["lease", lease, ordinal]) => {
				let ordinal = ordinal.parse().map_err(|_| not_found())?;
				self.get_output(scope(false)?, lease.parse().map_err(|_| not_found())?, ordinal)
					.await
			}
			(&Method::DELETE, ["lease", lease]) => {
				let scope = scope(false)?;
				let lease: u64 = lease.parse().map_err(|_| not_found())?;
				let mut leases = self.leases();
				if leases
					.live
					.get(&lease)
					.is_some_and(|pinned| pinned.lease.scope() == scope)
				{
					leases.live.remove(&lease);
				}
				Ok(Response::new(ChannelBody::full(Bytes::new())))
			}
			(&Method::GET, ["inputs", invocation]) => self.get_inputs(scope(false)?, digest(invocation)?).await,
			(&Method::POST, ["missing"]) => self.missing(scope(true)?, request.into_body()).await,
			_ => Err(not_found()),
		}
	}

	async fn grants(&self, headers: &HeaderMap) -> std::result::Result<Grants, Reject> {
		let unauthorized = || Reject::Status(StatusCode::UNAUTHORIZED, "missing or invalid credential");
		let token = headers
			.get(header::AUTHORIZATION)
			.and_then(|value| value.to_str().ok()?.strip_prefix("Bearer "))
			.ok_or_else(unauthorized)?;
		if let Some(oidc) = &self.oidc
			&& token.split('.').count() == 3
		{
			return oidc.grants(token).await.ok_or_else(unauthorized);
		}
		self.tokens
			.get(&blake3::hash(token.as_bytes()))
			.cloned()
			.ok_or_else(unauthorized)
	}

	async fn get_action(&self, scope: Scope, key: Digest) -> Reply {
		let transfer = self.socket.buffer().await?;
		let store = self.server.store.clone();
		let Some((lease, record, digests)) = self
			.server
			.work(move || {
				let Some((lease, record)) = store.pin(scope, key)? else {
					return Ok(None);
				};
				let digests = lease.digests()?;
				Ok(Some((lease, record, digests)))
			})
			.await?
		else {
			return Err(not_found());
		};
		let result: ActionResult = serde_json::from_slice(&record).map_err(Error::from)?;
		let lease = Arc::new(lease);
		let id = {
			let mut leases = self.leases();
			if leases.live.len() >= LEASES {
				return Err(Error::Busy.into());
			}
			leases.next += 1;
			let id = leases.next;
			leases.live.insert(
				id,
				Pinned {
					lease: lease.clone(),
					expires: Instant::now() + LEASE,
				},
			);
			id
		};
		let server = self.server.clone();
		let runtime = tokio::runtime::Handle::current();
		let body = stream::produce(None, move |writer| {
			let _transfer = transfer;
			let fail = io::Error::other;

			let manifest = Manifest {
				blobs: digests.iter().flatten().copied().collect(),
				result,
			};
			let mut encoder = CODEC.encoder(writer)?;
			manifest.write(&[], &mut encoder).map_err(fail)?;
			for (ordinal, digest) in digests.iter().enumerate() {
				if digest.is_none() {
					// Headers are committed. Wait fairly without a Busy timeout,
					// and return the slot before writing to a potentially slow peer.
					let slot = runtime.block_on(server.slots.acquire()).map_err(io::Error::other)?;
					let Delivery::Inline(bytes) = lease.output(ordinal).map_err(fail)? else {
						return Err(fail(Error::Corrupt("inline output stored as a blob")));
					};
					drop(slot);
					encoder.write_all(&bytes)?;
				}
			}
			encoder.finish()?;
			Ok(())
		});
		let mut response = Response::new(body);
		response
			.headers_mut()
			.insert(http::HeaderName::from_static(LEASE_HEADER), id.into());
		response
			.headers_mut()
			.insert(header::CONTENT_ENCODING, http::HeaderValue::from_static(CODEC.name()));
		Ok(response)
	}

	async fn get_output(&self, scope: Scope, id: u64, ordinal: usize) -> Reply {
		let lease = {
			let mut leases = self.leases();
			let pinned = leases
				.live
				.get_mut(&id)
				.filter(|pinned| pinned.lease.scope() == scope)
				.ok_or_else(not_found)?;
			pinned.expires = Instant::now() + LEASE;
			pinned.lease.clone()
		};
		let transfer = self.socket.buffer().await?;
		let leased = lease.clone();
		let delivery = match self.server.work(move || leased.output(ordinal)).await {
			// The action was invalidated or its blob damaged since: a miss for the client.
			Err(Error::Corrupt(reason)) => {
				eprintln!("vangod: {reason}");
				return Err(not_found());
			}
			delivery => delivery?,
		};
		let body = stream::produce(None, move |writer| {
			// The lease stays pinned until the stream ends, even if it lapses meanwhile.
			let _lease = lease;
			let _transfer = transfer;
			let mut encoder = CODEC.encoder(writer)?;
			match delivery {
				Delivery::Inline(bytes) => encoder.write_all(&bytes)?,
				#[cfg(unix)]
				Delivery::Blob { mut file } => {
					io::copy(&mut file, &mut encoder)?;
				}
				#[cfg(windows)]
				Delivery::Blob { path } => {
					io::copy(&mut std::fs::File::open(path)?, &mut encoder)?;
				}
			}
			encoder.finish()?;
			Ok(())
		});
		let mut response = Response::new(body);
		response
			.headers_mut()
			.insert(header::CONTENT_ENCODING, http::HeaderValue::from_static(CODEC.name()));
		Ok(response)
	}

	async fn get_inputs(&self, scope: Scope, invocation: Digest) -> Reply {
		let _transfer = self.socket.buffer().await?;
		let store = self.server.store.clone();
		let sets = self.server.work(move || store.input_sets(scope, invocation)).await?;
		// Splice the stored JSON into a list without parsing it.
		let mut body = b"[".to_vec();
		for (index, set) in sets.iter().enumerate() {
			if index > 0 {
				body.push(b',');
			}
			body.extend_from_slice(set);
		}
		body.push(b']');
		Ok(Response::new(ChannelBody::full(body)))
	}

	async fn missing(&self, scope: Scope, body: Incoming) -> Reply {
		let _transfer = self.socket.buffer().await?;
		let bytes = stream::consume(body, |mut reader| {
			let mut bytes = Vec::new();
			(&mut reader).take(FRAME as u64 + 1).read_to_end(&mut bytes)?;
			Ok(bytes)
		})
		.await?;
		if bytes.len() > FRAME {
			return Err(Error::Invalid("existence check exceeds 1 MiB").into());
		}
		let digests: Vec<Digest> = serde_json::from_slice(&bytes).map_err(Error::from)?;
		if digests.len() > MISSING_MAX {
			return Err(Error::Invalid("existence check lists too many digests").into());
		}
		let store = self.server.store.clone();
		let missing = self.server.work(move || store.missing(scope, &digests)).await?;
		Ok(Response::new(ChannelBody::full(
			serde_json::to_vec(&missing).map_err(Error::from)?,
		)))
	}

	async fn put_action(&self, scope: Scope, key: Digest, body: Incoming) -> Reply {
		let transfer = self.socket.buffer().await?;
		let (reader, feed) = stream::pipe(body);
		let commit = async {
			let (mut decoder, manifest) = spawn_blocking(move || {
				let mut decoder = CODEC.decoder(reader)?;
				let manifest = Manifest::read_header(key, &mut decoder)?;
				Ok::<_, Error>((decoder, manifest))
			})
			.await??;
			let record = serde_json::to_vec(&manifest.result)?;
			let declared = crate::protocol::validate(&manifest.result)?
				.checked_add(record.len() as u64)
				.ok_or(Error::Invalid("action size overflow"))?;
			if declared > self.server.byte_budget {
				return Err(Error::Invalid("action exceeds the cache budget"));
			}
			if declared > self.socket.staging {
				return Err(Error::Busy);
			}
			let mut staging = Staging {
				socket: self.socket.clone(),
				bytes: 0,
			};
			staging.charge(record.len() as u64)?;
			let store = self.server.store.clone();
			let mut staged = self.server.work(move || store.begin(&record)).await?;
			let (staged, staging) = spawn_blocking(move || {
				let mut charge = |bytes| staging.charge(bytes);
				for (ordinal, output) in manifest.result.outputs.iter().enumerate() {
					if output.size > 0 && output.size < INLINE {
						copy_exact(&mut decoder, &staged.path(ordinal), output.size, &mut charge)?;
					}
				}
				for (blob, ordinal) in manifest.blob_ordinals().enumerate() {
					let (digest, size) = (manifest.blobs[blob], manifest.result.outputs[ordinal].size);
					let mut sent = [0];
					decoder.read_exact(&mut sent)?;
					match sent {
						// The store refuses the commit unless this namespace already holds the blob.
						[0] => {}
						[1] => {
							let path = staged.path(ordinal);
							if copy_exact(&mut decoder, &path, size, &mut charge)? != digest {
								return Err(Error::Invalid("uploaded blob differs from its digest"));
							}
							seal(&path)?;
						}
						_ => return Err(Error::Invalid("invalid blob marker")),
					}
					staged.digests.push(digest);
				}
				stream::expect_end(&mut decoder)?;
				Ok::<_, Error>((staged, staging))
			})
			.await??;
			let store = self.server.store.clone();
			let outcome = self.server.work_committed(move || store.commit(scope, staged)).await?;
			drop(staging);
			drop(transfer);
			Ok(outcome)
		};
		let outcome = stream::drive(feed, commit).await?;
		Ok(Response::new(ChannelBody::full(
			serde_json::to_vec(&outcome).map_err(Error::from)?,
		)))
	}
}

fn not_found() -> Reject {
	Reject::Status(StatusCode::NOT_FOUND, "not found")
}

fn digest(hex: &str) -> std::result::Result<Digest, Reject> {
	Digest::from_hex(hex).map_err(|_| not_found())
}

#[cfg(test)]
mod test;
