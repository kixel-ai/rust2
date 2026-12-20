#[cfg_attr(rust_pure, rust_pure::linear)]
pub struct AckToken(pub u32);

#[cfg_attr(rust_pure, rust_pure::linear)]
pub enum Frame {
	Ack(u64),
	Data(Vec<u8>),
}
impl Drop for Frame {
	fn drop(&mut self) {}
}

#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "retire acknowledged token"))]
fn retire(_: AckToken) {}
#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "consume nested option"))]
fn consume_nested(_: Option<Result<AckToken, ()>>) {}
#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "drain and release frames"))]
pub fn drain(mut items: Vec<Frame>, frame: Box<Frame>) {
	items.push(*frame);
	for item in items {
		drop(item)
	}
}
pub fn optional(t: Option<AckToken>) {
	if let Some(x) = t {
		retire(x)
	}
}
pub fn aggregate_reinit(mut x: Option<AckToken>, clear: bool) {
	if let Some(token) = x {
		retire(token);
		if clear {
			x = None;
			let _ = &x;
		}
	}
}
pub fn fallible(t: Result<AckToken, ()>) -> Result<(), ()> {
	retire(t?);
	Ok(())
}
pub fn pair((a, b): (AckToken, AckToken)) {
	let f = move || retire(a);
	f();
	retire(b)
}
pub fn borrow(frames: &[Frame], r: std::cell::Ref<'_, Frame>, g: std::sync::MutexGuard<'_, Frame>) {
	let _ = (frames.iter(), r, g);
}
pub fn recurse(t: AckToken, b: bool) {
	if b { recurse(t, false) } else { retire(t) }
}
pub fn take(t: &mut Option<AckToken>) {
	optional(t.take())
}
pub enum Event {
	Idle,
	Active(AckToken),
}
pub fn event(e: Event) {
	match e {
		Event::Active(a) => retire(a),
		Event::Idle => {}
	}
}
pub struct PlainList {
	pub next: Option<Box<PlainList>>,
}
pub fn plain_list(_: PlainList) {}
#[cfg(feature = "copy")]
#[derive(Copy, Clone)]
#[cfg_attr(rust_pure, rust_pure::linear)]
pub struct Bad<T>(pub T);
#[cfg(feature = "copy")]
#[derive(Copy, Clone)]
#[cfg_attr(rust_pure, rust_pure::linear)]
pub struct Id<T>(pub u32, std::marker::PhantomData<T>);
#[cfg(feature = "leaks")]
pub mod leaks {
	use super::*;
	pub fn branch(token: AckToken, b: bool) {
		if b {
			retire(token)
		}
	}
	pub fn overwrite(mut a: AckToken, b: AckToken) {
		a = b;
		retire(a)
	}
	pub fn containers(
		_a: Option<AckToken>,
		_b: Vec<Frame>,
		_c: Box<Frame>,
		_d: std::rc::Rc<Frame>,
		_e: std::sync::Arc<Frame>,
		_f: std::mem::ManuallyDrop<Frame>,
	) {
	}
	pub fn iterate(v: Vec<Frame>) {
		for _ in v {}
	}
	pub fn explicit(a: AckToken, b: AckToken, c: AckToken) {
		drop(a);
		std::mem::forget(b);
		let _ = std::mem::ManuallyDrop::new(c);
	}
	pub fn discard<T>(_: T) {}
	pub fn generic(t: AckToken) {
		discard(t)
	}
	pub fn clear(v: &mut Vec<Frame>) {
		v.clear()
	}
	pub fn write(r: &mut AckToken, t: AckToken) {
		*r = t
	}
}

