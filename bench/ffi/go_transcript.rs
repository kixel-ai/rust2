//! The native reference for `ffi/moq/moq.go`: the same calls on the stand-in's API, printing the
//! same lines, which the Go consumers' output must equal byte for byte.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::Thread;
use std::time::{Duration, Instant};

use moq::{hang, mux, tokio};

type AnyError = Box<dyn std::error::Error>;

struct Unpark(Thread);

impl Wake for Unpark {
	fn wake(self: Arc<Self>) {
		self.0.unpark();
	}
}

fn block_on<F: Future>(future: F) -> F::Output {
	let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
	let mut future = pin!(future);
	let deadline = Instant::now() + Duration::from_secs(30);
	while Instant::now() < deadline {
		if let Poll::Ready(output) = future.as_mut().poll(&mut Context::from_waker(&waker)) {
			return output;
		}
		std::thread::park_timeout(deadline.saturating_duration_since(Instant::now()));
	}
	panic!("stalled");
}

fn hex(bytes: &[u8]) -> String {
	bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Runs an origin's driver on a thread of its own until it finishes, returning its error.
fn drive(mut driver: moq::origin::Driver) -> std::thread::JoinHandle<moq::Error> {
	std::thread::spawn(move || {
		let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
		let waiter = moq::Waiter::new(waker);
		loop {
			let now = moq::clock::now();
			match driver.poll(now, &waiter) {
				Err(err) => return err,
				Ok(Some(next)) => std::thread::park_timeout(next.saturating_duration_since(now)),
				Ok(None) => std::thread::park(),
			}
		}
	})
}

fn tracks() -> Result<(), AnyError> {
	let broadcast = moq::broadcast::Info::new().produce();
	let mut track = broadcast.create_track("video", None).unwrap();
	println!("track {}", track.name());
	println!("duplicate {}", broadcast.create_track("video", None).is_none());
	let mut subscriber = block_on(async { track.consume().subscribe(None).await })?;
	let info = moq::frame::Info { size: 5, timestamp: moq::Timestamp::unscaled(0) };
	let mut first_frame = track.append_frame(info)?;
	let mut first = block_on(subscriber.recv_group())?.unwrap();
	println!("group {}", first.index());
	first_frame.write(&b"hello"[..])?;
	let mut writer = first_frame.finish()?;
	let hello = block_on(first.read_frame())?.unwrap();
	println!("frame {} scaled {}", hex(&hello.payload), hello.timestamp.scale().is_some());

	let at = moq::Timestamp::from_millis(1500)?;
	let second = moq::Timestamp::from_secs(1)?;
	let key = moq::Timestamp::unscaled(0);
	println!("seconds {}", at.as_secs()?);
	println!("order {}", second.partial_cmp(&at).unwrap() as i8);
	println!("ordered {}", key.partial_cmp(&at).is_some());
	println!("late {}", writer.write_frame(moq::frame::Frame::new(at, &b"late"[..])).unwrap_err());
	writer.write_frame(moq::frame::Frame::new(key, &b"\xffworld"[..]))?;
	writer.finish()?;
	println!("last {}", hex(&block_on(first.read_frame())?.unwrap().payload));
	println!("end {}", block_on(first.read_frame())?.is_none());
	Ok(())
}

fn origins() -> Result<(), AnyError> {
	let (origin, driver) = moq::origin::Producer::new(moq::origin::Config::default());
	let finished = drive(driver);
	println!("root {:?}", origin.root().as_str());
	let mut prefixes = moq::Prefixes::new();
	println!("inserted {}", prefixes.insert(moq::Prefix::all().rooted("alice")?));
	let scoped = origin.scope("room", &prefixes)?;
	println!("scope {} {}", scoped.root(), scoped.absolute("alice")?);
	println!("allowed {} {}", scoped.allowed().matches("alice/cam"), scoped.allowed().matches("bob"));
	println!("consumer {}", scoped.consume().absolute("bob")?);
	drop(scoped);

	let publication = origin.route("room/alice", moq::origin::RouteOptions::default())?;
	let path = publication.broadcast().info().path.clone();
	drop(publication);
	println!("path {path}");
	println!("empty {}", moq::Path::new("/cam/").unwrap_err());
	let cam = moq::Path::new("cam")?;
	let joined = path.join(&cam)?;
	println!("joined {joined}");
	println!("stripped {} {}", joined.strip_prefix(&path).unwrap(), path.strip_prefix(&joined).is_none());
	println!("resolved {}", joined.resolve(&moq::path::Relative::new("../bob")?)?);
	drop(origin);
	println!("driver {}", finished.join().unwrap());
	Ok(())
}

fn media() -> Result<(), AnyError> {
	let head = b"OpusHead\x01\x02\x38\x01\x44\xac\0\0\0\0\0";
	let audio = mux::codec::opus::config(head)?;
	println!("opus {} {} {}", audio.sample_rate, audio.channel_count, hex(audio.description.as_deref().unwrap()));
	println!("truncated {}", mux::codec::opus::config(&head[..8]).unwrap_err());

	let mut publisher = moq::broadcast::Info::new().produce();
	let config = mux::catalog::Config::default()
		.with_catalog(hang::Catalog::<hang::catalog::Extra>::default());
	let mut catalog = mux::catalog::Producer::new(&mut publisher, config)?;
	println!("claimed {}", catalog.is_claimed::<hang::catalog::JsonConfig>("status"));
	let info = moq::track::Info::default().with_timescale(moq::Timescale::MILLI);
	let track = publisher.create_track("status", info).unwrap();
	let mut status = catalog.json_snapshot(track, mux::json::Config::default(), mux::json::Options::default())?;
	println!("claimed {}", catalog.is_claimed::<hang::catalog::JsonConfig>("status"));
	// The section's value names serde_json's type, which the stand-in does not re-export.
	let mut on = hang::catalog::Extra::default();
	on.set("on", r#"{"on": true}"#.parse()?)?;
	status.update(on.get("on").unwrap(), moq::Timestamp::from_millis(1)?)?;
	let mut latest = block_on(status.consume().recv_group())?.unwrap();
	println!("snapshot {}", String::from_utf8(block_on(latest.read_frame())?.unwrap().payload.to_vec())?);
	let section = r#"{"v": [1, true]}"#.parse()?;
	let at = catalog.next_timestamp();
	catalog.mutate(|lent| lent.ext.set("app", section).unwrap(), at)?;
	let at = catalog.next_timestamp();
	catalog.mutate(
		|lent| {
			println!("lists {}", lent.to_json().unwrap().contains("\"status\""));
			println!("section {}", lent.ext.get("app").unwrap());
		},
		at,
	)?;
	let mut extra = hang::catalog::Extra::default();
	let mut set = |text: &str| -> Result<(), AnyError> { Ok(extra.set("json", text.parse()?)?) };
	println!("malformed {}", set(r#"{"v":"#).unwrap_err());
	println!("reserved {}", set("1").unwrap_err());
	Ok(())
}

fn configs() -> Result<(), AnyError> {
	println!("connect {}", tokio::ConnectError::Unauthorized);
	let mut connect = tokio::connect::Config::default();
	let mut parse = |text: &str| -> Result<(), AnyError> {
		connect.url = Some(text.parse()?);
		Ok(())
	};
	println!("relative {}", parse("relay.example").unwrap_err());
	parse("https://relay.example:4443/demo")?;
	println!("url {}", connect.url.unwrap());
	println!("alpns {}", moq::ALPNS.join(","));
	println!("versions {}", moq::Versions::default().alpns().join(","));
	println!("bind {}", tokio::listen::Bind::Addr("[::1]:4443".parse()?));
	println!("bind {}", tokio::listen::Bind::Addr("127.0.0.1:0".parse()?));
	Ok(())
}

/// A session over QUIC on moq-tokio's fallback runtime, as a program with no runtime runs it.
fn session() -> Result<(), AnyError> {
	let served = tokio::origin::spawn();
	let live = served.route("live", moq::origin::RouteOptions::default())?;
	let mut track = live.broadcast().create_track("video", None).unwrap();
	track.write_frame(moq::frame::Frame::new(moq::Timestamp::unscaled(0), &b"hello"[..]))?;

	let mut config = tokio::server::Config::default();
	config.listen.bind = Some(tokio::listen::Bind::Addr("[::]:0".parse()?));
	config.listen.tls.generate = vec!["localhost".into()];
	let server = config.init()?;
	let port = server.local_addr().unwrap().port();
	let consumer = served.consume();
	std::thread::spawn(move || block_on(server.serve_publish(consumer)));

	let mut config = tokio::client::Config::default();
	config.connect.url = Some(format!("moqt://localhost:{port}").parse()?);
	config.connect.tls.insecure = Some(true);
	let client = config.init()?;
	let received = tokio::origin::spawn();
	let remote = received.consume();
	let connecting = client.clone().with_reconnect(false).consume(received).unwrap();
	let established = block_on(kio::wait(|waiter| connecting.poll_established(waiter)))?;
	let broadcast = block_on(async { remote.request("live", None).await })?;
	let mut subscriber = block_on(async { broadcast.track("video")?.subscribe(None).await })?;
	let frame = block_on(async { subscriber.recv_group().await?.unwrap().read_frame().await })?.unwrap();
	println!("session {}", hex(&frame.payload));
	println!("closed {}", block_on(established.close()).is_ok());
	block_on(client.close());
	Ok(())
}

fn main() -> Result<(), AnyError> {
	tracks()?;
	origins()?;
	media()?;
	configs()?;
	session()?;
	println!("ok");
	Ok(())
}
