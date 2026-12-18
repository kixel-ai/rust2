use std::future::Future;
use std::task::{Context, Poll};
use std::time::Duration;

use rust2_web_host::{Js, JsRef};
use serde::{Deserialize, Serialize};

use crate::codec::{Input, Output};
use crate::host::{self, Kind};
use crate::value::micros;
use crate::video::inputs;
use crate::{
	AacBitstreamFormat, AudioSampleFormat, BitrateMode, CodecState, EncodedAudioChunk, Error, OpusApplication,
	OpusBitstreamFormat, OpusSignal, Timestamp, class, codec,
};

/// How to decode an audio stream: `AudioDecoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioDecoderConfig {
	/// The codec string, such as `opus` or `mp4a.40.2`.
	pub codec: String,
	/// Its sample rate, in hertz.
	pub sample_rate: u32,
	/// How many channels it has.
	pub number_of_channels: u32,
	/// The codec's out-of-band setup, such as AAC's `AudioSpecificConfig` or Opus's
	/// identification header.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub description: Option<Vec<u8>>,
}

impl AudioDecoderConfig {
	/// The config of `codec` at `sample_rate` hertz with `number_of_channels` channels,
	/// setting nothing else.
	pub fn new(codec: impl Into<String>, sample_rate: u32, number_of_channels: u32) -> Self {
		Self {
			codec: codec.into(),
			sample_rate,
			number_of_channels,
			description: None,
		}
	}
}

/// How to encode an audio stream: `AudioEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioEncoderConfig {
	/// The codec string, such as `opus`.
	pub codec: String,
	/// Its sample rate, in hertz.
	pub sample_rate: u32,
	/// How many channels it has.
	pub number_of_channels: u32,
	/// The target bitrate, in bits per second.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub bitrate: Option<u64>,
	/// How the bitrate is held.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub bitrate_mode: Option<BitrateMode>,
	/// Opus's own config.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub opus: Option<OpusEncoderConfig>,
	/// AAC's own config.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub aac: Option<AacEncoderConfig>,
}

impl AudioEncoderConfig {
	/// The config of `codec` at `sample_rate` hertz with `number_of_channels` channels,
	/// setting nothing else.
	pub fn new(codec: impl Into<String>, sample_rate: u32, number_of_channels: u32) -> Self {
		Self {
			codec: codec.into(),
			sample_rate,
			number_of_channels,
			..Self::default()
		}
	}
}

/// Opus's encoder config: `OpusEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OpusEncoderConfig {
	/// How it frames its output.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<OpusBitstreamFormat>,
	/// What the signal is.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub signal: Option<OpusSignal>,
	/// What it is for.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub application: Option<OpusApplication>,
	/// Each frame's duration, in whole microseconds, such as 20 ms.
	#[serde(with = "micros::option", skip_serializing_if = "Option::is_none", default)]
	pub frame_duration: Option<Duration>,
	/// Its complexity, 0 to 10.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub complexity: Option<u32>,
	/// The packet loss it expects, in percent.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub packetlossperc: Option<u32>,
	/// Whether to add in-band forward error correction.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub useinbandfec: Option<bool>,
	/// Whether to send nothing through silence.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub usedtx: Option<bool>,
}

/// AAC's encoder config: `AacEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AacEncoderConfig {
	/// How it frames its output.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<AacBitstreamFormat>,
}

impl AacEncoderConfig {
	/// The config framing its output as `format`.
	pub fn new(format: AacBitstreamFormat) -> Self {
		Self { format: Some(format) }
	}
}

/// What an audio encoder says beside a chunk: `EncodedAudioChunkMetadata`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EncodedAudioChunkMetadata {
	/// The config to decode it and those after it with, which it says as it starts and as it
	/// changes.
	pub decoder_config: Option<AudioDecoderConfig>,
}

/// Raw samples: `AudioDataInit`, whose bytes [`AudioData::new`] copies.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioDataInit {
	/// How its bytes lay out its samples.
	pub format: AudioSampleFormat,
	/// Its sample rate, in hertz.
	pub sample_rate: f32,
	/// How many samples each channel has.
	pub number_of_frames: u32,
	/// How many channels it has.
	pub number_of_channels: u32,
	/// When it is presented.
	pub timestamp: Timestamp,
}

