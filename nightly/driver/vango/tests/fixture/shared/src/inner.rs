pub(crate) fn explode() {
	panic!("boom");
}

pub(super) fn half(x: u32) -> u32 {
	x / 2
}

#[cfg(test)]
mod test;
