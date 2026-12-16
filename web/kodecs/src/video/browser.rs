use super::*;
use crate::browser::{Failure, callbacks, error, get, set};
use js_sys::{Array, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
	type VideoDecoder;
	#[wasm_bindgen(static_method_of=VideoDecoder,catch,js_name=isConfigSupported)]
	fn supported(config: &Object) -> Result<Promise, JsValue>;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<VideoDecoder, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn configure(this: &VideoDecoder, config: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn decode(this: &VideoDecoder, chunk: &EncodedVideoChunk) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn flush(this: &VideoDecoder) -> Result<Promise, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn close(this: &VideoDecoder) -> Result<(), JsValue>;
	type EncodedVideoChunk;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<EncodedVideoChunk, JsValue>;
	#[wasm_bindgen(method,getter,js_name=byteLength)]
	fn len(this: &EncodedVideoChunk) -> u32;
	#[wasm_bindgen(method, getter)]
	fn timestamp(this: &EncodedVideoChunk) -> f64;
	#[wasm_bindgen(method, getter)]
	fn duration(this: &EncodedVideoChunk) -> Option<f64>;
	#[wasm_bindgen(method,getter,js_name=type)]
	fn kind(this: &EncodedVideoChunk) -> String;
	#[wasm_bindgen(method,catch,js_name=copyTo)]
	fn copy(this: &EncodedVideoChunk, dst: &Uint8Array) -> Result<(), JsValue>;

	type VideoEncoder;
	#[wasm_bindgen(static_method_of=VideoEncoder,catch,js_name=isConfigSupported)]
	fn supported(config: &Object) -> Result<Promise, JsValue>;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<VideoEncoder, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn configure(this: &VideoEncoder, config: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn encode(this: &VideoEncoder, data: &VideoFrame, options: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn flush(this: &VideoEncoder) -> Result<Promise, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn close(this: &VideoEncoder) -> Result<(), JsValue>;

	type VideoFrame;
	#[wasm_bindgen(method, getter)]
	fn format(this: &VideoFrame) -> Option<String>;

	#[wasm_bindgen(method, getter, js_name = codedWidth)]
	fn width(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, getter, js_name = codedHeight)]
	fn height(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, getter)]
	fn timestamp(this: &VideoFrame) -> f64;
	#[wasm_bindgen(method, getter)]
	fn duration(this: &VideoFrame) -> Option<f64>;
	#[wasm_bindgen(constructor, catch)]
	fn new(data: &[u8], init: &Object) -> Result<VideoFrame, JsValue>;
	#[wasm_bindgen(method, js_name = clone)]
	fn duplicate(this: &VideoFrame) -> VideoFrame;
	#[wasm_bindgen(method)]
	fn close(this: &VideoFrame);
	#[wasm_bindgen(method, js_name = allocationSize)]
	fn allocation_size(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, js_name = copyTo, catch)]
	fn copy_to(this: &VideoFrame, dst: &Uint8Array) -> Result<Promise, JsValue>;

	#[wasm_bindgen(method, getter, js_name = visibleRect)]
	fn visible_rect(this: &VideoFrame) -> DOMRectReadOnly;
	type DOMRectReadOnly;
	#[wasm_bindgen(method, getter)]
	fn x(this: &DOMRectReadOnly) -> f64;
	#[wasm_bindgen(method, getter)]
	fn y(this: &DOMRectReadOnly) -> f64;
	#[wasm_bindgen(method, getter, js_name = width)]
	fn rect_width(this: &DOMRectReadOnly) -> f64;
	#[wasm_bindgen(method, getter, js_name = height)]
	fn rect_height(this: &DOMRectReadOnly) -> f64;

	type PlaneLayout;
	#[wasm_bindgen(method, getter, structural)]
	fn offset(this: &PlaneLayout) -> u32;
	#[wasm_bindgen(method, getter, structural)]
	fn stride(this: &PlaneLayout) -> u32;
}

pub(super) struct Storage(VideoFrame, Format);

impl Clone for Storage {
	fn clone(&self) -> Self {
		Self(self.0.duplicate(), self.1)
	}
}

impl Drop for Storage {
	fn drop(&mut self) {
		self.0.close();
	}
}

