//! The client of a `vangod` hub's HTTP/2 API. Bodies are LZ4 frames, cheap enough for any LAN or tailnet.

use std::{
	io::{self, Read, Seek, Write},
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use reqwest::{Method, RequestBuilder};

use super::{
	CONNECT, Fault, Manifest, Publication, RemoteCas, RemoteHit, small_body, status,
	stream::{self, Codec},
	write_blob,
};
use crate::{CommitOutcome, Digest, Error, InputSet, Namespace, Result, model::FRAME, protocol::CHUNK};

pub(crate) const CODEC: Codec = Codec::Lz4;
/// The most digests one existence check carries.
pub(crate) const MISSING_MAX: usize = 4096;

pub(crate) struct Client {
	http: reqwest::Client,
	base: String,
	token: PathBuf,
	cached: tokio::sync::Mutex<Option<(std::time::SystemTime, String)>>,
}

impl Client {
	pub fn new(url: &str, token: PathBuf, ca: Option<&Path>, identity: Option<&Path>) -> Result<Self> {
		let base = url.trim_end_matches('/');
		if !(base.starts_with("http://") || base.starts_with("https://")) {
			return Err(Error::Invalid("hub URL must be http:// or https://"));
		}
		let keepalive = Duration::from_secs(10);
		let mut builder = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none());
		if (ca.is_some() || identity.is_some()) && !base.starts_with("https://") {
			return Err(Error::Invalid("remote TLS credentials require https://"));
		}
		if let Some(path) = ca {
			let roots = reqwest::Certificate::from_pem_bundle(&std::fs::read(path)?).map_err(io::Error::other)?;
			if roots.is_empty() {
				return Err(Error::Invalid("empty remote CA bundle"));
			}
			builder = builder.tls_certs_only(roots);
		}
		if let Some(path) = identity {
			builder = builder.identity(reqwest::Identity::from_pem(&std::fs::read(path)?).map_err(io::Error::other)?);
		}
		let http = builder
			.http2_prior_knowledge()
			.connect_timeout(CONNECT)
			.http2_keep_alive_interval(keepalive)
			.http2_keep_alive_timeout(keepalive)
			.http2_keep_alive_while_idle(true)
			.build()
			.map_err(io::Error::other)?;
		Ok(Self {
			http,
			base: base.into(),
			token,
			cached: Default::default(),
		})
	}

	async fn request(&self, method: Method, path: &str) -> std::result::Result<RequestBuilder, Fault> {
		let mut cache = self.cached.lock().await;
		let metadata = tokio::fs::metadata(&self.token).await?;
		let modified = metadata.modified()?;
		if cache
			.as_ref()
			.is_none_or(|(stamp, token)| *stamp != modified || token.len() as u64 != metadata.len())
		{
			*cache = Some((modified, tokio::fs::read_to_string(&self.token).await?));
		}
		let (_, token) = cache.as_ref().expect("loaded token");
		Ok(self
			.http
			.request(method, format!("{}{path}", self.base))
			.bearer_auth(token.trim()))
	}

	async fn execute(&self, request: RequestBuilder) -> std::result::Result<reqwest::Response, Fault> {
		let response = request.send().await?;
		// Rotation may replace a token within one filesystem timestamp tick.
		if response.status() == reqwest::StatusCode::UNAUTHORIZED {
			self.cached.lock().await.take();
		}
		Ok(response)
	}

	pub async fn probe(&self) -> bool {
		self.http.get(format!("{}/v1/health", self.base)).send().await.is_ok()
	}

	pub async fn release(&self, namespace: Namespace, lease: u64) {
		if let Ok(request) = self
			.request(Method::DELETE, &format!("/v1/{}/lease/{lease}", namespace.as_str()))
			.await
		{
			let _ = self.execute(request.timeout(stream::IDLE)).await;
		}
	}

	/// The digests among `digests` the hub lacks in `namespace`.
	pub(crate) async fn missing(
		&self,
		namespace: Namespace,
		digests: &[Digest],
	) -> std::result::Result<Vec<Digest>, Fault> {
		let mut missing = Vec::new();
		for batch in digests.chunks(MISSING_MAX) {
			let request = self
				.request(Method::POST, &format!("/v1/{}/missing", namespace.as_str()))
				.await?;
			let batch = serde_json::to_vec(batch).map_err(Error::from)?;
			let request = request.header(http::header::CONTENT_TYPE, "application/json");
			let response = status(self.execute(request.body(batch)).await?)?;
			let found: Vec<Digest> =
				serde_json::from_slice(&small_body(response, FRAME).await?).map_err(Error::from)?;
			missing.extend(found);
		}
		Ok(missing)
	}

	pub async fn put(&self, namespace: Namespace, upload: &Publication) -> std::result::Result<CommitOutcome, Fault> {
		let missing = self.missing(namespace, &upload.manifest.blobs).await?;
		let omit: Vec<bool> = upload
			.manifest
			.blobs
			.iter()
			.map(|digest| !missing.contains(digest))
			.collect();
		match self.send(namespace, upload, omit).await {
			// The hub collected an omitted blob since the check: send everything.
			Err(Fault::Omitted) => self.send(namespace, upload, vec![false; upload.blobs.len()]).await,
			sent => sent,
		}
	}

	/// Stream the manifest, inline outputs, and each blob not marked in `omit`.
	pub(crate) async fn send(
		&self,
		namespace: Namespace,
		upload: &Publication,
		omit: Vec<bool>,
	) -> std::result::Result<CommitOutcome, Fault> {
		let manifest = upload.manifest.clone();
		let inline = upload.inline.clone();
		let blobs = upload
			.blobs
			.iter()
			.map(|file| file.try_clone())
			.collect::<io::Result<Vec<_>>>()?;
		let sizes: Vec<u64> = (0..blobs.len())
			.map(|blob| manifest.blob(blob).map(|(_, _, size)| size))
			.collect::<Option<_>>()
			.ok_or(Error::Corrupt("upload blobs differ from the manifest"))?;
		let blobs = Arc::new(blobs);
		let body = stream::produce(None, move |writer| {
			let mut encoder = CODEC.encoder(writer)?;
			manifest.write(&inline, &mut encoder).map_err(io::Error::other)?;
			for ((file, omitted), size) in blobs.iter().zip(&omit).zip(&sizes) {
				encoder.write_all(&[u8::from(!omitted)])?;
				if !omitted {
					let mut file = file;
					file.rewind()?;
					let copied = io::copy(&mut file.take(*size), &mut encoder)?;
					if copied != *size {
						return Err(io::ErrorKind::UnexpectedEof.into());
					}
				}
			}
			encoder.finish()?;
			Ok(())
		});
		let key = upload.manifest.result.key;
		let request = self
			.request(Method::PUT, &format!("/v1/{}/ac/{key}", namespace.as_str()))
			.await?;
		let response = self
			.execute(
				request
					.header(http::header::CONTENT_ENCODING, CODEC.name())
					.body(reqwest::Body::wrap(body)),
			)
			.await?;
		if response.status() == reqwest::StatusCode::CONFLICT {
			return Err(Fault::Omitted);
		}
		let body = small_body(status(response)?, CHUNK).await?;
		Ok(serde_json::from_slice(&body).map_err(Error::from)?)
	}
}

