//! An immutable S3-compatible bucket (AWS S3, Cloudflare R2, Backblaze B2) signed with SigV4. Objects
//! are zstd-compressed, written once, and checked with `HEAD` before each `PUT`, so a recompiled
//! identical output never pays for an upload or a rejected conditional write. A credential without an
//! unconditioned `s3:ListBucket` reads a missing object as `403`, so a `403` is settled with a listing of
//! that exact key, which a policy scoped by `s3:prefix` allows.
//!
//! Layout under the prefix, per namespace, so bucket policies can isolate each trust tier:
//! `<ns>/ac/<key>` holds an action's manifest and inline outputs, `<ns>/cas/<digest>` a blob, and
//! `<ns>/inputs/<invocation>/<newest-first stamp>-<key>` an observed input set.

use std::{
	fmt::Write as _,
	fs::File,
	io::{self, Read, Seek},
	path::Path,
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use aws_lc_rs::{digest, hmac};
use reqwest::{Method, RequestBuilder, Response, StatusCode};

use super::{
	CONNECT, Fault, Manifest, Publication, RemoteCas, RemoteHit, small_body, status,
	stream::{self, Codec, Progress},
	write_blob,
};
use crate::{CommitOutcome, Digest, Error, InputSet, Namespace, Result, model::FRAME, model::RECENT_SETS};

const CODEC: Codec = Codec::Zstd;
/// The SHA-256 of an empty payload.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
/// How long a conditional write refused as conflicting waits for the other write to land.
const CONFLICT_RETRY: Duration = Duration::from_secs(1);
/// Bodies are sent over TLS, which already protects their integrity.
const UNSIGNED: &str = "UNSIGNED-PAYLOAD";

pub(crate) struct Client {
	http: reqwest::Client,
	/// The scheme and authority requests go to.
	origin: String,
	/// The `host` header value, which the signature covers.
	host: String,
	/// The path before each object key: `/` for a virtual-hosted bucket, `/<bucket>/` for path style.
	root: String,
	/// The key prefix, empty or ending in `/`.
	prefix: String,
	region: String,
	credentials: Credentials,
}

pub(crate) struct Credentials {
	pub access: String,
	pub secret: String,
	pub token: Option<String>,
}

impl Client {
	pub fn from_env(url: &str) -> Result<Self> {
		let var = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
		let credentials = Credentials {
			access: var("AWS_ACCESS_KEY_ID").ok_or(Error::Invalid("set AWS_ACCESS_KEY_ID for the S3 remote"))?,
			secret: var("AWS_SECRET_ACCESS_KEY")
				.ok_or(Error::Invalid("set AWS_SECRET_ACCESS_KEY for the S3 remote"))?,
			token: var("AWS_SESSION_TOKEN"),
		};
		let region = var("AWS_REGION")
			.or_else(|| var("AWS_DEFAULT_REGION"))
			.ok_or(Error::Invalid("set AWS_REGION for the S3 remote"))?;
		let endpoint = var("AWS_ENDPOINT_URL_S3").or_else(|| var("AWS_ENDPOINT_URL"));
		Self::new(url, endpoint.as_deref(), region, credentials)
	}

	pub fn new(url: &str, endpoint: Option<&str>, region: String, credentials: Credentials) -> Result<Self> {
		let path = url
			.strip_prefix("s3://")
			.ok_or(Error::Invalid("S3 remote must be s3://bucket/prefix"))?;
		let (bucket, prefix) = path.split_once('/').unwrap_or((path, ""));
		if bucket.is_empty()
			|| !bucket
				.bytes()
				.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-".contains(&byte))
		{
			return Err(Error::Invalid(
				"S3 bucket names are lowercase letters, digits, dots, and dashes",
			));
		}
		if !prefix
			.bytes()
			.all(|byte| byte.is_ascii_alphanumeric() || b"._-/".contains(&byte))
			|| prefix.starts_with('/')
			|| prefix.contains("//")
		{
			return Err(Error::Invalid(
				"S3 prefix must be letters, digits, dots, dashes, and single slashes",
			));
		}
		let prefix = match prefix.trim_end_matches('/') {
			"" => String::new(),
			prefix => format!("{prefix}/"),
		};
		let (origin, host, root) = match endpoint {
			Some(endpoint) => {
				let endpoint = reqwest::Url::parse(endpoint).map_err(|_| Error::Invalid("invalid S3 endpoint URL"))?;
				if !matches!(endpoint.scheme(), "http" | "https") || endpoint.path() != "/" {
					return Err(Error::Invalid("S3 endpoint must be an http or https origin"));
				}
				let host = endpoint.host_str().ok_or(Error::Invalid("S3 endpoint has no host"))?;
				let host = match endpoint.port() {
					Some(port) => format!("{host}:{port}"),
					None => host.to_owned(),
				};
				(format!("{}://{host}", endpoint.scheme()), host, format!("/{bucket}/"))
			}
			None => {
				let host = format!("{bucket}.s3.{region}.amazonaws.com");
				(format!("https://{host}"), host, "/".into())
			}
		};
		// HTTP/1.1 has no keepalive pings, so `send` fails a request that stops moving bytes. A client-wide
		// read timeout would instead cap an upload's whole duration, since S3 replies only once it ends.
		let http = reqwest::Client::builder()
			.connect_timeout(CONNECT)
			.build()
			.map_err(io::Error::other)?;
		Ok(Self {
			http,
			origin,
			host,
			root,
			prefix,
			region,
			credentials,
		})
	}

	fn key(&self, namespace: Namespace, kind: &str, name: impl std::fmt::Display) -> String {
		format!("{}{}/{kind}/{name}", self.prefix, namespace.as_str())
	}

	/// A signed request for an object, or for the bucket when `key` is `None`.
	fn request(&self, method: Method, key: Option<&str>, query: &[(&str, &str)], payload: &str) -> RequestBuilder {
		let uri = match key {
			Some(key) => format!("{}{key}", self.root),
			// A path-style bucket is named without its trailing slash.
			None if self.root.len() > 1 => self.root.trim_end_matches('/').to_owned(),
			None => self.root.clone(),
		};
		let mut query: Vec<(String, String)> = query
			.iter()
			.map(|(name, value)| (encode(name), encode(value)))
			.collect();
		query.sort();
		let query = query
			.iter()
			.map(|(name, value)| format!("{name}={value}"))
			.collect::<Vec<_>>()
			.join("&");
		let date = amz_date(SystemTime::now());
		let mut headers = vec![
			("host", self.host.as_str()),
			("x-amz-content-sha256", payload),
			("x-amz-date", date.as_str()),
		];
		if let Some(token) = &self.credentials.token {
			headers.push(("x-amz-security-token", token));
		}
		let authorization = authorization(
			&self.credentials,
			&self.region,
			&Canonical {
				method: method.as_str(),
				uri: &uri,
				query: &query,
				headers: &headers,
				payload,
				date: &date,
			},
		);
		let url = match query.as_str() {
			"" => format!("{}{uri}", self.origin),
			query => format!("{}{uri}?{query}", self.origin),
		};
		let mut request = self
			.http
			.request(method, url)
			.header(http::header::AUTHORIZATION, authorization);
		// reqwest sets `host` itself, from the same origin.
		for (name, value) in headers.into_iter().skip(1) {
			request = request.header(name, value);
		}
		request
	}

	/// `GET` an object, `Fault::Gone` if it does not exist.
	async fn get(&self, key: &str) -> std::result::Result<Response, Fault> {
		let response = check(send(self.request(Method::GET, Some(key), &[], EMPTY), &Progress::new()).await?).await;
		match response {
			Err(Fault::Denied) => {
				// A successful listing proves access to the prefix. Even if the key is now
				// present, it may have appeared after GET. Only a denied list rules out the namespace.
				self.list(key, 1).await?;
				Err(Fault::Gone)
			}
			response => response,
		}
	}

	/// Whether an object exists. After an ambiguous `403`, the exact-key listing is the answer, so an
	/// object another runner wrote in between counts as present rather than denied.
	async fn exists(&self, key: &str) -> std::result::Result<bool, Fault> {
		match check(send(self.request(Method::HEAD, Some(key), &[], EMPTY), &Progress::new()).await?).await {
			Ok(_) => Ok(true),
			Err(Fault::Gone) => Ok(false),
			Err(Fault::Denied) => self.listed(key).await,
			Err(fault) => Err(fault),
		}
	}

	/// Up to `limit` keys starting with `prefix`, in order.
	async fn list(&self, prefix: &str, limit: u32) -> std::result::Result<Vec<String>, Fault> {
		let limit = limit.to_string();
		let query = [("list-type", "2"), ("prefix", prefix), ("max-keys", &limit)];
		let response = check(send(self.request(Method::GET, None, &query, EMPTY), &Progress::new()).await?).await?;
		let listing = String::from_utf8(small_body(response, FRAME).await?)
			.map_err(|_| Fault::Failed("S3 listing is not UTF-8".into()))?;
		keys(&listing)
			.map(|key| {
				// Each key is the prefix and URL-safe characters, so it needs no unescaping.
				if !key.starts_with(prefix) || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
					return Err(Fault::Failed("S3 listing returned an unexpected key".into()));
				}
				Ok(key.to_owned())
			})
			.collect()
	}

	/// Whether a listing finds exactly `key`, which settles a `403` on HEAD.
	async fn listed(&self, key: &str) -> std::result::Result<bool, Fault> {
		Ok(self.list(key, 1).await?.iter().any(|listed| listed == key))
	}

	/// Upload a spooled body. `exclusive` refuses to replace an existing object, returning `false`.
	async fn upload(&self, key: &str, file: &File, exclusive: bool) -> std::result::Result<bool, Fault> {
		// Another conditional write of the same key in flight gets `409`, to be retried once it settles.
		for attempt in 0..2 {
			if attempt > 0 {
				tokio::time::sleep(CONFLICT_RETRY).await;
			}
			let mut file = file.try_clone()?;
			let size = file.seek(io::SeekFrom::End(0))?;
			file.rewind()?;
			let body = stream::produce(Some(size), move |writer| {
				io::copy(&mut file, writer)?;
				Ok(())
			});
			let progress = body.progress();
			let mut request = self
				.request(Method::PUT, Some(key), &[], UNSIGNED)
				.header(http::header::CONTENT_LENGTH, size);
			if exclusive {
				request = request.header(http::header::IF_NONE_MATCH, "*");
			}
			let response = send(request.body(reqwest::Body::wrap(body)), &progress).await?;
			match response.status() {
				StatusCode::PRECONDITION_FAILED if exclusive => return Ok(false),
				StatusCode::CONFLICT if exclusive => continue,
				_ => {
					check(response).await?;
					return Ok(true);
				}
			}
		}
		Err(Fault::Failed(
			"S3 kept refusing a conditional write as conflicting".into(),
		))
	}

	pub async fn put(&self, namespace: Namespace, upload: &Publication) -> std::result::Result<CommitOutcome, Fault> {
		let manifest = &upload.manifest;
		let key = manifest.result.key;
		let action = self.key(namespace, "ac", key);
		let present = self.exists(&action).await?;
		// Every blob is checked even under an existing action, since lifecycle rules can expire a blob that
		// newer actions still reuse, and only a later upload restores it.
		let send = |lane: usize| async move {
			for (blob, file) in upload.blobs.iter().enumerate().skip(lane).step_by(2) {
				let (_, digest, size) = manifest
					.blob(blob)
					.ok_or(Error::Corrupt("upload blobs differ from the manifest"))?;
				let object = self.key(namespace, "cas", digest);
				if self.exists(&object).await? {
					continue;
				}
				let mut file = file.try_clone()?;
				let spooled = tokio::task::spawn_blocking(move || {
					file.rewind()?;
					let mut encoder = CODEC.encoder(tempfile::tempfile()?)?;
					if io::copy(&mut (&mut file).take(size), &mut encoder)? != size {
						return Err(io::ErrorKind::UnexpectedEof.into());
					}
					encoder.finish()
				})
				.await
				.map_err(io::Error::other)??;
				self.upload(&object, &spooled, false).await?;
			}
			Ok::<_, Fault>(())
		};
		let (left, right) = tokio::join!(send(0), send(1));
		left?;
		right?;
		if present {
			return Ok(CommitOutcome::AlreadyPresent);
		}
		if let Some(observation) = &manifest.result.observation {
			let stamp = u64::MAX - millis(SystemTime::now());
			let object = self.key(
				namespace,
				"inputs",
				format_args!("{}/{stamp:016x}-{key}", observation.invocation),
			);
			let mut file = tempfile::tempfile()?;
			serde_json::to_writer(&mut file, &observation.inputs).map_err(Error::from)?;
			self.upload(&object, &file, false).await?;
		}
		let manifest = manifest.clone();
		let inline = upload.inline.clone();
		let spooled = tokio::task::spawn_blocking(move || {
			let mut encoder = CODEC.encoder(tempfile::tempfile()?)?;
			manifest.write(&inline, &mut encoder).map_err(io::Error::other)?;
			encoder.finish()
		})
		.await
		.map_err(io::Error::other)??;
		Ok(match self.upload(&action, &spooled, true).await? {
			true => CommitOutcome::Stored,
			false => CommitOutcome::AlreadyPresent,
		})
	}

	pub async fn probe(&self) -> bool {
		send(self.request(Method::HEAD, None, &[], EMPTY), &Progress::new())
			.await
			.is_ok()
	}
}

