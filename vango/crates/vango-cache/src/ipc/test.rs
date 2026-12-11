use super::{Access, Namespace, Role};

#[test]
fn system_roles_only_access_their_authorized_namespaces() {
	use Namespace::*;
	let matrix: [(Role, &[Namespace], &[Namespace]); 8] = [
		(Role::Admin, &[], &[]),
		(Role::Agent, &[Public, ReleasePublic, Agent], &[Agent]),
		(Role::NixPublic, &[Public, ReleasePublic], &[]),
		(Role::NixPrivate, &[Private, ReleasePrivate], &[]),
		(Role::CiPublic, &[Public, ReleasePublic], &[Public]),
		(Role::CiPrivate, &[Private, ReleasePrivate], &[Private]),
		(Role::ReleasePublic, &[ReleasePublic], &[ReleasePublic]),
		(Role::ReleasePrivate, &[ReleasePrivate], &[ReleasePrivate]),
	];
	for (role, read, write) in matrix {
		let access = Access::System(role, 65001);
		for namespace in [Local, Agent, Public, Private, ReleasePublic, ReleasePrivate] {
			for (writing, allowed) in [(false, read), (true, write)] {
				let scope = access.scope(namespace, writing);
				assert_eq!(
					scope.is_ok(),
					allowed.contains(&namespace),
					"{role:?} {namespace:?} write={writing}"
				);
				if let Ok(scope) = scope {
					assert_eq!(scope.uid, if namespace == Agent { 65001 } else { 0 });
				}
			}
		}
	}
}

#[test]
fn mounted_sockets_trust_only_owners_the_caller_cannot_be() {
	use super::unix::Owners;
	let host = Owners::parse("         0          0 4294967295\n", 65534).unwrap();
	assert!(host.trusted(0));
	assert!(!host.trusted(65534), "nobody is a real host account");
	let nix = Owners::parse("      1000        962          1\n", 65534).unwrap();
	assert!(nix.trusted(65534), "the supervisor's files are unmapped in a Nix build");
	assert!(!nix.trusted(0) && !nix.trusted(1000));
	let rootless = Owners::parse("0 1000 1\n1 100000 65536\n", 65534).unwrap();
	assert!(!rootless.trusted(0) && !rootless.trusted(65534));
}

#[tokio::test]
async fn nix_roles_refuse_a_socket_an_unprivileged_account_placed() {
	use crate::{Client, Endpoint, Error};
	let root = tempfile::tempdir().unwrap();
	let _listener = tokio::net::UnixListener::bind(root.path().join(Role::NixPublic.socket())).unwrap();
	let client = Client::new(Endpoint::system_at(root.path(), Role::NixPublic), Namespace::Public);
	let result = client.lookup(blake3::hash(b"planted")).await;
	assert!(
		matches!(&result, Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::PermissionDenied),
		"{:?}",
		result.err()
	);
}
