use super::*;
use crate::browser::error;
use js_sys::{Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
	type AudioData;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<AudioData, JsValue>;
	#[wasm_bindgen(method,js_name=clone)]
	fn duplicate(this: &AudioData) -> AudioData;
	#[wasm_bindgen(method)]
	fn close(this: &AudioData);
	#[wasm_bindgen(method,catch,js_name=copyTo)]
	fn copy(this: &AudioData, dst: &Uint8Array, options: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, getter)]
	fn timestamp(this: &AudioData) -> f64;
	#[wasm_bindgen(method,getter,js_name=numberOfFrames)]
	fn frames(this: &AudioData) -> u32;
	#[wasm_bindgen(method,getter,js_name=numberOfChannels)]
	fn channels(this: &AudioData) -> u32;
	#[wasm_bindgen(method,getter,js_name=sampleRate)]
	fn rate(this: &AudioData) -> f32;
	#[wasm_bindgen(method, getter)]
	fn format(this: &AudioData) -> String;

	type EncodedAudioChunk;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<EncodedAudioChunk, JsValue>;
	#[wasm_bindgen(method,getter,js_name=byteLength)]
	fn len(this: &EncodedAudioChunk) -> u32;
	#[wasm_bindgen(method, getter)]
	fn timestamp(this: &EncodedAudioChunk) -> f64;
	#[wasm_bindgen(method, getter)]
	fn duration(this: &EncodedAudioChunk) -> Option<f64>;
	#[wasm_bindgen(method,getter,js_name=type)]
	fn kind(this: &EncodedAudioChunk) -> String;
	#[wasm_bindgen(method,catch,js_name=copyTo)]
	fn copy(this: &EncodedAudioChunk, dst: &Uint8Array) -> Result<(), JsValue>;

	type AudioEncoder;
	#[wasm_bindgen(static_method_of=AudioEncoder,catch,js_name=isConfigSupported)]
	fn supported(config: &Object) -> Result<Promise, JsValue>;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<AudioEncoder, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn configure(this: &AudioEncoder, config: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn encode(this: &AudioEncoder, data: &AudioData) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn flush(this: &AudioEncoder) -> Result<Promise, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn close(this: &AudioEncoder) -> Result<(), JsValue>;

	type AudioDecoder;
	#[wasm_bindgen(static_method_of=AudioDecoder,catch,js_name=isConfigSupported)]
	fn supported(config: &Object) -> Result<Promise, JsValue>;
	#[wasm_bindgen(constructor, catch)]
	fn new(init: &Object) -> Result<AudioDecoder, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn configure(this: &AudioDecoder, config: &Object) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn decode(this: &AudioDecoder, chunk: &EncodedAudioChunk) -> Result<(), JsValue>;
	#[wasm_bindgen(method, catch)]
	fn flush(this: &AudioDecoder) -> Result<Promise, JsValue>;
	#[wasm_bindgen(method, catch)]
	fn close(this: &AudioDecoder) -> Result<(), JsValue>;
}

fn set(dict: &Object, key: &str, value: &JsValue) {
	Reflect::set(dict, &key.into(), value).unwrap();
}
fn get(obj: &JsValue, key: &str) -> JsValue {
	Reflect::get(obj, &key.into()).unwrap()
}

