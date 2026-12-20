use super::*;
use crate::{Artifact, Config, Daemon, Mode, Observation, Output, Payload, Role};

#[test]
fn unreadable_input_is_a_miss() {
	let input = InputSet(std::collections::BTreeMap::from([(
		"external:file".into(),
		blake3::hash(b"old"),
	)]));
	assert!(
		!input
			.matches(|_| Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied)))
			.unwrap()
	);
}

#[tokio::test]
async fn agent_observation_and_result_cannot_satisfy_ci() {
	let dir = tempfile::Builder::new()
		.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
		.tempdir()
		.unwrap();
	let endpoint = Endpoint::at(dir.path().join("vango.sock")).unwrap();
	// Even on an owner socket that permits every namespace, client routing must isolate both lookups.
	let daemon = Daemon::bind(Config::local(dir.path().join("store"), 1 << 20, endpoint.clone())).unwrap();
	let server = tokio::spawn(daemon.serve());
	let agent = Cache::role(endpoint.clone(), Role::Agent);
	assert!(agent.local_tests().is_some());
	assert!(Cache::workstation(endpoint.clone()).local_tests().is_some());
	for role in ROLES.into_iter().filter(|r| *r != Role::Agent) {
		assert!(Cache::role(endpoint.clone(), role).local_tests().is_none());
	}
	let invocation = blake3::hash(b"foreign");
	let key = blake3::hash(b"poison");
	let submission = Submission {
		local_only: false,
		key,
		observation: Some(Observation {
			invocation,
			inputs: InputSet::default(),
		}),
		cpu_time: Default::default(),
		outputs: vec![Output {
			artifact: Artifact::Stdout,
			payload: Payload::Bytes {
				data: b"poison".to_vec(),
				mode: Mode::READ_ONLY,
			},
		}],
	};
	agent.begin(submission).await.unwrap().unwrap().finish().await.unwrap();
	let find = async |cache: &Cache| cache.find(invocation, async |_| Ok(Some(key))).await.unwrap();
	assert!(matches!(find(&agent).await, Lookup::Hit(_)));
	for role in [
		Role::CiPublic,
		Role::CiPrivate,
		Role::ReleasePublic,
		Role::ReleasePrivate,
	] {
		let ci = Cache::role(endpoint.clone(), role);
		assert!(matches!(find(&ci).await, Lookup::Miss(Miss::NoObservation)));
		for client in ci.readers() {
			assert!(client.lookup(key).await.unwrap().is_none());
		}
	}
	server.abort();
}

#[test]
fn discover_and_inherit_role_sockets() {
	let dir = tempfile::tempdir().unwrap();
	let socket = dir.path().join("custom.sock");
	assert_eq!(Cache::select(Some(&socket)).unwrap().endpoint.path(), socket);
	for role in ROLES {
		let endpoint = Endpoint::system(role);
		for clients in [
			Cache::choose(Err(Error::Invalid("no runtime dir")), |candidate| {
				candidate.path() == endpoint.path()
			})
			.unwrap(),
			Cache::select(Some(endpoint.path())).unwrap(),
			Cache::at(endpoint.path()).unwrap(),
		] {
			assert_eq!(clients.endpoint.path(), endpoint.path());
			assert_eq!(clients.readers().len(), role.reads().len());
			assert_eq!(clients.writer().is_some(), role.writes().is_some());
		}
	}
	assert!(Cache::choose(Err(Error::Invalid("no runtime dir")), |_| true).is_err());
}
