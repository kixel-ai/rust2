pub struct Entry<'a>(pub &'a mut i32);
impl Drop for Entry<'_> {
	fn drop(&mut self) {
		*self.0 += 1;
	}
}

#[cfg(refusal)]
pub struct Bad;
#[cfg(refusal)]
impl Drop for Bad {
	fn drop(&mut self) {
		unsafe extern "C" {
			fn foreign();
		}
		unsafe { foreign() }
	}
}
