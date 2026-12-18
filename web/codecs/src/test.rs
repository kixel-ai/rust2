use std::time::Duration;

use serde_json::json;

use crate::*;

/// The JSON a value crosses as, which `host.ts` hands the browser's WebIDL dictionary.
fn crossed(value: &impl serde::Serialize) -> serde_json::Value {
	serde_json::from_slice(&crate::host::json(value)).unwrap()
}

#[test]
fn configs_cross_as_their_webidl_members() {
	let mut decoder = VideoDecoderConfig::new("avc1.42001f");
	decoder.description = Some(vec![1, 66, 0, 31]);
	decoder.coded_width = Some(64);
	decoder.coded_height = Some(48);
	decoder.hardware_acceleration = Some(HardwareAcceleration::PreferSoftware);
	decoder.optimize_for_latency = Some(true);
	decoder.color_space = Some(VideoColorSpace {
		matrix: Some(VideoMatrixCoefficients::Bt2020Ncl),
		full_range: Some(false),
		..VideoColorSpace::default()
	});
	assert_eq!(
		crossed(&decoder),
		json!({
			"codec": "avc1.42001f",
			"description": [1, 66, 0, 31],
			"codedWidth": 64,
			"codedHeight": 48,
			"colorSpace": { "matrix": "bt2020-ncl", "fullRange": false },
			"hardwareAcceleration": "prefer-software",
			"optimizeForLatency": true,
		})
	);

	let mut encoder = VideoEncoderConfig::new("avc1.42001f", 64, 48);
	encoder.bitrate = Some(1_000_000);
	encoder.framerate = Some(30.0);
	encoder.latency_mode = Some(LatencyMode::Realtime);
	encoder.bitrate_mode = Some(VideoEncoderBitrateMode::Quantizer);
	encoder.scalability_mode = Some("L1T2".to_string());
	encoder.alpha = Some(AlphaOption::Keep);
	encoder.avc = Some(AvcEncoderConfig::new(AvcBitstreamFormat::Annexb));
	assert_eq!(
		crossed(&encoder),
		json!({
			"codec": "avc1.42001f",
			"width": 64,
			"height": 48,
			"bitrate": 1_000_000,
			"framerate": 30.0,
			"alpha": "keep",
			"scalabilityMode": "L1T2",
			"bitrateMode": "quantizer",
			"latencyMode": "realtime",
			"avc": { "format": "annexb" },
		})
	);

	let mut options = VideoEncoderEncodeOptions::key(true);
	options.vp9 = Some(QuantizerOptions::new(30));
	assert_eq!(
		crossed(&options),
		json!({ "keyFrame": true, "vp9": { "quantizer": 30 } })
	);
	// A delta frame still says so, rather than leaving the browser's default to stand in.
	assert_eq!(
		crossed(&VideoEncoderEncodeOptions::default()),
		json!({ "keyFrame": false })
	);

	let mut audio = AudioEncoderConfig::new("opus", 48_000, 2);
	audio.bitrate = Some(64_000);
	audio.opus = Some(OpusEncoderConfig::default());
	if let Some(opus) = &mut audio.opus {
		opus.frame_duration = Some(Duration::from_millis(20));
		opus.application = Some(OpusApplication::Lowdelay);
		opus.useinbandfec = Some(true);
	}
	assert_eq!(
		crossed(&audio),
		json!({
			"codec": "opus",
			"sampleRate": 48_000,
			"numberOfChannels": 2,
			"bitrate": 64_000,
			"opus": { "application": "lowdelay", "frameDuration": 20_000, "useinbandfec": true },
		})
	);
	assert_eq!(
		crossed(&AudioDecoderConfig::new("mp4a.40.2", 44_100, 1)),
		json!({ "codec": "mp4a.40.2", "sampleRate": 44_100, "numberOfChannels": 1 })
	);
}

