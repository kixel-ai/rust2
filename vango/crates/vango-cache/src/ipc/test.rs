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