pub(super) struct Storage(AudioData);
impl Clone for Storage {
	fn clone(&self) -> Self {
		Self(self.0.duplicate())
	}
}
impl Drop for Storage {
	fn drop(&mut self) {
		self.0.close();
	}
}
impl Storage {
	pub(super) fn new(format: Format, channels: u8, timestamp: Timestamp, bytes: &[u8]) -> Result<Self, Error> {
		let init = Object::new();
		let name = match format {
			Format::F32 => "f32",
			Format::F32Planar => "f32-planar",
			Format::I16 => "s16",
			Format::I16Planar => "s16-planar",
		};
		set(&init, "format", &name.into());
		set(&init, "sampleRate", &RATE.into());
		set(&init, "numberOfChannels", &channels.into());
		set(
			&init,
			"numberOfFrames",
			&((bytes.len() / format.width() / channels as usize) as u32).into(),
		);
		set(&init, "timestamp", &(timestamp.0 as f64).into());
		set(&init, "data", &Uint8Array::from(bytes));
		Ok(Self(AudioData::new(&init).map_err(error)?))
	}
	fn decoded(self, channels: u8) -> Result<Data, Error> {
		if self.0.rate() != RATE as f32 || self.0.channels() != channels as u32 {
			return Err(Error::NotSupported);
		}
		let timestamp = Timestamp::from_micros(self.0.timestamp() as i64)?;
		let frames = self.0.frames();
		if self.0.format() == "f32" {
			return Ok(Data {
				format: Format::F32,
				channels,
				frames,
				timestamp,
				storage: self,
			});
		}
		// WebCodecs guarantees conversion to planar f32 for every decoder format.
		let mut bytes = vec![0; frames as usize * channels as usize * 4];
		let buffer = Uint8Array::new_with_length(frames * 4);
		let options = Object::new();
		set(&options, "format", &"f32-planar".into());
		for ch in 0..channels {
			set(&options, "planeIndex", &ch.into());
			self.0.copy(&buffer, &options).map_err(error)?;
			for (i, sample) in buffer.to_vec().as_chunks::<4>().0.iter().enumerate() {
				let offset = (i * channels as usize + ch as usize) * 4;
				bytes[offset..offset + 4].copy_from_slice(sample);
			}
		}
		Data::new(Format::F32, channels, timestamp, &bytes)
	}
	pub(super) fn copy_to(&self, plane: u8, dst: &mut [u8]) -> Result<(), Error> {
		let options = Object::new();
		set(&options, "planeIndex", &plane.into());
		let buffer = Uint8Array::new_with_length(dst.len() as u32);
		self.0.copy(&buffer, &options).map_err(error)?;
		buffer.copy_to(dst);
		Ok(())
	}
}

fn config(codec: Codec, channels: u8) -> Object {
	let dict = Object::new();
	set(&dict, "codec", &codec.as_str().into());
	set(&dict, "numberOfChannels", &channels.into());
	set(&dict, "sampleRate", &RATE.into());
	dict
}
fn encoding(c: &EncoderConfig) -> Object {
	let dict = config(c.codec, c.channels);
	set(&dict, "bitrate", &BITRATE.into());
	let opus = Object::new();
	set(&opus, "frameDuration", &(INTERVAL.0 as u32).into());
	set(&dict, "opus", &opus);
	dict
}
fn decoding(c: &DecoderConfig) -> Object {
	let dict = config(c.codec, c.channels);
	set(&dict, "description", &Uint8Array::from(&c.description[..]));
	dict
}
async fn supported(p: Result<Promise, JsValue>) -> bool {
	let Ok(p) = p else { return false };
	let Ok(value) = JsFuture::from(p).await else {
		return false;
	};
	get(&value, "supported").as_bool() == Some(true)
}
pub(super) async fn encoder_supported(c: &EncoderConfig) -> bool {
	supported(AudioEncoder::supported(&encoding(c))).await
}
pub(super) async fn decoder_supported(c: &DecoderConfig) -> bool {
	supported(AudioDecoder::supported(&decoding(c))).await
}

type Failure = Closure<dyn FnMut(JsValue)>;
fn callbacks<T: 'static>(queue: Sink<T>, output: &JsValue) -> (Object, Failure) {
	let init = Object::new();
	let failure = Closure::<dyn FnMut(JsValue)>::new(move |e| {
		fail(&queue, error(e));
	});
	set(&init, "error", failure.as_ref());
	set(&init, "output", output);
	(init, failure)
}

