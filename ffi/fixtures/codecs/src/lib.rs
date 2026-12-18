//! Browser WebCodecs a crate drives through rust2-web-codecs, which the web binding alone
//! exports: codecs encode and decode in the browser, each chunk crossing between them as
//! bytes in Rust's memory, each frame and each `AudioData` crossing to JavaScript as the
//! browser's own object, and what fails returning as its error's name and message.

use std::time::Duration;

use rust2_web_codecs::{
	AudioData, AudioDataCopyToOptions, AudioDataInit, AudioDecoded, AudioDecoder, AudioDecoderConfig, AudioEncoded,
	AudioEncoder, AudioEncoderConfig, AudioSampleFormat, AvcBitstreamFormat, AvcEncoderConfig, EncodedAudioChunk,
	EncodedChunkInit, EncodedChunkType, EncodedVideoChunk, Error, Timestamp, VideoDecoded, VideoDecoder,
	VideoDecoderConfig, VideoEncoded, VideoEncoder, VideoEncoderConfig, VideoEncoderEncodeOptions, VideoFrame,
	VideoFrameBufferInit, VideoFrameCopyToOptions, VideoPixelFormat, class,
};
use rust2_web_host::{Js, JsHandle};

/// An error as JavaScript checks it: its name, then its message.
fn shown(error: Error) -> String {
	error.to_string()
}

/// What a step did, as a transcript says it: `ok`, `end` for a stream's end, or the error's
/// name alone, since each browser words its messages its own way.
fn said<T>(result: &Result<T, Error>) -> String {
	match result {
		Ok(_) => "ok".to_string(),
		Err(error) => error.name().to_string(),
	}
}

/// Whether the browser decodes `codec` at 64 by 64, or the error a malformed config throws.
pub async fn video_decodes(codec: String) -> Result<bool, String> {
	VideoDecoder::is_config_supported(&video_config(codec))
		.await
		.map_err(shown)
}

/// Whether the browser encodes `codec` at 64 by 64.
pub async fn video_encodes(codec: String) -> Result<bool, String> {
	VideoEncoder::is_config_supported(&VideoEncoderConfig::new(codec, 64, 64))
		.await
		.map_err(shown)
}

/// Whether the browser decodes `codec` at 48 kHz in stereo.
pub async fn audio_decodes(codec: String) -> Result<bool, String> {
	AudioDecoder::is_config_supported(&AudioDecoderConfig::new(codec, 48_000, 2))
		.await
		.map_err(shown)
}

/// Whether the browser encodes `codec` at 48 kHz in stereo.
pub async fn audio_encodes(codec: String) -> Result<bool, String> {
	AudioEncoder::is_config_supported(&AudioEncoderConfig::new(codec, 48_000, 2))
		.await
		.map_err(shown)
}

/// A 64 by 64 decoder config of `codec`.
fn video_config(codec: String) -> VideoDecoderConfig {
	let mut config = VideoDecoderConfig::new(codec);
	config.coded_width = Some(64);
	config.coded_height = Some(64);
	config
}

/// A frame Rust makes of the `width` by `height` RGBA pixels `rgba`, presented at `timestamp`
/// microseconds, which crosses to JavaScript as itself.
pub fn frame(rgba: Vec<u8>, width: u32, height: u32, timestamp: i64) -> Result<Js<class::VideoFrame>, String> {
	let init = VideoFrameBufferInit::new(VideoPixelFormat::Rgba, width, height, Timestamp::from_micros(timestamp));
	VideoFrame::new(&init, &rgba).map(VideoFrame::into_js).map_err(shown)
}

/// What a frame JavaScript lent says of itself.
pub struct FrameInfo {
	/// Its pixel format, or empty if it says none.
	pub format: String,
	/// Its width, padding included.
	pub coded_width: u32,
	/// Its height, padding included.
	pub coded_height: u32,
	/// The width to display it at.
	pub display_width: u32,
	/// The height to display it at.
	pub display_height: u32,
	/// The visible rectangle's width, or 0 if it has none.
	pub visible_width: f64,
	/// When it is presented, in microseconds.
	pub timestamp: i64,
	/// How long it is presented, if it says.
	pub duration: Option<Duration>,
}

