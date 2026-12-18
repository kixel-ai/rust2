use super::{Error, headers};

/// The bytes `fetch_read` writes of `pairs`.
fn encode(pairs: &[(&[u8], &[u8])]) -> Vec<u8> {
	let mut out = (pairs.len() as u32).to_le_bytes().to_vec();
	for (name, value) in pairs {
		for part in [name, value] {
			out.extend((part.len() as u32).to_le_bytes());
			out.extend(*part);
		}
	}
	out
}

#[test]
fn headers_read_each_pair_in_order() {
	let read = headers(&encode(&[
		(b"content-type", b"text/plain"),
		(b"x-repeat", b"1"),
		(b"x-repeat", b"2"),
		(b"x-latin1", b"caf\xe9"),
		(b"x-empty", b""),
	]))
	.unwrap();
	assert_eq!(read.len(), 5);
	assert_eq!(read["content-type"], "text/plain");
	let repeated: Vec<_> = read.get_all("x-repeat").iter().collect();
	assert_eq!(repeated, ["1", "2"]);
	assert_eq!(read["x-latin1"].as_bytes(), b"caf\xe9");
	assert_eq!(read["x-empty"], "");
	assert!(headers(&encode(&[])).unwrap().is_empty());
}

#[test]
fn headers_cut_short_or_running_over_are_errors() {
	let whole = encode(&[(b"a", b"b")]);
	for end in 0..whole.len() {
		let cut = whole.get(..end).unwrap();
		assert!(matches!(headers(cut), Err(Error::Response(_))), "{end} bytes");
	}
	let mut over = whole.clone();
	over.push(0);
	assert!(matches!(headers(&over), Err(Error::Response(_))));
	// A length past the end, rather than one that wraps.
	let mut huge = 1u32.to_le_bytes().to_vec();
	huge.extend(u32::MAX.to_le_bytes());
	assert!(matches!(headers(&huge), Err(Error::Response(_))));
}

#[test]
fn headers_http_does_not_take_are_errors() {
	assert!(matches!(
		headers(&encode(&[(b"bad name", b"v")])),
		Err(Error::Response(_))
	));
	assert!(matches!(
		headers(&encode(&[(b"name", b"a\nb")])),
		Err(Error::Response(_))
	));
}