impl Storage {
	pub(super) fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
		let dict = Object::new();
		let set = |key: &str, value: JsValue| Reflect::set(&dict, &key.into(), &value).map_err(error);
		let format = match init.format {
			Format::I420 => "I420",
			Format::Nv12 => "NV12",
			Format::Rgba => "RGBA",
			Format::Bgra => "BGRA",
		};
		set("format", format.into())?;
		set("codedWidth", init.size.width.into())?;
		set("codedHeight", init.size.height.into())?;
		set("timestamp", (init.timestamp.as_micros() as f64).into())?;
		if let Some(duration) = init.duration {
			set("duration", (duration.as_micros() as f64).into())?;
		}
		Ok(Self(VideoFrame::new(data, &dict).map_err(error)?, init.format))
	}

	pub(super) fn size(&self) -> Size {
		Size {
			width: self.0.width(),
			height: self.0.height(),
		}
	}

	pub(super) fn format(&self) -> Format {
		self.1
	}
	pub(super) fn visible_rect(&self) -> Rect {
		let rect = self.0.visible_rect();
		Rect {
			x: rect.x() as u32,
			y: rect.y() as u32,
			size: Size {
				width: rect.rect_width() as u32,
				height: rect.rect_height() as u32,
			},
		}
	}

	// WebCodecs forwards the submitted chunk timing.
	pub(super) fn timestamp(&self) -> Timestamp {
		Timestamp(self.0.timestamp() as i64)
	}
	pub(super) fn duration(&self) -> Option<Duration> {
		self.0.duration().map(|us| Duration(us as u64))
	}

	pub(super) fn len(&self) -> usize {
		self.0.allocation_size() as usize
	}

	pub(super) async fn copy_to(&self, dst: &mut [u8]) -> Result<Vec<Plane>, Error> {
		// JS can retain the buffer after cancellation or a WASM memory growth.
		let buffer = Uint8Array::new_with_length(dst.len() as u32);
		let result = JsFuture::from(self.0.copy_to(&buffer).map_err(error)?)
			.await
			.map_err(error)?;
		let layouts: Array = result.unchecked_into();
		let mut planes = Vec::new();
		for i in 0..layouts.length() {
			let layout: PlaneLayout = layouts.get(i).unchecked_into();
			planes.push(Plane {
				offset: layout.offset(),
				stride: layout.stride(),
			});
		}
		buffer.copy_to(dst);
		Ok(planes)
	}
}
fn config(c: &DecoderConfig) -> Object {
	let dict = Object::new();
	set(&dict, "codec", &c.codec.to_string().into());
	if let Some(bytes) = &c.description {
		set(&dict, "description", &Uint8Array::from(&bytes[..]));
	}
	dict
}
pub(super) fn supported(c: &DecoderConfig, _: &[&[u8]]) -> impl Future<Output = bool> {
	crate::browser::supported(VideoDecoder::supported(&config(c)))
}

pub(super) struct Decoder {
	codec: VideoDecoder,
	_output: Closure<dyn FnMut(VideoFrame)>,
	_error: Failure,
}
impl Drop for Decoder {
	fn drop(&mut self) {
		let _ = self.codec.close();
	}
}
impl Decoder {
	pub(super) async fn new(c: &DecoderConfig, queue: Sink<Frame>, params: &[&[u8]]) -> Result<Self, Error> {
		if !supported(c, params).await {
			return Err(Error::NotSupported);
		}
		let sink = queue.clone();
		let output = Closure::<dyn FnMut(VideoFrame)>::new(move |video: VideoFrame| {
			let format = match video.format().as_deref() {
				Some("I420") => Format::I420,
				Some("NV12") => Format::Nv12,
				_ => {
					video.close();
					fail(&sink, Error::NotSupported);
					return;
				}
			};
			let _ = sink.try_push(Ok(Frame {
				storage: Storage(video, format),
			}));
		});
		let (init, failure) = callbacks(queue, output.as_ref());
		let decoder = Self {
			codec: VideoDecoder::new(&init).map_err(error)?,
			_output: output,
			_error: failure,
		};
		decoder.codec.configure(&config(c)).map_err(error)?;
		Ok(decoder)
	}
	pub(super) fn decode(&mut self, chunk: &Chunk, _units: &[&[u8]]) -> Result<(), Error> {
		let init = Object::new();
		let kind = match chunk.kind {
			ChunkType::Key => "key",
			ChunkType::Delta => "delta",
		};
		set(&init, "type", &kind.into());
		set(&init, "timestamp", &(chunk.timestamp.0 as f64).into());
		if let Some(d) = chunk.duration {
			set(&init, "duration", &(d.0 as f64).into());
		}
		set(&init, "data", &Uint8Array::from(&chunk.data[..]));
		let encoded = EncodedVideoChunk::new(&init).map_err(error)?;
		self.codec.decode(&encoded).map_err(error)
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		JsFuture::from(self.codec.flush().map_err(error)?)
			.await
			.map_err(error)?;
		Ok(())
	}
}

