//! Guest workload for mir-vm.py, including checked indexing and drop.
use bytes::{Buf, BufMut, Bytes, BytesMut};

fn consume(size: usize, chunk: usize) {
	let mut data = Bytes::from(vec![37u8; size]);
	for i in 0..size / chunk {
		assert_eq!(data.chunk()[0], 37);
		match i % 3 {
			0 => data.advance(chunk),
			1 => assert_eq!(data.split_to(chunk)[chunk - 1], 37),
			_ => assert_eq!(data.copy_to_bytes(chunk)[0], 37),
		}
	}
	assert!(data.is_empty());
}

#[test]
fn read_4k() {
	consume(4096, 1);
}
#[test]
fn read_16k() {
	consume(16384, 1);
}
#[test]
fn read_64k() {
	consume(65536, 1);
}
#[test]
fn blocks_64k() {
	consume(65536, 256);
}
#[test]
fn chunks_64k() {
	consume(65536, 16);
}

#[test]
fn window() {
	let mut data = BytesMut::from(Bytes::from(vec![0u8; 4096]));
	for i in 0..65536 {
		let expected = if i < 4096 { 0 } else { (i - 4096) as u8 };
		assert_eq!(data.split_to(1)[0], expected);
		data.put_u8(i as u8);
	}
	assert_eq!(data.len(), 4096);
	assert_eq!(data[4095], 255);
}