#[test]
fn inits_cross_without_their_bytes() {
	let data = [1, 2, 3];
	let chunk = EncodedChunkInit {
		kind: EncodedChunkType::Delta,
		timestamp: Timestamp::from_micros(-33_333),
		duration: Some(Duration::from_nanos(33_333_999)),
		data: &data,
	};
	// WebCodecs counts whole microseconds; a timestamp before the origin is negative.
	assert_eq!(
		crossed(&chunk),
		json!({ "type": "delta", "timestamp": -33_333, "duration": 33_333 })
	);

	let mut frame = VideoFrameBufferInit::new(VideoPixelFormat::I420a, 16, 8, Timestamp::from_micros(5));
	frame.layout = Some(vec![PlaneLayout { offset: 0, stride: 16 }]);
	frame.visible_rect = Some(Rect {
		x: 0.0,
		y: 0.0,
		width: 15.0,
		height: 8.0,
	});
	assert_eq!(
		crossed(&frame),
		json!({
			"format": "I420A",
			"codedWidth": 16,
			"codedHeight": 8,
			"timestamp": 5,
			"layout": [{ "offset": 0, "stride": 16 }],
			"visibleRect": { "x": 0.0, "y": 0.0, "width": 15.0, "height": 8.0 },
		})
	);

	let audio = AudioDataInit::new(
		AudioSampleFormat::F32Planar,
		48_000.0,
		960,
		2,
		Timestamp::from_micros(0),
	);
	assert_eq!(
		crossed(&audio),
		json!({ "format": "f32-planar", "sampleRate": 48_000.0, "numberOfFrames": 960, "numberOfChannels": 2, "timestamp": 0 })
	);
	let mut copy = AudioDataCopyToOptions::plane(1);
	copy.format = Some(AudioSampleFormat::S16);
	assert_eq!(crossed(&copy), json!({ "planeIndex": 1, "format": "s16" }));
}

#[test]
fn reports_read_as_the_browser_writes_them() {
	// As Chrome describes an H.264 encoder's first chunk: its decoder config, with the avcC
	// as bytes, and a color space with members unset.
	let metadata: EncodedVideoChunkMetadata = serde_json::from_value(json!({
		"decoderConfig": {
			"codec": "avc1.42001f",
			"codedWidth": 64,
			"codedHeight": 64,
			"description": [1, 66, 0, 31, 255],
			"colorSpace": { "primaries": "bt709", "transfer": null, "matrix": "bt709", "fullRange": false },
			"hardwareAcceleration": "no-preference",
		},
		"svc": { "temporalLayerId": 1 },
	}))
	.unwrap();
	let config = metadata.decoder_config.unwrap();
	assert_eq!(config.description.as_deref(), Some(&[1, 66, 0, 31, 255][..]));
	let color = config.color_space.unwrap();
	assert_eq!(color.primaries, Some(VideoColorPrimaries::Bt709));
	assert_eq!(color.transfer, None);
	assert_eq!(metadata.svc.map(|svc| svc.temporal_layer_id), Some(Some(1)));

	let frame: VideoFrameInfo = serde_json::from_value(json!({
		"format": "I420",
		"codedWidth": 128,
		"codedHeight": 64,
		"codedRect": { "x": 0, "y": 0, "width": 128, "height": 64 },
		"visibleRect": { "x": 0, "y": 0, "width": 64, "height": 64 },
		"displayWidth": 64,
		"displayHeight": 64,
		"duration": null,
		"timestamp": 66_666,
		"colorSpace": { "primaries": null, "transfer": null, "matrix": null, "fullRange": null },
	}))
	.unwrap();
	assert_eq!(frame.format, Some(VideoPixelFormat::I420));
	assert_eq!(
		(frame.coded_width, frame.timestamp.as_micros(), frame.duration),
		(128, 66_666, None)
	);
	assert_eq!(frame.rotation, None);

	// A closed frame's format is null.
	let closed: VideoFrameInfo = serde_json::from_value(json!({
		"format": null, "codedWidth": 0, "codedHeight": 0, "displayWidth": 0, "displayHeight": 0,
		"timestamp": 0, "duration": 1000, "colorSpace": {},
	}))
	.unwrap();
	assert_eq!((closed.format, closed.duration), (None, Some(Duration::from_millis(1))));

	let audio: AudioDataInfo = serde_json::from_value(json!({
		"format": "f32", "sampleRate": 48_000, "numberOfFrames": 648, "numberOfChannels": 2,
		"duration": 13_500, "timestamp": -6_500,
	}))
	.unwrap();
	assert_eq!(audio.format, Some(AudioSampleFormat::F32));
	assert_eq!(audio.duration, Duration::from_micros(13_500));
	assert_eq!(audio.timestamp, Timestamp::from_micros(-6_500));

	let chunk: EncodedChunkInfo =
		serde_json::from_value(json!({ "type": "key", "timestamp": 0, "duration": null, "byteLength": 812 })).unwrap();
	assert_eq!(
		(chunk.kind, chunk.duration, chunk.byte_length),
		(EncodedChunkType::Key, None, 812)
	);
}