fn encoding(c: &EncoderConfig) -> Object {
	let dict = Object::new();
	set(&dict, "codec", &c.codec.to_string().into());
	set(&dict, "width", &c.size.width.into());
	set(&dict, "height", &c.size.height.into());
	set(&dict, "framerate", &(c.fps.0 as f64 / c.fps.1 as f64).into());
	if let Some(bits) = c.bitrate {
		set(&dict, "bitrate", &bits.into());
	}
	// AVC (the default) puts SPS/PPS in decoderConfig.description.
	dict
}
pub(super) async fn encoder_supported(c: &EncoderConfig) -> bool {
	crate::browser::supported(VideoEncoder::supported(&encoding(c))).await
}

pub(super) struct Encoder {
	codec: VideoEncoder,
	_output: Closure<dyn FnMut(EncodedVideoChunk, JsValue)>,
	_error: Failure,
}
impl Drop for Encoder {
	fn drop(&mut self) {
		let _ = self.codec.close();
	}
}

fn packet(chunk: EncodedVideoChunk, meta: JsValue, active: &mut Option<DecoderConfig>) -> Result<Packet, Error> {
	let dc = get(&meta, "decoderConfig");
	let mut config = None;
	if !dc.is_undefined() {
		let next = DecoderConfig {
			codec: get(&dc, "codec").as_string().ok_or(Error::Data)?.parse()?,
			description: Some(Uint8Array::new(&get(&dc, "description")).to_vec().into()),
		};
		h264::config(&next)?;
		if active.as_ref() != Some(&next) {
			*active = Some(next.clone());
			config = Some(next);
		}
	}
	if active.is_none() {
		return Err(Error::Data);
	}
	let buffer = Uint8Array::new_with_length(chunk.len());
	chunk.copy(&buffer).map_err(error)?;
	let kind = match chunk.kind().as_str() {
		"key" => ChunkType::Key,
		"delta" => ChunkType::Delta,
		_ => return Err(Error::Data),
	};
	let chunk = Chunk {
		kind,
		timestamp: Timestamp::from_micros(chunk.timestamp() as i64)?,
		duration: match chunk.duration() {
			Some(us) => Some(Duration::from_micros(us as u64)?),
			None => None,
		},
		data: buffer.to_vec().into(),
	};
	Ok(Packet { config, chunk })
}
impl Encoder {
	pub(super) fn new(c: &EncoderConfig, queue: Sink<Packet>) -> Result<Self, Error> {
		let sink = queue.clone();
		let mut active = None;
		let output = Closure::<dyn FnMut(EncodedVideoChunk, JsValue)>::new(move |chunk, meta| {
			match packet(chunk, meta, &mut active) {
				Ok(packet) => {
					let _ = sink.try_push(Ok(packet));
				}
				Err(e) => {
					fail(&sink, e);
				}
			}
		});
		let (init, failure) = callbacks(queue, output.as_ref());
		let encoder = Self {
			codec: VideoEncoder::new(&init).map_err(error)?,
			_output: output,
			_error: failure,
		};
		encoder.codec.configure(&encoding(c)).map_err(error)?;
		Ok(encoder)
	}
	pub(super) fn encode(&mut self, frame: &Frame, key: bool) -> Result<(), Error> {
		let options = Object::new();
		set(&options, "keyFrame", &key.into());
		self.codec.encode(&frame.storage.0, &options).map_err(error)
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		JsFuture::from(self.codec.flush().map_err(error)?)
			.await
			.map_err(error)?;
		Ok(())
	}
}