impl AudioDataInit {
	/// The init of samples laid out as `format`, `number_of_frames` of each of
	/// `number_of_channels` at `sample_rate` hertz, presented at `timestamp`.
	pub fn new(
		format: AudioSampleFormat,
		sample_rate: f32,
		number_of_frames: u32,
		number_of_channels: u32,
		timestamp: Timestamp,
	) -> Self {
		Self {
			format,
			sample_rate,
			number_of_frames,
			number_of_channels,
			timestamp,
		}
	}
}

/// What an `AudioData` says of itself, as its attributes read once it is closed too.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioDataInfo {
	/// How its samples lay out, unless closed.
	pub format: Option<AudioSampleFormat>,
	/// Its sample rate, in hertz: 0 once closed.
	pub sample_rate: f32,
	/// How many samples each channel has: 0 once closed.
	pub number_of_frames: u32,
	/// How many channels it has: 0 once closed.
	pub number_of_channels: u32,
	/// How long it lasts.
	#[serde(with = "micros")]
	pub duration: Duration,
	/// When it is presented.
	pub timestamp: Timestamp,
}

/// Which samples of a plane to copy: `AudioDataCopyToOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AudioDataCopyToOptions {
	/// The plane: in a planar format, the channel; in an interleaved one, 0.
	pub plane_index: u32,
	/// The first sample to copy.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame_offset: Option<u32>,
	/// How many samples to copy, by default those after the first.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame_count: Option<u32>,
	/// The format to convert to, by default its own.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<AudioSampleFormat>,
}

impl AudioDataCopyToOptions {
	/// The options copying plane `plane_index` whole, in its own format.
	pub fn plane(plane_index: u32) -> Self {
		Self {
			plane_index,
			..Self::default()
		}
	}
}

/// An `AudioData`: samples the browser holds, which closes as this drops. It crosses to
/// JavaScript as the same object, by [`Self::into_js`], to play in an `AudioWorklet` or send to
/// a worker.
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct AudioData {
	js: Js<class::AudioData>,
}

impl AudioData {
	/// Samples of the bytes `data`, laid out as `init` says, which it copies.
	pub fn new(init: &AudioDataInit, data: &[u8]) -> Result<Self, Error> {
		let json = host::json(init);
		// SAFETY: the JSON, the bytes, and `out` outlive the call.
		let js =
			host::attempt(|out| unsafe { host::data_new(json.as_ptr(), json.len(), data.as_ptr(), data.len(), out) })?;
		Ok(Self { js: host::object(js) })
	}

	/// What it says of itself.
	pub fn info(&self) -> Result<AudioDataInfo, Error> {
		// SAFETY: the handle and `out` outlive the call.
		let json = host::attempt(|out| unsafe { host::data_info(self.js.as_ref(), out) })?;
		host::parse(&json)
	}

	/// How many bytes a copy of it with `options` takes.
	pub fn allocation_size(&self, options: &AudioDataCopyToOptions) -> Result<u32, Error> {
		let json = host::json(options);
		let mut size = 0;
		// SAFETY: the handle, the JSON, and `size` outlive the call.
		host::check(unsafe { host::data_allocation(self.js.as_ref(), json.as_ptr(), json.len(), &mut size) })?;
		Ok(size)
	}

	/// Copy its samples with `options` into `dst`, which holds at least
	/// [`Self::allocation_size`] bytes.
	pub fn copy_to(&self, dst: &mut [u8], options: &AudioDataCopyToOptions) -> Result<(), Error> {
		let json = host::json(options);
		// SAFETY: the handle, the JSON, and `dst` outlive the call, which writes no more than
		// `dst` holds.
		host::check(unsafe {
			host::data_copy(self.js.as_ref(), json.as_ptr(), json.len(), dst.as_mut_ptr(), dst.len())
		})
	}

	/// The object JavaScript lent, as a `&Js<C>` parameter takes it, without a clone of its own.
	pub fn from_js_ref(js: &Js<class::AudioData>) -> &Self {
		// SAFETY: `Self` is `repr(transparent)` over the `Js`.
		unsafe { &*std::ptr::from_ref(js).cast::<Self>() }
	}

	/// The JavaScript object, borrowed for a call.
	pub fn as_ref(&self) -> JsRef<'_> {
		self.js.as_ref()
	}

	/// The JavaScript object, which closes as it drops, or crosses to JavaScript as it is.
	pub fn into_js(self) -> Js<class::AudioData> {
		self.js
	}
}

impl From<Js<class::AudioData>> for AudioData {
	fn from(js: Js<class::AudioData>) -> Self {
		Self { js }
	}
}

impl From<AudioData> for Js<class::AudioData> {
	fn from(data: AudioData) -> Self {
		data.js
	}
}