impl RemoteCas for Client {
	async fn get_action(&self, namespace: Namespace, key: Digest) -> std::result::Result<Option<RemoteHit>, Fault> {
		let object = self.key(namespace, "ac", key);
		let response = match self.get(&object).await {
			Err(Fault::Gone) => return Ok(None),
			response => response?,
		};
		let (manifest, inline) = stream::consume(reqwest::Body::from(response), move |reader| {
			let mut decoder = CODEC.decoder(reader)?;
			let document = Manifest::read(key, &mut decoder).map_err(io::Error::other)?;
			stream::expect_end(&mut decoder)?;
			Ok(document)
		})
		.await?;
		Ok(Some(RemoteHit {
			manifest,
			inline,
			lease: None,
		}))
	}

	async fn get_blob(
		&self,
		namespace: Namespace,
		hit: &RemoteHit,
		blob: usize,
		dest: &Path,
	) -> std::result::Result<(), Fault> {
		let (_, digest, size) = hit.manifest.blob(blob).ok_or(Error::Invalid("unknown remote blob"))?;
		let object = self.key(namespace, "cas", digest);
		let response = self.get(&object).await?;
		let dest = dest.to_path_buf();
		stream::consume(reqwest::Body::from(response), move |reader| {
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
		let prefix = format!("{}/", self.key(namespace, "inputs", invocation));
		let mut sets = Vec::new();
		for object in self.list(&prefix, RECENT_SETS).await?.iter().take(RECENT_SETS as usize) {
			let response = match self.get(object).await {
				Err(Fault::Gone) => continue,
				response => response?,
			};
			let body = small_body(response, FRAME).await?;
			sets.push(serde_json::from_slice(&body).map_err(Error::from)?);
		}
		Ok(sets)
	}
}

/// Send a request, failing once it moves no bytes for `IDLE`. An upload's body ticks `progress` as it is
/// sent, so the wait for S3's reply, which starts once the body ends, gets a whole idle window.
async fn send(request: RequestBuilder, progress: &Progress) -> std::result::Result<Response, Fault> {
	Ok(progress.guard(request.send()).await??)
}

/// Turn a reply's failure status into a fault. A `403` is a missing grant only when S3 says
/// `AccessDenied`; an expired or invalid credential is `Unauthenticated`, and a later request may pass.
async fn check(response: Response) -> std::result::Result<Response, Fault> {
	if response.status() != StatusCode::FORBIDDEN {
		return status(response);
	}
	let body = small_body(response, FRAME).await?;
	let body = String::from_utf8_lossy(&body);
	let code = body
		.split_once("<Code>")
		.and_then(|(_, rest)| rest.split_once("</Code>"))
		.map(|(code, _)| code);
	Err(match code {
		// A `HEAD` reply has no body to name its reason.
		Some("AccessDenied") | None => Fault::Denied,
		Some(_) => Fault::Unauthenticated,
	})
}

/// The `<Key>` values of a ListObjectsV2 reply, in order.
fn keys(listing: &str) -> impl Iterator<Item = &str> {
	listing
		.split("<Key>")
		.skip(1)
		.filter_map(|rest| rest.split_once("</Key>").map(|(key, _)| key))
}

/// Percent-encode everything but RFC 3986's unreserved characters, as SigV4 requires.
fn encode(value: &str) -> String {
	let mut encoded = String::with_capacity(value.len());
	for byte in value.bytes() {
		if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
			encoded.push(byte as char);
		} else {
			write!(encoded, "%{byte:02X}").expect("writing to a string cannot fail");
		}
	}
	encoded
}

fn hex(bytes: &[u8]) -> String {
	bytes
		.iter()
		.fold(String::with_capacity(bytes.len() * 2), |mut hex, byte| {
			write!(hex, "{byte:02x}").expect("writing to a string cannot fail");
			hex
		})
}

fn sign(key: &[u8], data: &str) -> hmac::Tag {
	hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), data.as_bytes())
}

