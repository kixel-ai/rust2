use super::*;

/// A body that sends one byte every `gap` for `count` bytes.
fn trickle(gap: Duration, count: usize) -> ChannelBody {
	let (sender, chunks) = mpsc::channel(1);
	tokio::spawn(async move {
		for _ in 0..count {
			tokio::time::sleep(gap).await;
			if sender.send(Ok(Bytes::from_static(b"x"))).await.is_err() {
				return;
			}
		}
	});
	ChannelBody {
		chunks,
		size: None,
		progress: Progress::new(),
	}
}

/// Drain a piped body without a blocking thread, which would hold the paused clock still.
async fn read_all(body: ChannelBody) -> io::Result<usize> {
	let (mut reader, feed) = pipe(body);
	let read = async {
		let mut count = 0;
		while let Some(chunk) = reader.chunks.recv().await {
			count += chunk?.len();
		}
		Ok(count)
	};
	let ((), count) = tokio::join!(feed, read);
	count
}

#[tokio::test(start_paused = true)]
async fn a_slow_body_outlasts_any_deadline_while_it_moves() {
	// Two minutes at one byte per nine seconds.
	let started = Instant::now();
	assert_eq!(read_all(trickle(Duration::from_secs(9), 14)).await.unwrap(), 14);
	assert!(started.elapsed() > Duration::from_secs(120));
}

#[tokio::test(start_paused = true)]
async fn a_stalled_body_fails_after_the_idle_window() {
	let started = Instant::now();
	let error = read_all(trickle(Duration::from_secs(11), 3)).await.unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::TimedOut);
	assert_eq!(started.elapsed(), IDLE);
}

#[tokio::test(start_paused = true)]
async fn a_send_fails_once_its_reader_stalls() {
	let (sender, mut chunks) = mpsc::channel::<Chunk>(1);
	sender.send(Ok(Bytes::new())).await.unwrap();
	let progress = Progress::new();
	let started = Instant::now();
	// The reader takes nothing, so the send never completes.
	let error = progress.guard(sender.send(Ok(Bytes::new()))).await.unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::TimedOut);
	assert_eq!(started.elapsed(), IDLE);
	chunks.close();
}

/// An upload whose peer takes a chunk every `gap`, then replies once it has all `count`.
async fn upload(gap: Duration, count: usize) -> io::Result<()> {
	let body = trickle(Duration::ZERO, count);
	let progress = body.progress();
	let peer = async move {
		tokio::pin!(body);
		while let Some(frame) = std::future::poll_fn(|cx| body.as_mut().poll_frame(cx)).await {
			frame.unwrap();
			tokio::time::sleep(gap).await;
		}
	};
	progress.guard(peer).await
}

#[tokio::test(start_paused = true)]
async fn an_upload_waits_for_its_reply_as_long_as_its_body_moves() {
	let started = Instant::now();
	upload(Duration::from_secs(9), 14).await.unwrap();
	assert!(started.elapsed() > Duration::from_secs(120));
	let error = upload(Duration::from_secs(11), 3).await.unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::TimedOut);
}

#[test]
fn codecs_round_trip() {
	for codec in [Codec::Lz4, Codec::Zstd] {
		let data: Vec<u8> = (0..300_000_u32).map(|value| (value % 251) as u8).collect();
		let mut encoder = codec.encoder(Vec::new()).unwrap();
		encoder.write_all(&data).unwrap();
		let encoded = encoder.finish().unwrap();
		assert!(encoded.len() < data.len());
		let mut decoded = Vec::new();
		codec
			.decoder(encoded.as_slice())
			.unwrap()
			.read_to_end(&mut decoded)
			.unwrap();
		assert_eq!(decoded, data);
	}
}
