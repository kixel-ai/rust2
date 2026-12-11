//! GitHub Actions OIDC token verification: RS256 JWTs checked against the issuer's published keys.

use std::{
	collections::{BTreeSet, HashMap},
	io,
	sync::Mutex,
	time::{Duration, SystemTime, UNIX_EPOCH},
};

use aws_lc_rs::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use tokio::time::Instant;

use super::{Grants, Oidc};
use crate::{Error, Namespace, Result, remote};

/// Clock skew tolerated on `exp` and `nbf`.
const LEEWAY: u64 = 60;
/// The least time between key fetches, so unknown key IDs cannot make the hub hammer its issuer.
const REFETCH: Duration = Duration::from_secs(60);
const JWKS_MAX: usize = 1024 * 1024;

pub(super) struct Verifier {
	issuer: String,
	owners: Vec<String>,
	http: reqwest::Client,
	keys: Mutex<Keys>,
}

#[derive(Default)]
struct Keys {
	/// Each RSA key's modulus and exponent by key ID.
	keys: HashMap<String, (Vec<u8>, Vec<u8>)>,
	fetched: Option<Instant>,
}

#[derive(Deserialize)]
struct Header {
	alg: String,
	kid: String,
}

#[derive(Deserialize)]
struct Jwks {
	keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
	kty: String,
	kid: Option<String>,
	n: Option<String>,
	e: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
	One(String),
	Many(Vec<String>),
}

/// The claims GitHub Actions puts in its tokens that the hub reads.
#[derive(Deserialize)]
pub(super) struct Claims {
	iss: String,
	aud: Audience,
	exp: u64,
	nbf: Option<u64>,
	repository_owner: String,
	repository_visibility: String,
	event_name: String,
	#[serde(rename = "ref")]
	reference: String,
	/// GitHub sends `"true"` or `"false"`.
	#[serde(default)]
	ref_protected: serde_json::Value,
}

impl Verifier {
	pub fn new(oidc: Oidc) -> Result<Self> {
		if oidc.owners.is_empty() {
			return Err(Error::Invalid("OIDC needs at least one repository owner"));
		}
		let http = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(5))
			.timeout(Duration::from_secs(10))
			.build()
			.map_err(io::Error::other)?;
		Ok(Self {
			issuer: oidc.issuer.trim_end_matches('/').into(),
			owners: oidc.owners,
			http,
			keys: Mutex::new(Keys::default()),
		})
	}

	/// The grants a valid token carries, or `None` for any invalid token.
	pub async fn grants(&self, token: &str) -> Option<Grants> {
		let claims = self.verify(token, SystemTime::now()).await?;
		self.owners
			.iter()
			.any(|owner| owner.eq_ignore_ascii_case(&claims.repository_owner))
			.then(|| grants(&claims))
	}

	async fn verify(&self, token: &str, now: SystemTime) -> Option<Claims> {
		let mut parts = token.split('.');
		let (header, payload, signature) = (parts.next()?, parts.next()?, parts.next()?);
		let header: Header = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(header).ok()?).ok()?;
		if header.alg != "RS256" {
			return None;
		}
		let (n, e) = self.key(&header.kid).await?;
		let signed = &token[..header_len(token)?];
		RsaPublicKeyComponents { n: &n, e: &e }
			.verify(
				&RSA_PKCS1_2048_8192_SHA256,
				signed.as_bytes(),
				&URL_SAFE_NO_PAD.decode(signature).ok()?,
			)
			.ok()?;
		let claims: Claims = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).ok()?).ok()?;
		let now = now.duration_since(UNIX_EPOCH).ok()?.as_secs();
		let audience = match &claims.aud {
			Audience::One(audience) => audience == Oidc::AUDIENCE,
			Audience::Many(audiences) => audiences.iter().any(|audience| audience == Oidc::AUDIENCE),
		};
		let valid = claims.iss == self.issuer
			&& audience
			&& claims.exp + LEEWAY > now
			&& claims.nbf.is_none_or(|nbf| nbf <= now + LEEWAY);
		valid.then_some(claims)
	}

	async fn key(&self, kid: &str) -> Option<(Vec<u8>, Vec<u8>)> {
		{
			let mut keys = self.keys.lock().expect("OIDC key lock poisoned");
			if let Some(key) = keys.keys.get(kid) {
				return Some(key.clone());
			}
			if keys.fetched.is_some_and(|fetched| fetched.elapsed() < REFETCH) {
				return None;
			}
			keys.fetched = Some(Instant::now());
		}
		let fetched = match self.fetch().await {
			Ok(fetched) => fetched,
			Err(error) => {
				eprintln!("vangod: could not fetch OIDC keys: {error}");
				return None;
			}
		};
		let mut keys = self.keys.lock().expect("OIDC key lock poisoned");
		keys.keys = fetched;
		keys.keys.get(kid).cloned()
	}

	async fn fetch(&self) -> std::result::Result<HashMap<String, (Vec<u8>, Vec<u8>)>, remote::Fault> {
		let response = self
			.http
			.get(format!("{}/.well-known/jwks", self.issuer))
			.send()
			.await?;
		let jwks: Jwks = serde_json::from_slice(&remote::small_body(remote::status(response)?, JWKS_MAX).await?)
			.map_err(Error::from)?;
		Ok(jwks
			.keys
			.into_iter()
			.filter(|key| key.kty == "RSA")
			.filter_map(|key| {
				let n = URL_SAFE_NO_PAD.decode(key.n?).ok()?;
				let e = URL_SAFE_NO_PAD.decode(key.e?).ok()?;
				Some((key.kid?, (n, e)))
			})
			.collect())
	}
}

/// The length of a JWT's signed part: its header, a dot, and its payload.
fn header_len(token: &str) -> Option<usize> {
	token.rfind('.')
}

/// A repository's visibility namespace and release namespace are readable. Only a merge queue run or
/// a push to a protected branch writes, and only the visibility namespace.
pub(super) fn grants(claims: &Claims) -> Grants {
	let (namespace, release) = match claims.repository_visibility.as_str() {
		"public" => (Namespace::Public, Namespace::ReleasePublic),
		_ => (Namespace::Private, Namespace::ReleasePrivate),
	};
	let protected =
		matches!(&claims.ref_protected, serde_json::Value::Bool(true)) || claims.ref_protected.as_str() == Some("true");
	let trusted = claims.event_name == "merge_group"
		|| claims.event_name == "push" && claims.reference.starts_with("refs/heads/") && protected;
	Grants {
		read: BTreeSet::from([namespace, release]),
		write: if trusted {
			BTreeSet::from([namespace])
		} else {
			BTreeSet::new()
		},
	}
}

#[cfg(test)]
mod test;
