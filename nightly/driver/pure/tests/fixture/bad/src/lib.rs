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

pub fn unknown(f: fn()) {
	f()
}
pub fn object(r: &dyn good::Read) {
	r.chunk();
}
pub fn owned(payload: bytes::Bytes) -> Result<bytes::Bytes, ()> {
	if payload.len() > 16 {
		return Err(());
	}
	Ok(payload)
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

pub fn forwarded(f: fn()) {
	fn call(f: fn()) {
		f()
	}
	call(|| {});
	call(f);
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
