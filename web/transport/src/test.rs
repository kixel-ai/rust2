use std::task::Poll;

use url::Url;

use crate::{fetch, js, web_socket, web_transport};

#[test]
fn values_cross_threads_as_their_traits_need() {
	// A web module runs Rust on JavaScript's one thread, and a handle crosses it as a token.
	fn sent<T: Send>() {}
	fn shared<T: Send + Sync>() {}
	shared::<web_transport::Session>();
	sent::<web_transport::Connecting>();
	sent::<web_transport::SendStream>();
	sent::<web_transport::RecvStream>();
	shared::<web_transport::Error>();
	sent::<web_socket::Connecting>();
	sent::<web_socket::WebSocket>();
	shared::<web_socket::Error>();
	sent::<fetch::Fetch>();
	shared::<fetch::Error>();
}

#[test]
fn off_the_web_each_api_is_unsupported() {
	let mut cx = js::noop();
	let url = Url::parse("https://localhost:4443/").unwrap();
	let mut session = web_transport::Session::connect(&url, &web_transport::Options::default());
	assert!(matches!(
		session.poll_connected(&mut cx),
		Poll::Ready(Err(web_transport::Error::Unsupported("WebTransport")))
	));
	let url = Url::parse("wss://localhost:4443/").unwrap();
	let mut socket = web_socket::WebSocket::connect(&url, &web_socket::Options::default());
	assert!(matches!(
		socket.poll_connected(&mut cx),
		Poll::Ready(Err(web_socket::Error::Unsupported))
	));
	let request = http::Request::get("https://localhost:4443/").body(b"").unwrap();
	let mut response = fetch::fetch(&request);
	assert!(matches!(
		response.poll_response(&mut cx),
		Poll::Ready(Err(fetch::Error::Unsupported))
	));
}
