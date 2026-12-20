//! Daemons sharing actions through a `vangod` hub and through an S3-compatible bucket.

use std::{
	collections::{BTreeMap, HashMap},
	convert::Infallible,
	fs,
	io::{BufRead, BufReader},
	path::PathBuf,
	process::{Child, Command, Stdio},
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
	time::{Duration, Instant},
};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Method, Request, Response, StatusCode, body::Incoming};
use hyper_util::rt::TokioIo;
use tempfile::TempDir;
use vango_cache::{
	Artifact, Client, Digest, Endpoint, Health, InputSearch, InputSet, Mode, Namespace, Observation, Output, Payload,
	Submission,
};

const BUDGET: &str = "536870912";

struct Daemon {
	child: Child,
	root: TempDir,
	endpoint: Endpoint,
	hub: Option<String>,
	_tokens: Option<tempfile::NamedTempFile>,
}

impl Drop for Daemon {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

fn daemon_paths() -> (TempDir, PathBuf) {
	let mut builder = tempfile::Builder::new();
	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;
		builder.permissions(fs::Permissions::from_mode(0o700));
	}
	let root = builder.prefix("vango-remote").tempdir().unwrap();
	#[cfg(unix)]
	let socket = root.path().join("vango.sock");
	#[cfg(windows)]
	let socket = PathBuf::from(format!(
		r"\\.\pipe\vango-remote-{}-{}",
		std::process::id(),
		root.path().file_name().unwrap().to_string_lossy()
	));
	(root, socket)
}

impl Daemon {
	/// Start a daemon in its own directory with extra `serve` arguments and environment.
	fn start(args: &[&str], env: &[(&str, &str)]) -> Self {
		let (root, socket) = daemon_paths();
		let mut command = Command::new(env!("CARGO_BIN_EXE_vangod"));
		command
			.arg("--socket")
			.arg(&socket)
			.args(["serve", "--max-bytes", BUDGET, "--directory"])
			.arg(root.path().join("cache"))
			.args(args)
			.env_remove("AWS_ENDPOINT_URL_S3")
			.envs(env.iter().copied())
			.stdout(Stdio::piped());
		let mut child = command.spawn().unwrap();
		let mut stdout = BufReader::new(child.stdout.take().unwrap());
		let mut hub = None;
		loop {
			let mut line = String::new();
			stdout.read_line(&mut line).unwrap();
			match line.trim().split_once(' ') {
				Some(("hub", addr)) => hub = Some(format!("http://{addr}")),
				_ if line.trim() == "ready" => break,
				_ => panic!("unexpected daemon output {line:?}"),
			}
		}
		Self {
			child,
			_tokens: None,
			root,
			endpoint: Endpoint::at(socket).unwrap(),
			hub,
		}
	}

	fn client(&self) -> Client {
		Client::new(self.endpoint.clone(), Namespace::Local)
	}

	fn path(&self, name: &str) -> PathBuf {
		self.root.path().join(name)
	}

	/// Run a `vangod` admin command against this daemon.
	fn run(&self, args: &[&str]) -> std::process::Output {
		Command::new(env!("CARGO_BIN_EXE_vangod"))
			.arg("--socket")
			.arg(self.endpoint.path())
			.args(args)
			.output()
			.unwrap()
	}
}