pub(super) struct Encoder {
	codec: AudioEncoder,
	_output: Closure<dyn FnMut(EncodedAudioChunk, JsValue)>,
	_error: Failure,
}
impl Drop for Encoder {
	fn drop(&mut self) {
		let _ = self.codec.close();
	}
}
impl Encoder {
	pub(super) fn new(c: &EncoderConfig, queue: Sink<Packet>) -> Result<Self, Error> {
		let sink = queue.clone();
		let channels = c.channels;
		let codec = c.codec;
		let mut active = None;
		let output =
			Closure::<dyn FnMut(EncodedAudioChunk, JsValue)>::new(move |chunk: EncodedAudioChunk, meta: JsValue| {
				let dc = get(&meta, "decoderConfig");
				if !dc.is_undefined() {
					let config = DecoderConfig {
						codec,
						channels,
						description: Uint8Array::new(&get(&dc, "description")).to_vec().into(),
					};
					if get(&dc, "codec").as_string().as_deref() != Some(config.codec.as_str())
						|| get(&dc, "sampleRate").as_f64() != Some(RATE as f64)
						|| get(&dc, "numberOfChannels").as_f64() != Some(channels as f64)
						|| !config.valid_header()
					{
						fail(&sink, Error::NotSupported);
						return;
					}
					active = Some(config);
				}
				let Some(config) = active.clone() else {
					fail(&sink, Error::Data);
					return;
				};
				let buffer = Uint8Array::new_with_length(chunk.len());
				if let Err(e) = chunk.copy(&buffer) {
					fail(&sink, error(e));
					return;
				}
				if chunk.kind() != "key" || chunk.duration() != Some(INTERVAL.0 as f64) {
					fail(&sink, Error::Data);
					return;
				}
				let Ok(timestamp) = Timestamp::from_micros(chunk.timestamp() as i64) else {
					fail(&sink, Error::Range);
					return;
				};
				let _ = sink.try_push(Ok(Packet {
					config,
					chunk: Chunk {
						kind: ChunkType::Key,
						timestamp,
						duration: Some(INTERVAL),
						data: buffer.to_vec().into(),
					},
				}));
			});
		let (init, failure) = callbacks(queue, output.as_ref());
		let encoder = Self {
			codec: AudioEncoder::new(&init).map_err(error)?,
			_output: output,
			_error: failure,
		};
		encoder.codec.configure(&encoding(c)).map_err(error)?;
		Ok(encoder)
	}
	pub(super) fn encode(&mut self, data: &Data) -> Result<(), Error> {
		self.codec.encode(&data.storage.0).map_err(error)
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		JsFuture::from(self.codec.flush().map_err(error)?)
			.await
			.map_err(error)?;
		Ok(())
	}
}

pub(super) struct Decoder {
	codec: AudioDecoder,
	_output: Closure<dyn FnMut(AudioData)>,
	_error: Failure,
}
impl Drop for Decoder {
	fn drop(&mut self) {
		let _ = self.codec.close();
	}
}
impl Decoder {
	pub(super) fn new(c: &DecoderConfig, queue: Sink<Data>) -> Result<Self, Error> {
		let sink = queue.clone();
		let channels = c.channels;
		let output =
			Closure::<dyn FnMut(AudioData)>::new(move |audio: AudioData| match Storage(audio).decoded(channels) {
				Ok(data) => {
					let _ = sink.try_push(Ok(data));
				}
				Err(e) => {
					fail(&sink, e);
				}
			});
		let (init, failure) = callbacks(queue, output.as_ref());
		let decoder = Self {
			codec: AudioDecoder::new(&init).map_err(error)?,
			_output: output,
			_error: failure,
		};
		decoder.codec.configure(&decoding(c)).map_err(error)?;
		Ok(decoder)
	}
	pub(super) fn decode(&mut self, chunk: &Chunk) -> Result<(), Error> {
		let init = Object::new();
		set(&init, "type", &"key".into());
		set(&init, "timestamp", &(chunk.timestamp.0 as f64).into());
		set(&init, "duration", &(INTERVAL.0 as u32).into());
		set(&init, "data", &Uint8Array::from(&chunk.data[..]));
		let chunk = EncodedAudioChunk::new(&init).map_err(error)?;
		self.codec.decode(&chunk).map_err(error)
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		JsFuture::from(self.codec.flush().map_err(error)?)
			.await
			.map_err(error)?;
		Ok(())
	}
}
