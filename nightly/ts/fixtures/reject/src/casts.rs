//! bytemuck's casts translation refuses: a mutable cast into bytes whose copy is never
//! written back, and a cast out of bytes, which fails on an alignment only WASM's addresses
//! decide.

/// A mutable cast returned: no variable of the function holds it.
pub fn cast_returned(v: &mut [f32]) -> &mut [u8] {
	bytemuck::cast_slice_mut(v)
}

/// Mutable casts of each pair, kept together: the one variable holding the copy the call
/// makes can't keep them apart.
pub fn casts_kept(pairs: &mut [[f32; 2]]) {
	let mut kept = Vec::new();
	for pair in pairs.iter_mut() {
		kept.push(bytemuck::cast_slice_mut::<f32, u8>(pair));
	}
	for bytes in kept {
		bytes[0] = 1;
	}
}

/// Bytes cast to the floats they hold, which panics unless they are aligned to four.
pub fn cast_from_bytes(bytes: &[u8]) -> f32 {
	bytemuck::cast_slice::<u8, f32>(bytes)[0]
}
