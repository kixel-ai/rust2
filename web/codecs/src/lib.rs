//! Browser WebCodecs for crates a rust2-wasm web module runs, over rust2-web-host: no
//! wasm-bindgen, and no pixel copy unless asked for.
//!
//! Each codec splits into its input, which configures it and queues what it works on, and
//! its output, which takes what it made in order, as a poll-native stream: a decoder's
//! [`VideoFrame`]s or [`AudioData`], or an encoder's [`EncodedVideoChunk`]s or
//! [`EncodedAudioChunk`]s with their metadata. The browser's callbacks never reach Rust: the
//! runtime queues each output, and wakes the output's task once there is one. A codec closes
//! as either half drops; dropping its output also closes each output not taken, and its input
//! leaves them to take. [`VideoDecoder::queue_size`] and [`VideoDecoder::dequeue`] hold a
//! producer to the codec's pace.
//!
//! A [`VideoFrame`] or [`AudioData`] is the browser's object, often on the GPU, which crosses to
//! JavaScript as itself, by token, to draw, upload, or play, and closes as Rust drops it; its
//! pixels or samples reach Rust's memory only by `copy_to`. Configs, options, and attributes
//! cross as the JSON of the WebIDL dictionaries they are, so every member the browser takes is
//! here, and what it throws is an [`Error`] rather than an abort.
//!
//! The binding's runtime implements the host module `rust2-web/codecs@1` in
//! `ffi/wasm/runtime/host.ts`, and unloading the module closes every codec, frame, and audio
//! Rust still held. Off the web no handle exists, so the crate builds for every target, and
//! each call making one fails as a `NotSupportedError`.

#![cfg_attr(
	not(test),
	deny(
		clippy::unwrap_used,
		clippy::expect_used,
		clippy::panic,
		clippy::indexing_slicing,
		clippy::arithmetic_side_effects,
		clippy::await_holding_lock
	)
)]

mod audio;
mod chunk;
mod codec;
mod error;
mod host;
mod value;
mod video;

#[cfg(test)]
mod test;

pub use audio::*;
pub use chunk::*;
pub use error::*;
pub use value::{
	AacBitstreamFormat, AlphaOption, AudioSampleFormat, AvcBitstreamFormat, BitrateMode, CodecState, EncodedChunkType,
	HardwareAcceleration, HevcBitstreamFormat, LatencyMode, OpusApplication, OpusBitstreamFormat, OpusSignal,
	PlaneLayout, PredefinedColorSpace, Rect, Timestamp, Unknown, VideoColorPrimaries, VideoColorSpace,
	VideoEncoderBitrateMode, VideoMatrixCoefficients, VideoPixelFormat, VideoTransferCharacteristics,
};
pub use video::{
	AvcEncoderConfig, EncodedVideoChunkMetadata, HevcEncoderConfig, QuantizerOptions, SvcOutputMetadata, VideoDecoded,
	VideoDecoder, VideoDecoderConfig, VideoEncoded, VideoEncoder, VideoEncoderConfig, VideoEncoderEncodeOptions,
	VideoFrame, VideoFrameBufferInit, VideoFrameCopy, VideoFrameCopyToOptions, VideoFrameInfo,
};

/// The JavaScript classes of this crate's handles, which a `pub` function an export takes or
/// returns as `Js<C>`, as each type here converts to and from.
pub mod class {
	pub use rust2_web_host::{AudioData, VideoFrame};

	rust2_web_host::class! {
		/// `EncodedVideoChunk`
		pub EncodedVideoChunk,
		/// `EncodedAudioChunk`
		pub EncodedAudioChunk,
	}
}
