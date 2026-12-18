//! The daemon connection: which namespaces this process reads, in order, and the one it writes.

use std::path::Path;

use crate::telemetry::{Lookup, Miss};
use crate::{
	CacheHit, Claim, Client, Commit, Digest, Endpoint, Error, InputSearch, InputSet, Namespace, Result, Submission,
};

#[cfg(target_os = "linux")]
use crate::Role;

#[cfg(target_os = "linux")]
const ROLES: [Role; 7] = [
	Role::Agent,
	Role::CiPrivate,
	Role::CiPublic,
	Role::ReleasePrivate,
	Role::ReleasePublic,
	Role::NixPrivate,
	Role::NixPublic,
];

/// Ordered readers and the optional writer selected for one daemon.
pub struct Cache {
	pub endpoint: Endpoint,
	reads: Vec<Client>,
	write: Option<Client>,
}

impl Cache {
	/// Authorized clients in lookup order.
	pub fn readers(&self) -> &[Client] {
		&self.reads
	}
	/// The single-user daemon's socket when it exists, else the one Linux system role socket this process
	/// may connect to.
	pub fn discover() -> Result<Self> {
		Self::select(None)
	}

	/// A traced compiler inherits the socket already selected by its script. Probing a socket
	/// inside the trace would make the run unreplayable. Connections still authenticate the peer.
	pub fn select(inherited: Option<&Path>) -> Result<Self> {
		if let Some(path) = inherited {
			return Self::at(path);
		}
		Self::choose(Endpoint::local(), |endpoint| {
			#[cfg(target_os = "linux")]
			if endpoint.path().parent() == Some(Path::new("/run/vango")) {
				return rustix::fs::access(
					endpoint.path(),
					rustix::fs::Access::READ_OK | rustix::fs::Access::WRITE_OK,
				)
				.is_ok();
			}
			cfg!(windows) || endpoint.path().exists()
		})
	}

	fn choose(local: Result<Endpoint>, usable: impl Fn(&Endpoint) -> bool) -> Result<Self> {
		if let Ok(endpoint) = &local
			&& usable(endpoint)
		{
			return Ok(Self::workstation(endpoint.clone()));
		}
		#[cfg(target_os = "linux")]
		{
			let mut usable = ROLES
				.into_iter()
				.map(|role| (role, Endpoint::system(role)))
				.filter(|(_, endpoint)| usable(endpoint));
			if let Some((role, endpoint)) = usable.next() {
				if let Some((other, _)) = usable.next() {
					return Err(Error::Refused(format!(
						"this process may use both the {} and {} system sockets",
						role.socket(),
						other.socket()
					)));
				}
				return Ok(Self::role(endpoint, role));
			}
		}
		Err(local.err().unwrap_or(Error::Invalid("no cache daemon socket exists")))
	}

	/// Select an explicit user socket or a fixed Linux role socket without probing it.
	pub fn at(path: &Path) -> Result<Self> {
		#[cfg(target_os = "linux")]
		if let Some(role) = ROLES.into_iter().find(|role| Endpoint::system(*role).path() == path) {
			return Ok(Self::role(Endpoint::system(role), role));
		}
		Ok(Self::workstation(Endpoint::at(path)?))
	}

	fn workstation(endpoint: Endpoint) -> Self {
		use Namespace::*;
		let reads = [Local, Private, Public, ReleasePrivate, ReleasePublic]
			.into_iter()
			.map(|ns| Client::new(endpoint.clone(), ns))
			.collect();
		Self {
			reads,
			write: Some(Client::new(endpoint.clone(), Local)),
			endpoint,
		}
	}

	#[cfg(target_os = "linux")]
	fn role(endpoint: Endpoint, role: Role) -> Self {
		let client = |namespace| Client::new(endpoint.clone(), namespace);
		Self {
			reads: role.reads().iter().copied().map(client).collect(),
			write: role.writes().map(client),
			endpoint,
		}
	}

	/// The only client that may publish results, absent for read-only sockets.
	pub fn writer(&self) -> Option<&Client> {
		self.write.as_ref()
	}

	/// The private client allowed to read and write local test evidence.
	pub fn local_tests(&self) -> Option<&Client> {
		self.writer()
			.filter(|c| matches!(c.namespace, Namespace::Local | Namespace::Agent))
	}

	/// Try every observation and readable namespace before deciding why the action missed.
	pub async fn find(
		&self,
		invocation: Digest,
		matched: impl AsyncFn(&InputSet) -> Result<Option<Digest>>,
	) -> Result<Lookup<CacheHit>> {
		let mut search = InputSearch::new(&self.reads, invocation).await?;
		let mut reason = Miss::NoObservation;
		while let Some(set) = search.next().await? {
			let Some(key) = matched(&set).await? else {
				reason = reason.max(Miss::InputMismatch);
				continue;
			};
			search.matched();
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

#[cfg(all(test, target_os = "linux"))]
mod test;