/// What `frame`, which JavaScript lent and keeps, says of itself.
pub fn frame_info(frame: &Js<class::VideoFrame>) -> Result<FrameInfo, String> {
	let info = VideoFrame::from_js_ref(frame).info().map_err(shown)?;
	Ok(FrameInfo {
		format: info.format.map(|f| f.to_string()).unwrap_or_default(),
		coded_width: info.coded_width,
		coded_height: info.coded_height,
		display_width: info.display_width,
		display_height: info.display_height,
		visible_width: info.visible_rect.map_or(0.0, |r| r.width),
		timestamp: info.timestamp.as_micros(),
		duration: info.duration,
	})
}

/// The pixels of `frame`, copied into Rust's memory in its own format, after which Rust drops
/// it, closing it. The copy fills the size its `allocationSize` gave, one plane after another.
pub async fn pixels(frame: Js<class::VideoFrame>) -> Result<Vec<u8>, String> {
	let frame = VideoFrame::from(frame);
	let options = VideoFrameCopyToOptions::default();
	let size = frame.allocation_size(&options).map_err(shown)?;
	let copy = frame.copy_to(&options).await.map_err(shown)?;
	if copy.data.len() != size as usize {
		return Err(format!(
			"the copy holds {} bytes, not the {size} its allocation size gave",
			copy.data.len()
		));
	}
	if copy.layout.first().map(|plane| plane.offset) != Some(0) {
		return Err(format!("the copy's first plane does not start it: {:?}", copy.layout));
	}
	Ok(copy.data)
}

/// The bytes of a chunk an encoder made, as a decoder takes them back: its type and timestamp,
/// and its bytes, copied into Rust's memory.
struct Chunk {
	kind: EncodedChunkType,
	timestamp: Timestamp,
	duration: Option<Duration>,
	data: Vec<u8>,
}

impl Chunk {
	fn of_video(chunk: &EncodedVideoChunk) -> Result<Self, Error> {
		let info = chunk.info()?;
		let data = chunk.to_vec()?;
		Ok(Self {
			kind: info.kind,
			timestamp: info.timestamp,
			duration: info.duration,
			data,
		})
	}

	fn of_audio(chunk: &EncodedAudioChunk) -> Result<Self, Error> {
		let info = chunk.info()?;
		let mut data = vec![0; info.byte_length as usize];
		chunk.copy_to(&mut data)?;
		Ok(Self {
			kind: info.kind,
			timestamp: info.timestamp,
			duration: info.duration,
			data,
		})
	}

	fn init(&self) -> EncodedChunkInit<'_> {
		EncodedChunkInit {
			kind: self.kind,
			timestamp: self.timestamp,
			duration: self.duration,
			data: &self.data,
		}
	}
}

/// A video encoder whose chunks a decoder decodes, each crossing between them as bytes in
/// Rust's memory.
pub struct Video {
	width: u32,
	height: u32,
	encoder: Option<VideoEncoder>,
	encoded: VideoEncoded,
	decoder: Option<VideoDecoder>,
	decoded: VideoDecoded,
	config: Option<VideoDecoderConfig>,
	chunks: Vec<Chunk>,
	pulled: Option<VideoFrame>,
}

impl Video {
	/// Encode `codec` at `width` by `height`, its H.264 as Annex B if `annexb`.
	pub fn new(codec: String, width: u32, height: u32, annexb: bool) -> Result<Self, String> {
		let (encoder, encoded) = VideoEncoder::new().map_err(shown)?;
		let (decoder, decoded) = VideoDecoder::new().map_err(shown)?;
		let mut config = VideoEncoderConfig::new(codec, width, height);
		config.bitrate = Some(1_000_000);
		config.framerate = Some(30.0);
		if annexb {
			config.avc = Some(AvcEncoderConfig::new(AvcBitstreamFormat::Annexb));
		}
		encoder.configure(&config).map_err(shown)?;
		Ok(Self {
			width,
			height,
			encoder: Some(encoder),
			encoded,
			decoder: Some(decoder),
			decoded,
			config: None,
			chunks: Vec::new(),
			pulled: None,
		})
	}

	fn encoder(&self) -> Result<&VideoEncoder, String> {
		self.encoder
			.as_ref()
			.ok_or_else(|| "the encoder was finished".to_string())
	}

