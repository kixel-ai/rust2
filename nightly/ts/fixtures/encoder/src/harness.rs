//! The one entry point both sides of the differential test run: native Rust built for
//! wasm32 and run through wasm-bindgen's CLI, and its TypeScript translation, in one
//! browser. It reports each step as a line of text, so the two sides agree only if each
//! step does: closures called from JS, promises awaited and made, tasks spawned, and
//! web-codecs' video and audio encoders and decoders, as published.

use std::cell::RefCell;
use std::fmt::Write;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;

use js_sys::{Array, Function, Promise};
use wasm_bindgen::closure::ScopedClosure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};

use web_codecs::{
	AudioCopy, AudioCopyOptions, AudioData, AudioDecoderConfig, AudioEncoderConfig, Dimensions, EncodedFrame, Error,
	VideoBitrateMode, VideoColorPrimaries, VideoColorSpaceConfig, VideoDecoderConfig, VideoEncodeOptions,
	VideoEncoderConfig, VideoFrame, VideoMatrixCoefficients, VideoTransferCharacteristics,
};

/// Run every step, to a promise of the report.
pub fn run() -> Promise {
	future_to_promise(async {
		let mut out = String::new();
		closures(&mut out);
		futures(&mut out).await;
		let (config, frames) = encode(&mut out).await;
		decode(&mut out, config, frames).await;
		failure(&mut out).await;
		audio_data(&mut out);
		let (config, frames) = audio_encode(&mut out).await;
		audio_decode(&mut out, config, frames).await;
		Ok(JsValue::from(out))
	})
}

/// What JS threw or gave, as text the same on both sides: an error's name and message,
/// never its stack, which names where it was thrown.
fn text(v: &JsValue) -> String {
	match v.dyn_ref::<js_sys::Error>() {
		Some(e) => format!("{}: {}", String::from(e.name()), String::from(e.message())),
		None => format!("{v:?}"),
	}
}

/// What a call of a JS function gave, or threw.
fn called(r: Result<JsValue, JsValue>) -> String {
	match r {
		Ok(v) => format!("ok {}", text(&v)),
		Err(e) => format!("threw {}", text(&e)),
	}
}

/// The function a closure is, to call from Rust as JS does.
fn function<T: ?Sized>(c: &ScopedClosure<'_, T>) -> Function {
	c.as_ref().clone().unchecked_into()
}

/// Log `line`, made before the log is borrowed: what made it may log too.
fn note(log: &RefCell<Vec<String>>, line: String) {
	log.borrow_mut().push(line);
}

/// An object whose `valueOf` counts its calls in its `n`.
fn counted() -> JsValue {
	Function::new_no_args("return { n: 0, valueOf() { this.n += 1; return 7; } };")
		.call0(&JsValue::NULL)
		.unwrap()
}