/// A workstation token reads shared results and publishes only to local.
fn hub() -> Daemon {
	let tokens = tempfile::NamedTempFile::new().unwrap();
	let digest = vango_cache::Hasher::new().update(b"secret").finalize();
	fs::write(
		tokens.path(),
		format!(r#"{{"{digest}": {{"read": ["local","public","private"], "write": ["local"]}}}}"#),
	)
	.unwrap();
	let mut hub = Daemon::start(
		&["--hub", "127.0.0.1:0", "--hub-tokens", tokens.path().to_str().unwrap()],
		&[],
	);
	hub._tokens = Some(tokens);
	fs::write(hub.path("token"), "secret\n").unwrap();
	hub
}

/// A daemon using `hub` as its remote.
fn hub_client(hub: &Daemon) -> Daemon {
	Daemon::start(
		&[
			"--remote",
			hub.hub.as_deref().unwrap(),
			"--remote-token",
			hub.path("token").to_str().unwrap(),
		],
		&[],
	)
}

fn hash(bytes: impl AsRef<[u8]>) -> Digest {
	vango_cache::Hasher::new().update(bytes.as_ref()).finalize()
}

/// A compressible blob, distinct per seed.
fn blob(seed: u8, size: usize) -> Vec<u8> {
	(0..size).map(|index| (index % 251) as u8 ^ seed).collect()
}

fn submission(key: Digest, blob: &[u8], observation: Option<Observation>) -> Submission {
	Submission {
		local_only: false,
		key,
		observation,
		cpu_time: Duration::from_millis(40),
		outputs: vec![
			Output {
				artifact: Artifact::Stdout,
				payload: Payload::Bytes {
					data: b"compiled".to_vec(),
					mode: Mode::WRITABLE,
				},
			},
			Output {
				artifact: Artifact::File("lib.rlib".into()),
				payload: Payload::Bytes {
					data: blob.to_vec(),
					mode: Mode::READ_ONLY,
				},
			},
		],
	}
}

/// Look up `key` and return its blob's restored bytes.
async fn restore(daemon: &Daemon, key: Digest) -> Option<Vec<u8>> {
	let mut hit = daemon.client().lookup(key).await.unwrap()?;
	let dest = daemon.path(&format!("restored-{key}"));
	hit.restore(1, dest.clone()).await.unwrap();
	hit.finish(true).await.unwrap();
	Some(fs::read(dest).unwrap())
}

#[tokio::test]
async fn workstation_reads_shared_results_and_only_publishes_local() {
	let hub = hub();
	let daemon = hub_client(&hub);
	let clients = vango_cache::cache::Cache::at(daemon.endpoint.path()).unwrap();
	for namespace in [Namespace::Public, Namespace::Private] {
		let key = hash(namespace.as_str());
		let observation = Observation {
			invocation: key,
			inputs: InputSet(BTreeMap::new()),
		};
		Client::new(hub.endpoint.clone(), namespace)
			.commit(submission(key, b"bytes", Some(observation)))
			.await
			.unwrap();
		let hit = clients.find(key, async |_| Ok(Some(key))).await.unwrap();
		let vango_cache::telemetry::Lookup::Hit(hit) = hit else {
			panic!("missing {namespace:?}")
		};
		hit.finish(true).await.unwrap();
	}
	let key = hash("local result");
	clients
		.writer()
		.unwrap()
		.commit(submission(key, b"result", None))
		.await
		.unwrap();
	let uploads = daemon.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.denied, uploads.failed), (1, 0, 0));
	assert!(hub.client().lookup(key).await.unwrap().is_some());
}

#[tokio::test]
async fn a_hub_shares_commits_between_daemons() {
	let hub = hub();
	let producer = hub_client(&hub);
	let key = hash("action");
	let bytes = blob(1, 3 * 1024 * 1024);
	let invocation = hash("invocation");
	let inputs = InputSet(BTreeMap::from([("src/lib.rs".into(), hash("source"))]));
	let observation = Observation {
		invocation,
		inputs: inputs.clone(),
	};
	producer
		.client()
		.commit(submission(key, &bytes, Some(observation)))
		.await
		.unwrap();
	let uploads = producer.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.failed), (1, 0));

	// A cold daemon reads the observation and the action from the hub, then holds both itself.
	let consumer = hub_client(&hub);
	assert_eq!(consumer.client().input_sets(invocation).await.unwrap(), vec![inputs]);
	assert_eq!(restore(&consumer, key).await.unwrap(), bytes);
	let stats = consumer.client().stats().await.unwrap();
	assert_eq!((stats.remote_hits, stats.local_hits, stats.blobs), (1, 1, 1));
	assert!(restore(&consumer, hash("absent")).await.is_none());

	// The hub's own local builds read the same store.
	assert_eq!(restore(&hub, key).await.unwrap(), bytes);
	let status = consumer.run(&["status", "--json"]);
	assert!(status.status.success());
	let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
	assert_eq!(status["remote"]["backend"], "hub");
	assert_eq!(status["remote"]["health"], "healthy");
}

#[tokio::test]
async fn a_rejected_token_fails_its_upload_until_the_token_rotates() {
	let hub = hub();
	fs::write(hub.path("token"), "expired").unwrap();
	let daemon = hub_client(&hub);
	daemon
		.client()
		.commit(submission(hash("first"), &blob(5, 200_000), None))
		.await
		.unwrap();
	let flush = daemon.run(&["flush"]);
	assert!(!flush.status.success());
	let uploads: serde_json::Value = serde_json::from_slice(&flush.stdout).unwrap();
	assert_eq!((&uploads["failed"], &uploads["denied"]), (&1.into(), &0.into()));

	// The rotated token is read for the next upload.
	fs::write(hub.path("token"), "secret").unwrap();
	daemon
		.client()
		.commit(submission(hash("second"), &blob(6, 200_000), None))
		.await
		.unwrap();
	let uploads = daemon.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.failed, uploads.denied), (1, 1, 0));
}

