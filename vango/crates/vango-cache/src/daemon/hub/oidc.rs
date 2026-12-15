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
/// The least time between successful key fetches, so unknown key IDs cannot make the hub hammer its
/// issuer.
const REFETCH: Duration = Duration::from_secs(60);
const JWKS_MAX: usize = 1024 * 1024;
/// The branches whose pushes write, besides merge queue runs.
const TRUSTED_BRANCHES: [&str; 2] = ["refs/heads/main", "refs/heads/release"];

pub(super) struct Verifier {
	issuer: String,
	owners: Vec<u64>,
	workflows: Vec<String>,
	http: reqwest::Client,
	keys: Mutex<Keys>,
	/// Held for each fetch, so requests that arrive meanwhile wait for its keys rather than refetching.
	fetching: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct Keys {
	/// Each RSA key's modulus and exponent by key ID.
	keys: HashMap<String, (Vec<u8>, Vec<u8>)>,
	/// When the keys were last fetched successfully.
	fetched: Option<Instant>,
	/// Fetches finished, successful or not.
	attempts: u64,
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
	/// The owner's numeric ID, which a rename or a new account reusing the name never changes. GitHub sends
	/// it as a decimal string.
	repository_owner_id: String,
	repository: String,
	workflow_ref: Option<String>,
	repository_visibility: String,
	event_name: String,
	#[serde(rename = "ref")]
	reference: String,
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
			workflows: oidc.workflows,
			http,
			keys: Mutex::new(Keys::default()),
			fetching: tokio::sync::Mutex::new(()),
		})
	}

	/// The grants a valid token carries, or `None` for any invalid token.
	pub async fn grants(&self, token: &str) -> Option<Grants> {
		let claims = self.verify(token, SystemTime::now()).await?;
		let owner: u64 = claims.repository_owner_id.parse().ok()?;
		self.owners.contains(&owner).then(|| grants(&claims, &self.workflows))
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

	fn keys(&self) -> std::sync::MutexGuard<'_, Keys> {
		self.keys.lock().expect("OIDC key lock poisoned")
	}

	async fn key(&self, kid: &str) -> Option<(Vec<u8>, Vec<u8>)> {
		let seen = {
			let keys = self.keys();
			if let Some(key) = keys.keys.get(kid) {
				return Some(key.clone());
			}
			keys.attempts
		};
		let _fetching = self.fetching.lock().await;
		{
			let keys = self.keys();
			// A fetch finished while this request waited: its keys are the freshest there are.
			if keys.attempts != seen {
				return keys.keys.get(kid).cloned();
			}
			if keys.fetched.is_some_and(|fetched| fetched.elapsed() < REFETCH) {
				return None;
			}
		}
		let fetched = self.fetch().await;
		let mut keys = self.keys();
		keys.attempts += 1;
		match fetched {
			Ok(fetched) => {
				keys.keys = fetched;
				keys.fetched = Some(Instant::now());
				keys.keys.get(kid).cloned()
			}
			Err(error) => {
				eprintln!("vangod: could not fetch OIDC keys: {error}");
				None
			}
		}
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
/// a push to `main` or `release` writes, and only the visibility namespace. GitHub's tokens carry no
/// branch protection claim, so the trusted branches are named exactly.
fn grants(claims: &Claims, workflows: &[String]) -> Grants {
	let (namespace, release) = match claims.repository_visibility.as_str() {
		"public" => (Namespace::Public, Namespace::ReleasePublic),
		_ => (Namespace::Private, Namespace::ReleasePrivate),
	};
	let allowed = claims.workflow_ref.as_deref().is_some_and(|workflow| {
		let Some((path, reference)) = workflow.split_once('@') else {
			return false;
		};
		reference == claims.reference
			&& path
				.strip_prefix(&claims.repository)
				.is_some_and(|rest| rest.starts_with("/.github/workflows/"))
			&& workflows.iter().any(|allowed| allowed == path)
	});
	let trusted = claims.event_name == "merge_group" && claims.reference.starts_with("refs/heads/gh-readonly-queue/")
		|| claims.event_name == "push" && TRUSTED_BRANCHES.contains(&claims.reference.as_str());
	Grants {
		read: BTreeSet::from([namespace, release]),
		write: if allowed && trusted {
			BTreeSet::from([namespace])
		} else {
			BTreeSet::new()
		},
	}
}

#[cfg(test)]
mod test;
