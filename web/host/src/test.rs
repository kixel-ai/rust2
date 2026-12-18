use super::*;

#[test]
fn handles_cross_as_their_token() {
	// An import passes each by its token, `Option` of an owned one its `0` for `None`.
	assert_eq!(size_of::<JsHandle>(), size_of::<u32>());
	assert_eq!(size_of::<Option<JsHandle>>(), size_of::<u32>());
	assert_eq!(size_of::<Js<VideoFrame>>(), size_of::<u32>());
	assert_eq!(size_of::<Option<Js<ReadableStream>>>(), size_of::<u32>());
	assert_eq!(size_of::<JsRef<'_>>(), size_of::<u32>());
}

#[test]
fn classes_are_named_as_their_constructors() {
	assert_eq!((ReadableStream::NAME, ReadableStream::CLOSE), ("ReadableStream", false));
	assert_eq!((Promise::NAME, Promise::CLOSE), ("Promise", false));
	assert_eq!((VideoFrame::NAME, VideoFrame::CLOSE), ("VideoFrame", true));
	assert_eq!((AudioData::NAME, AudioData::CLOSE), ("AudioData", true));
}

#[test]
fn handles_are_send_and_sync() {
	fn shared<T: Send + Sync>() {}
	shared::<JsHandle>();
	shared::<Js<WebTransport>>();
	shared::<JsRef<'static>>();
	fn sent<T: Send>() {}
	sent::<JsPromise>();
}
