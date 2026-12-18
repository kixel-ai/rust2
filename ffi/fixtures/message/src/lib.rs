//! Typed messages a crate posts and receives through rust2-web-message: packed as the
//! plain values TypeScript names, each object they hold transferred rather than copied,
//! across a `MessagePort` or a `Worker`, whose own module answers through its global scope.

use rust2_web_host::Js;
use rust2_web_message::{
	ArrayBuffer, Handle, Message, MessagePort, OffscreenCanvas, ReadableStream, Receiver, Value, VideoFrame, Worker,
	post,
};

/// A message of every plain kind, at the edges of what each Rust type holds.
#[derive(Message, Clone, Debug, PartialEq)]
struct Hello {
	text: String,
	big: u64,
	wide: i128,
	small: i8,
	ratio: f32,
	missing: Option<u32>,
	list: Vec<i32>,
	bytes: Vec<u8>,
	letter: char,
	shape: Shape,
}

#[derive(Message, Clone, Debug, PartialEq)]
enum Shape {
	Dot,
	Line(u8, u8),
}

fn hello() -> Hello {
	Hello {
		text: "héllo 😀".into(),
		big: u64::MAX,
		wide: i128::MIN,
		small: -128,
		ratio: 0.1,
		missing: None,
		list: vec![i32::MIN, 0, i32::MAX],
		bytes: vec![0, 7, 255],
		letter: 'λ',
		shape: Shape::Line(1, 255),
	}
}

/// What crosses between the sides.
#[derive(Message)]
enum Msg {
	/// A worker's module listens.
	Ready,
	Hello(Hello),
	Buffer(Js<ArrayBuffer>),
	Port(Js<MessagePort>),
	Stream(Js<ReadableStream>),
	Frame(Js<VideoFrame>),
	Canvas(Js<OffscreenCanvas>),
	Pair {
		frame: Js<VideoFrame>,
		buffer: Js<ArrayBuffer>,
	},
}

/// Where a [`Link`] posts.
enum Target {
	Port(Js<MessagePort>),
	Worker(Js<Worker>),
}

/// One side of a port or a worker: what Rust posts there, and receives from it.
pub struct Link {
	target: Target,
	receiver: Receiver<Msg>,
}

impl Link {
	/// Post to and receive from `port`.
	pub fn port(port: Js<MessagePort>) -> Self {
		let receiver = Receiver::new(&port);
		Self {
			target: Target::Port(port),
			receiver,
		}
	}

	/// Post to and receive from `worker`.
	pub fn worker(worker: Js<Worker>) -> Self {
		let receiver = Receiver::new(&worker);
		Self {
			target: Target::Worker(worker),
			receiver,
		}
	}

	fn post(&self, msg: impl Message) -> Result<(), String> {
		match &self.target {
			Target::Port(port) => post(port, msg),
			Target::Worker(worker) => post(worker, msg),
		}
		.map_err(|e| e.to_string())
	}

	/// The next message, or why it is none.
	async fn next(&mut self) -> Result<Msg, String> {
		self.receiver.recv().await.map_err(|e| e.to_string())
	}

	/// Once the worker's module listens.
	pub async fn ready(&mut self) -> Result<(), String> {
		match self.next().await? {
			Msg::Ready => Ok(()),
			_ => Err("another message than Ready".into()),
		}
	}

	/// Post a [`Hello`].
	pub fn hello(&self) -> Result<(), String> {
		self.post(Msg::Hello(hello()))
	}

	/// Whether the next message is the [`Hello`] [`Self::hello`] posts, exactly.
	pub async fn hello_back(&mut self) -> Result<bool, String> {
		match self.next().await? {
			Msg::Hello(back) => Ok(back == hello()),
			_ => Err("another message than Hello".into()),
		}
	}

	/// The next message's error, or `"ok"` if it is one.
	pub async fn error(&mut self) -> String {
		match self.next().await {
			Ok(_) => "ok".into(),
			Err(e) => e,
		}
	}

	/// Post `depth` arrays, each inside the next.
	pub fn send_nested(&self, depth: u32) -> Result<(), String> {
		self.post((0..depth).fold(Value::Null, |inside, _| Value::Array(vec![inside])))
	}

	/// Post `buffer`, transferring it.
	pub fn send_buffer(&self, buffer: Js<ArrayBuffer>) -> Result<(), String> {
		self.post(Msg::Buffer(buffer))
	}