/// A value whose drop is logged, so the log shows when a closure holding it drops.
struct Noisy(Rc<RefCell<Vec<String>>>, &'static str);

impl Drop for Noisy {
	fn drop(&mut self) {
		self.0.borrow_mut().push(format!("drop {}", self.1));
	}
}

fn closures(out: &mut String) {
	let log = Rc::new(RefCell::new(Vec::new()));

	// An `FnMut` keeps its state between calls, and converts its argument and result.
	let mut count = 0;
	let counter = Closure::wrap(Box::new(move |x: u32| -> u32 {
		count += 1;
		x * 2 + count
	}) as Box<dyn FnMut(u32) -> u32>);
	let f = function(&counter);
	writeln!(out, "counter {}", called(f.call1(&JsValue::NULL, &3.into()))).unwrap();
	writeln!(out, "counter {}", called(f.call1(&JsValue::NULL, &4.into()))).unwrap();
	writeln!(out, "counter {}", called(f.call1(&JsValue::NULL, &"x".into()))).unwrap();
	drop(counter);
	writeln!(out, "dropped {}", called(f.call1(&JsValue::NULL, &3.into()))).unwrap();
	// A call converts its arguments before it finds the closure dropped, as WASM's ABI
	// coerces them before the closure's code runs: a `BigInt` can't be a `u32`, and an
	// object's `valueOf` runs.
	let bigint = called(f.call1(&JsValue::NULL, &JsValue::from(1u64)));
	writeln!(out, "dropped bigint {bigint}").unwrap();
	let counted = counted();
	writeln!(out, "dropped object {}", called(f.call1(&JsValue::NULL, &counted))).unwrap();
	let n = js_sys::Reflect::get(&counted, &"n".into());
	writeln!(out, "dropped coerced {}", called(n)).unwrap();

	// An `FnMut` called again while it runs throws, and a `Fn` runs again.
	let again = Rc::new(RefCell::new(None::<Function>));
	let inner = again.clone();
	let reentrant = Closure::<dyn FnMut(u32) -> JsValue>::new(move |x: u32| -> JsValue {
		match x {
			0 => "bottom".into(),
			_ => called(inner.borrow().as_ref().unwrap().call1(&JsValue::NULL, &(x - 1).into())).into(),
		}
	});
	*again.borrow_mut() = Some(function(&reentrant));
	writeln!(
		out,
		"fn mut {}",
		called(function(&reentrant).call1(&JsValue::NULL, &1.into()))
	)
	.unwrap();
	let inner = again.clone();
	let shared = Closure::<dyn Fn(u32) -> JsValue>::new(move |x: u32| -> JsValue {
		match x {
			0 => "bottom".into(),
			_ => called(inner.borrow().as_ref().unwrap().call1(&JsValue::NULL, &(x - 1).into())).into(),
		}
	});
	*again.borrow_mut() = Some(function(&shared));
	writeln!(out, "fn {}", called(function(&shared).call1(&JsValue::NULL, &2.into()))).unwrap();
	*again.borrow_mut() = None;
	drop((reentrant, shared));

	// A closure that drops its own `Closure` while it runs drops what it owns once it returns.
	let held = Rc::new(RefCell::new(None::<Closure<dyn FnMut() -> String>>));
	let (inner, noisy, logged) = (held.clone(), Noisy(log.clone(), "self"), log.clone());
	*held.borrow_mut() = Some(Closure::new(move || {
		let _ = &noisy;
		drop(inner.borrow_mut().take());
		logged.borrow_mut().push("taken".into());
		"returned".to_string()
	}));
	let f = function(held.borrow().as_ref().unwrap());
	note(&log, called(f.call0(&JsValue::NULL)));
	note(&log, called(f.call0(&JsValue::NULL)));

	// `forget` and `into_js_value` keep a closure alive, and what it owns undropped.
	let noisy = Noisy(log.clone(), "forgotten");
	let forgotten = Closure::<dyn Fn() -> u32>::new(move || noisy.1.len() as u32);
	let f = function(&forgotten);
	forgotten.forget();
	note(&log, format!("forgotten {}", called(f.call0(&JsValue::NULL))));
	let noisy = Noisy(log.clone(), "leaked");
	let f: Function = Closure::<dyn Fn() -> u32>::new(move || noisy.1.len() as u32)
		.into_js_value()
		.unchecked_into();
	note(&log, format!("leaked {}", called(f.call0(&JsValue::NULL))));

	// A once closure runs once.
	let noisy = Noisy(log.clone(), "once");
	let once = Closure::once(move |s: String| -> String {
		let _ = &noisy;
		format!("{s}!")
	});
	let f = function(&once);
	note(&log, format!("once {}", called(f.call1(&JsValue::NULL, &"a".into()))));
	note(&log, format!("once {}", called(f.call1(&JsValue::NULL, &"b".into()))));
	drop(once);
	let noisy = Noisy(log.clone(), "once_into_js");
	let f: Function = Closure::once_into_js(move |x: f64| -> f64 {
		let _ = &noisy;
		x / 2.0
	})
	.unchecked_into();
	note(
		&log,
		format!("once_into_js {}", called(f.call1(&JsValue::NULL, &5.into()))),
	);
	note(
		&log,
		format!("once_into_js {}", called(f.call1(&JsValue::NULL, &5.into()))),
	);

	// A closure's `Err` is thrown, and its `Ok` returned.
	let fallible = Closure::<dyn Fn(i32) -> Result<i32, JsValue>>::new(|x: i32| match x {
		0 => Err(js_sys::Error::new("zero").into()),
		_ => Ok(100 / x),
	});
	let f = function(&fallible);
	writeln!(out, "fallible {}", called(f.call1(&JsValue::NULL, &4.into()))).unwrap();
	writeln!(out, "fallible {}", called(f.call1(&JsValue::NULL, &0.into()))).unwrap();
	drop(fallible);

	// A borrowed closure, valid until its `ScopedClosure` drops.
	let mut sum = 0;
	let f = {
		let mut add = |x: u32| sum += x;
		let scoped = ScopedClosure::borrow_mut(&mut add);
		let f = function(&scoped);
		writeln!(out, "borrowed {}", called(f.call1(&JsValue::NULL, &5.into()))).unwrap();
		f
	};
	writeln!(out, "borrowed {}", called(f.call1(&JsValue::NULL, &6.into()))).unwrap();
	let bigint = called(f.call1(&JsValue::NULL, &JsValue::from(1u64)));
	writeln!(out, "borrowed bigint {bigint}").unwrap();
	writeln!(out, "sum {sum}").unwrap();

	// A closure an import borrows only for the call, whose arguments convert from JS.
	let items = Array::of3(&1.into(), &"two".into(), &3.5.into());
	let mut seen = Vec::new();
	items.for_each(&mut |v, i, all| seen.push(format!("{i}:{}/{}", text(&v), all.length())));
	writeln!(out, "for_each {}", seen.join(" ")).unwrap();

	for line in log.borrow().iter() {
		writeln!(out, "log {line}").unwrap();
	}
}

async fn futures(out: &mut String) {
	// A promise's value and its rejection, awaited.
	let resolved = JsFuture::from(Promise::resolve(&JsValue::from(5))).await;
	writeln!(out, "resolved {}", called(resolved)).unwrap();
	let rejected = JsFuture::from(Promise::reject(&js_sys::Error::new("no").into())).await;
	writeln!(out, "rejected {}", called(rejected)).unwrap();
	let awaited = Promise::resolve(&JsValue::from("into")).await;
	writeln!(out, "awaited {}", called(awaited)).unwrap();

	// A future's promise settles with its result.
	let ok = JsFuture::from(future_to_promise(async { Ok(JsValue::from(7)) })).await;
	writeln!(out, "future ok {}", called(ok)).unwrap();
	let err = JsFuture::from(future_to_promise(async { Err(JsValue::from("bad")) })).await;
	writeln!(out, "future err {}", called(err)).unwrap();

	// Spawned tasks, which run in order with this one, on the microtasks they queue.
	let log = Rc::new(RefCell::new(Vec::new()));
	for name in ["a", "b"] {
		let log = log.clone();
		spawn_local(async move {
			note(&log, format!("{name}1"));
			let _ = JsFuture::from(Promise::resolve(&JsValue::NULL)).await;
			note(&log, format!("{name}2"));
			let _ = JsFuture::from(Promise::resolve(&JsValue::NULL)).await;
			note(&log, format!("{name}3"));
		});
	}
	spawn_local(Countdown(log.clone(), 2));
	log.borrow_mut().push("m1".into());
	for _ in 0..3 {
		let _ = JsFuture::from(Promise::resolve(&JsValue::NULL)).await;
		log.borrow_mut().push("m".into());
	}
	writeln!(out, "tasks {}", log.borrow().join(" ")).unwrap();
}

/// A crate's own future, which wakes itself until its count runs out, logging each poll
/// and its drop.
struct Countdown(Rc<RefCell<Vec<String>>>, u32);

impl Future for Countdown {
	type Output = ();

	fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
		let left = self.1;
		self.0.borrow_mut().push(format!("c{left}"));
		if left == 0 {
			return Poll::Ready(());
		}
		self.1 -= 1;
		cx.waker().wake_by_ref();
		Poll::Pending
	}
}