#[tokio::test]
async fn flush_reports_failed_uploads_and_an_unreachable_remote_misses_fast() {
	let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
	let url = format!("http://{}", closed.local_addr().unwrap());
	drop(closed);
	let token = tempfile::NamedTempFile::new().unwrap();
	fs::write(token.path(), "secret").unwrap();
	let daemon = Daemon::start(
		&["--remote", &url, "--remote-token", token.path().to_str().unwrap()],
		&[],
	);
	for attempt in 0..2 {
		let started = Instant::now();
		assert!(restore(&daemon, hash("missing")).await.is_none());
		assert!(
			started.elapsed() < Duration::from_secs(1),
			"attempt {attempt} took {:?}",
			started.elapsed()
		);
	}
	assert_eq!(
		daemon.client().status().await.unwrap().remote.unwrap().health,
		Health::Unreachable
	);
	daemon
		.client()
		.commit(submission(hash("local"), &blob(2, 200_000), None))
		.await
		.unwrap();
	let flush = daemon.run(&["flush"]);
	assert!(!flush.status.success());
	let uploads: serde_json::Value = serde_json::from_slice(&flush.stdout).unwrap();
	assert_eq!(uploads["failed"], 1);
}

/// An in-memory S3-compatible bucket named `bucket`, counting the objects each `PUT` writes.
#[derive(Default)]
struct Bucket {
	requests: AtomicUsize,
	lists: AtomicUsize,
	objects: Mutex<BTreeMap<String, Bytes>>,
	puts: Mutex<HashMap<String, usize>>,
	throttle: AtomicBool,
	/// Answer a missing object's `GET` or `HEAD` with `403`, as AWS does for a credential whose
	/// `s3:ListBucket` is conditioned on `s3:prefix`.
	scoped: AtomicBool,
	/// The next GET misses just before another runner publishes the object.
	publishing: AtomicBool,
	/// Conditional writes still to refuse with `409`, as AWS does while another is in flight.
	conflicts: AtomicUsize,
}

impl Bucket {
	async fn serve() -> (Arc<Self>, String) {
		let bucket = Arc::new(Self::default());
		let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
		let endpoint = format!("http://{}", listener.local_addr().unwrap());
		let serving = bucket.clone();
		tokio::spawn(async move {
			loop {
				let (tcp, _) = listener.accept().await.unwrap();
				let bucket = serving.clone();
				tokio::spawn(async move {
					let service = hyper::service::service_fn(move |request| {
						let bucket = bucket.clone();
						async move { Ok::<_, Infallible>(bucket.handle(request).await) }
					});
					let _ = hyper::server::conn::http1::Builder::new()
						.serve_connection(TokioIo::new(tcp), service)
						.await;
				});
			}
		});
		(bucket, endpoint)
	}

