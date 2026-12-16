use super::*;
use vango_cache::{Endpoint, Role, cache::Cache};

#[test]
fn verdict_write_failure_warns_for_local_and_agent() {
	for path in [Path::new("/tmp/local.sock"), Endpoint::system(Role::Agent).path()] {
		let clients = Cache::at(path).unwrap();
		let mut stderr = Vec::new();
		write_error(Some(&clients), anyhow::anyhow!("upload failed"), &mut stderr).unwrap();
		let warning = String::from_utf8(stderr).unwrap();
		assert!(warning.contains("cannot store test verdict") && warning.contains("upload failed"));
	}
}

#[test]
fn verdict_write_failure_fails_ci() {
	for role in [Role::CiPublic, Role::CiPrivate] {
		let clients = Cache::at(Endpoint::system(role).path()).unwrap();
		let mut stderr = Vec::new();
		let error = std::io::Error::from(std::io::ErrorKind::BrokenPipe);
		let failure = write_error(Some(&clients), error.into(), &mut stderr).unwrap_err();
		assert_eq!(
			failure.downcast_ref::<std::io::Error>().unwrap().kind(),
			std::io::ErrorKind::BrokenPipe
		);
	}
}
