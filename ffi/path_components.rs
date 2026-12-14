/// A lossless encoding of the values Rust compares, including normalized Windows prefixes.
fn components(path: &std::path::Path) -> Vec<u8> {
	use std::path::{Component, Prefix};
	fn part(out: &mut Vec<u8>, s: &std::ffi::OsStr) {
		let bytes = s.as_encoded_bytes();
		out.extend_from_slice(&bytes.len().to_le_bytes());
		out.extend_from_slice(bytes);
	}
	let mut out = Vec::new();
	for component in path.components() {
		match component {
			Component::RootDir => out.push(0),
			Component::CurDir => out.push(1),
			Component::ParentDir => out.push(2),
			Component::Normal(name) => {
				out.push(3);
				part(&mut out, name);
			}
			Component::Prefix(prefix) => match prefix.kind() {
				Prefix::Verbatim(s) => {
					out.push(4);
					part(&mut out, s);
				}
				Prefix::VerbatimUNC(a, b) => {
					out.push(5);
					part(&mut out, a);
					part(&mut out, b);
				}
				Prefix::VerbatimDisk(d) => out.extend([6, d]),
				Prefix::DeviceNS(s) => {
					out.push(7);
					part(&mut out, s);
				}
				Prefix::UNC(a, b) => {
					out.push(8);
					part(&mut out, a);
					part(&mut out, b);
				}
				Prefix::Disk(d) => out.extend([9, d]),
			},
		}
	}
	out
}
