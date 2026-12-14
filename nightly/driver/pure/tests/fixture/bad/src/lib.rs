pub fn random_state() {
	let _ = std::collections::hash_map::RandomState::new();
}
pub fn map() {
	let _ = std::collections::HashMap::<u8, u8>::new();
}
pub fn clock() {
	inner()
}
fn inner() {
	let _ = std::time::Instant::now();
}
pub fn wall() {
	let _ = std::time::SystemTime::now();
}
pub fn file() {
	let _ = std::fs::read("file");
}
pub fn env() {
	let _ = std::env::var("HOME");
}
pub fn thread() {
	std::thread::spawn(|| ());
}
pub fn before_panic() {
	panic!("{:?}", std::time::Instant::now());
}

unsafe extern "C" {
	fn outside();
}
fn foreign() {
	// SAFETY: this fixture is only compiled, never executed.
	unsafe { outside() }
}

pub fn generic<T>(value: &T) {
	helper(value)
}
fn helper<T>(_: &T) {
	foreign()
}

struct Concrete;
impl good::Read for Concrete {
	fn chunk(&self) -> u8 {
		foreign();
		1
	}
}
pub fn concrete() -> u8 {
	good::decode(&Concrete)
}

pub fn assembly() {
	// SAFETY: empty template has no effects.
	unsafe { std::arch::asm!("") }
}

#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
#[unsafe(naked)]
pub extern "C" fn naked() {
	std::arch::naked_asm!("ret");
}

#[cfg_attr(rust_pure, rust_pure::pure)]
fn selected() {
	foreign()
}

pub fn closure() {
	[1].iter().for_each(|_| foreign())
}
static HOOK: fn() = foreign;
pub fn via_static() {
	HOOK()
}
pub fn impure_pointer() {
	let f: fn() = foreign;
	f()
}
#[derive(Debug)]
pub struct Guard;
impl Drop for Guard {
	fn drop(&mut self) {
		foreign()
	}
}
pub fn generic_drop<T>(x: T) {
	drop((x, Guard));
}

#[cfg_attr(rust_pure, rust_pure::pure)]
mod collection {
	pub fn select_module() {
		super::foreign()
	}
}

struct Boundary;
#[cfg_attr(rust_pure, rust_pure::pure)]
impl Boundary {
	fn select_impl() {
		foreign()
	}
}

pub fn through_vtable() {
	fn call(r: &dyn good::Read) {
		r.chunk();
	}
	call(&Concrete);
}
pub async fn future() {
	foreign()
}
pub fn generic_object<T>(_: T) {
	let obj: &dyn good::Read = &Concrete;
	obj.chunk();
}

pub fn drop_error(result: Result<(), Guard>) {
	result.unwrap()
}
pub type Timer = std::time::Instant;

pub use clock::ImpureDefault;
pub use std::net::Incoming;
pub type System = clock::Source<clock::OsClock>;

pub fn generic_map<K, V>() -> std::collections::HashMap<K, V> {
	std::collections::HashMap::new()
}
trait Stamp {
	fn stamp(&self);
}
impl<T: Clone> Stamp for T {
	fn stamp(&self) {
		foreign()
	}
}
pub fn bounded<T: Clone>(x: &T) {
	x.stamp()
}

pub fn callback() -> impl Fn() {
	|| foreign()
}
pub fn lazy() -> impl Iterator<Item = ()> {
	[()].into_iter().map(|_| foreign())
}
pub fn deferred() -> impl Future<Output = ()> {
	async { foreign() }
}
pub fn make_obj<T>() -> Box<dyn good::Read> {
	Box::new(Concrete)
}
pub fn reify<T>() -> fn() {
	foreign
}
pub fn dynamic_caller() {
	good::invoke(&|_| foreign(), &1)
}

struct Owner;
impl AsRef<[u8]> for Owner {
	fn as_ref(&self) -> &[u8] {
		&[1]
	}
}
impl Drop for Owner {
	fn drop(&mut self) {
		foreign()
	}
}
pub fn owner() {
	drop(bytes::Bytes::from_owner(Owner))
}

struct Secret;
impl std::fmt::Display for Secret {
	fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		foreign();
		Ok(())
	}
}
pub fn render() -> String {
	format!("{}", Secret)
}

mod hidden {
	pub struct Handle;
	impl Handle {
		pub fn read(&self) {
			super::foreign()
		}
	}
}
pub fn handle() -> hidden::Handle {
	hidden::Handle
}

pub use clock::DefaultClock;

pub fn generic_callback<T>() {
	const HOOK: fn() = foreign;
	HOOK()
}
pub fn generic_owner<T: Send + 'static>(x: T) {
	struct Wrapped<T>(T, Owner);
	impl<T> AsRef<[u8]> for Wrapped<T> {
		fn as_ref(&self) -> &[u8] {
			self.1.as_ref()
		}
	}
	drop(bytes::Bytes::from_owner(Wrapped(x, Owner)))
}
pub const PUBLIC_CLOCK: fn() -> std::time::Instant = std::time::Instant::now;

struct Notify<T>(T);
impl<T: Send + Sync + 'static> std::task::Wake for Notify<T> {
	fn wake(self: std::sync::Arc<Self>) {
		foreign()
	}
}
pub fn waker<T: Send + Sync + 'static>(value: T) {
	std::task::Waker::from(std::sync::Arc::new(Notify(value))).wake()
}
pub fn table<T>(i: usize) {
	const TABLE: [fn(); 1] = [foreign];
	TABLE[i]()
}
pub const CALLBACKS: [fn(); 1] = [foreign];
pub fn item() -> impl Fn() {
	foreign
}
pub fn ids() -> impl Iterator<Item = ()> {
	std::iter::repeat_with(foreign)
}
pub trait Consumer {
	fn consume(&self, f: impl Fn());
}
pub fn pass_item(c: impl Consumer) {
	c.consume(foreign)
}
struct Ticks;
impl Iterator for Ticks {
	type Item = ();
	fn next(&mut self) -> Option<()> {
		foreign();
		None
	}
}
pub fn ticks() -> impl Iterator<Item = ()> {
	Ticks
}
pub trait Platform {
	type Time;
}
pub struct Host;
impl Platform for Host {
	type Time = std::time::Instant;
}
pub type Projected = <Host as Platform>::Time;

struct Dispatch<T>(T);
impl<T> Dispatch<T> {
	const TABLE: [fn(T); 1] = [|_| foreign()];
}
pub fn associated<T>(value: T, i: usize) {
	Dispatch::<T>::TABLE[i](value)
}
