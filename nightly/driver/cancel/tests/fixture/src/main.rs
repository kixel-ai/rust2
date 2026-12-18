use std::io::{Read, Write};

fn main() {
	// In replay the parent test exits before stopping us. Keep its output handles
	// open until the sweep returns, then acknowledge the test runner's signal.
	if std::env::var_os("RUST2_CANCEL_TARGET").is_some() {
		let mut stream = std::net::TcpStream::connect(std::env::var("CANCEL_FIXTURE_LISTENER").unwrap()).unwrap();
		stream
			.set_read_timeout(Some(std::time::Duration::from_secs(10)))
			.unwrap();
		let mut signal = [0];
		stream.read_exact(&mut signal).unwrap();
		stream.write_all(&signal).unwrap();
	}
}
