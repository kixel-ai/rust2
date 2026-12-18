use std::future::Future;
use std::task::{Context, Poll};
use std::time::Duration;

use rust2_web_host::{Js, JsPromise, JsRef};
use serde::{Deserialize, Serialize};

use crate::codec::{self, Input, Output};
use crate::host::{self, Kind};
use crate::value::micros;
use crate::{
	AlphaOption, AvcBitstreamFormat, CodecState, EncodedVideoChunk, Error, HardwareAcceleration, HevcBitstreamFormat,
	LatencyMode, PlaneLayout, PredefinedColorSpace, Rect, Timestamp, VideoColorSpace, VideoEncoderBitrateMode,
	VideoPixelFormat, class,
};

/// How to decode a video stream: `VideoDecoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoDecoderConfig {
	/// The codec string, such as `avc1.42001f`, `vp09.00.10.08`, or `av01.0.04M.08`.
	pub codec: String,
	/// The codec's out-of-band setup: for H.264, the `avcC` box, whose presence means its
	/// chunks are length-prefixed, and whose absence that they are Annex B.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub description: Option<Vec<u8>>,
	/// The frames' coded width.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub coded_width: Option<u32>,
	/// The frames' coded height.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub coded_height: Option<u32>,
	/// The width of the frames' display aspect ratio.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_aspect_width: Option<u32>,
	/// The height of the frames' display aspect ratio.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_aspect_height: Option<u32>,
	/// The frames' color space, where the stream does not say.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub color_space: Option<VideoColorSpace>,
	/// Which implementation it prefers.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub hardware_acceleration: Option<HardwareAcceleration>,
	/// Whether to output each frame as soon as it can, rather than buffering for throughput.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub optimize_for_latency: Option<bool>,
	/// The clockwise rotation, in degrees, a multiple of 90, its frames carry.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub rotation: Option<f64>,
	/// Whether its frames are mirrored horizontally, after the rotation.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub flip: Option<bool>,
}

impl VideoDecoderConfig {
	/// The config of `codec`, setting nothing else.
	pub fn new(codec: impl Into<String>) -> Self {
		Self {
			codec: codec.into(),
			..Self::default()
		}
	}
}

/// How to encode a video stream: `VideoEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoEncoderConfig {
	/// The codec string, such as `avc1.42001f`.
	pub codec: String,
	/// The frames' width, as encoded.
	pub width: u32,
	/// The frames' height, as encoded.
	pub height: u32,
	/// The width to display them at.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_width: Option<u32>,
	/// The height to display them at.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_height: Option<u32>,
	/// The target bitrate, in bits per second.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub bitrate: Option<u64>,
	/// The expected frame rate, in frames per second.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub framerate: Option<f64>,
	/// Which implementation it prefers.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub hardware_acceleration: Option<HardwareAcceleration>,
	/// Whether to keep the frames' alpha.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub alpha: Option<AlphaOption>,
	/// The scalability mode, such as `L1T2`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub scalability_mode: Option<String>,
	/// How the bitrate is held.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub bitrate_mode: Option<VideoEncoderBitrateMode>,
	/// What it favors.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub latency_mode: Option<LatencyMode>,
	/// The content hint, as a `MediaStreamTrack`'s, such as `motion`, `detail`, or `text`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub content_hint: Option<String>,
	/// H.264's own config.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub avc: Option<AvcEncoderConfig>,
	/// H.265's own config.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub hevc: Option<HevcEncoderConfig>,
}

impl VideoEncoderConfig {
	/// The config of `codec` encoding `width` by `height` frames, setting nothing else.
	pub fn new(codec: impl Into<String>, width: u32, height: u32) -> Self {
		Self {
			codec: codec.into(),
			width,
			height,
			..Self::default()
		}
	}
}

/// H.264's encoder config: `AvcEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AvcEncoderConfig {
	/// How it frames its output.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<AvcBitstreamFormat>,
}