	async fn handle(&self, request: Request<Incoming>) -> Response<Full<Bytes>> {
		let reply = |status: StatusCode, body: Bytes| {
			let mut response = Response::new(Full::new(body));
			*response.status_mut() = status;
			response
		};
		self.requests.fetch_add(1, Ordering::Relaxed);
		let signed = request
			.headers()
			.get("authorization")
			.and_then(|value| value.to_str().ok())
			.is_some_and(|value| value.starts_with("AWS4-HMAC-SHA256 Credential=test/"));
		if !signed || request.headers().get("x-amz-date").is_none() {
			return reply(StatusCode::FORBIDDEN, Bytes::new());
		}
		if self.throttle.load(Ordering::Relaxed) {
			return reply(
				StatusCode::SERVICE_UNAVAILABLE,
				Bytes::from_static(b"<Error><Code>SlowDown</Code></Error>"),
			);
		}
		let path = request.uri().path().to_owned();
		if path == "/bucket" && request.method() == Method::GET {
			self.lists.fetch_add(1, Ordering::Relaxed);
			let query: HashMap<String, String> = request
				.uri()
				.query()
				.unwrap_or_default()
				.split('&')
				.filter_map(|pair| pair.split_once('='))
				.map(|(name, value)| (name.to_owned(), unescape(value)))
				.collect();
			if query["prefix"].starts_with("ci/private/") {
				return reply(
					StatusCode::FORBIDDEN,
					Bytes::from_static(b"<Error><Code>AccessDenied</Code></Error>"),
				);
			}
			let limit: usize = query["max-keys"].parse().unwrap();
			let objects = self.objects.lock().unwrap();
			let keys: String = objects
				.keys()
				.filter(|key| key.starts_with(&query["prefix"]))
				.take(limit)
				.map(|key| format!("<Contents><Key>{key}</Key></Contents>"))
				.collect();
			return reply(
				StatusCode::OK,
				format!("<ListBucketResult>{keys}</ListBucketResult>").into(),
			);
		}
		let Some(key) = path.strip_prefix("/bucket/").map(str::to_owned) else {
			return reply(StatusCode::NOT_FOUND, Bytes::new());
		};
		match *request.method() {
			Method::HEAD | Method::GET => match self.objects.lock().unwrap().get(&key) {
				Some(_) if request.method() == Method::GET && self.publishing.swap(false, Ordering::Relaxed) => reply(
					StatusCode::FORBIDDEN,
					Bytes::from_static(b"<Error><Code>AccessDenied</Code></Error>"),
				),
				Some(body) if request.method() == Method::GET => reply(StatusCode::OK, body.clone()),
				Some(_) => reply(StatusCode::OK, Bytes::new()),
				None if self.scoped.load(Ordering::Relaxed) && request.method() == Method::HEAD => {
					reply(StatusCode::FORBIDDEN, Bytes::new())
				}
				None if self.scoped.load(Ordering::Relaxed) => reply(
					StatusCode::FORBIDDEN,
					Bytes::from_static(b"<Error><Code>AccessDenied</Code></Error>"),
				),
				None => reply(StatusCode::NOT_FOUND, Bytes::new()),
			},
			Method::PUT => {
				let exclusive = request.headers().get("if-none-match").is_some();
				let body = request.into_body().collect().await.unwrap().to_bytes();
				if exclusive
					&& self
						.conflicts
						.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1))
						.is_ok()
				{
					return reply(
						StatusCode::CONFLICT,
						Bytes::from_static(b"<Error><Code>ConditionalRequestConflict</Code></Error>"),
					);
				}
				let mut objects = self.objects.lock().unwrap();
				if exclusive && objects.contains_key(&key) {
					return reply(StatusCode::PRECONDITION_FAILED, Bytes::new());
				}
				*self.puts.lock().unwrap().entry(key.clone()).or_default() += 1;
				objects.insert(key, body);
				reply(StatusCode::OK, Bytes::new())
			}
			_ => reply(StatusCode::METHOD_NOT_ALLOWED, Bytes::new()),
		}
	}

	fn puts(&self, prefix: &str) -> usize {
		self.puts
			.lock()
			.unwrap()
			.iter()
			.filter(|(key, _)| key.starts_with(prefix))
			.map(|(_, count)| count)
			.sum()
	}
}

fn unescape(value: &str) -> String {
	let bytes = value.as_bytes();
	let mut decoded = Vec::new();
	let mut index = 0;
	while index < bytes.len() {
		if bytes[index] == b'%' {
			decoded.push(u8::from_str_radix(&value[index + 1..index + 3], 16).unwrap());
			index += 3;
		} else {
			decoded.push(bytes[index]);
			index += 1;
		}
	}
	String::from_utf8(decoded).unwrap()
}

fn s3_daemon(endpoint: &str) -> Daemon {
	Daemon::start(
		&["--remote", "s3://bucket/ci"],
		&[
			("AWS_ACCESS_KEY_ID", "test"),
			("AWS_SECRET_ACCESS_KEY", "secret"),
			("AWS_REGION", "auto"),
			("AWS_ENDPOINT_URL", endpoint),
		],
	)
}

#[tokio::test]
async fn denied_reads_are_remembered_only_for_that_namespace() {
	let (bucket, endpoint) = Bucket::serve().await;
	let daemon = s3_daemon(&endpoint);
	let private = Client::new(daemon.endpoint.clone(), Namespace::Private);
	assert!(private.input_sets(hash("first")).await.unwrap().is_empty());
	let requests = bucket.requests.load(Ordering::Relaxed);
	assert!(requests > 0);
	assert!(private.lookup(hash("other")).await.unwrap().is_none());
	assert!(private.input_sets(hash("other")).await.unwrap().is_empty());
	assert_eq!(bucket.requests.load(Ordering::Relaxed), requests);
	assert!(daemon.client().input_sets(hash("other")).await.unwrap().is_empty());
	assert!(bucket.requests.load(Ordering::Relaxed) > requests);
}

