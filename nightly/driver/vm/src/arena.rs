//! Guest pointers name a storage lifetime. Moving a value leaves its storage alive,
//! so a later assignment can reinitialize the same place.

#[cfg(test)]
mod test;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trap {
	DanglingRef,
	UseAfterMove,
	StaleSlice,
	InvalidAssumption,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address {
	index: usize,
	epoch: u32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct Container {
	owner: Address,
	version: u32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct Slice {
	container: Container,
	pub start: usize,
	pub len: usize,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct Slot<T> {
	epoch: u32,
	version: u32,
	value: Option<T>,
}

#[derive(serde::Serialize, serde::Deserialize)]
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
		let slot = self
			.slots
			.get_mut(at.index)
			.filter(|s| s.epoch == at.epoch)
			.ok_or(Trap::DanglingRef)?;
		slot.version = slot.version.checked_add(1).ok_or(Trap::StaleSlice)?;
		// Most assignment destinations are uninitialized. Avoid moving the
		// entire displaced enum through the caller on that path.
		if slot.value.is_none() {
			slot.value = value;
			return Ok(None);
		}
		Ok(std::mem::replace(&mut slot.value, value))
	}

	pub fn take(&mut self, at: Address) -> Result<T, Trap> {
		self.replace(at, None)?.ok_or(Trap::UseAfterMove)
	}

	pub fn end(&mut self, mut at: Address) -> Result<Option<T>, Trap> {
		let value = self.reset(&mut at)?;
		self.free.push(at.index);
		Ok(value)
	}

	// Stack reuse starts a new storage lifetime without a round-trip via
	// the free list. Old addresses must still fail their epoch check.
	pub fn reset(&mut self, at: &mut Address) -> Result<Option<T>, Trap> {
		self.slot(*at)?;
		let slot = &mut self.slots[at.index];
		// Never permit an ancient reference to name a new allocation after wraparound.
		slot.epoch = slot.epoch.checked_add(1).ok_or(Trap::DanglingRef)?;
		at.epoch = slot.epoch;
		slot.version = 0;
		if slot.value.is_none() {
			return Ok(None);
		}
		Ok(slot.value.take())
	}

	pub fn container(&self, owner: Address) -> Result<Container, Trap> {
		self.read(owner)?;
		Ok(Container {
			owner,
			version: self.slot(owner)?.version,
		})
	}

	pub fn owner(&self, container: Container) -> Result<Address, Trap> {
		if self.slot(container.owner)?.version != container.version {
			return Err(Trap::StaleSlice);
		}
		Ok(container.owner)
	}

	pub fn slice(&self, owner: Address, start: usize, len: usize) -> Result<Slice, Trap> {
		Ok(Slice {
			container: self.container(owner)?,
			start,
			len,
		})
	}

	pub fn resolve(&self, slice: Slice) -> Result<&T, Trap> {
		self.read(self.owner(slice.container)?)
	}
}