impl Drop for Countdown {
	fn drop(&mut self) {
		self.0.borrow_mut().push("c dropped".into());
	}
}

/// What a web-codecs call gave, or why it failed: a JS error by its name and message, as
/// [`text`] shows it, and the crate's own errors by their `Debug` and `Display`.
fn shown<T: std::fmt::Debug>(r: &Result<T, Error>) -> String {
	match r {
		Ok(v) => format!("Ok({v:?})"),
		Err(Error::Unknown(e)) => format!("Err({})", text(e)),
		Err(e) => format!("Err({e:?}: {e})"),
	}
}

/// FNV-1a of `bytes`, which stands in for an encoded payload too long to print.
fn fnv(bytes: &[u8]) -> u64 {
	bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
		(h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
	})
}

/// A 64x64 RGBA frame of a gradient that moves with `i`, 33.333 ms apart.
fn frame(i: u32) -> VideoFrame {
	let mut data = Vec::with_capacity(64 * 64 * 4);
	for y in 0..64u32 {
		for x in 0..64u32 {
			data.extend([(x * 4 + i * 8) as u8, (y * 4) as u8, ((x + y) * 2) as u8, 255]);
		}
	}
	let init = web_sys::VideoFrameBufferInit::new(64, 64, web_sys::VideoPixelFormat::Rgba, (i * 33_333) as i32);
	web_sys::VideoFrame::new_with_u8_slice_and_video_frame_buffer_init(&mut data, &init)
		.unwrap()
		.into()
}