impl AvcEncoderConfig {
	/// The config framing its output as `format`.
	pub fn new(format: AvcBitstreamFormat) -> Self {
		Self { format: Some(format) }
	}
}

/// H.265's encoder config: `HevcEncoderConfig`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct HevcEncoderConfig {
	/// How it frames its output.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<HevcBitstreamFormat>,
}

impl HevcEncoderConfig {
	/// The config framing its output as `format`.
	pub fn new(format: HevcBitstreamFormat) -> Self {
		Self { format: Some(format) }
	}
}

/// How to encode one frame: `VideoEncoderEncodeOptions`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoEncoderEncodeOptions {
	/// Whether to encode it as a key frame.
	pub key_frame: bool,
	/// H.264's quantizer, under [`VideoEncoderBitrateMode::Quantizer`].
	#[serde(skip_serializing_if = "Option::is_none")]
	pub avc: Option<QuantizerOptions>,
	/// H.265's quantizer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub hevc: Option<QuantizerOptions>,
	/// VP9's quantizer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub vp9: Option<QuantizerOptions>,
	/// AV1's quantizer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub av1: Option<QuantizerOptions>,
}

impl VideoEncoderEncodeOptions {
	/// The options encoding a key frame, or a frame of the encoder's choosing.
	pub fn key(key_frame: bool) -> Self {
		Self {
			key_frame,
			..Self::default()
		}
	}
}

/// A frame's quantizer, under [`VideoEncoderBitrateMode::Quantizer`]: each codec's
/// `VideoEncoderEncodeOptionsFor*`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct QuantizerOptions {
	/// The quantizer, in the codec's own range.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub quantizer: Option<u16>,
}

impl QuantizerOptions {
	/// The options of `quantizer`.
	pub fn new(quantizer: u16) -> Self {
		Self {
			quantizer: Some(quantizer),
		}
	}
}

/// What a video encoder says beside a chunk: `EncodedVideoChunkMetadata`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EncodedVideoChunkMetadata {
	/// The config to decode it and those after it with, which it says as it starts and as it
	/// changes.
	pub decoder_config: Option<VideoDecoderConfig>,
	/// Where the chunk sits in a scalable stream.
	pub svc: Option<SvcOutputMetadata>,
	/// The chunk's alpha, encoded apart.
	pub alpha_side_data: Option<Vec<u8>>,
}

/// Where a chunk sits in a scalable stream: `SvcOutputMetadata`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SvcOutputMetadata {
	/// Its temporal layer, where the browser says.
	pub temporal_layer_id: Option<u32>,
}

/// A frame of raw pixels: `VideoFrameBufferInit`, whose bytes [`VideoFrame::new`] copies.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoFrameBufferInit {
	/// How its bytes lay out its pixels.
	pub format: VideoPixelFormat,
	/// Its width, in pixels, padding included.
	pub coded_width: u32,
	/// Its height, in pixels, padding included.
	pub coded_height: u32,
	/// When it is presented.
	pub timestamp: Timestamp,
	/// How long it is presented, in whole microseconds.
	#[serde(with = "micros::option", skip_serializing_if = "Option::is_none")]
	pub duration: Option<Duration>,
	/// Where each plane starts, and its stride, if not packed tight.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub layout: Option<Vec<PlaneLayout>>,
	/// What of it is shown.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub visible_rect: Option<Rect>,
	/// Its clockwise rotation, in degrees, a multiple of 90.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub rotation: Option<f64>,
	/// Whether it is mirrored horizontally, after the rotation.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub flip: Option<bool>,
	/// The width to display it at.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_width: Option<u32>,
	/// The height to display it at.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub display_height: Option<u32>,
	/// Its color space.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub color_space: Option<VideoColorSpace>,
}

