// One site of each kind, included by the crates that try them at each level.

pub struct Args<'a> {
	pub bytes: &'a [u8],
	pub grown: &'a mut Vec<u8>,
	pub n: usize,
	pub option: Option<u64>,
	pub call: fn() -> u64,
}

macro_rules! sites {
	($make:ident) => {
		$make! {
			(bounds, |a| u64::from(a.bytes[a.n])),
			(slice, |a| a.bytes[a.n..].len() as u64),
			(overflow, |a| (a.n + 1) as u64),
			(division, |a| (10 / a.n) as u64),
			(unwrap, |a| a.option.unwrap()),
			(explicit, |a| if a.n == 3 { panic!("bad length {}", a.n) } else { 0 }),
			(capacity, |a| { a.grown.push(1); 0 }),
			(unproven, |a| (a.call)()),
		}
	};
}
