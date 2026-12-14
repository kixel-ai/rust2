fn add_one(i: u8) -> u8 {
	i + 1
}

fn apply(f: impl Fn(u8) -> u8) -> u8 {
	f(2)
}

fn twice(mut f: impl FnMut(u8) -> u8) -> u8 {
	let first = f(1);
	f(first)
}

struct Log<'a>(&'a mut u8);

impl Drop for Log<'_> {
	fn drop(&mut self) {
		*self.0 += 1;
	}
}

#[test]
fn functions() {
	let mut drops = 0u8;
	let log = Log(&mut drops);
	let closure = move |x| {
		let _borrow = &log;
		add_one(x)
	};
	assert_eq!(apply(&closure), 3);
	assert_eq!(Some(3).map(closure), Some(4));
	assert_eq!(drops, 1);
	let mut count = 0;
	assert_eq!(
		twice(|i| {
			count += 1;
			i + count
		}),
		4
	);
	assert_eq!(Some(7).map(add_one), Some(8));
	assert!(Result::<u8, u8>::Err(2).map_err(add_one).is_err());
}

#[test]
fn pointers() {
	let table: [fn(u8) -> u8; 2] = [add_one, |i| i + 2];
	assert_eq!(table[1](4), 6);
	assert_eq!(apply(table[0]), 3);
	assert_eq!(Some(2).map(table[1]), Some(4));
}

#[test]
fn shims() {
	let v = vec![1u8, 2];
	assert_eq!(Some(&v).map(Vec::len), Some(2));
	let len: fn(&Vec<u8>) -> usize = Vec::len;
	assert!(len(&v) == 2);
	const LEN: fn(&Vec<u8>) -> usize = Vec::len;
	assert!(LEN(&v) == 2);
	let s = Some("hi").map(str::to_string).unwrap();
	assert!(s.len() == 2);
}

#[test]
fn constant_method() {
	const COPY: fn(&str) -> String = str::to_string;
	assert!(COPY("abc") == "abc");
}

#[test]
fn constant_closure() {
	const ADD: fn(u8) -> u8 = |x| x + 1;
	static TABLE: [fn(u8) -> u8; 1] = [|x| x * 2];
	assert_eq!(TABLE[0](ADD(20)), 42);
}