	/// Encode `frame`, which JavaScript gave, as a key frame if `key`: Rust drops it after,
	/// closing it, as the encoder holds its own reference.
	pub fn encode(&self, frame: Js<class::VideoFrame>, key: bool) -> Result<(), String> {
		let frame = VideoFrame::from(frame);
		self.encoder()?
			.encode(&frame, &VideoEncoderEncodeOptions::key(key))
			.map_err(shown)
	}

	/// Encode a frame Rust makes of `rgba`, its RGBA pixels, at `timestamp` microseconds.
	pub fn encode_rgba(&self, rgba: Vec<u8>, timestamp: i64, key: bool) -> Result<(), String> {
		let init = VideoFrameBufferInit::new(
			VideoPixelFormat::Rgba,
			self.width,
			self.height,
			Timestamp::from_micros(timestamp),
		);
		let frame = VideoFrame::new(&init, &rgba).map_err(shown)?;
		self.encoder()?
			.encode(&frame, &VideoEncoderEncodeOptions::key(key))
			.map_err(shown)
	}

	/// How many frames the encoder has queued and not yet worked through.
	pub fn queue_size(&self) -> Result<u32, String> {
		Ok(self.encoder()?.queue_size())
	}

	/// Wait for the encoder's queue to next shrink.
	pub async fn dequeue(&self) -> Result<(), String> {
		self.encoder()?.dequeue().await;
		Ok(())
	}

	/// Flush the encoder, then close it, taking each chunk it made until its output ends:
	/// how many. The last decoder config its metadata gave configures the decoder.
	pub async fn finish(&mut self) -> Result<u32, String> {
		let encoder = self.encoder.take().ok_or("the encoder was finished")?;
		encoder.flush().await.map_err(shown)?;
		// Its output stays to take once it closes, then ends.
		drop(encoder);
		while let Some((chunk, metadata)) = self.encoded.next().await.map_err(shown)? {
			if let Some(config) = metadata.and_then(|m| m.decoder_config) {
				self.config = Some(config);
			}
			self.chunks.push(Chunk::of_video(&chunk).map_err(shown)?);
		}
		Ok(self.chunks.len() as u32)
	}

	/// The description the encoder's decoder config gave, if any: an H.264 encoder's `avcC`
	/// unless its chunks are Annex B.
	pub fn description(&self) -> Option<Vec<u8>> {
		self.config.as_ref().and_then(|config| config.description.clone())
	}

	/// The types of the chunks it made, `key` or `delta`, in order.
	pub fn kinds(&self) -> Vec<String> {
		(self.chunks.iter())
			.map(|chunk| format!("{:?}", chunk.kind).to_lowercase())
			.collect()
	}

	/// Configure the decoder as the encoder's metadata said, decode each chunk, made again
	/// of its bytes, then flush and close it: its frames stay to take, by [`Self::frame`].
	pub async fn decode(&mut self) -> Result<(), String> {
		let decoder = self.decoder.take().ok_or("the decoder was finished")?;
		let config = self.config.clone().ok_or("the encoder gave no decoder config")?;
		decoder.configure(&config).map_err(shown)?;
		for chunk in &self.chunks {
			decoder
				.decode(&EncodedVideoChunk::new(&chunk.init()).map_err(shown)?)
				.map_err(shown)?;
		}
		decoder.flush().await.map_err(shown)
	}

	/// Take the next frame decoded, which [`Self::frame`] hands over: whether there was one,
	/// or none once every frame was taken.
	pub async fn pull(&mut self) -> Result<bool, String> {
		self.pulled = self.decoded.next().await.map_err(shown)?;
		Ok(self.pulled.is_some())
	}

	/// The frame [`Self::pull`] took, which crosses to JavaScript as the decoder's own object.
	pub fn frame(&mut self) -> Js<class::VideoFrame> {
		self.pulled.take().expect("a frame was pulled").into_js()
	}
}

/// An audio encoder whose chunks a decoder decodes, as [`Video`]'s.
pub struct Audio {
	sample_rate: u32,
	channels: u32,
	encoder: Option<AudioEncoder>,
	encoded: AudioEncoded,
	decoder: Option<AudioDecoder>,
	decoded: AudioDecoded,
	config: Option<AudioDecoderConfig>,
	chunks: Vec<Chunk>,
	pulled: Option<AudioData>,
}

