//! Guest pointers name a storage lifetime. Moving a value leaves its storage alive,
//! so a later assignment can reinitialize the same place.

#[cfg(test)]
mod test;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trap {
	DanglingRef,
	UseAfterMove,
	StaleSlice,
	InvalidAssumption,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
	index: usize,
	epoch: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Slice {
	pub owner: Address,
	version: u32,
	pub start: usize,
	pub len: usize,
}

#[derive(Debug)]
struct Slot<T> {
	epoch: u32,
	version: u32,
	value: Option<T>,
}

pub struct Arena<T> {
	slots: Vec<Slot<T>>,
	free: Vec<usize>,
}

impl<T> Arena<T> {
	pub fn new() -> Self {
		Self {
			slots: Vec::new(),
			free: Vec::new(),
		}
	}

	pub fn alloc(&mut self, value: Option<T>) -> Address {
		if let Some(index) = self.free.pop() {
			let slot = &mut self.slots[index];
			slot.value = value;
			slot.version = 0;
			return Address {
				index,
				epoch: slot.epoch,
			};
		}
		let index = self.slots.len();
		self.slots.push(Slot {
			epoch: 0,
			version: 0,
			value,
		});
		Address { index, epoch: 0 }
	}

	fn slot(&self, at: Address) -> Result<&Slot<T>, Trap> {
		self.slots
			.get(at.index)
			.filter(|s| s.epoch == at.epoch)
			.ok_or(Trap::DanglingRef)
	}

	pub fn read(&self, at: Address) -> Result<&T, Trap> {
		self.slot(at)?.value.as_ref().ok_or(Trap::UseAfterMove)
	}

	pub fn replace(&mut self, at: Address, value: Option<T>) -> Result<Option<T>, Trap> {
		self.slot(at)?;
		let slot = &mut self.slots[at.index];
		slot.version = slot.version.checked_add(1).ok_or(Trap::StaleSlice)?;
		Ok(std::mem::replace(&mut slot.value, value))
	}

	pub fn take(&mut self, at: Address) -> Result<T, Trap> {
		self.replace(at, None)?.ok_or(Trap::UseAfterMove)
	}

	pub fn end(&mut self, at: Address) -> Result<Option<T>, Trap> {
		self.slot(at)?;
		let slot = &mut self.slots[at.index];
		// Never permit an ancient reference to name a new allocation after wraparound.
		slot.epoch = slot.epoch.checked_add(1).ok_or(Trap::DanglingRef)?;
		self.free.push(at.index);
		Ok(slot.value.take())
	}

	pub fn slice(&self, owner: Address, start: usize, len: usize) -> Result<Slice, Trap> {
		self.read(owner)?;
		Ok(Slice {
			owner,
			version: self.slot(owner)?.version,
			start,
			len,
		})
	}

	pub fn resolve(&self, slice: Slice) -> Result<&T, Trap> {
		if self.slot(slice.owner)?.version != slice.version {
			return Err(Trap::StaleSlice);
		}
		self.read(slice.owner)
	}
}