impl VideoFrameBufferInit {
	/// The init of a `coded_width` by `coded_height` frame of `format` presented at
	/// `timestamp`, setting nothing else.
	pub fn new(format: VideoPixelFormat, coded_width: u32, coded_height: u32, timestamp: Timestamp) -> Self {
		Self {
			format,
			coded_width,
			coded_height,
			timestamp,
			duration: None,
			layout: None,
			visible_rect: None,
			rotation: None,
			flip: None,
			display_width: None,
			display_height: None,
			color_space: None,
		}
	}
}

/// What a `VideoFrame` says of itself, as its attributes read once it is closed too.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoFrameInfo {
	/// How its pixels lay out, unless the browser keeps them where only it reads them, or it
	/// is closed.
	pub format: Option<VideoPixelFormat>,
	/// Its width, in pixels, padding included: 0 once closed.
	pub coded_width: u32,
	/// Its height, in pixels, padding included: 0 once closed.
	pub coded_height: u32,
	/// The rectangle of its coded size, unless closed.
	#[serde(default)]
	pub coded_rect: Option<Rect>,
	/// What of it is shown, unless closed.
	#[serde(default)]
	pub visible_rect: Option<Rect>,
	/// The width to display it at.
	pub display_width: u32,
	/// The height to display it at.
	pub display_height: u32,
	/// How long it is presented, if it says.
	#[serde(with = "micros::option", default)]
	pub duration: Option<Duration>,
	/// When it is presented.
	pub timestamp: Timestamp,
	/// Its color space.
	pub color_space: VideoColorSpace,
	/// Its clockwise rotation, in degrees, where the browser says.
	#[serde(default)]
	pub rotation: Option<f64>,
	/// Whether it is mirrored, where the browser says.
	#[serde(default)]
	pub flip: Option<bool>,
}

/// How to copy a frame's pixels: `VideoFrameCopyToOptions`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoFrameCopyToOptions {
	/// What of it to copy, by default what is shown.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub rect: Option<Rect>,
	/// Where each plane goes, by default packed tight.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub layout: Option<Vec<PlaneLayout>>,
	/// The format to convert to, by default its own: an RGB one where the browser converts.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub format: Option<VideoPixelFormat>,
	/// The color space of an RGB conversion.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub color_space: Option<PredefinedColorSpace>,
}

/// A frame's pixels, copied out of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VideoFrameCopy {
	/// The bytes.
	pub data: Vec<u8>,
	/// Where each plane starts in them, and its stride.
	pub layout: Vec<PlaneLayout>,
}

/// A `VideoFrame`: an image the browser holds, often on the GPU, which no copy reaches Rust's
/// memory unless asked for, and which closes as this drops, freeing it at once rather than
/// when the collector runs. It crosses to JavaScript as the same object, by
/// [`Self::into_js`], to draw on a canvas, upload to WebGPU, or send to a worker.
#[derive(Clone, Debug)]
#[repr(transparent)]
pub struct VideoFrame {
	js: Js<class::VideoFrame>,
}

impl VideoFrame {
	/// A frame of the raw pixels `data`, laid out as `init` says, which it copies.
	pub fn new(init: &VideoFrameBufferInit, data: &[u8]) -> Result<Self, Error> {
		let json = host::json(init);
		// SAFETY: the JSON, the bytes, and `out` outlive the call.
		let js =
			host::attempt(|out| unsafe { host::frame_new(json.as_ptr(), json.len(), data.as_ptr(), data.len(), out) })?;
		Ok(Self { js: host::object(js) })
	}

	/// What it says of itself.
	pub fn info(&self) -> Result<VideoFrameInfo, Error> {
		// SAFETY: the handle and `out` outlive the call.
		let json = host::attempt(|out| unsafe { host::frame_info(self.js.as_ref(), out) })?;
		host::parse(&json)
	}

	/// How many bytes a copy of it with `options` takes.
	pub fn allocation_size(&self, options: &VideoFrameCopyToOptions) -> Result<u32, Error> {
		let json = host::json(options);
		let mut size = 0;
		// SAFETY: the handle, the JSON, and `size` outlive the call.
		host::check(unsafe { host::frame_allocation(self.js.as_ref(), json.as_ptr(), json.len(), &mut size) })?;
		Ok(size)
	}