/// Log what an encoder's output gave, keeping its frame in `frames`: false once it ended.
fn drained(
	out: &mut String,
	what: &str,
	frames: &mut Vec<EncodedFrame>,
	r: Result<Option<EncodedFrame>, Error>,
) -> bool {
	match r {
		Ok(Some(frame)) => {
			writeln!(out, "{what} {frame:?} {:016x}", fnv(&frame.payload)).unwrap();
			frames.push(frame);
			true
		}
		r => {
			writeln!(out, "{what} end {}", shown(&r.map(|_| ()))).unwrap();
			false
		}
	}
}

/// Four VP8 frames through `VideoEncoder`, its decoder config and the frames returned for
/// [`decode`]: a forced key frame, two the GOP limit decides, and a forced delta.
async fn encode(out: &mut String) -> (Option<VideoDecoderConfig>, Vec<EncodedFrame>) {
	let mut config = VideoEncoderConfig::new("vp8", Dimensions::new(64, 64));
	config.bitrate = Some(200_000);
	config.framerate = Some(30.0);
	config.latency_optimized = Some(true);
	config.alpha_preserved = Some(false);
	config.bitrate_mode = Some(VideoBitrateMode::Variable);
	config.max_gop_duration = Some(Duration::from_millis(50));
	writeln!(out, "bitrate mode {}", VideoBitrateMode::Variable).unwrap();
	writeln!(out, "valid {}", shown(&config.is_valid())).unwrap();
	writeln!(out, "supported {}", shown(&config.is_supported().await)).unwrap();
	let unsupported = VideoEncoderConfig::new("unsupported", Dimensions::new(64, 64));
	writeln!(out, "unsupported {}", shown(&unsupported.is_supported().await)).unwrap();
	let mut empty = VideoEncoderConfig::new("vp8", Dimensions::new(64, 64));
	empty.display = Some(Dimensions::new(0, 64));
	writeln!(out, "empty valid {}", shown(&empty.is_valid())).unwrap();
	writeln!(out, "empty supported {}", shown(&empty.is_supported().await)).unwrap();

	let (mut encoder, mut encoded) = config.init().unwrap();
	writeln!(out, "codec {}", encoder.config().codec).unwrap();
	for (i, key_frame) in [Some(true), None, None, Some(false)].into_iter().enumerate() {
		let frame = frame(i as u32);
		let options = VideoEncodeOptions { key_frame };
		writeln!(out, "encode {i} {}", shown(&encoder.encode(&frame, options))).unwrap();
	}
	writeln!(out, "queued {}", encoder.queue_size() <= 4).unwrap();
	writeln!(out, "flush {}", shown(&encoder.flush().await)).unwrap();
	let config = encoded.config();
	writeln!(out, "decoder config {config:?}").unwrap();
	// Dropped, the encoder closes and drops its closures, whose sender then closes the channel.
	drop(encoder);
	let mut frames = Vec::new();
	while drained(out, "frame", &mut frames, encoded.frame().await) {}
	(config, frames)
}

