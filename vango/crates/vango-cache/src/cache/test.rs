use super::*;
use crate::{Artifact, Config, Daemon, Mode, Observation, Output, Payload, Role};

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