#[tokio::test]
async fn agent_actions_observations_and_claims_never_contact_s3() {
	let (bucket, endpoint) = Bucket::serve().await;
	let daemon = s3_daemon(&endpoint);
	let agent = Client::new(daemon.endpoint.clone(), Namespace::Agent);
	let key = hash("agent");
	assert!(agent.lookup(key).await.unwrap().is_none());
	assert!(agent.input_sets(key).await.unwrap().is_empty());
	let vango_cache::Claim::Produce(producer) = agent.claim(key).await.unwrap() else {
		panic!()
	};
	producer
		.publish(submission(
			key,
			b"agent",
			Some(Observation {
				invocation: key,
				inputs: InputSet(BTreeMap::new()),
			}),
		))
		.await
		.unwrap();
	agent.commit(submission(hash("other"), b"agent", None)).await.unwrap();
	daemon.client().flush().await.unwrap();
	assert!(agent.lookup(key).await.unwrap().is_some());
	assert_eq!(bucket.requests.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn input_search_only_lists_remote_sets_on_mismatch_and_bounds_both_batches() {
	let (bucket, endpoint) = Bucket::serve().await;
	let producer = s3_daemon(&endpoint);
	let consumer = s3_daemon(&endpoint);
	let invocation = hash("invocation");
	let clients = [consumer.client()];
	let set = |index| InputSet(BTreeMap::from([("source".into(), hash([index]))]));
	for index in 0..5 {
		let observation = Observation {
			invocation,
			inputs: set(index),
		};
		producer
			.client()
			.commit(submission(hash([index]), b"artifact", Some(observation)))
			.await
			.unwrap();
	}
	assert_eq!(producer.client().flush().await.unwrap().stored, 5);
	assert!(restore(&consumer, hash([0])).await.is_some());
	let before = bucket.lists.load(Ordering::Relaxed);
	let mut warm = InputSearch::new(&clients, invocation).await.unwrap();
	assert_eq!(warm.next().await.unwrap(), Some(set(0)));
	warm.matched();
	assert!(warm.next().await.unwrap().is_none());
	assert_eq!(bucket.lists.load(Ordering::Relaxed), before);

	// The batches overlap, but expiring the first observation leaves five distinct candidates.
	assert!(restore(&consumer, hash([1])).await.is_some());
	let expired = hash([0]).to_string();
	bucket.objects.lock().unwrap().retain(|key, _| !key.ends_with(&expired));
	let mut search = InputSearch::new(&clients, invocation).await.unwrap();
	let mut found = Vec::new();
	while let Some(inputs) = search.next().await.unwrap() {
		assert!(!found.contains(&inputs));
		found.push(inputs);
	}
	assert_eq!(bucket.lists.load(Ordering::Relaxed), before + 1);
	assert_eq!(found.len(), 4);
}

#[tokio::test]
async fn an_s3_bucket_takes_each_object_once() {
	let (bucket, endpoint) = Bucket::serve().await;
	let producer = s3_daemon(&endpoint);
	let bytes = blob(3, 2 * 1024 * 1024);
	let digest = hash(&bytes);
	let first = hash("first");
	let invocation = hash("invocation");
	let inputs = InputSet(BTreeMap::from([("src/lib.rs".into(), hash("source"))]));
	let observation = Observation {
		invocation,
		inputs: inputs.clone(),
	};
	producer
		.client()
		.commit(submission(first, &bytes, Some(observation)))
		.await
		.unwrap();
	// The same output from another action, uploaded after the first so its existence check finds it.
	producer.client().flush().await.unwrap();
	producer
		.client()
		.commit(submission(hash("second"), &bytes, None))
		.await
		.unwrap();
	let uploads = producer.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.failed), (2, 0));
	assert_eq!(bucket.puts(&format!("ci/local/cas/{digest}")), 1);
	let stored = bucket.objects.lock().unwrap()[&format!("ci/local/cas/{digest}")].len();
	assert!(stored < bytes.len() / 4, "zstd stored {stored} bytes");

	// A cold hosted runner commits the identical action: `HEAD` finds it, so nothing is written.
	let rerun = s3_daemon(&endpoint);
	rerun.client().commit(submission(first, &bytes, None)).await.unwrap();
	let uploads = rerun.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.present), (0, 1));
	assert_eq!(bucket.puts(&format!("ci/local/ac/{first}")), 1);
	assert_eq!(bucket.puts(&format!("ci/local/cas/{digest}")), 1);

	let consumer = s3_daemon(&endpoint);
	assert_eq!(consumer.client().input_sets(invocation).await.unwrap(), vec![inputs]);
	assert_eq!(restore(&consumer, first).await.unwrap(), bytes);
	assert_eq!(consumer.client().stats().await.unwrap().remote_hits, 1);

	// An object the bucket expired is a clean miss.
	bucket.objects.lock().unwrap().remove(&format!("ci/local/cas/{digest}"));
	let cold = s3_daemon(&endpoint);
	assert!(restore(&cold, hash("second")).await.is_none());
	assert_eq!(
		cold.client().status().await.unwrap().remote.unwrap().health,
		Health::Healthy
	);
	// Recompiling the action uploads the expired blob again, though the action itself is present.
	cold.client()
		.commit(submission(hash("second"), &bytes, None))
		.await
		.unwrap();
	let uploads = cold.client().flush().await.unwrap();
	assert_eq!((uploads.present, uploads.failed), (1, 0));
	assert_eq!(bucket.puts(&format!("ci/local/cas/{digest}")), 2);
	assert_eq!(restore(&s3_daemon(&endpoint), hash("second")).await.unwrap(), bytes);
}