/// The encoded frames back through `VideoDecoder`, into frames of their size and time.
async fn decode(out: &mut String, config: Option<VideoDecoderConfig>, frames: Vec<EncodedFrame>) {
	let mut config = config.unwrap_or_else(|| VideoDecoderConfig::new("vp8"));
	writeln!(out, "undisplayed supported {}", shown(&config.is_supported().await)).unwrap();
	config.display = config.resolution;
	config.color_space = Some(
		VideoColorSpaceConfig::new()
			.full_range(false)
			.matrix(VideoMatrixCoefficients::Bt709)
			.primaries(VideoColorPrimaries::Bt709)
			.transfer(VideoTransferCharacteristics::Bt709),
	);
	config.hardware_acceleration = Some(false);
	config.latency_optimized = Some(true);
	writeln!(out, "decode supported {}", shown(&config.is_supported().await)).unwrap();
	let roundtrip = VideoDecoderConfig::from(web_sys::VideoDecoderConfig::from(&config));
	writeln!(out, "decode config {roundtrip:?}").unwrap();

	let (decoder, mut decoded) = config.build().unwrap();
	let mut frames = frames.into_iter();
	// A delta frame first is refused: a decoder starts at a key frame.
	let delta = EncodedFrame {
		payload: Bytes::from_static(&[0; 16]),
		timestamp: Duration::ZERO,
		keyframe: false,
	};
	writeln!(out, "decode delta {}", shown(&decoder.decode(delta))).unwrap();
	for (i, frame) in frames.by_ref().enumerate() {
		writeln!(out, "decode {i} {}", shown(&decoder.decode(frame))).unwrap();
	}
	writeln!(out, "decode queued {}", decoder.queue_size() <= 4).unwrap();
	writeln!(out, "decode flush {}", shown(&decoder.flush().await)).unwrap();
	drop(decoder);
	loop {
		match decoded.next().await {
			Ok(Some(frame)) => {
				let copy = frame.clone();
				writeln!(
					out,
					"decoded {:?} {:?} {:?} {:?}",
					frame.timestamp(),
					frame.duration(),
					frame.dimensions(),
					frame.format(),
				)
				.unwrap();
				// Converting clones the JS frame, so closing what it gives leaves `copy` open.
				let raw: web_sys::VideoFrame = frame.into();
				raw.close();
				writeln!(out, "decoded copy {:?}", copy.dimensions()).unwrap();
			}
			r => {
				writeln!(out, "decoded end {}", shown(&r.map(|_| ()))).unwrap();
				break;
			}
		}
	}
}

/// An encoder and a decoder the browser rejects the config of, through their error
/// callbacks.
async fn failure(out: &mut String) {
	let config = VideoEncoderConfig::new("bogus", Dimensions::new(64, 64));
	let (mut encoder, mut encoded) = config.init().unwrap();
	writeln!(out, "failed {}", shown(&encoded.frame().await)).unwrap();
	let frame = frame(0);
	writeln!(
		out,
		"encode after {}",
		shown(&encoder.encode(&frame, VideoEncodeOptions::default()))
	)
	.unwrap();

	let (decoder, mut decoded) = VideoDecoderConfig::new("bogus").build().unwrap();
	writeln!(
		out,
		"decoder failed {}",
		shown(&decoded.next().await.map(|f| f.is_some()))
	)
	.unwrap();
	writeln!(out, "decoder flush after {}", shown(&decoder.flush().await)).unwrap();

	let (decoder, mut decoded) = AudioDecoderConfig::new("bogus", 2, 48_000).build().unwrap();
	writeln!(
		out,
		"audio decoder failed {}",
		shown(&decoded.next().await.map(|f| f.is_some()))
	)
	.unwrap();
	drop(decoder);
}

