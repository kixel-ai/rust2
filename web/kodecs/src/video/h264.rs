//! Validate access-unit framing before either decoder mutates state.
use super::*;

fn take<'a>(data: &mut &'a [u8], n: usize) -> Result<&'a [u8], Error> {
	let head = data.get(..n).ok_or(Error::Data)?;
	*data = &data[n..];
	Ok(head)
}
fn prefixed<'a>(data: &mut &'a [u8], width: usize) -> Result<&'a [u8], Error> {
	let mut len = 0;
	for byte in take(data, width)? {
		len = (len << 8) | *byte as usize;
	}
	if len == 0 {
		return Err(Error::Data);
	}
	take(data, len)
}

/// ISO 14496-15 AVCDecoderConfigurationRecord.
pub(super) fn config(c: &DecoderConfig) -> Result<(Option<usize>, Vec<&[u8]>), Error> {
	let Some(mut data) = c.description.as_deref() else {
		return Ok((None, Vec::new()));
	};
	let header = take(&mut data, 6)?;
	let Codec::H264 { profile, .. } = c.codec;
	if header[0] != 1 || header[1] != profile || header[4] < 252 || header[4] == 254 || header[5] < 224 {
		return Err(Error::Data);
	}
	let mut units = Vec::new();
	for kind in [7, 8] {
		let count = if kind == 7 {
			header[5] & 31
		} else {
			take(&mut data, 1)?[0]
		};
		if count == 0 {
			return Err(Error::Data);
		}
		for _ in 0..count {
			let nal = prefixed(&mut data, 2)?;
			if nal[0] & 0x9f != kind || (kind == 7 && nal.get(1) != Some(&profile)) {
				return Err(Error::Data);
			}
			units.push(nal);
		}
	}
	// Some muxers omit the optional High profile extension. Only 8-bit 4:2:0 fits.
	if !data.is_empty() && !(profile == 100 && data == [0xfd, 0xf8, 0xf8, 0]) {
		return Err(Error::Data);
	}
	Ok((Some((header[4] & 3) as usize + 1), units))
}

pub(super) fn units(chunk: &Chunk, length: Option<usize>) -> Result<Vec<&[u8]>, Error> {
	let mut data = &chunk.data[..];
	let mut units = Vec::new();
	if let Some(width) = length {
		while !data.is_empty() {
			units.push(prefixed(&mut data, width)?);
		}
	} else {
		// Include any zero_byte and trailing_zero_8bits in the separator.
		let mut start = None;
		let mut zeros = 0;
		for i in 0..data.len() {
			if data[i] == 0 {
				zeros += 1;
				continue;
			}
			if data[i] == 1 && zeros >= 2 {
				if let Some(begin) = start {
					units.push(&data[begin..i - zeros]);
				}
				start = Some(i + 1);
			} else if start.is_none() {
				return Err(Error::Data);
			}
			zeros = 0;
		}
		units.push(&data[start.ok_or(Error::Data)?..data.len() - zeros]);
	}
	let (mut sps, mut pps, mut idr, mut first) = (false, false, false, false);
	for nal in &units {
		let byte = *nal.first().ok_or(Error::Data)?;
		if byte & 128 != 0 {
			return Err(Error::Data);
		}
		match byte & 31 {
			7 => sps = true,
			8 => pps = true,
			// first_mb_in_slice is Exp-Golomb coded. Only zero starts with a one.
			// A second slice starting at macroblock zero belongs to another picture.
			1 | 5 if nal.get(1).ok_or(Error::Data)? & 128 != 0 => {
				if first {
					return Err(Error::Data);
				}
				first = true;
				idr = byte & 31 == 5;
			}
			_ => {}
		}
	}
	if !first || (chunk.kind == ChunkType::Key && (!idr || length.is_none() && !(sps && pps))) {
		return Err(Error::Data);
	}
	Ok(units)
}
