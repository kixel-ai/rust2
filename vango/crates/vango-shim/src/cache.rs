//! The daemon connection: which namespaces this process reads, in order, and the one it writes.

use vango_cache::telemetry::{Lookup, Miss};
use vango_cache::{CacheHit, Claim, Client, Commit, Digest, Endpoint, Error, InputSet, Namespace, Result, Submission};

pub struct Cache {
	reads: Vec<Client>,
	write: Option<Client>,
}

impl Cache {
	pub fn readers(&self) -> &[Client] {
		&self.reads
	}
	/// The single-user daemon's socket when it exists, else the one Linux system role socket this process
	/// may connect to.
	pub fn discover() -> Result<Self> {
		let local = Endpoint::local();
		if let Ok(endpoint) = &local
			&& (cfg!(windows) || endpoint.path().exists())
		{
			let client = Client::new(endpoint.clone(), Namespace::Local);
			return Ok(Self {
				reads: vec![client.clone()],
				write: Some(client),
			});
		}
		#[cfg(target_os = "linux")]
		{
			use vango_cache::Role;
			let roles = [
				Role::Agent,
				Role::CiPrivate,
				Role::CiPublic,
				Role::ReleasePrivate,
				Role::ReleasePublic,
				Role::NixPrivate,
				Role::NixPublic,
			];
			let mut usable = roles
				.into_iter()
				.map(|role| (role, Endpoint::system(role)))
				.filter(|(_, endpoint)| {
					rustix::fs::access(
						endpoint.path(),
						rustix::fs::Access::READ_OK | rustix::fs::Access::WRITE_OK,
					)
					.is_ok()
				});
			if let Some((role, endpoint)) = usable.next() {
				if let Some((other, _)) = usable.next() {
					return Err(Error::Refused(format!(
						"this process may use both the {} and {} system sockets",
						role.socket(),
						other.socket()
					)));
				}
				let client = |namespace| Client::new(endpoint.clone(), namespace);
				return Ok(Self {
					reads: role.reads().iter().copied().map(client).collect(),
					write: role.writes().map(client),
				});
			}
		}
		Err(local.err().unwrap_or(Error::Invalid("no cache daemon socket exists")))
	}

	/// Try every observation and readable namespace before deciding why the action missed.
	pub async fn find(
		&self,
		invocation: Digest,
		matched: impl AsyncFn(&InputSet) -> Result<Option<Digest>>,
	) -> Result<Lookup<CacheHit>> {
		let mut sets = Vec::new();
		for client in &self.reads {
			for set in client.input_sets(invocation).await? {
				if !sets.contains(&set) {
					sets.push(set);
				}
			}
		}
		let mut reason = Miss::NoObservation;
		for set in sets {
			let Some(key) = matched(&set).await? else {
				reason = reason.max(Miss::InputMismatch);
				continue;
			};
			for client in &self.reads {
				if let Some(hit) = client.lookup(key).await? {
					return Ok(Lookup::Hit(hit));
				}
			}
			reason = Miss::ResultUnavailable;
		}
		Ok(Lookup::Miss(reason))
	}

	/// Elect one producer across processes for a cold invocation, when this role writes.
	pub async fn claim(&self, invocation: Digest) -> Result<Option<Claim>> {
		match &self.write {
			Some(client) => client.claim(invocation).await.map(Some),
			None => Ok(None),
		}
	}

	/// Have the writable namespace accept the result, when this role writes.
	pub async fn begin(&self, submission: Submission) -> Result<Option<Commit>> {
		match &self.write {
			Some(client) => client.begin(submission).await.map(Some),
			None => Ok(None),
		}
	}
}
