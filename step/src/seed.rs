//! The seeds of the tests that generate Rust.

/// splitmix64: a seed draws the same on every host.
pub struct Rng(pub u64);

impl Rng {
	pub fn bits(&mut self) -> u64 {
		self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
		let mut z = self.0;
		z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
		z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
		z ^ (z >> 31)
	}

	/// A number under `n`.
	pub fn below(&mut self, n: usize) -> usize {
		(self.bits() % n as u64) as usize
	}
}

/// The seed a nightly draws from: the variable `var`'s, to reproduce a run,
/// else the day's UTC date as the digits `YYYYMMDD`, so each night explores anew.
pub fn day_seed(var: &str) -> u64 {
	if let Some(seed) = std::env::var_os(var) {
		let seed = seed.to_str().and_then(|s| s.parse().ok());
		return seed.unwrap_or_else(|| panic!("{var} is a u64"));
	}
	let secs = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.expect("the clock is past 1970")
		.as_secs();
	let (year, month, day) = civil((secs / 86_400) as i64);
	(year * 10_000 + month * 100 + day) as u64
}

/// The proleptic Gregorian date of `days` since 1970-01-01, after Howard Hinnant's
/// `civil_from_days`.
fn civil(days: i64) -> (i64, i64, i64) {
	let z = days + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z.rem_euclid(146_097);
	let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = doy - (153 * mp + 2) / 5 + 1;
	let month = if mp < 10 { mp + 3 } else { mp - 9 };
	(yoe + era * 400 + i64::from(month <= 2), month, day)
}