/// A request as SigV4 signs it.
pub(crate) struct Canonical<'a> {
	pub method: &'a str,
	pub uri: &'a str,
	/// The already canonical query string.
	pub query: &'a str,
	/// The signed headers, lowercase and sorted by name.
	pub headers: &'a [(&'a str, &'a str)],
	pub payload: &'a str,
	/// The `x-amz-date` value.
	pub date: &'a str,
}

/// The SigV4 `authorization` header for a request.
pub(crate) fn authorization(credentials: &Credentials, region: &str, request: &Canonical<'_>) -> String {
	let Canonical {
		method,
		uri,
		query,
		headers,
		payload,
		date,
	} = request;
	let canonical_headers: String = headers
		.iter()
		.map(|(name, value)| format!("{name}:{}\n", value.trim()))
		.collect();
	let signed = headers.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(";");
	let request = format!("{method}\n{uri}\n{query}\n{canonical_headers}\n{signed}\n{payload}");
	let day = &date[..8];
	let scope = format!("{day}/{region}/s3/aws4_request");
	let to_sign = format!(
		"AWS4-HMAC-SHA256\n{date}\n{scope}\n{}",
		hex(digest::digest(&digest::SHA256, request.as_bytes()).as_ref())
	);
	let key = sign(format!("AWS4{}", credentials.secret).as_bytes(), day);
	let key = sign(key.as_ref(), region);
	let key = sign(key.as_ref(), "s3");
	let key = sign(key.as_ref(), "aws4_request");
	let signature = hex(sign(key.as_ref(), &to_sign).as_ref());
	format!(
		"AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed}, Signature={signature}",
		credentials.access
	)
}

fn millis(time: SystemTime) -> u64 {
	time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_millis() as u64
}

/// A time as SigV4's `YYYYMMDDTHHMMSSZ`.
pub(crate) fn amz_date(time: SystemTime) -> String {
	let seconds = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs();
	let (days, second) = (seconds / 86_400, seconds % 86_400);
	// Howard Hinnant's civil-from-days, for days since 1970-01-01.
	let z = days as i64 + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z.rem_euclid(146_097);
	let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = doy - (153 * mp + 2) / 5 + 1;
	let month = if mp < 10 { mp + 3 } else { mp - 9 };
	let year = yoe + era * 400 + i64::from(month <= 2);
	format!(
		"{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
		second / 3600,
		second / 60 % 60,
		second % 60
	)
}

#[cfg(test)]
mod test;
