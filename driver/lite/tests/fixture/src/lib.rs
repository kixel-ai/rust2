//! What rust2-lite's tests lint. A line ending in `//~` and lint names is where rust2-lite
//! reports each of them, `async_code` and `impl_future` only under `--deny-async`, and no
//! other line has a report.

use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;

/// The one future type spawns go through.
pub type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Spawns a boxed future, which compiles tokio's task machinery once.
pub fn spawn_boxed(future: BoxFuture) {
	tokio::spawn(future);
}

/// Spawns unboxed futures.
pub fn spawns() {
	tokio::spawn(async {}); //~ unboxed_spawn async_code
	let mut set = tokio::JoinSet::default();
	set.spawn(std::future::ready(())); //~ unboxed_spawn
	set.spawn(Box::pin(std::future::ready(())) as BoxFuture);
	let spawn = tokio::spawn;
	spawn(std::future::ready(())); //~ unboxed_spawn
	// Reported where the macro is called, not in tokio's source.
	tokio::spawn_ready!(); //~ unboxed_spawn
	cold();
	spawn_boxed(boxed());
	let _ = (private(), private_generic(1));
}

#[cfg_attr(rust_lite_lint, allow(rust_lite::unboxed_spawn, reason = "a cold path"))]
fn cold() {
	tokio::spawn(std::future::ready(()));
}

/// An exported `async fn`.
pub async fn fetch() -> u8 { //~ unboxed_async_boundary async_code
	1
}

/// An exported `-> impl Future`.
pub fn later() -> impl Future<Output = u8> { //~ unboxed_async_boundary impl_future
	std::future::ready(1)
}

/// An exported boxed future.
pub fn boxed() -> BoxFuture {
	Box::pin(async {}) //~ async_code
}

async fn private() {} //~ async_code

/// An exported generic function.
pub fn generic<T: Copy>(value: T) -> T { //~ generic_boundary
	value
}

/// A generic function that erases its parameter at once.
pub fn erased<T: Debug + 'static>(value: T) -> Box<dyn Debug> {
	Box::new(value)
}

/// One that erases it with a cast.
pub fn erased_cast<T: Debug + 'static>(value: T) -> String {
	format!("{:?}", Box::new(value) as Box<dyn Debug>)
}

/// One that converts its argument and forwards it to a non-generic function.
pub fn forwards(value: impl Into<String>) -> usize {
	let value = value.into();
	length(value)
}

/// One that converts its argument, but compiles its own logic per instantiation.
pub fn converts(value: impl Into<String>) -> usize { //~ generic_boundary
	let value = value.into();
	if value.is_empty() { 0 } else { length(value) }
}

/// One whose forward instantiates generic work of its own.
pub fn serializes<T: Debug>(value: T) -> usize { //~ generic_boundary
	format!("{value:?}").len()
}

/// One that binds its generic work before its forward.
pub fn bound<T: Debug>(value: T) -> usize { //~ generic_boundary
	let text = format!("{value:?}");
	text.len()
}

/// One whose forward instantiates its callee with its own const parameter.
pub fn forwards_const<const N: usize>() -> usize { //~ generic_boundary
	capacity::<N>()
}

fn capacity<const N: usize>() -> usize {
	N
}

/// A constant in a body has a body of its own.
pub fn sized() -> usize {
	[0u8; std::mem::size_of::<u32>()].len()
}

fn length(value: String) -> usize {
	value.len()
}

/// Lifetimes compile once.
pub fn lifetime<'a>(value: &'a str) -> &'a str {
	value
}

fn private_generic<T>(value: T) -> T {
	value
}

/// A justified exception.
#[cfg_attr(rust_lite_lint, allow(rust_lite::generic_boundary, reason = "a thin conversion"))]
pub fn allowed<T: Into<String>>(value: T) -> String {
	value.into()
}

/// An exported generic type.
pub struct Wrapper<T>(pub T); //~ generic_boundary

/// A concrete type.
pub struct Plain(pub u8);

impl Plain {
	/// An exported generic method.
	pub fn method<T: Into<u8>>(value: T) -> Self { //~ generic_boundary
		Plain(value.into().wrapping_add(1))
	}
}

/// An exported trait's generic method.
pub trait Visit {
	/// Visits a value.
	fn visit<T>(&self, value: T); //~ generic_boundary
}

/// Its signature is the trait's.
impl Visit for Plain {
	fn visit<T>(&self, _: T) {}
}