	/// A copy of its pixels with `options`, which the browser makes as this is called, and
	/// may finish later, as on the GPU.
	pub fn copy_to(
		&self,
		options: &VideoFrameCopyToOptions,
	) -> impl Future<Output = Result<VideoFrameCopy, Error>> + 'static {
		let json = host::json(options);
		// SAFETY: the handle and the JSON outlive the call.
		let promise = JsPromise::new(host::promise(unsafe {
			host::frame_copy(self.js.as_ref(), json.as_ptr(), json.len())
		}));
		async move {
			let copy = promise.await.map_err(|e| Error::thrown(&e))?;
			let (mut data, mut layout) = (None, None);
			// SAFETY: the handle and both outs outlive the call.
			unsafe { host::copied(copy.as_ref(), &mut data, &mut layout) };
			Ok(VideoFrameCopy {
				data: host::bytes(&host::given(data)),
				layout: host::parse(&host::given(layout))?,
			})
		}
	}

	/// The object JavaScript lent, as a `&Js<C>` parameter takes it, without a clone of its own.
	pub fn from_js_ref(js: &Js<class::VideoFrame>) -> &Self {
		// SAFETY: `Self` is `repr(transparent)` over the `Js`.
		unsafe { &*std::ptr::from_ref(js).cast::<Self>() }
	}

	/// The JavaScript object, borrowed for a call.
	pub fn as_ref(&self) -> JsRef<'_> {
		self.js.as_ref()
	}

	/// The JavaScript object, which closes as it drops, or crosses to JavaScript as it is.
	pub fn into_js(self) -> Js<class::VideoFrame> {
		self.js
	}
}

impl From<Js<class::VideoFrame>> for VideoFrame {
	fn from(js: Js<class::VideoFrame>) -> Self {
		Self { js }
	}
}

impl From<VideoFrame> for Js<class::VideoFrame> {
	fn from(frame: VideoFrame) -> Self {
		frame.js
	}
}

/// What feeds a `VideoDecoder`, which closes it as it drops: [`VideoDecoded`] takes its frames.
#[derive(Debug)]
pub struct VideoDecoder {
	input: Input,
}

/// The frames a `VideoDecoder` output, in order: dropping it closes the decoder, and each frame
/// it output that was not taken.
#[derive(Debug)]
pub struct VideoDecoded {
	output: Output,
}

/// What feeds a `VideoEncoder`, which closes it as it drops: [`VideoEncoded`] takes its chunks.
#[derive(Debug)]
pub struct VideoEncoder {
	input: Input,
}

/// The chunks a `VideoEncoder` output, in order, each with what it says beside it: dropping
/// it closes the encoder.
#[derive(Debug)]
pub struct VideoEncoded {
	output: Output,
}

impl VideoDecoder {
	/// A new unconfigured decoder, and what takes its frames.
	pub fn new() -> Result<(Self, VideoDecoded), Error> {
		let (input, output) = Input::new(Kind::VideoDecoder)?;
		Ok((Self { input }, VideoDecoded { output }))
	}

	/// Whether the browser decodes with `config`, or an error if it refuses it as malformed.
	pub fn is_config_supported(config: &VideoDecoderConfig) -> impl Future<Output = Result<bool, Error>> + 'static {
		codec::supported(Kind::VideoDecoder, config)
	}

	/// Configure it, or again: a config the browser cannot run fails it, as its output says.
	pub fn configure(&self, config: &VideoDecoderConfig) -> Result<(), Error> {
		self.input.configure(config)
	}

	/// Queue `chunk` to decode: the first after a configure or flush is a key chunk.
	pub fn decode(&self, chunk: &EncodedVideoChunk) -> Result<(), Error> {
		self.input.decode(chunk.as_ref())
	}
}