#[test]
fn an_unknown_enum_value_goes_back_as_it_came() {
	// A format a newer browser adds is kept, not refused or lost, and crosses back unchanged.
	let format: VideoPixelFormat = serde_json::from_value(json!("P010")).unwrap();
	assert!(matches!(&format, VideoPixelFormat::Other(other) if other.as_str() == "P010"));
	assert_eq!(crossed(&format), json!("P010"));
	assert_eq!(format.to_string(), "P010");
	// Each known value reads as its variant.
	for (value, known) in [
		("NV12", VideoPixelFormat::Nv12),
		("I444AP12", VideoPixelFormat::I444ap12),
		("BGRX", VideoPixelFormat::Bgrx),
	] {
		assert_eq!(serde_json::from_value::<VideoPixelFormat>(json!(value)).unwrap(), known);
		assert_eq!(crossed(&known), json!(value));
	}
}

#[test]
fn errors_name_their_kind() {
	let error = |name: &str| Error::from_parts(name, "message");
	assert_eq!(error("NotSupportedError").kind(), ErrorKind::NotSupported);
	assert_eq!(error("InvalidStateError").kind(), ErrorKind::InvalidState);
	assert_eq!(error("DataError").kind(), ErrorKind::Data);
	assert_eq!(error("EncodingError").kind(), ErrorKind::Encoding);
	assert_eq!(error("AbortError").kind(), ErrorKind::Abort);
	assert_eq!(error("TypeError").kind(), ErrorKind::Type);
	assert_eq!(error("SecurityError").kind(), ErrorKind::Other);
	assert_eq!(error("DataError").to_string(), "DataError: message");
}

#[test]
fn off_the_web_every_value_is_an_error() {
	let off = |error: Error| {
		assert_eq!(error.kind(), ErrorKind::NotSupported, "{error}");
	};
	off(VideoDecoder::new().unwrap_err());
	off(VideoEncoder::new().unwrap_err());
	off(AudioDecoder::new().unwrap_err());
	off(AudioEncoder::new().unwrap_err());
	let frame = VideoFrameBufferInit::new(VideoPixelFormat::Rgba, 1, 1, Timestamp::from_micros(0));
	off(VideoFrame::new(&frame, &[0; 4]).unwrap_err());
	let audio = AudioDataInit::new(AudioSampleFormat::F32, 48_000.0, 1, 1, Timestamp::from_micros(0));
	off(AudioData::new(&audio, &[0; 4]).unwrap_err());
	let chunk = EncodedChunkInit {
		kind: EncodedChunkType::Key,
		timestamp: Timestamp::from_micros(0),
		duration: None,
		data: &[0],
	};
	off(EncodedVideoChunk::new(&chunk).unwrap_err());
	off(EncodedAudioChunk::new(&chunk).unwrap_err());
	// Settled as it is first polled, with no browser to wait on.
	let support = std::pin::pin!(VideoDecoder::is_config_supported(&VideoDecoderConfig::new("vp8")));
	match support.poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
		std::task::Poll::Ready(result) => off(result.unwrap_err()),
		std::task::Poll::Pending => panic!("the support check waits off the web"),
	}
}