#[tokio::test]
async fn a_prefix_scoped_credential_misses_and_writes_cleanly() {
	let (bucket, endpoint) = Bucket::serve().await;
	bucket.scoped.store(true, Ordering::Relaxed);
	let daemon = s3_daemon(&endpoint);
	assert!(restore(&daemon, hash("action")).await.is_none());
	let bytes = blob(4, 300_000);
	daemon
		.client()
		.commit(submission(hash("action"), &bytes, None))
		.await
		.unwrap();
	// Another runner's conditional write of the same action is in flight, so S3 asks for a retry.
	bucket.conflicts.store(1, Ordering::Relaxed);
	let uploads = daemon.client().flush().await.unwrap();
	assert_eq!((uploads.stored, uploads.denied, uploads.failed), (1, 0, 0));
	assert_eq!(bucket.conflicts.load(Ordering::Relaxed), 0);
	let consumer = s3_daemon(&endpoint);
	bucket.publishing.store(true, Ordering::Relaxed);
	assert!(restore(&consumer, hash("action")).await.is_none());
	assert_eq!(restore(&consumer, hash("action")).await.unwrap(), bytes);
}

#[tokio::test]
async fn a_throttled_bucket_is_reported_apart_from_an_outage() {
	let (bucket, endpoint) = Bucket::serve().await;
	bucket.throttle.store(true, Ordering::Relaxed);
	let daemon = s3_daemon(&endpoint);
	assert!(restore(&daemon, hash("action")).await.is_none());
	let status = daemon.run(&["status", "--json"]);
	let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
	assert_eq!(status["remote"]["backend"], "s3");
	assert_eq!(status["remote"]["health"], "throttled");
}