/// `count` samples of a tone in each of two channels, from sample `start`.
fn tone(start: usize, count: usize) -> [Vec<f32>; 2] {
	let at = |i: usize, hz: f32| (i as f32 * hz * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
	[
		(start..start + count).map(|i| at(i, 440.0)).collect(),
		(start..start + count).map(|i| at(i, 660.0)).collect(),
	]
}

/// `AudioData` made from Rust's samples and copied back out each way web-codecs offers.
fn audio_data(out: &mut String) {
	let none: [&[f32]; 0] = [];
	let empty = AudioData::new(none.into_iter(), 48_000, Duration::ZERO);
	writeln!(out, "no channels {}", shown(&empty.map(|_| ()))).unwrap();

	let channels = [
		(0..8).map(|i| i as f32 / 8.0).collect::<Vec<_>>(),
		(0..8).map(|i| -(i as f32) / 4.0).collect(),
	];
	let data = AudioData::new(channels.iter().map(Vec::as_slice), 48_000, Duration::from_micros(1_500)).unwrap();
	writeln!(
		out,
		"data {:?} {:?} {} {} {} {:?}",
		data.timestamp(),
		data.duration(),
		data.sample_rate(),
		data.number_of_channels(),
		data.number_of_frames(),
		data.format(),
	)
	.unwrap();

	let mut floats = [0f32; 8];
	let r = AudioCopy::copy_to(&mut floats[..], &data, 1, AudioCopyOptions::default());
	writeln!(out, "copy f32 {} {floats:?}", shown(&r)).unwrap();
	let mut bytes = [0u8; 16];
	let options = AudioCopyOptions {
		offset: 2,
		count: Some(4),
	};
	let r = AudioCopy::copy_to(&mut bytes[..], &data, 0, options);
	writeln!(out, "copy u8 {} {bytes:?}", shown(&r)).unwrap();
	let mut array = js_sys::Uint8Array::new_with_length(8);
	let options = AudioCopyOptions { offset: 6, count: None };
	let r = data.copy_to(&mut array, 1, options);
	writeln!(out, "copy Uint8Array {} {:?}", shown(&r), array.to_vec()).unwrap();
	let mut array = js_sys::Float32Array::new_with_length(8);
	let r = data.copy_to(&mut array, 0, AudioCopyOptions::default());
	writeln!(out, "copy Float32Array {} {:?}", shown(&r), array.to_vec()).unwrap();
	let mut small = [0f32; 2];
	let r = AudioCopy::copy_to(&mut small[..], &data, 0, AudioCopyOptions::default());
	writeln!(out, "copy short {} {small:?}", shown(&r)).unwrap();
	let r = AudioCopy::copy_to(&mut floats[..], &data, 2, AudioCopyOptions::default());
	writeln!(out, "copy channel {}", shown(&r)).unwrap();

	let mut appended = vec![9.0f32];
	let r = data.append_to(&mut appended, 0, AudioCopyOptions { offset: 5, count: None });
	writeln!(out, "append {} {appended:?}", shown(&r)).unwrap();
	let r = data.append_to(
		&mut appended,
		1,
		AudioCopyOptions {
			offset: 1,
			count: Some(2),
		},
	);
	writeln!(out, "append {} {appended:?}", shown(&r)).unwrap();

	// A clone is the same JS object, so dropping it closes the original too.
	drop(data.clone());
	writeln!(out, "closed by clone {}", data.number_of_frames()).unwrap();
	let r = AudioCopy::copy_to(&mut floats[..], &data, 0, AudioCopyOptions::default());
	writeln!(out, "copy closed {}", shown(&r)).unwrap();
	let leaked = AudioData::from(data.leak());
	writeln!(out, "leaked {}", leaked.number_of_frames()).unwrap();
}

/// Five 20 ms frames of a tone through an Opus `AudioEncoder`, its decoder config and the
/// frames returned for [`audio_decode`].
async fn audio_encode(out: &mut String) -> (Option<AudioDecoderConfig>, Vec<EncodedFrame>) {
	let mut config = AudioEncoderConfig::new("opus");
	config.channel_count = Some(2);
	config.sample_rate = Some(48_000);
	config.bitrate = Some(64_000);
	writeln!(out, "audio supported {}", shown(&config.is_supported().await)).unwrap();
	let unsupported = AudioEncoderConfig::new("unsupported");
	writeln!(out, "audio unsupported {}", shown(&unsupported.is_supported().await)).unwrap();

	let (mut encoder, mut encoded) = config.init().unwrap();
	writeln!(out, "audio codec {:?}", encoder.config()).unwrap();
	for i in 0..5 {
		let channels = tone(i * 960, 960);
		let timestamp = Duration::from_millis(20 * i as u64);
		let data = AudioData::new(channels.iter().map(Vec::as_slice), 48_000, timestamp).unwrap();
		writeln!(out, "audio encode {i} {}", shown(&encoder.encode(&data))).unwrap();
	}
	writeln!(out, "audio queued {}", encoder.queue_size() <= 5).unwrap();
	writeln!(out, "audio flush {}", shown(&encoder.flush().await)).unwrap();
	let config = encoded.config();
	writeln!(out, "audio decoder config {config:?}").unwrap();
	drop(encoder);
	let mut frames = Vec::new();
	while drained(out, "audio frame", &mut frames, encoded.frame().await) {}
	(config, frames)
}

/// The Opus frames back through `AudioDecoder`, into samples summed per channel.
async fn audio_decode(out: &mut String, config: Option<AudioDecoderConfig>, frames: Vec<EncodedFrame>) {
	let config = config.unwrap_or_else(|| AudioDecoderConfig::new("opus", 2, 48_000));
	writeln!(out, "audio decode supported {}", shown(&config.is_supported().await)).unwrap();
	let roundtrip = AudioDecoderConfig::from(web_sys::AudioDecoderConfig::from(&config));
	writeln!(out, "audio decode config {roundtrip:?}").unwrap();

	let (decoder, mut decoded) = config.build().unwrap();
	let count = frames.len() as u32;
	for (i, frame) in frames.into_iter().enumerate() {
		writeln!(out, "audio decode {i} {}", shown(&decoder.decode(frame))).unwrap();
	}
	writeln!(out, "audio decode queued {}", decoder.queue_size() <= count).unwrap();
	writeln!(out, "audio decode flush {}", shown(&decoder.flush().await)).unwrap();
	drop(decoder);
	let mut samples = [Vec::new(), Vec::new()];
	loop {
		match decoded.next().await {
			Ok(Some(data)) => {
				writeln!(
					out,
					"audio decoded {:?} {:?} {} {}",
					data.timestamp(),
					data.duration(),
					data.sample_rate(),
					data.number_of_frames(),
				)
				.unwrap();
				// `append_to` copies in the data's own format, which an interleaved one fails, where
				// a slice's `copy_to` asks for planar samples.
				let mut appended = Vec::new();
				let r = data.append_to(&mut appended, 0, AudioCopyOptions::default());
				writeln!(out, "audio append {:?} {} {}", data.format(), shown(&r), appended.len()).unwrap();
				for (channel, samples) in samples.iter_mut().enumerate() {
					let mut planar = vec![0f32; data.number_of_frames() as usize];
					let r = AudioCopy::copy_to(&mut planar[..], &data, channel, AudioCopyOptions::default());
					writeln!(out, "audio copy {channel} {}", shown(&r)).unwrap();
					samples.extend(planar);
				}
			}
			r => {
				writeln!(out, "audio decoded end {}", shown(&r.map(|_| ()))).unwrap();
				break;
			}
		}
	}
	for samples in &samples {
		let bits: Vec<u8> = samples.iter().flat_map(|s| s.to_bits().to_le_bytes()).collect();
		writeln!(out, "audio samples {} {:016x}", samples.len(), fnv(&bits)).unwrap();
	}
}