/// What the decoded audio held.
pub struct Decoded {
	/// How many samples each channel held, in all.
	pub frames: u32,
	/// The last `AudioData`'s sample rate, in hertz.
	pub sample_rate: f32,
	/// The last `AudioData`'s channels.
	pub channels: u32,
	/// The first `AudioData`'s timestamp, in microseconds.
	pub first: i64,
	/// The root mean square of the first channel's samples.
	pub rms: f64,
}

impl Audio {
	/// Encode `codec` at `sample_rate` hertz with `channels` channels.
	pub fn new(codec: String, sample_rate: u32, channels: u32) -> Result<Self, String> {
		let (encoder, encoded) = AudioEncoder::new().map_err(shown)?;
		let (decoder, decoded) = AudioDecoder::new().map_err(shown)?;
		let mut config = AudioEncoderConfig::new(codec, sample_rate, channels);
		config.bitrate = Some(128_000);
		encoder.configure(&config).map_err(shown)?;
		Ok(Self {
			sample_rate,
			channels,
			encoder: Some(encoder),
			encoded,
			decoder: Some(decoder),
			decoded,
			config: None,
			chunks: Vec::new(),
			pulled: None,
		})
	}

	fn encoder(&self) -> Result<&AudioEncoder, String> {
		self.encoder
			.as_ref()
			.ok_or_else(|| "the encoder was finished".to_string())
	}

	/// Encode `frames` samples of a sine of `hertz` and `amplitude` in each channel, the
	/// stream's `start`th sample on, as `AudioData` Rust makes of planar 32-bit floats.
	pub fn encode_sine(&self, start: u32, frames: u32, hertz: f32, amplitude: f32) -> Result<(), String> {
		let rate = self.sample_rate as f32;
		let channel: Vec<f32> = (start..start + frames)
			.map(|i| amplitude * (std::f32::consts::TAU * hertz * i as f32 / rate).sin())
			.collect();
		let bytes: Vec<u8> = (0..self.channels)
			.flat_map(|_| channel.iter().flat_map(|sample| sample.to_le_bytes()))
			.collect();
		let timestamp = Timestamp::from_micros(i64::from(start) * 1_000_000 / i64::from(self.sample_rate));
		let init = AudioDataInit::new(AudioSampleFormat::F32Planar, rate, frames, self.channels, timestamp);
		let data = AudioData::new(&init, &bytes).map_err(shown)?;
		self.encoder()?.encode(&data).map_err(shown)
	}

	/// Encode `data`, which JavaScript gave: Rust drops it after, closing it.
	pub fn encode(&self, data: Js<class::AudioData>) -> Result<(), String> {
		self.encoder()?.encode(&AudioData::from(data)).map_err(shown)
	}

	/// Flush the encoder, then close it, taking each chunk it made: how many.
	pub async fn finish(&mut self) -> Result<u32, String> {
		let encoder = self.encoder.take().ok_or("the encoder was finished")?;
		encoder.flush().await.map_err(shown)?;
		drop(encoder);
		while let Some((chunk, metadata)) = self.encoded.next().await.map_err(shown)? {
			if let Some(config) = metadata.and_then(|m| m.decoder_config) {
				self.config = Some(config);
			}
			self.chunks.push(Chunk::of_audio(&chunk).map_err(shown)?);
		}
		Ok(self.chunks.len() as u32)
	}

	/// Configure the decoder as the encoder's metadata said, decode each chunk, made again
	/// of its bytes, then flush and close it.
	pub async fn decode(&mut self) -> Result<(), String> {
		let decoder = self.decoder.take().ok_or("the decoder was finished")?;
		let config = self.config.clone().ok_or("the encoder gave no decoder config")?;
		decoder.configure(&config).map_err(shown)?;
		for chunk in &self.chunks {
			decoder
				.decode(&EncodedAudioChunk::new(&chunk.init()).map_err(shown)?)
				.map_err(shown)?;
		}
		decoder.flush().await.map_err(shown)
	}

	/// Take the next `AudioData` decoded, which [`Self::data`] hands over: whether there was one.
	pub async fn pull(&mut self) -> Result<bool, String> {
		self.pulled = self.decoded.next().await.map_err(shown)?;
		Ok(self.pulled.is_some())
	}

