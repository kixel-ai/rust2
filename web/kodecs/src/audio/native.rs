use super::*;
use kodecs_opus::{Application, Mapping};

#[derive(Clone)]
pub(super) struct Storage(Vec<u8>);
impl Storage {
	pub(super) fn new(_: Format, _: u8, _: Timestamp, data: &[u8]) -> Result<Self, Error> {
		Ok(Self(data.to_vec()))
	}
	pub(super) fn copy_to(&self, plane: u8, dst: &mut [u8]) -> Result<(), Error> {
		let start = plane as usize * dst.len();
		dst.copy_from_slice(&self.0[start..start + dst.len()]);
		Ok(())
	}
}

pub(super) async fn encoder_supported(_: &EncoderConfig) -> bool {
	true
}
pub(super) async fn decoder_supported(_: &DecoderConfig) -> bool {
	true
}

pub(super) struct Encoder {
	codec: Box<kodecs_opus::Encoder>,
	pcm: Vec<f32>,
	size: usize,
	config: DecoderConfig,
	next: Option<i64>,
	output: Sink<Packet>,
}
impl Encoder {
	pub(super) fn new(config: &EncoderConfig, output: Sink<Packet>) -> Result<Self, Error> {
		let mut codec = Box::new(
			kodecs_opus::Encoder::new(RATE, config.channels, Application::Audio).map_err(|_| Error::NotSupported)?,
		);
		codec.set_bitrate(BITRATE).map_err(|_| Error::NotSupported)?;
		if codec.lookahead() != Ok(DELAY) {
			return Err(Error::NotSupported);
		}
		let size = FRAME * config.channels as usize;
		let mut header = b"OpusHead".to_vec();
		header.extend_from_slice(&[1, config.channels]);
		header.extend_from_slice(&(DELAY as u16).to_le_bytes());
		header.extend_from_slice(&RATE.to_le_bytes());
		// Zero gain, mapping family zero (mono/stereo).
		header.extend_from_slice(&[0, 0, 0]);
		Ok(Self {
			codec,
			pcm: Vec::with_capacity(size),
			config: DecoderConfig {
				codec: config.codec,
				channels: config.channels,
				description: header.into(),
			},
			size,
			next: None,
			output,
		})
	}
	pub(super) fn encode(&mut self, data: &Data) -> Result<(), Error> {
		self.next.get_or_insert(data.timestamp.0);
		let channels = data.channels as usize;
		let samples = &data.storage.0;
		for frame in 0..data.frames as usize {
			for channel in 0..channels {
				let i = if data.format.planar() {
					channel * data.frames as usize + frame
				} else {
					frame * channels + channel
				};
				let bytes = &samples[i * data.format.width()..];
				self.pcm.push(match data.format {
					Format::F32 | Format::F32Planar => f32::from_ne_bytes(bytes[..4].try_into().unwrap()),
					Format::I16 | Format::I16Planar => {
						i16::from_ne_bytes(bytes[..2].try_into().unwrap()) as f32 / 32768.0
					}
				});
			}
			if self.pcm.len() == self.size {
				self.packet()?;
			}
		}
		Ok(())
	}
	fn packet(&mut self) -> Result<(), Error> {
		let mut bytes = vec![0; 1276];
		let len = self
			.codec
			.encode_float(&self.pcm, &mut bytes)
			.map_err(|_| Error::Data)?;
		bytes.truncate(len);
		let timestamp = self.next.as_mut().unwrap();
		let chunk = Chunk {
			kind: ChunkType::Key,
			timestamp: Timestamp(*timestamp),
			duration: Some(INTERVAL),
			data: bytes.into(),
		};
		self.output
			.try_push(Ok(Packet {
				config: self.config.clone(),
				chunk,
			}))
			.map_err(|_| Error::InvalidState)?;
		*timestamp += INTERVAL.0 as i64;
		self.pcm.clear();
		Ok(())
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		if self.next.is_some() {
			let remaining = self.pcm.len() + DELAY * (self.size / FRAME);
			for _ in 0..remaining.div_ceil(self.size) {
				self.pcm.resize(self.size, 0.0);
				self.packet()?;
			}
		}
		Ok(())
	}
}

pub(super) struct Decoder {
	codec: kodecs_opus::Decoder,
	channels: u8,
	skip: usize,
	start: Option<Timestamp>,
	frames: u64,
	output: Sink<Data>,
}
impl Decoder {
	pub(super) fn new(config: &DecoderConfig, output: Sink<Data>) -> Result<Self, Error> {
		let mapping = Mapping::family0(config.channels).map_err(|_| Error::NotSupported)?;
		let mut codec = kodecs_opus::Decoder::new(RATE, &mapping).map_err(|_| Error::NotSupported)?;
		let h = &config.description;
		codec
			.set_gain(i16::from_le_bytes([h[16], h[17]]))
			.map_err(|_| Error::NotSupported)?;
		Ok(Self {
			codec,
			channels: config.channels,
			skip: u16::from_le_bytes([h[10], h[11]]) as usize,
			start: None,
			frames: 0,
			output,
		})
	}
	pub(super) fn decode(&mut self, chunk: &Chunk) -> Result<(), Error> {
		let channels = self.channels as usize;
		let mut pcm = vec![0.0; FRAME * channels];
		if self
			.codec
			.decode_float(&chunk.data, &mut pcm)
			.map_err(|_| Error::Data)?
			!= FRAME
		{
			return Err(Error::Data);
		}
		let start = self.start.get_or_insert(chunk.timestamp);
		let skip = self.skip.min(FRAME);
		self.skip -= skip;
		if skip == FRAME {
			return Ok(());
		}
		let timestamp = Timestamp(start.0 + (self.frames * 1000 / 48) as i64);
		self.frames += (FRAME - skip) as u64;
		let bytes = pcm[skip * channels..].iter().flat_map(|s| s.to_ne_bytes()).collect();
		self.output
			.try_push(Ok(Data {
				storage: Storage(bytes),
				format: Format::F32,
				channels: self.channels,
				frames: (FRAME - skip) as u32,
				timestamp,
			}))
			.map_err(|_| Error::InvalidState)
	}
	pub(super) async fn flush(&mut self) -> Result<(), Error> {
		Ok(())
	}
}
