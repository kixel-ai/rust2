use aws_lc_rs::{
	rand::SystemRandom,
	rsa::{KeyPair, KeySize},
	signature::{KeyPair as _, RSA_PKCS1_SHA256},
};
use base64::Engine;
use serde_json::json;
use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpListener,
};

use super::*;

struct Issuer {
	key: KeyPair,
	verifier: Verifier,
}

impl Issuer {
	/// A verifier for owner ID 1234 whose issuer serves one RSA key, as GitHub's does.
	async fn new() -> Self {
		let key = KeyPair::generate(KeySize::Rsa2048).unwrap();
		let public = key.public_key();
		let jwks = json!({"keys": [{
			"kty": "RSA",
			"kid": "github",
			"alg": "RS256",
			"n": URL_SAFE_NO_PAD.encode(public.modulus().big_endian_without_leading_zero()),
			"e": URL_SAFE_NO_PAD.encode(public.exponent().big_endian_without_leading_zero()),
		}]})
		.to_string();
		let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
		let issuer = format!("http://{}", listener.local_addr().unwrap());
		tokio::spawn(async move {
			loop {
				let (mut stream, _) = listener.accept().await.unwrap();
				let mut request = [0; 4096];
				let read = stream.read(&mut request).await.unwrap();
				assert!(request[..read].starts_with(b"GET /.well-known/jwks "));
				let reply = format!(
					"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{jwks}",
					jwks.len()
				);
				stream.write_all(reply.as_bytes()).await.unwrap();
			}
		});
		let verifier = Verifier::new(Oidc {
			issuer,
			owners: vec![1234],
			workflows: vec!["kixel-ai/rust2/.github/workflows/queue.yml".into()],
		})
		.unwrap();
		Self { key, verifier }
	}

	fn sign(&self, kid: &str, claims: serde_json::Value) -> String {
		let encode = |value: serde_json::Value| URL_SAFE_NO_PAD.encode(value.to_string());
		let signed = format!(
			"{}.{}",
			encode(json!({"alg": "RS256", "typ": "JWT", "kid": kid})),
			encode(claims)
		);
		let mut signature = vec![0; self.key.public_modulus_len()];
		self.key
			.sign(
				&RSA_PKCS1_SHA256,
				&SystemRandom::new(),
				signed.as_bytes(),
				&mut signature,
			)
			.unwrap();
		format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))
	}

	fn claims(&self, changes: serde_json::Value) -> serde_json::Value {
		let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
		let mut claims = json!({
			"iss": self.verifier.issuer,
			"aud": "vango",
			"exp": now + 300,
			"nbf": now - 5,
			"repository": "kixel-ai/rust2",
			"repository_owner": "kixel-ai",
			"repository_owner_id": "1234",
			"repository_visibility": "public",
			"event_name": "merge_group",
			"ref": "refs/heads/gh-readonly-queue/main/pr-1-abc",
		});
		for (name, value) in changes.as_object().unwrap() {
			claims[name] = value.clone();
		}
		if claims.get("workflow_ref").is_none() {
			claims["workflow_ref"] = json!(format!(
				"kixel-ai/rust2/.github/workflows/queue.yml@{}",
				claims["ref"].as_str().unwrap()
			));
		}
		claims
	}

	async fn grants(&self, changes: serde_json::Value) -> Option<Grants> {
		self.verifier.grants(&self.sign("github", self.claims(changes))).await
	}
}

fn grants(read: &[Namespace], write: &[Namespace]) -> Option<Grants> {
	Some(Grants {
		read: read.iter().copied().collect(),
		write: write.iter().copied().collect(),
	})
}