	/// The `AudioData` [`Self::pull`] took, which crosses to JavaScript as the decoder's own object.
	pub fn data(&mut self) -> Js<class::AudioData> {
		self.pulled.take().expect("audio was pulled").into_js()
	}

	/// Take every `AudioData` decoded, copying each one's first channel into Rust's memory as
	/// planar 32-bit floats, whatever its own format.
	pub async fn drain(&mut self) -> Result<Decoded, String> {
		let mut samples: Vec<f32> = Vec::new();
		let mut first = None;
		let (mut sample_rate, mut channels) = (0.0, 0);
		while let Some(data) = self.decoded.next().await.map_err(shown)? {
			let info = data.info().map_err(shown)?;
			first.get_or_insert(info.timestamp.as_micros());
			(sample_rate, channels) = (info.sample_rate, info.number_of_channels);
			let mut options = AudioDataCopyToOptions::plane(0);
			options.format = Some(AudioSampleFormat::F32Planar);
			let mut bytes = vec![0; data.allocation_size(&options).map_err(shown)? as usize];
			data.copy_to(&mut bytes, &options).map_err(shown)?;
			samples.extend(
				bytes
					.chunks_exact(4)
					.map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
			);
		}
		let squares: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
		Ok(Decoded {
			frames: samples.len() as u32,
			sample_rate,
			channels,
			first: first.unwrap_or_default(),
			rms: (squares / samples.len().max(1) as f64).sqrt(),
		})
	}
}

/// A 64 by 64 decoder of `codec`, and what takes its frames.
fn video_decoder(codec: String) -> Result<(VideoDecoder, VideoDecoded), Error> {
	let (decoder, decoded) = VideoDecoder::new()?;
	decoder.configure(&video_config(codec))?;
	Ok((decoder, decoded))
}

/// A chunk of `kind` no decoder decodes: as a key, a VP8 key frame's header, which a decoder
/// takes, whose first partition is cut short, which it then fails to decode; as a delta, zeros.
fn garbage(kind: EncodedChunkType) -> Result<EncodedVideoChunk, Error> {
	let data: &[u8] = match kind {
		EncodedChunkType::Key => &[
			0x10, 0x7d, 0x00, 0x9d, 0x01, 0x2a, 0x40, 0x00, 0x40, 0x00, 0, 0, 0, 0, 0, 0,
		],
		EncodedChunkType::Delta => &[0; 16],
	};
	EncodedVideoChunk::new(&EncodedChunkInit {
		kind,
		timestamp: Timestamp::from_micros(0),
		duration: None,
		data,
	})
}

/// What a decoder configured with `codec`, which the browser cannot run, does: its configure,
/// its output, its state, then a decode and a flush.
pub async fn unsupported(codec: String) -> String {
	let (decoder, mut decoded) = match VideoDecoder::new() {
		Ok(codec) => codec,
		Err(e) => return format!("new {}", e.name()),
	};
	let configure = said(&decoder.configure(&video_config(codec)));
	let output = said(&decoded.next().await);
	let state = decoder.state();
	let decode = garbage(EncodedChunkType::Key).and_then(|chunk| decoder.decode(&chunk));
	let flush = decoder.flush().await;
	format!(
		"configure {configure}, output {output}, {state:?}, decode {}, flush {}",
		said(&decode),
		said(&flush)
	)
}

/// What a malformed config does: the configure throws, and the decoder stays unconfigured.
pub fn malformed() -> String {
	let (decoder, _decoded) = match VideoDecoder::new() {
		Ok(codec) => codec,
		Err(e) => return format!("new {}", e.name()),
	};
	let configure = said(&decoder.configure(&VideoDecoderConfig::new("")));
	format!("configure {configure}, {:?}", decoder.state())
}

/// What a decoder of `codec` does with a delta chunk before any key: refuses it.
pub fn delta_first(codec: String) -> String {
	let (decoder, _decoded) = match video_decoder(codec) {
		Ok(codec) => codec,
		Err(e) => return format!("configure {}", e.name()),
	};
	let decode = garbage(EncodedChunkType::Delta).and_then(|chunk| decoder.decode(&chunk));
	format!("decode {}, {:?}", said(&decode), decoder.state())
}