/// What feeds an `AudioDecoder`, which closes it as it drops: [`AudioDecoded`] takes its samples.
#[derive(Debug)]
pub struct AudioDecoder {
	input: Input,
}

/// The samples an `AudioDecoder` output, in order: dropping it closes the decoder, and each
/// `AudioData` it output that was not taken.
#[derive(Debug)]
pub struct AudioDecoded {
	output: Output,
}

/// What feeds an `AudioEncoder`, which closes it as it drops: [`AudioEncoded`] takes its chunks.
#[derive(Debug)]
pub struct AudioEncoder {
	input: Input,
}

/// The chunks an `AudioEncoder` output, in order, each with what it says beside it: dropping
/// it closes the encoder.
#[derive(Debug)]
pub struct AudioEncoded {
	output: Output,
}

impl AudioDecoder {
	/// A new unconfigured decoder, and what takes its samples.
	pub fn new() -> Result<(Self, AudioDecoded), Error> {
		let (input, output) = Input::new(Kind::AudioDecoder)?;
		Ok((Self { input }, AudioDecoded { output }))
	}

	/// Whether the browser decodes with `config`, or an error if it refuses it as malformed.
	pub fn is_config_supported(config: &AudioDecoderConfig) -> impl Future<Output = Result<bool, Error>> + 'static {
		codec::supported(Kind::AudioDecoder, config)
	}

	/// Configure it, or again: a config the browser cannot run fails it, as its output says.
	pub fn configure(&self, config: &AudioDecoderConfig) -> Result<(), Error> {
		self.input.configure(config)
	}

	/// Queue `chunk` to decode: the first after a configure or flush is a key chunk.
	pub fn decode(&self, chunk: &EncodedAudioChunk) -> Result<(), Error> {
		self.input.decode(chunk.as_ref())
	}
}

impl AudioEncoder {
	/// A new unconfigured encoder, and what takes its chunks.
	pub fn new() -> Result<(Self, AudioEncoded), Error> {
		let (input, output) = Input::new(Kind::AudioEncoder)?;
		Ok((Self { input }, AudioEncoded { output }))
	}

	/// Whether the browser encodes with `config`, or an error if it refuses it as malformed.
	pub fn is_config_supported(config: &AudioEncoderConfig) -> impl Future<Output = Result<bool, Error>> + 'static {
		codec::supported(Kind::AudioEncoder, config)
	}

	/// Configure it, or again: a config the browser cannot run fails it, as its output says.
	pub fn configure(&self, config: &AudioEncoderConfig) -> Result<(), Error> {
		self.input.configure(config)
	}

	/// Queue `data` to encode; it stays the caller's to drop.
	pub fn encode(&self, data: &AudioData) -> Result<(), Error> {
		self.input.encode(data.as_ref(), None::<&()>)
	}
}

inputs!(AudioDecoder, AudioEncoder);

impl AudioDecoded {
	/// The next samples; `None` once the decoder closed and all were taken; or what it failed
	/// with, once all before were taken.
	pub fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<AudioData>, Error>> {
		self.output.poll_take(cx).map_ok(|output| {
			output.map(|taken| AudioData {
				js: host::object(taken.output),
			})
		})
	}

	/// The next samples, as [`Self::poll_next`] polls them.
	pub async fn next(&mut self) -> Result<Option<AudioData>, Error> {
		std::future::poll_fn(|cx| self.poll_next(cx)).await
	}
}

impl AudioEncoded {
	/// The next chunk, with what the encoder says beside it; `None` once the encoder closed
	/// and every chunk was taken; or what it failed with, once every chunk before was taken.
	#[expect(clippy::type_complexity, reason = "a poll of a stream of the encoder's two outputs")]
	pub fn poll_next(
		&mut self,
		cx: &mut Context<'_>,
	) -> Poll<Result<Option<(EncodedAudioChunk, Option<EncodedAudioChunkMetadata>)>, Error>> {
		self.output.poll_take(cx).map(|output| {
			let Some(taken) = output? else {
				return Ok(None);
			};
			let (chunk, metadata) = (taken.output, taken.metadata);
			let metadata = metadata.map(|json| host::parse(&json)).transpose()?;
			Ok(Some((host::object::<class::EncodedAudioChunk>(chunk).into(), metadata)))
		})
	}

	/// The next chunk, as [`Self::poll_next`] polls it.
	pub async fn next(&mut self) -> Result<Option<(EncodedAudioChunk, Option<EncodedAudioChunkMetadata>)>, Error> {
		std::future::poll_fn(|cx| self.poll_next(cx)).await
	}
}