	/// Post a new buffer of a copy of `bytes`.
	pub fn send_bytes(&self, bytes: Vec<u8>) -> Result<(), String> {
		self.post(Msg::Buffer(rust2_web_message::buffer(&bytes)))
	}

	/// The next message's buffer.
	pub async fn recv_buffer(&mut self) -> Result<Js<ArrayBuffer>, String> {
		match self.next().await? {
			Msg::Buffer(buffer) => Ok(buffer),
			_ => Err("another message than Buffer".into()),
		}
	}

	/// A copy of the next message's buffer's bytes.
	pub async fn recv_bytes(&mut self) -> Result<Vec<u8>, String> {
		Ok(rust2_web_message::bytes(&self.recv_buffer().await?))
	}

	/// Post `port`, transferring it.
	pub fn send_port(&self, port: Js<MessagePort>) -> Result<(), String> {
		self.post(Msg::Port(port))
	}

	/// The next message's port.
	pub async fn recv_port(&mut self) -> Result<Js<MessagePort>, String> {
		match self.next().await? {
			Msg::Port(port) => Ok(port),
			_ => Err("another message than Port".into()),
		}
	}

	/// Post `stream`, transferring it.
	pub fn send_stream(&self, stream: Js<ReadableStream>) -> Result<(), String> {
		self.post(Msg::Stream(stream))
	}

	/// The next message's stream.
	pub async fn recv_stream(&mut self) -> Result<Js<ReadableStream>, String> {
		match self.next().await? {
			Msg::Stream(stream) => Ok(stream),
			_ => Err("another message than Stream".into()),
		}
	}

	/// Post `frame`, transferring it.
	pub fn send_frame(&self, frame: Js<VideoFrame>) -> Result<(), String> {
		self.post(Msg::Frame(frame))
	}

	/// The next message's frame.
	pub async fn recv_frame(&mut self) -> Result<Js<VideoFrame>, String> {
		match self.next().await? {
			Msg::Frame(frame) => Ok(frame),
			_ => Err("another message than Frame".into()),
		}
	}

	/// Post `frame` and `buffer` in one message, transferring both.
	pub fn send_pair(&self, frame: Js<VideoFrame>, buffer: Js<ArrayBuffer>) -> Result<(), String> {
		self.post(Msg::Pair { frame, buffer })
	}

	/// Post `canvas`, transferring it.
	pub fn send_canvas(&self, canvas: Js<OffscreenCanvas>) -> Result<(), String> {
		self.post(Msg::Canvas(canvas))
	}

	/// The next message's canvas.
	pub async fn recv_canvas(&mut self) -> Result<Js<OffscreenCanvas>, String> {
		match self.next().await? {
			Msg::Canvas(canvas) => Ok(canvas),
			_ => Err("another message than Canvas".into()),
		}
	}
}

/// Whether this module runs in a dedicated worker.
pub fn in_worker() -> bool {
	rust2_web_message::scope().is_some()
}

/// In a dedicated worker: say it listens, then post each of the next `count` messages back
/// as it arrived, each object it holds transferred twice.
pub async fn serve(count: u32) -> Result<(), String> {
	let scope = rust2_web_message::scope().ok_or("no worker runs this module")?;
	let mut receiver = Receiver::<Msg>::new(&scope);
	post(&scope, Msg::Ready).map_err(|e| e.to_string())?;
	for _ in 0..count {
		let msg = receiver.recv().await.map_err(|e| e.to_string())?;
		post(&scope, msg).map_err(|e| e.to_string())?;
	}
	Ok(())
}

/// A copy of `buffer`'s bytes, none once a post detached it.
pub fn read(buffer: &Js<ArrayBuffer>) -> Vec<u8> {
	rust2_web_message::bytes(buffer)
}

/// Post the next message `from` receives to `to` as it arrived, any value at all: each
/// object it holds of a `Transferable` class is transferred, and any other cloned.
pub async fn forward(from: Js<MessagePort>, to: Js<MessagePort>) -> Result<(), String> {
	let value = Receiver::<Value>::new(&from).recv().await.map_err(|e| e.to_string())?;
	post(&to, value).map_err(|e| e.to_string())
}

/// Post `frame` to `to` as a clone, which leaves Rust's to close as it drops.
pub fn post_clone(to: Js<MessagePort>, frame: Js<VideoFrame>) -> Result<(), String> {
	post(&to, Value::Handle(Handle::clone_of(frame))).map_err(|e| e.to_string())
}

/// Panic, which aborts the module.
pub fn crash() {
	panic!("the fixture crashed");
}