/// What a decoder of `codec` does with a key chunk it cannot decode: fails, as its output says,
/// and closes.
pub async fn undecodable(codec: String) -> String {
	let (decoder, mut decoded) = match video_decoder(codec) {
		Ok(codec) => codec,
		Err(e) => return format!("configure {}", e.name()),
	};
	let decode = garbage(EncodedChunkType::Key).and_then(|chunk| decoder.decode(&chunk));
	let output = decoded.next().await;
	format!(
		"decode {}, output {}, {:?}",
		said(&decode),
		said(&output),
		decoder.state()
	)
}

/// What a reset does to a decoder of `codec` with a flush pending: abandons the flush, and
/// leaves it unconfigured, open, and configurable again.
pub async fn reset(codec: String) -> String {
	let (decoder, _decoded) = match video_decoder(codec.clone()) {
		Ok(codec) => codec,
		Err(e) => return format!("configure {}", e.name()),
	};
	let flush = decoder.flush();
	let reset = said(&decoder.reset());
	let flushed = said(&flush.await);
	let state = decoder.state();
	let again = said(&decoder.configure(&video_config(codec)));
	format!(
		"reset {reset}, flush {flushed}, {state:?}, configure {again}, {:?}",
		decoder.state()
	)
}

/// What dropping a decoder's output does: closes the decoder, which refuses what follows.
pub fn detached(codec: String) -> String {
	let (decoder, decoded) = match video_decoder(codec) {
		Ok(codec) => codec,
		Err(e) => return format!("configure {}", e.name()),
	};
	drop(decoded);
	let decode = garbage(EncodedChunkType::Key).and_then(|chunk| decoder.decode(&chunk));
	format!("{:?}, decode {}", decoder.state(), said(&decode))
}

/// What dropping a decoder's input does: its output ends.
pub async fn ended(codec: String) -> String {
	let (decoder, mut decoded) = match video_decoder(codec) {
		Ok(codec) => codec,
		Err(e) => return format!("configure {}", e.name()),
	};
	drop(decoder);
	match decoded.next().await {
		Ok(None) => "end".to_string(),
		Ok(Some(_)) => "a frame".to_string(),
		Err(e) => e.name().to_string(),
	}
}

/// What Rust holds until it drops: frames and audio JavaScript gave it, handles of frames it
/// lent, and codecs left open.
#[derive(Default)]
pub struct Held {
	frames: Vec<VideoFrame>,
	handles: Vec<JsHandle>,
	audio: Vec<AudioData>,
	video: Vec<(VideoDecoder, VideoDecoded)>,
	encoders: Vec<(AudioEncoder, AudioEncoded)>,
}

impl Held {
	/// Nothing yet.
	pub fn new() -> Self {
		Self::default()
	}

	/// Keep `frame`: how many it keeps.
	pub fn keep(&mut self, frame: Js<class::VideoFrame>) -> u32 {
		self.frames.push(frame.into());
		self.frames.len() as u32
	}

	/// Keep a handle of the lent frame, which never closes it, as the frame stays the caller's.
	pub fn keep_handle(&mut self, frame: &Js<class::VideoFrame>) {
		self.handles.push(frame.as_ref().to_owned());
	}

	/// Keep `data`: how many it keeps.
	pub fn keep_audio(&mut self, data: Js<class::AudioData>) -> u32 {
		self.audio.push(data.into());
		self.audio.len() as u32
	}

	/// Open a video decoder of `video` and an audio encoder of `audio`, configured, and keep
	/// both.
	pub fn open(&mut self, video: String, audio: String) -> Result<(), String> {
		self.video.push(video_decoder(video).map_err(shown)?);
		let (encoder, encoded) = AudioEncoder::new().map_err(shown)?;
		encoder
			.configure(&AudioEncoderConfig::new(audio, 48_000, 2))
			.map_err(shown)?;
		self.encoders.push((encoder, encoded));
		Ok(())
	}

	/// Wait, borrowing `frame` throughout, for the first decoder kept to output a frame, which
	/// it never does unfed: a call unloading the module fails, leaving `frame` the caller's.
	pub async fn wait(&mut self, frame: &Js<class::VideoFrame>) -> Result<bool, String> {
		match self.video.first_mut() {
			Some((_, decoded)) => {
				let next = decoded.next().await.map_err(shown)?;
				VideoFrame::from_js_ref(frame).info().map_err(shown)?;
				Ok(next.is_some())
			}
			None => Err("no decoder is kept".to_string()),
		}
	}
}
