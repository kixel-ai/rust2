//! The values WebCodecs' dictionaries hold, each serialized as its WebIDL form.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Declare a WebIDL enum: its values, each as WebCodecs spells it, and [`Unknown`] for one a
/// newer browser reports, kept as it was spelled.
macro_rules! web_enum {
	($(#[$attr:meta])* pub enum $name:ident { $($(#[$vattr:meta])* $variant:ident = $value:literal,)+ }) => {
		$(#[$attr])*
		#[derive(Clone, Debug, PartialEq, Eq, Hash)]
		#[non_exhaustive]
		pub enum $name {
			$($(#[$vattr])* $variant,)+
			/// A value a newer browser reported, which this crate does not know yet.
			Other(Unknown),
		}

		impl $name {
			/// The value, as WebCodecs spells it.
			pub fn as_str(&self) -> &str {
				match self {
					$(Self::$variant => $value,)+
					Self::Other(other) => other.as_str(),
				}
			}
		}

		impl fmt::Display for $name {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				f.write_str(self.as_str())
			}
		}

		impl Serialize for $name {
			fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
				serializer.serialize_str(self.as_str())
			}
		}

		impl<'de> Deserialize<'de> for $name {
			fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
				let value = String::deserialize(deserializer)?;
				Ok(match value.as_str() {
					$($value => Self::$variant,)+
					_ => Self::Other(Unknown(value)),
				})
			}
		}
	};
}

/// A value of a WebIDL enum a newer browser reported, as it spelled it, which goes back to
/// the browser as it came.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unknown(String);

impl Unknown {
	/// The value, as the browser spelled it.
	pub fn as_str(&self) -> &str {
		&self.0
	}
}

web_enum! {
	/// `VideoPixelFormat`: how a `VideoFrame` lays out its pixels.
	pub enum VideoPixelFormat {
		/// `I420`: 8-bit Y, U, and V planes, U and V at half width and height.
		I420 = "I420",
		/// `I420P10`
		I420p10 = "I420P10",
		/// `I420P12`
		I420p12 = "I420P12",
		/// `I420A`: `I420` and an alpha plane.
		I420a = "I420A",
		/// `I420AP10`
		I420ap10 = "I420AP10",
		/// `I420AP12`
		I420ap12 = "I420AP12",
		/// `I422`: U and V at half width.
		I422 = "I422",
		/// `I422P10`
		I422p10 = "I422P10",
		/// `I422P12`
		I422p12 = "I422P12",
		/// `I422A`
		I422a = "I422A",
		/// `I422AP10`
		I422ap10 = "I422AP10",
		/// `I422AP12`
		I422ap12 = "I422AP12",
		/// `I444`: U and V at full size.
		I444 = "I444",
		/// `I444P10`
		I444p10 = "I444P10",
		/// `I444P12`
		I444p12 = "I444P12",
		/// `I444A`
		I444a = "I444A",
		/// `I444AP10`
		I444ap10 = "I444AP10",
		/// `I444AP12`
		I444ap12 = "I444AP12",
		/// `NV12`: a Y plane, and U and V interleaved at half width and height.
		Nv12 = "NV12",
		/// `RGBA`
		Rgba = "RGBA",
		/// `RGBX`: `RGBA` whose alpha is ignored.
		Rgbx = "RGBX",
		/// `BGRA`
		Bgra = "BGRA",
		/// `BGRX`
		Bgrx = "BGRX",
	}
}

web_enum! {
	/// `VideoColorPrimaries`
	pub enum VideoColorPrimaries {
		/// `bt709`
		Bt709 = "bt709",
		/// `bt470bg`
		Bt470bg = "bt470bg",
		/// `smpte170m`
		Smpte170m = "smpte170m",
		/// `bt2020`
		Bt2020 = "bt2020",
		/// `smpte432`
		Smpte432 = "smpte432",
	}
}

web_enum! {
	/// `VideoTransferCharacteristics`
	pub enum VideoTransferCharacteristics {
		/// `bt709`
		Bt709 = "bt709",
		/// `smpte170m`
		Smpte170m = "smpte170m",
		/// `iec61966-2-1`, sRGB's.
		Iec6196621 = "iec61966-2-1",
		/// `linear`
		Linear = "linear",
		/// `pq`
		Pq = "pq",
		/// `hlg`
		Hlg = "hlg",
	}
}

web_enum! {
	/// `VideoMatrixCoefficients`
	pub enum VideoMatrixCoefficients {
		/// `rgb`
		Rgb = "rgb",
		/// `bt709`
		Bt709 = "bt709",
		/// `bt470bg`
		Bt470bg = "bt470bg",
		/// `smpte170m`
		Smpte170m = "smpte170m",
		/// `bt2020-ncl`
		Bt2020Ncl = "bt2020-ncl",
	}
}

web_enum! {
	/// `HardwareAcceleration`: which implementation a codec prefers.
	pub enum HardwareAcceleration {
		/// `no-preference`, the default.
		NoPreference = "no-preference",
		/// `prefer-hardware`
		PreferHardware = "prefer-hardware",
		/// `prefer-software`
		PreferSoftware = "prefer-software",
	}
}

web_enum! {
	/// `AlphaOption`: whether an encoder keeps a frame's alpha.
	pub enum AlphaOption {
		/// `keep`
		Keep = "keep",
		/// `discard`, the default.
		Discard = "discard",
	}
}

web_enum! {
	/// `LatencyMode`: what an encoder favors.
	pub enum LatencyMode {
		/// `quality`, the default.
		Quality = "quality",
		/// `realtime`
		Realtime = "realtime",
	}
}

web_enum! {
	/// `VideoEncoderBitrateMode`
	pub enum VideoEncoderBitrateMode {
		/// `constant`
		Constant = "constant",
		/// `variable`, the default.
		Variable = "variable",
		/// `quantizer`: each frame's quantizer, from [`crate::VideoEncoderEncodeOptions`].
		Quantizer = "quantizer",
	}
}

web_enum! {
	/// `BitrateMode`, an audio encoder's.
	pub enum BitrateMode {
		/// `constant`
		Constant = "constant",
		/// `variable`, the default.
		Variable = "variable",
	}
}

web_enum! {
	/// `AvcBitstreamFormat`: how an H.264 encoder frames its output.
	pub enum AvcBitstreamFormat {
		/// `annexb`: start codes, with each key chunk's parameter sets.
		Annexb = "annexb",
		/// `avc`: length prefixes, with the parameter sets in the decoder config's description,
		/// the default.
		Avc = "avc",
	}
}

web_enum! {
	/// `HevcBitstreamFormat`: how an H.265 encoder frames its output.
	pub enum HevcBitstreamFormat {
		/// `annexb`
		Annexb = "annexb",
		/// `hevc`, the default.
		Hevc = "hevc",
	}
}

web_enum! {
	/// `OpusBitstreamFormat`
	pub enum OpusBitstreamFormat {
		/// `opus`: raw packets, the default.
		Opus = "opus",
		/// `ogg`: with the Ogg identification header in the decoder config's description.
		Ogg = "ogg",
	}
}

web_enum! {
	/// `OpusSignal`
	pub enum OpusSignal {
		/// `auto`
		Auto = "auto",
		/// `music`
		Music = "music",
		/// `voice`
		Voice = "voice",
	}
}

web_enum! {
	/// `OpusApplication`
	pub enum OpusApplication {
		/// `voip`
		Voip = "voip",
		/// `audio`
		Audio = "audio",
		/// `lowdelay`
		Lowdelay = "lowdelay",
	}
}

web_enum! {
	/// `AacBitstreamFormat`
	pub enum AacBitstreamFormat {
		/// `aac`: raw frames, the default.
		Aac = "aac",
		/// `adts`
		Adts = "adts",
	}
}

web_enum! {
	/// `AudioSampleFormat`: how `AudioData` lays out its samples.
	pub enum AudioSampleFormat {
		/// `u8`, interleaved.
		U8 = "u8",
		/// `s16`
		S16 = "s16",
		/// `s32`
		S32 = "s32",
		/// `f32`
		F32 = "f32",
		/// `u8-planar`: a plane of each channel.
		U8Planar = "u8-planar",
		/// `s16-planar`
		S16Planar = "s16-planar",
		/// `s32-planar`
		S32Planar = "s32-planar",
		/// `f32-planar`
		F32Planar = "f32-planar",
	}
}

web_enum! {
	/// `PredefinedColorSpace`: an RGB copy's color space.
	pub enum PredefinedColorSpace {
		/// `srgb`
		Srgb = "srgb",
		/// `display-p3`
		DisplayP3 = "display-p3",
	}
}

/// A media time: microseconds from the stream's origin, as WebCodecs stamps each frame and
/// chunk, before it if negative.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
	/// The time `micros` microseconds from the origin.
	pub const fn from_micros(micros: i64) -> Self {
		Self(micros)
	}

	/// Its microseconds from the origin.
	pub const fn as_micros(self) -> i64 {
		self.0
	}
}