impl RemoteCas for Client {
	async fn get_action(&self, namespace: Namespace, key: Digest) -> std::result::Result<Option<RemoteHit>, Fault> {
		let request = self
			.request(Method::GET, &format!("/v1/{}/ac/{key}", namespace.as_str()))
			.await?;
		let response = match status(self.execute(request).await?) {
			Err(Fault::Gone) => return Ok(None),
			response => response?,
		};
		let lease = response
			.headers()
			.get(super::LEASE_HEADER)
			.and_then(|value| value.to_str().ok()?.parse().ok())
			.ok_or(Fault::Failed("hub hit carries no lease".into()))?;
		let (manifest, inline) = stream::consume(http::Response::from(response).into_body(), move |reader| {
			let mut decoder = CODEC.decoder(reader)?;
			let document = Manifest::read(key, &mut decoder).map_err(io::Error::other)?;
			stream::expect_end(&mut decoder)?;
			Ok(document)
		})
		.await?;
		Ok(Some(RemoteHit {
			manifest,
			inline,
			lease: Some(lease),
		}))
	}

	async fn get_blob(
		&self,
		namespace: Namespace,
		hit: &RemoteHit,
		blob: usize,
		dest: &Path,
	) -> std::result::Result<(), Fault> {
		let (ordinal, digest, size) = hit.manifest.blob(blob).ok_or(Error::Invalid("unknown remote blob"))?;
		let lease = hit.lease.ok_or(Fault::Failed("hub hit carries no lease".into()))?;
		let request = self
			.request(
				Method::GET,
				&format!("/v1/{}/lease/{lease}/{ordinal}", namespace.as_str()),
			)
			.await?;
		let response = status(self.execute(request).await?)?;
		let dest = dest.to_path_buf();
		stream::consume(http::Response::from(response).into_body(), move |reader| {
			write_blob(&mut CODEC.decoder(reader)?, &dest, digest, size).map_err(io::Error::other)
		})
		.await?;
		Ok(())
	}

	async fn get_input_sets(
		&self,
		namespace: Namespace,
		invocation: Digest,
	) -> std::result::Result<Vec<InputSet>, Fault> {
		let request = self
			.request(Method::GET, &format!("/v1/{}/inputs/{invocation}", namespace.as_str()))
			.await?;
		let body = small_body(status(self.execute(request).await?)?, 4 * FRAME + 1024).await?;
		Ok(serde_json::from_slice(&body).map_err(Error::from)?)
	}
}