// The marker carries no token. The manual impls avoid a spurious T: Copy bound.
pub struct Key<T>(pub u32, std::marker::PhantomData<T>);
impl<T> Copy for Key<T> {}
impl<T> Clone for Key<T> {
	fn clone(&self) -> Self {
		*self
	}
}
pub fn copy_key(key: Key<AckToken>) {
	let _pair = (key, key);
}
pub struct PlainA(pub Option<Box<(PlainB,)>>);
pub struct PlainB(pub Box<PlainA>);
pub fn mutual_plain(_: PlainA) {}
pub struct Node(pub Option<Box<(Link,)>>);
pub struct Link(pub Node, pub (AckToken,));
pub fn drain_swap(t: AckToken) {
	let mut a = Some(t);
	let mut b = None;
	std::mem::swap(&mut a, &mut b);
	optional(a);
	optional(b);
}
pub fn drain_replace(t: AckToken) {
	let mut b = None;
	optional(std::mem::replace(&mut b, Some(t)));
	optional(b);
}
pub fn drain_take(t: AckToken) {
	let mut b = Some(t);
	optional(b.take());
	optional(b);
}
pub fn guarded(e: (Event, Option<AckToken>), flag: bool) {
	match e.0 {
		Event::Active(a) if flag => retire(a),
		Event::Active(a) => retire(a),
		Event::Idle => (),
	}
	optional(e.1);
}
pub fn projected(t: AckToken) {
	let mut pair = (Some(t), None);
	optional(pair.0);
	pair.0 = None;
	optional(pair.1);
}
pub fn question<E>(value: Result<AckToken, E>) -> Result<(), E> {
	retire(value?);
	Ok(())
}
pub fn unpack(a: Option<AckToken>, b: Result<AckToken, ()>) {
	retire(a.unwrap());
	retire(b.expect("token"));
}
pub fn closures(a: AckToken, b: AckToken) {
	let f = |v| retire(v);
	f(a);
	let mut i = 0;
	let mut g = |v| {
		i += 1;
		retire(v);
	};
	g(b);
}
pub fn immutable(t: &AckToken, i: std::slice::Iter<'_, AckToken>, r: std::cell::Ref<'_, AckToken>) {
	let _ = std::hint::black_box((t, i, r));
}
pub fn variant_return(x: Option<Result<AckToken, ()>>) -> Result<(), ()> {
	if let Some(Err(error)) = x {
		return Err(error);
	}
	consume_nested(x);
	Ok(())
}
pub fn array_destructure([a, b]: [AckToken; 2]) {
	retire(a);
	retire(b);
}
pub fn unrelated_call(x: Option<AckToken>, slot: &mut Option<AckToken>) {
	let None = x else { return optional(x) };
	take(slot);
}
#[cfg(feature = "leaks")]
pub mod regressions {
	use super::*;
	pub struct Slot(pub Option<AckToken>);
	impl Slot {
		#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "replace slot token"))]
		pub fn put(&mut self, t: AckToken) {
			optional(std::mem::replace(&mut self.0, Some(t)));
		}
	}
	pub fn two_phase(mut s: Slot, t: AckToken) {
		s.put({
			let Slot(None) = s else { unreachable!() };
			t
		});
	}
	pub fn conditional_drain(mut s: Slot, t: AckToken, drain: bool) {
		s.put({
			let Slot(None) = s else { unreachable!() };
			t
		});
		if drain && let Some(token) = s.0 {
			retire(token);
		}
	}
	pub fn array_untouched(tokens: [AckToken; 2]) {
		let _ = &tokens;
	}
	pub fn array_partial([a, ..]: [AckToken; 2]) {
		retire(a);
	}
	pub trait Sink {
		#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "only covers the default body"))]
		fn consume(&self, t: AckToken) {
			retire(t)
		}
	}
	pub fn dispatch(sink: &impl Sink, t: AckToken) {
		sink.consume(t)
	}
	pub fn swap_leak(t: AckToken) {
		let mut a = Some(t);
		let mut swapped = None;
		std::mem::swap(&mut a, &mut swapped);
		optional(a);
	}
	pub fn replace_leak(t: AckToken) {
		let mut replaced = None;
		optional(std::mem::replace(&mut replaced, Some(t)));
	}
	pub fn local_take(t: AckToken) {
		let mut taken = Some(t);
		optional(taken.take());
	}
	fn take(_: &mut AckToken) {}
	pub fn fake_take(mut t: AckToken) {
		take(&mut t);
	}
	pub fn ambiguous(mut a: Option<AckToken>, mut b: Option<AckToken>, flag: bool) {
		let r = if flag { &mut a } else { &mut b };
		optional(r.take());
	}
	pub fn nested_option(v: Option<&mut AckToken>) {
		leaks::discard(v);
	}
	pub fn nested_tuple(v: (&mut AckToken,)) {
		leaks::discard(v);
	}
	pub fn nested_mut(v: &mut &mut AckToken) {
		leaks::discard(v);
	}
	pub struct Wrapped<'a>(pub &'a mut AckToken);
	pub fn nested_struct(v: Wrapped<'_>) {
		leaks::discard(v);
	}
	pub fn nested_cell(v: Option<&std::cell::Cell<AckToken>>) {
		leaks::discard(v);
	}
	pub fn ref_mut(v: std::cell::RefMut<'_, AckToken>) {
		leaks::discard(v);
	}
	pub fn iter_mut(v: std::slice::IterMut<'_, AckToken>) {
		leaks::discard(v);
	}
	pub fn guard_mut(v: std::sync::MutexGuard<'_, AckToken>) {
		leaks::discard(v);
	}
	pub fn option_mut(v: &mut Option<AckToken>) {
		let _ = v.as_mut();
	}
	pub fn result_mut(v: &mut Result<AckToken, ()>) {
		let _ = v.as_mut();
	}
	pub fn default_take(v: &mut Option<AckToken>) {
		optional(std::mem::take(v));
	}
	pub fn recursive(Link(_tail, (token,)): Link) {
		retire(token);
	}
	pub fn destructure(token: AckToken) {
		let AckToken(_) = token;
	}
	#[cfg_attr(rust_pure, rust_pure::linear)]
	pub struct Root(pub String);
	pub fn partial(root: Root) -> String {
		root.0
	}
	pub fn erase(boxed: Box<AckToken>, t: AckToken) -> (Box<dyn std::any::Any>, AckToken) {
		let mut pair: (Box<dyn std::any::Any>, AckToken) = (Box::new(()), t);
		pair.0 = boxed;
		pair
	}
	#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "only the factory is trusted"))]
	fn factory() -> impl FnOnce(AckToken) {
		|_| {}
	}
	pub fn escaped(t: AckToken) {
		factory()(t);
	}
	#[cfg_attr(rust_pure, allow(rust_pure::linear, reason = "construct a callback"))]
	fn capture(t: AckToken) -> impl FnOnce() {
		move || std::mem::forget(t)
	}
	pub fn escaped_capture(t: AckToken) {
		capture(t)();
	}
	pub fn constant() {
		const TOKEN: AckToken = AckToken(42);
		std::mem::forget(TOKEN);
	}
	pub fn promoted() -> &'static AckToken {
		&AckToken(7)
	}
	pub fn zero_repeat(t: AckToken) {
		let _ = [t; 0];
	}
	pub fn overwrite_some(t: AckToken, u: AckToken) {
		let mut pair = (Some(t), Some(u));
		pair.0 = None;
		optional(pair.1);
	}
}
