pub use std::time::Instant as Clock;

pub trait PureDefault {
	fn answer(&self) -> u8 {
		42
	}
}
pub trait ImpureDefault {
	fn tick(&self) -> Clock {
		Clock::now()
	}
}
pub trait Time {
	fn now() -> u64;
}
pub struct OsClock;
impl Time for OsClock {
	fn now() -> u64 {
		Clock::now().elapsed().as_secs()
	}
}
pub struct Source<T>(pub T);
impl<T: Time> Source<T> {
	pub fn read(&self) -> u64 {
		T::now()
	}
}
impl<T> Source<T> {
	pub fn bounded(&self) -> Clock
	where
		T: Time,
	{
		Clock::now()
	}
}
pub struct DefaultClock;
impl ImpureDefault for DefaultClock {}
