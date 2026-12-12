//! bytemuck's casts of slices of numbers into their bytes, which translation maps: a
//! shared one's bytes, and a mutable one's written by index, by a std method, through a
//! subslice, by a function it is given, and in a loop, then read back as the numbers.

/// The input's `N`-byte chunks.
fn chunks<const N: usize>(data: &[u8]) -> impl Iterator<Item = [u8; N]> + '_ {
	data.chunks_exact(N).map(|c| {
		let mut chunk = [0; N];
		chunk.copy_from_slice(c);
		chunk
	})
}

/// Every element's quiet bit set, which keeps each NaN quiet: V8 quiets a signaling one
/// stored in an array, as the README says, so the cases make none.
fn quiet(bytes: &mut [u8], size: usize) {
	let (at, bit) = match size {
		4 => (2, 0x40),
		_ => (6, 0x08),
	};
	for element in bytes.chunks_exact_mut(size) {
		element[at] |= bit;
	}
}

/// Write `seed` and what follows it into `bytes`, as a function given the slice does.
fn scramble(bytes: &mut [u8], seed: u8) {
	for (i, b) in bytes.iter_mut().enumerate() {
		*b = b.wrapping_mul(31).wrapping_add(seed).wrapping_add(i as u8);
	}
}

/// The bytes of each type's numbers made of the input, and of `f32`s and `f64`s after
/// writes through their bytes the input picks.
pub(crate) fn casts(data: &[u8], out: &mut Vec<u8>) {
	let pick = data.first().copied().unwrap_or(0);
	let shorts: Vec<i16> = chunks(data).map(i16::from_le_bytes).collect();
	let words: [u32; 2] = [
		0x0102_0304,
		u32::from_le_bytes(chunks(data).next().unwrap_or([0xff; 4])),
	];
	let longs: Vec<u64> = chunks(data).map(u64::from_le_bytes).collect();
	let wides: Vec<i128> = chunks(data).map(i128::from_le_bytes).collect();
	let sizes: Vec<usize> = chunks(data).map(usize::from_le_bytes).collect();
	let signed: Vec<i8> = data.iter().map(|&b| b as i8).collect();
	out.extend_from_slice(bytemuck::cast_slice::<i16, u8>(&shorts));
	out.extend_from_slice(bytemuck::cast_slice::<u32, u8>(&words));
	out.extend_from_slice(bytemuck::cast_slice::<u64, u8>(&longs));
	out.extend_from_slice(bytemuck::cast_slice::<i128, u8>(&wides));
	out.extend_from_slice(bytemuck::cast_slice::<usize, u8>(&sizes));
	out.extend_from_slice(bytemuck::cast_slice::<i8, u8>(&signed));
	out.extend_from_slice(bytemuck::cast_slice::<u8, u8>(data));

	let mut floats: Vec<f32> = chunks(data)
		.map(|c| f32::from_bits(u32::from_le_bytes(c) | 0x0040_0000))
		.collect();
	out.extend_from_slice(bytemuck::cast_slice::<f32, u8>(&floats));
	{
		let bytes = bytemuck::cast_slice_mut::<f32, u8>(&mut floats);
		// By index, as the input picks, and reading back what was written.
		for (i, &b) in data.iter().enumerate().skip(1) {
			if let Some(at) = bytes.get_mut(b as usize % (i + 1)) {
				*at ^= b;
			}
		}
		out.push(bytes.iter().fold(0, |a, &b| a ^ b));
		match pick % 4 {
			0 => bytes.reverse(),
			1 => scramble(bytes, pick),
			2 => {
				let half = bytes.len() / 2;
				scramble(&mut bytes[half..], pick);
			}
			_ => bytes.fill(pick),
		}
		quiet(bytes, 4);
	}
	for f in &floats {
		out.extend_from_slice(&f.to_bits().to_le_bytes());
	}

	// A vector's new tail, as web-codecs' `append_to` fills one.
	let mut doubles = vec![1.5f64, -0.0];
	let len = doubles.len();
	doubles.resize(len + data.len() / 8, 0.0);
	{
		let bytes = bytemuck::cast_slice_mut::<f64, u8>(&mut doubles[len..]);
		let n = bytes.len();
		bytes.copy_from_slice(&data[..n]);
		quiet(bytes, 8);
	}
	for d in &doubles {
		out.extend_from_slice(&d.to_bits().to_le_bytes());
	}

	// A cast in each run of a loop, whose slice no later run sees.
	let mut pairs = [0.25f32, -2.0, 3.5, f32::INFINITY, 1e-40];
	for (i, pair) in pairs.chunks_mut(2).enumerate() {
		let bytes = bytemuck::cast_slice_mut::<f32, u8>(pair);
		bytes[0] ^= pick.wrapping_add(i as u8);
		if let Some(last) = bytes.last_mut() {
			*last ^= 0x80;
		}
	}
	for f in &pairs {
		out.extend_from_slice(&f.to_bits().to_le_bytes());
	}

	// A mutable cast of bytes is the bytes.
	let mut own = data.to_vec();
	bytemuck::cast_slice_mut::<u8, u8>(&mut own).reverse();
	out.extend_from_slice(&own);
}