/// Peak resident memory of a process, from Linux's `/proc`.
#[cfg(target_os = "linux")]
fn peak_rss(pid: u32) -> u64 {
	let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
	let line = status.lines().find(|line| line.starts_with("VmHWM:")).unwrap();
	line.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() * 1024
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_hub_streams_concurrent_restores_in_bounded_memory() {
	const ACTIONS: u8 = 8;
	const SIZE: usize = 8 * 1024 * 1024;
	let hub = hub();
	for index in 0..ACTIONS {
		// Incompressible, so the stream carries every byte.
		let mut bytes = vec![0; SIZE];
		let mut state = hash([index]);
		for chunk in bytes.chunks_mut(32) {
			chunk.copy_from_slice(&state.as_bytes()[..chunk.len()]);
			state = hash(state.as_bytes());
		}
		hub.client()
			.commit(submission(hash([index]), &bytes, None))
			.await
			.unwrap();
	}
	let clients: Vec<_> = (0..4).map(|_| hub_client(&hub)).collect();
	let mut restores = tokio::task::JoinSet::new();
	for client in &clients {
		for index in 0..ACTIONS {
			let endpoint = client.endpoint.clone();
			let dest = client.path(&format!("restored-{index}"));
			restores.spawn(async move {
				let mut hit = Client::new(endpoint, Namespace::Local)
					.lookup(hash([index]))
					.await
					.unwrap()
					.unwrap();
				hit.restore(1, dest.clone()).await.unwrap();
				hit.finish(true).await.unwrap();
				assert_eq!(fs::metadata(dest).unwrap().len(), SIZE as u64);
			});
		}
	}
	restores.join_all().await;
	let peak = peak_rss(hub.child.id());
	assert!(peak < 256 * 1024 * 1024, "hub peaked at {peak} bytes");
	eprintln!("hub peak RSS {} MiB", peak / 1024 / 1024);
}

#[test]
fn hub_and_remote_flags_are_checked() {
	let (root, socket) = daemon_paths();
	let run = |args: &[&str]| {
		Command::new(env!("CARGO_BIN_EXE_vangod"))
			.arg("--socket")
			.arg(&socket)
			.args(["serve", "--directory"])
			.arg(root.path().join("cache"))
			.args(args)
			.output()
			.unwrap()
	};
	let error = |args: &[&str]| {
		let output = run(args);
		assert!(output.stdout.is_empty() && !output.status.success());
		String::from_utf8(output.stderr).unwrap()
	};
	assert!(error(&["--hub", "127.0.0.1:0", "--hub-cert", "cert"]).contains("--hub-key"));
	assert!(error(&["--hub", "127.0.0.1:0", "--hub-ca", "ca"]).contains("--hub-cert"));
	assert!(
		error(&[
			"--remote",
			"http://localhost",
			"--remote-token",
			"token",
			"--remote-ca",
			"roots"
		])
		.contains("require https://")
	);
	assert!(error(&["--hub", "127.0.0.1:0"]).contains("the hub needs bearer tokens or OIDC owners"));
	assert!(error(&["--remote", "http://127.0.0.1:1"]).contains("needs --remote-token"));
	assert!(error(&["--remote", "ftp://cache", "--remote-token", "/dev/null"]).contains("http:// or https://"));
}

#[tokio::test]
async fn local_only_results_never_cross_the_hub() {
	let hub = hub();
	let peer = hub_client(&hub);
	let key = hash("session");
	let invocation = hash("compiler");
	let inputs = InputSet::default();
	for daemon in [&peer, &hub] {
		let client = daemon.client();
		let observation = Observation {
			invocation,
			inputs: inputs.clone(),
		};
		let mut seed = submission(key, b"seed", Some(observation));
		seed.local_only = true;
		client.commit(seed).await.unwrap();
		assert_eq!(client.flush().await.unwrap().stored, 0);
		assert_eq!(client.input_sets_local(invocation).await.unwrap(), vec![inputs.clone()]);
		client
			.lookup_local(key)
			.await
			.unwrap()
			.unwrap()
			.finish(true)
			.await
			.unwrap();
	}
	let cold = hub_client(&hub);
	assert!(cold.client().lookup(key).await.unwrap().is_none());
	assert!(cold.client().input_sets(invocation).await.unwrap().is_empty());

	// A shared result on the hub must also be invisible to a local-only request.
	let observation = Observation { invocation, inputs };
	hub.client()
		.commit(submission(key, b"shared", Some(observation)))
		.await
		.unwrap();
	assert!(cold.client().lookup_local(key).await.unwrap().is_none());
	assert!(cold.client().input_sets_local(invocation).await.unwrap().is_empty());
	assert_eq!(restore(&cold, key).await.unwrap(), b"shared");
}

#[tokio::test]
async fn hub_tls_and_mutual_tls() {
	let root = tempfile::tempdir().unwrap();
	let file = |name: &str, data: &str| {
		let path = root.path().join(name);
		fs::write(&path, data).unwrap();
		path.to_str().unwrap().to_owned()
	};
	let server = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
	let cert = file("server.pem", &server.cert.pem());
	let key = file("key.pem", &server.signing_key.serialize_pem());
	let client = rcgen::generate_simple_self_signed(vec!["peer".into()]).unwrap();
	let ca = file("client.pem", &client.cert.pem());
	let identity = file(
		"identity.pem",
		&(client.cert.pem() + &client.signing_key.serialize_pem()),
	);
	let tokens = file("tokens", &format!(r#"{{"{}":{{"write":["local"]}}}}"#, hash("secret")));
	let token = file("token", "secret");
	for mutual in [false, true] {
		let mut args = vec![
			"--hub",
			"127.0.0.1:0",
			"--hub-tokens",
			&tokens,
			"--hub-cert",
			&cert,
			"--hub-key",
			&key,
		];
		if mutual {
			args.extend(["--hub-ca", &ca]);
		}
		let hub = Daemon::start(&args, &[]);
		let url = hub.hub.as_ref().unwrap().replace("http:", "https:");
		let mut args = vec!["--remote", &url, "--remote-token", &token, "--remote-ca", &cert];
		if mutual {
			args.extend(["--remote-identity", &identity]);
		}
		let peer = Daemon::start(&args, &[]);
		peer.client()
			.commit(submission(hash("tls"), b"data", None))
			.await
			.unwrap();
		assert_eq!(peer.client().flush().await.unwrap().stored, 1);
		if mutual {
			let stranger = rcgen::generate_simple_self_signed(vec!["other".into()]).unwrap();
			let pem = stranger.cert.pem() + &stranger.signing_key.serialize_pem();
			for identity in [None, Some(reqwest::Identity::from_pem(pem.as_bytes()).unwrap())] {
				let mut builder = reqwest::Client::builder()
					.http2_prior_knowledge()
					.tls_certs_only([reqwest::Certificate::from_der(server.cert.der()).unwrap()]);
				if let Some(identity) = identity {
					builder = builder.identity(identity);
				}
				assert!(
					builder
						.build()
						.unwrap()
						.get(format!("{url}/v1/health"))
						.send()
						.await
						.is_err()
				);
			}
		}
	}
}

#[tokio::test]
async fn rotating_hub_tokens_preserves_a_live_lease() {
	let root = tempfile::tempdir().unwrap();
	let path = root.path().join("tokens");
	let grants = |token: &str| format!(r#"{{"{}":{{"read":["local"]}}}}"#, hash(token));
	fs::write(&path, "{}").unwrap();
	let hub = Daemon::start(&["--hub", "127.0.0.1:0", "--hub-tokens", path.to_str().unwrap()], &[]);
	let key = hash("leased");
	hub.client()
		.commit(submission(key, &blob(7, 1024 * 1024), None))
		.await
		.unwrap();
	let http = reqwest::Client::builder().http2_prior_knowledge().build().unwrap();
	let base = format!("{}/v1/local", hub.hub.as_ref().unwrap());
	let get = |token: &str, path: &str| http.get(format!("{base}/{path}")).bearer_auth(token).send();
	let action = format!("ac/{key}");
	assert_eq!(get("old", &action).await.unwrap().status(), StatusCode::UNAUTHORIZED);
	fs::write(&path, grants("old")).unwrap();
	let wait_for = async |resource: &str, token: &str, expected: StatusCode| {
		tokio::time::timeout(Duration::from_secs(5), async {
			loop {
				let response = get(token, resource).await.unwrap();
				let status = response.status();
				assert!(matches!(status, StatusCode::OK | StatusCode::UNAUTHORIZED));
				if status == expected {
					return response;
				}
				tokio::time::sleep(Duration::from_millis(25)).await;
			}
		})
		.await
		.unwrap()
	};
	let hit = wait_for(&action, "old", StatusCode::OK).await;
	let lease = hit.headers()["x-vango-lease"].to_str().unwrap().to_owned();
	hit.bytes().await.unwrap();
	let output = format!("lease/{lease}/1");
	assert_eq!(get("new", &output).await.unwrap().status(), StatusCode::UNAUTHORIZED);
	let next = root.path().join("next");
	fs::write(&next, grants("new")).unwrap();
	fs::File::options()
		.write(true)
		.open(&next)
		.unwrap()
		.set_modified(path.metadata().unwrap().modified().unwrap())
		.unwrap();
	fs::rename(next, &path).unwrap();
	let response = wait_for(&output, "new", StatusCode::OK).await;
	assert!(!response.bytes().await.unwrap().is_empty());
	assert_eq!(get("old", &output).await.unwrap().status(), StatusCode::UNAUTHORIZED);
	#[cfg(unix)]
	{
		fs::write(&path, "{}").unwrap();
		assert!(
			Command::new("kill")
				.arg("-HUP")
				.arg(hub.child.id().to_string())
				.status()
				.unwrap()
				.success()
		);
		wait_for(&output, "new", StatusCode::UNAUTHORIZED).await;
	}
}
