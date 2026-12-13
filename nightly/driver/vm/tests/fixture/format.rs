#[derive(Debug)]
struct Pair {
	lo: i8,
	hi: u16,
}

struct Message(u16);

impl std::fmt::Display for Message {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "id={:04}", self.0)
	}
}

#[test]
fn formatting() {
	let n = -3i8;
	let p = Pair { lo: n, hi: 42 };
	let msg = Message(p.hi);
	assert_eq!(format!("{n:>4} {n:x?} {msg} {msg}").as_bytes(), b"  -3 fd id=0042 id=0042");
	assert_eq!(format!("{p:#?}").as_bytes(), b"Pair {\n    lo: -3,\n    hi: 42,\n}");
	assert_eq!(p.lo, n);
	assert_eq!(msg.to_string().as_bytes(), b"id=0042");
}