impl VideoEncoder {
	/// A new unconfigured encoder, and what takes its chunks.
	pub fn new() -> Result<(Self, VideoEncoded), Error> {
		let (input, output) = Input::new(Kind::VideoEncoder)?;
		Ok((Self { input }, VideoEncoded { output }))
	}

	/// Whether the browser encodes with `config`, or an error if it refuses it as malformed.
	pub fn is_config_supported(config: &VideoEncoderConfig) -> impl Future<Output = Result<bool, Error>> + 'static {
		codec::supported(Kind::VideoEncoder, config)
	}

	/// Configure it, or again: a config the browser cannot run fails it, as its output says.
	pub fn configure(&self, config: &VideoEncoderConfig) -> Result<(), Error> {
		self.input.configure(config)
	}

	/// Queue `frame` to encode with `options`; the frame stays the caller's to drop.
	pub fn encode(&self, frame: &VideoFrame, options: &VideoEncoderEncodeOptions) -> Result<(), Error> {
		self.input.encode(frame.as_ref(), Some(options))
	}
}

/// The methods every codec's input shares.
macro_rules! inputs {
	($($name:ident),+) => {$(
		impl $name {
			/// Done once every output of what was queued before this call was output, or an
			/// error, as a reset or close abandons it.
			pub fn flush(&self) -> impl Future<Output = Result<(), Error>> + 'static {
				self.input.flush()
			}

			/// Abandon what is queued and unconfigure it: what it already output stays to take.
			pub fn reset(&self) -> Result<(), Error> {
				self.input.reset()
			}

			/// Its state.
			pub fn state(&self) -> CodecState {
				self.input.state()
			}

			/// How many inputs it has queued and not yet worked through.
			pub fn queue_size(&self) -> u32 {
				self.input.queue_size()
			}

			/// Done once its queue next shrinks, or it closes: how to hold a producer to its pace.
			pub fn dequeue(&self) -> impl Future<Output = ()> + 'static {
				self.input.dequeue()
			}
		}
	)+};
}
pub(crate) use inputs;

inputs!(VideoDecoder, VideoEncoder);

impl VideoDecoded {
	/// The next frame; `None` once the decoder closed and every frame was taken; or what it
	/// failed with, once every frame before was taken.
	pub fn poll_next(&mut self, cx: &mut Context<'_>) -> Poll<Result<Option<VideoFrame>, Error>> {
		self.output.poll_take(cx).map_ok(|output| {
			output.map(|taken| VideoFrame {
				js: host::object(taken.output),
			})
		})
	}

	/// The next frame, as [`Self::poll_next`] polls it.
	pub async fn next(&mut self) -> Result<Option<VideoFrame>, Error> {
		std::future::poll_fn(|cx| self.poll_next(cx)).await
	}
}

impl VideoEncoded {
	/// The next chunk, with what the encoder says beside it; `None` once the encoder closed
	/// and every chunk was taken; or what it failed with, once every chunk before was taken.
	#[expect(clippy::type_complexity, reason = "a poll of a stream of the encoder's two outputs")]
	pub fn poll_next(
		&mut self,
		cx: &mut Context<'_>,
	) -> Poll<Result<Option<(EncodedVideoChunk, Option<EncodedVideoChunkMetadata>)>, Error>> {
		self.output.poll_take(cx).map(|output| {
			let Some(taken) = output? else {
				return Ok(None);
			};
			let (chunk, metadata) = (taken.output, taken.metadata);
			let metadata = metadata.map(|json| host::parse(&json)).transpose()?;
			Ok(Some((host::object::<class::EncodedVideoChunk>(chunk).into(), metadata)))
		})
	}

	/// The next chunk, as [`Self::poll_next`] polls it.
	pub async fn next(&mut self) -> Result<Option<(EncodedVideoChunk, Option<EncodedVideoChunkMetadata>)>, Error> {
		std::future::poll_fn(|cx| self.poll_next(cx)).await
	}
}