#[tokio::test]
async fn trusted_runs_write_and_others_only_read() {
	use Namespace::*;
	let issuer = Issuer::new().await;
	assert_eq!(
		issuer.grants(json!({})).await,
		grants(&[Public, ReleasePublic], &[Public])
	);
	// GitHub's tokens carry no `ref_protected` claim, so trusted pushes are named by branch.
	for branch in ["refs/heads/main", "refs/heads/release"] {
		assert_eq!(
			issuer.grants(json!({"event_name": "push", "ref": branch})).await,
			grants(&[Public, ReleasePublic], &[Public]),
			"{branch}"
		);
	}
	for untrusted in [
		json!({"workflow_ref":null}),
		json!({"ref":"refs/heads/main"}),
		json!({"repository":"kixel-ai/other","workflow_ref":"kixel-ai/other/.github/workflows/queue.yml@refs/heads/gh-readonly-queue/main/pr-1-abc"}),
		json!({"repository":"kixel-ai/other"}),
		json!({"workflow_ref":"kixel-ai/rust2/.github/workflows/other.yml@refs/heads/gh-readonly-queue/main/pr-1-abc"}),
		json!({"workflow_ref":"kixel-ai/rust2/.github/workflows/queue.yml@refs/heads/other"}),
		json!({"event_name": "pull_request", "ref": "refs/pull/1/merge"}),
		json!({"event_name": "pull_request_target", "ref": "refs/heads/main"}),
		json!({"event_name": "push", "ref": "refs/heads/feature"}),
		json!({"event_name": "push", "ref": "refs/heads/main-backup"}),
		json!({"event_name": "push", "ref": "refs/heads/release/v1"}),
		json!({"event_name": "push", "ref": "refs/tags/main"}),
	] {
		assert_eq!(
			issuer.grants(untrusted.clone()).await,
			grants(&[Public, ReleasePublic], &[]),
			"{untrusted}"
		);
	}
	for visibility in ["private", "internal"] {
		assert_eq!(
			issuer.grants(json!({"repository_visibility": visibility})).await,
			grants(&[Private, ReleasePrivate], &[Private])
		);
	}
}

#[tokio::test]
async fn owner_alone_only_reads() {
	let mut issuer = Issuer::new().await;
	issuer.verifier.workflows.clear();
	assert_eq!(
		issuer.grants(json!({})).await,
		grants(&[Namespace::Public, Namespace::ReleasePublic], &[])
	);
}

#[tokio::test]
async fn invalid_tokens_carry_no_grants() {
	let issuer = Issuer::new().await;
	let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
	for invalid in [
		// The owner is matched by ID, so its name, which a rename frees, grants nothing.
		json!({"repository_owner_id": "4321"}),
		json!({"repository_owner_id": "kixel-ai"}),
		json!({"aud": "sts.amazonaws.com"}),
		json!({"iss": "https://token.actions.githubusercontent.com"}),
		json!({"exp": now - LEEWAY - 1}),
		json!({"nbf": now + LEEWAY + 60}),
	] {
		assert_eq!(issuer.grants(invalid.clone()).await, None, "{invalid}");
	}
	let token = issuer.sign("github", issuer.claims(json!({})));
	let (signed, signature) = token.rsplit_once('.').unwrap();
	let forged = issuer.claims(json!({"repository_owner": "kixel-ai", "event_name": "push"}));
	let (header, _) = signed.split_once('.').unwrap();
	let tampered = format!("{header}.{}.{signature}", URL_SAFE_NO_PAD.encode(forged.to_string()));
	assert_eq!(issuer.verifier.grants(&tampered).await, None);
	// An unknown key ID refetches the issuer's keys at most once a minute.
	assert_eq!(
		issuer
			.verifier
			.grants(&issuer.sign("rotated", issuer.claims(json!({}))))
			.await,
		None
	);
	let none = format!(
		"{}.{}.",
		URL_SAFE_NO_PAD.encode(json!({"alg": "none", "kid": "github"}).to_string()),
		URL_SAFE_NO_PAD.encode(issuer.claims(json!({})).to_string())
	);
	assert_eq!(issuer.verifier.grants(&none).await, None);
}

#[tokio::test]
async fn requests_during_the_first_key_fetch_wait_for_it() {
	let issuer = Issuer::new().await;
	let token = issuer.sign("github", issuer.claims(json!({})));
	let verifier = &issuer.verifier;
	let grants = tokio::join!(
		verifier.grants(&token),
		verifier.grants(&token),
		verifier.grants(&token),
		verifier.grants(&token)
	);
	assert!(
		grants.0.is_some() && grants.1.is_some() && grants.2.is_some() && grants.3.is_some(),
		"{grants:?}"
	);
}