/// A `Duration` as WebCodecs' whole microseconds, truncating what is finer.
pub(crate) mod micros {
	use std::time::Duration;

	use serde::{Deserialize, Deserializer, Serializer};

	pub(crate) fn serialize<S: Serializer>(value: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
		serializer.serialize_u128(value.as_micros())
	}

	pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
		u64::deserialize(deserializer).map(Duration::from_micros)
	}

	/// [`micros`](self) of an optional one, which a dictionary leaves out as `None`.
	pub(crate) mod option {
		use std::time::Duration;

		use serde::{Deserialize, Deserializer, Serializer};

		pub(crate) fn serialize<S: Serializer>(value: &Option<Duration>, serializer: S) -> Result<S::Ok, S::Error> {
			match value {
				Some(value) => super::serialize(value, serializer),
				None => serializer.serialize_none(),
			}
		}

		pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Duration>, D::Error> {
			Ok(Option::<u64>::deserialize(deserializer)?.map(Duration::from_micros))
		}
	}
}

/// A rectangle of a frame, in pixels: `DOMRectInit`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rect {
	/// Its left edge.
	pub x: f64,
	/// Its top edge.
	pub y: f64,
	/// Its width.
	pub width: f64,
	/// Its height.
	pub height: f64,
}

/// Where a plane of a frame's copy starts, and the bytes between its rows: `PlaneLayout`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlaneLayout {
	/// Its first byte's offset.
	pub offset: u32,
	/// The bytes from one row's start to the next's.
	pub stride: u32,
}

/// A frame's color space: `VideoColorSpaceInit`, each member unset as `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VideoColorSpace {
	/// Its primaries.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub primaries: Option<VideoColorPrimaries>,
	/// Its transfer characteristics.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub transfer: Option<VideoTransferCharacteristics>,
	/// Its matrix coefficients.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub matrix: Option<VideoMatrixCoefficients>,
	/// Whether it uses the full range of values rather than the limited one.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub full_range: Option<bool>,
}

/// Whether a chunk decodes on its own, `"key"`, or after those before it, `"delta"`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EncodedChunkType {
	/// `key`
	Key,
	/// `delta`
	Delta,
}

/// A codec's `state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodecState {
	/// `unconfigured`: made or reset, and not yet configured.
	Unconfigured,
	/// `configured`
	Configured,
	/// `closed`: closed, or failed, for good.
	Closed,
}
