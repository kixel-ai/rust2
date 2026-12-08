//! What rust2-lean translates and refuses. `Session` holds the constructs Aeneas refused in
//! kixel-ai/kio#9, written as kio first wrote them.

#![feature(allocator_api)]
#![feature(panic_internals)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sub {
	pub opening: Option<u8>,
	pub turn: u8,
}

pub struct Session<const S: usize> {
	pub subs: [Sub; S],
	pub out: Vec<u8>,
}

impl<const S: usize> Session<S> {
	/// Matching an enum read in place through an array.
	pub fn opening(&self, s: usize) -> u8 {
		let Some(k) = self.subs[s].opening else {
			return 0;
		};
		k
	}

	/// A `while` loop reading `self.subs[s].field`.
	pub fn turns(&self) -> u16 {
		let mut total = 0u16;
		let mut s = 0;
		while s < S {
			total += self.subs[s].turn as u16;
			s += 1;
		}
		total
	}

	/// `Option<T> == Option<T>`.
	pub fn same(&self, s: usize, t: usize) -> bool {
		self.subs[s].opening == self.subs[t].opening
	}

	/// `?` on `Option`.
	pub fn next(&self, s: usize) -> Option<u8> {
		let k = self.subs[s].opening?;
		k.checked_add(1)
	}

	/// `Vec::truncate`, undoing a partial step.
	pub fn step(&mut self, s: usize) -> bool {
		let len = self.out.len();
		self.out.push(self.subs[s].turn);
		if self.subs[s].opening.is_none() {
			self.out.truncate(len);
			return false;
		}
		self.subs[s].turn += 1;
		true
	}
}

/// Constructs a translation can get subtly wrong.
pub mod cases {
	/// A tuple struct, whose field Lean names `x0`.
	#[derive(Clone, Copy, PartialEq)]
	pub struct Cost(pub u64);

	impl Cost {
		pub fn value(self) -> u64 {
			self.0
		}

		/// Named as Lean names the field, so it gets a `'`.
		pub fn x0(self) -> u64 {
			self.0
		}
	}

	/// A derived `Clone`, which copies.
	pub fn dup(c: &Cost) -> Cost {
		Clone::clone(c)
	}

	pub struct Record(pub u8);

	/// Clones the reference, not the `Record`, which has no `Clone`.
	pub fn dup_ref(r: &Record) -> &Record {
		Clone::clone(&r)
	}

	fn set(x: &mut u8) {
		*x = 42;
	}

	/// As `snapshot`, but the block writes `x` through a mutable borrow.
	pub fn snapshot_borrow(mut x: u8) -> (u8, u8) {
		(x, {
			set(&mut x);
			x
		})
	}

	/// `{ x }` is a copy, so writing through its borrow leaves `x` as it was.
	pub fn temp_borrow(x: u8) -> u8 {
		set(&mut { x });
		x
	}

	/// A `Vec`'s clone copies its elements, whatever its allocator.
	pub fn clone_bytes(v: &Vec<u8>) -> Vec<u8> {
		v.clone()
	}

	/// A type parameter's `clone` uses the implementation chosen at the call site.
	pub fn dup_generic<T: Clone>(t: &T) -> T {
		t.clone()
	}

	pub fn dup_pair(x: u8) -> (u8, u8) {
		(dup_generic(&x), dup_generic(&x))
	}

	pub mod cloning {
		pub struct Fresh(pub u8);

		impl Clone for Fresh {
			fn clone(&self) -> Self {
				Fresh(0)
			}
		}

		pub struct Kept<T>(pub T);

		pub trait Renew {
			fn renew(&self) -> Self;
		}

		impl<T: Clone> Renew for Kept<T> {
			fn renew(&self) -> Self {
				Kept(super::dup_generic(&self.0))
			}
		}

		pub fn renew_of<G: Renew>(g: &G) -> G {
			g.renew()
		}

		pub fn trait_clone(x: u8) -> u8 {
			renew_of(&Kept(Fresh(x))).0.0
		}

		impl<T: Clone> Kept<T> {
			pub const DUP: fn(&T) -> T = super::dup_generic::<T>;
		}

		/// An instantiation outside the reached definitions has no effect on `dup_generic`.
		pub static UNREACHED: fn(&Fresh) -> Fresh = super::dup_generic::<Fresh>;

		pub fn constant_clone(x: u8) -> u8 {
			(Kept::<Fresh>::DUP)(&Fresh(x)).0
		}

		pub trait Read {
			fn id(&self) -> u8;
		}

		impl Read for Fresh {
			fn id(&self) -> u8 {
				self.0
			}
		}

		impl<T: Clone + Read> Read for Kept<T> {
			fn id(&self) -> u8 {
				super::dup_generic(&self.0).id()
			}
		}

		fn read(obj: &dyn Read) -> u8 {
			obj.id()
		}

		pub fn dyn_clone(x: u8) -> u8 {
			read(&Kept(Fresh(x)))
		}

		pub trait Plus {
			/// Early-bound lifetimes, which a dictionary resolves erased.
			fn plus<'a, 'b: 'a>(&'a self, by: &'b u8) -> u8;
		}

		impl Plus for Fresh {
			fn plus<'a, 'b: 'a>(&'a self, by: &'b u8) -> u8 {
				self.0 + by
			}
		}

		impl<T: Clone + Plus> Plus for Kept<T> {
			fn plus<'a, 'b: 'a>(&'a self, by: &'b u8) -> u8 {
				super::dup_generic(&self.0).plus(by)
			}
		}

		fn plus_of<G: Plus>(g: &G, by: u8) -> u8 {
			g.plus(&by)
		}

		pub fn bound_lifetimes(x: u8, y: u8) -> u8 {
			plus_of(&Kept(Fresh(x)), y) + plus_of(&Fresh(x), y)
		}

		pub fn arc_clone(x: u8) -> u8 {
			let obj: std::sync::Arc<dyn Read> = std::sync::Arc::new(Kept(Fresh(x)));
			obj.id()
		}

		struct Checked(u8);

		impl Clone for Checked {
			fn clone(&self) -> Self {
				Checked(self.0 + 1)
			}
		}

		struct Dropped<'a, A, B: Clone>(&'a A, &'a B);

		impl<B: Clone, A> Drop for Dropped<'_, A, B> {
			fn drop(&mut self) {
				let _ = super::dup_generic(self.1);
			}
		}

		pub fn drop_clone(x: u8) -> u8 {
			let input = Checked(x);
			let _dropped = Dropped(&(), &input);
			input.0
		}

		#[derive(Clone)]
		pub struct Outer<T>(Option<T>);

		fn via_closure<T: Clone>(x: &T) -> T {
			let f = || super::dup_generic(x);
			f()
		}

		pub fn derived_clone(x: u8) -> Option<u8> {
			via_closure(&Outer(Some(Fresh(x)))).0.map(|fresh| fresh.0)
		}

		#[derive(Clone)]
		struct Tagged<T>(u8, std::sync::Arc<T>);

		struct NotClone;

		impl Clone for Tagged<NotClone> {
			fn clone(&self) -> Self {
				Tagged(0, self.1.clone())
			}
		}

		pub fn selected_clone(x: u8) -> u8 {
			super::dup_generic(&Tagged(x, std::sync::Arc::new(NotClone))).0
		}

		/// A hand-written `Clone` carrying the attribute a derive emits, which proves no copy.
		pub struct Marked(pub u8);

		#[automatically_derived]
		impl Clone for Marked {
			fn clone(&self) -> Self {
				Marked(self.0 ^ 1)
			}
		}

		pub fn marked_clone(x: u8) -> u8 {
			super::dup_generic(&Marked(x)).0
		}

		pub fn lazy_clone(x: u8, y: u8) -> bool {
			[Checked(x), Checked(y)].iter().cloned().any(|c| c.0 == 1)
		}

		pub fn flat_clone(x: u8) -> bool {
			[Checked(x), Checked(255)]
				.iter()
				.cloned()
				.flat_map(|c| [c, Checked(255)].into_iter().map(|inner| inner.clone()))
				.any(|c| c.0 == 2)
		}

		pub fn map_clone(x: u8) -> Option<u8> {
			let mut original = std::collections::BTreeMap::new();
			original.insert(1, Fresh(x));
			super::dup_generic(&original).get(&1).map(|fresh| fresh.0)
		}

		/// A default body that clones `Self`, which a call through the bound reaches by the
		/// class's field, taking none of the default body's clones.
		pub trait Dup: Clone {
			fn dup(&self) -> Self {
				self.clone()
			}
		}

		impl Dup for Fresh {
			fn dup(&self) -> Self {
				Fresh(self.0 ^ 1)
			}
		}

		fn dup_of<X: Dup>(x: &X) -> X {
			x.dup()
		}

		pub fn bound_dup(x: u8) -> u8 {
			dup_of(&Fresh(x)).0
		}

		#[derive(Copy, PartialEq, Eq, PartialOrd, Ord)]
		pub struct Zeroed(pub u8);

		impl Clone for Zeroed {
			fn clone(&self) -> Self {
				Zeroed(0)
			}
		}

		pub fn extend_copy(v: &mut Vec<Zeroed>, s: &[Zeroed]) {
			v.extend_from_slice(s)
		}

		/// Extending by references clones each item, which `Zeroed`'s `clone` does not copy.
		pub fn extend_refs(v: &mut Vec<Zeroed>, z: &Zeroed) {
			v.extend(std::iter::once(z))
		}

		/// An iterator written here whose `next` clones its `T`.
		pub struct Again<T> {
			pub item: T,
			pub left: u8,
		}

		impl<T: Clone> Iterator for Again<T> {
			type Item = T;

			fn next(&mut self) -> Option<T> {
				self.left = self.left.checked_sub(1)?;
				Some(self.item.clone())
			}
		}

		/// `collect` calls `Again`'s `next` with the selected `Clone` of `Fresh`.
		pub fn again_reset(r: Fresh) -> Vec<Fresh> {
			Again { item: r, left: 2 }.collect()
		}

		/// Lazy iterators flattened out of lazy items, whose distinct panics show their order.
		pub fn flat_lazy(v: &[u8], w: &[u8]) -> usize {
			v.iter().map(|&b| b + 1).flat_map(|b| w.iter().map(move |&c| b / c)).count()
		}

		/// A closure a generic helper returns, whose Lean type is what it captures.
		pub(crate) fn maker<'a, T: Clone>(v: &'a [T]) -> Option<impl Fn() -> std::iter::Cloned<std::slice::Iter<'a, T>>> {
			Some(move || v.iter().cloned())
		}

		/// Whether `maker` made its closure, whose cloned items the caller never makes.
		pub fn made(v: &[u8]) -> bool {
			maker(v).is_some()
		}

		pub fn extend_set(z: &Zeroed) -> Option<Zeroed> {
			let mut set = std::collections::BTreeSet::new();
			set.extend(std::iter::once(z));
			set.pop_first()
		}
	}

	/// Rust unwraps `o` whatever `b` is.
	pub fn then_unwrap(b: bool, o: Option<u8>) -> Option<u8> {
		b.then_some(o.unwrap())
	}

	/// A type that appears twice is repeated, not recursive.
	pub fn clone_pairs(v: &Vec<(Option<u8>, Option<u8>)>) -> Vec<(Option<u8>, Option<u8>)> {
		v.clone()
	}

	#[derive(Copy)]
	pub struct Plain(pub u8);

	impl Clone for Plain {
		fn clone(&self) -> Self {
			*self
		}
	}

	/// `#[derive(Clone, Copy)]` copies `Plain` without calling its hand-written `Clone`.
	#[derive(Clone, Copy)]
	pub struct Wrap(pub Plain);

	pub fn dup_wrap(w: &Wrap) -> Wrap {
		w.clone()
	}

	/// The tuple's first element is `x` as it was before the block sets it.
	pub fn snapshot(mut x: u8) -> (u8, u8) {
		(x, {
			x = 42;
			x
		})
	}

	pub trait Machine {
		fn step(&self) -> u8;
	}

	pub struct M(pub u8);

	impl M {
		pub fn step(&self) -> u8 {
			self.0
		}
	}

	impl Machine for M {
		fn step(&self) -> u8 {
			if self.0 == 0 { 1 } else { 0 }
		}
	}

	/// The inherent `step`, then the trait's.
	pub fn both(m: &M) -> (u8, u8) {
		(m.step(), Machine::step(m))
	}

	pub struct Pair<const A: usize, const B: usize>(pub [u8; A], pub [u8; B]);

	impl<const A: usize, const B: usize> Machine for Pair<A, B> {
		fn step(&self) -> u8 {
			0
		}
	}

	/// A trait call that resolves to an impl with more generic parameters than the trait.
	pub fn pair_step(p: &Pair<2, 3>) -> u8 {
		Machine::step(p)
	}

	pub fn wait() -> u8 {
		loop {}
	}

	/// Each `+` may overflow, so the list holds actions, and one panics only when
	/// `collect` reaches it.
	pub fn shifted(v: &[u8], x: u8) -> Vec<u8> {
		v.iter().map(|y| y + x).collect()
	}

	/// `any` stops at the first match, so a later item's overflow never panics.
	pub fn reaches(v: &[u8], x: u8) -> bool {
		v.iter().map(|y| y + x).any(|y| y == 0)
	}

	/// `all` over items that cannot panic, chained, copied and enumerated.
	pub fn rising(a: &[u8], b: &[u8]) -> bool {
		a.iter().chain(b.iter()).copied().enumerate().all(|(i, y)| i <= y as usize)
	}

	/// Each overlapping pair's sum.
	pub fn pair_sums(v: &[u8]) -> Vec<u16> {
		v.windows(2).map(|w| w[0] as u16 + w[1] as u16).collect()
	}

	/// The first and last items, by slice pattern and by method.
	pub fn ends(v: &[u8]) -> Option<(u8, u8, u8)> {
		match v {
			[first, .., last] => Some((*first, *last, *v.last()?)),
			_ => v.first().map(|f| (*f, *f, *f)),
		}
	}

	/// Each kind of range a slice is indexed by, which panics as Rust's does.
	pub fn ranges(v: &[u8], n: usize) -> (usize, usize, usize, usize) {
		(v[..n].len(), v[n..].len(), v[1..n].len(), v[..].len())
	}

	/// A panic message that Lean's string literal escapes.
	pub fn must(o: Option<u8>) -> u8 {
		o.expect("no \"value\"\n")
	}

	pub fn saturating(a: u8, b: u8) -> (u8, u8) {
		(a.saturating_add(b), a.saturating_sub(b))
	}

	pub fn widen(a: u8, b: bool) -> (u32, u8) {
		(u32::from(a), u8::from(b))
	}

	pub fn options(o: Option<u8>, b: bool) -> (bool, Option<u16>, u8, Option<u8>) {
		(o.is_some_and(|x| x > 1), o.map(|x| x as u16 * 2), o.unwrap_or(7), b.then_some(3))
	}

	/// `Reverse` flips a derived order, compared field by field.
	#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
	pub struct Rank {
		pub up: bool,
		pub low: std::cmp::Reverse<i8>,
	}

	pub fn ranked(r: Rank) -> (bool, std::cmp::Reverse<i8>) {
		(r.up, r.low)
	}

	/// An `Arc` is the value it shares.
	pub fn shared(v: &[u8]) -> std::sync::Arc<[u8]> {
		let a = std::sync::Arc::new(v.iter().copied().collect::<Vec<u8>>());
		a.iter().copied().collect()
	}

	/// Lookups in a sorted map and set, keyed by a derived order.
	pub fn lookups(
		m: &std::collections::BTreeMap<Rank, u16>,
		s: &std::collections::BTreeSet<u8>,
		r: Rank,
		k: u8,
	) -> (Option<u16>, bool, bool, usize, bool) {
		(m.get(&r).copied(), m.contains_key(&r), s.contains(&k), s.len(), m.is_empty())
	}

	/// Rust orders `Severity` by discriminant, against declaration order, so its Lean type
	/// gets no `Ord` to disagree with; `len` needs none.
	#[derive(PartialEq, Eq, PartialOrd, Ord)]
	pub enum Severity {
		High = 2,
		Low = 1,
	}

	pub fn severities(s: &std::collections::BTreeSet<Severity>) -> usize {
		s.len()
	}

	/// A local trait, which a type parameter's bound calls.
	pub trait Weight {
		fn weight(&self) -> u8;
	}

	pub fn heavier<W: Weight>(a: &W, b: &W) -> bool {
		a.weight() > b.weight()
	}

	/// A local trait named as a Lean type, whose class takes a `'`, as its method's path does,
	/// with a default body, whose name its class's field takes.
	pub trait Repr {
		fn repr(&self) -> u8;

		fn half(&self) -> u8 {
			self.repr() / 2
		}

		/// A default body named by a Lean keyword, whose prime goes inside the escape.
		fn r#match(&self) -> u8 {
			self.repr()
		}

		/// A pure default body, whose class's field is still in `Rust.M`.
		fn plain(&self) -> bool {
			true
		}
	}

	pub fn halved<R: Repr>(r: &R) -> u8 {
		r.half() / 2
	}

	/// A call through the bound to a pure default body.
	pub fn plainly<R: Repr>(r: &R) -> bool {
		r.plain()
	}

	use std::collections::{BTreeMap, BTreeSet, VecDeque};
	use std::time::Duration;

	/// A `Duration` constant, which Lean builds from its seconds and nanoseconds.
	const TICK: Duration = Duration::from_millis(1500);

	pub fn spans(ms: u64, ns: u64, s: u64) -> (Duration, Duration, Duration, Duration, Duration, Duration) {
		(
			Duration::from_millis(ms),
			Duration::from_nanos(ns),
			Duration::from_secs(s),
			Duration::ZERO,
			Duration::MAX,
			TICK,
		)
	}

	/// `Duration`'s checked and saturating arithmetic, which overflows at its seconds' `u64`.
	pub fn sums(
		a: Duration,
		b: Duration,
		k: u32,
	) -> (Option<Duration>, Option<Duration>, Option<Duration>, Duration, Duration, Duration) {
		(
			a.checked_add(b),
			a.checked_sub(b),
			a.checked_mul(k),
			a.saturating_add(b),
			a.saturating_sub(b),
			a.saturating_mul(k),
		)
	}

	/// Comparisons through `PartialOrd` and `Ord` on derived orders: a `Duration`'s, and a
	/// tuple's, which compares field by field.
	pub fn compared(
		a: Duration,
		b: Duration,
		p: (u8, Rank),
		q: (u8, Rank),
	) -> (bool, bool, bool, bool, Duration, Duration, std::cmp::Ordering, bool, bool) {
		(a < b, a <= b, a > b, a >= b, a.max(b), a.min(b), a.cmp(&b), p < q, p >= q)
	}

	/// A dependency's code, translated from its MIR, and its generic function instantiated
	/// with its own type, from a crate further down.
	pub fn ticks(i: kio::clock::instant::Instant, d: Duration, j: u64) -> (Option<u64>, u64, Duration, u64) {
		let t = fixture_dep::Ticks::of(i);
		let u = fixture_dep::Ticks::of(kio::clock::instant::Instant(j));
		(
			t.checked_add(d).map(fixture_dep::Ticks::get),
			t.saturating_add(d).get(),
			t.since(u),
			fixture_dep::larger(t, u).get(),
		)
	}

	#[derive(Clone, Copy, PartialEq, Eq, Debug)]
	pub enum Step {
		Back,
		Ahead(u16),
	}

	/// Functions passed where a closure is taken: constructors, a `std` function, and one of
	/// the crate's that nothing else reaches.
	#[allow(clippy::type_complexity, reason = "one of each kind passed")]
	pub fn passed(
		o: Option<u16>,
		n: Option<u64>,
	) -> (
		Option<lenses::Seeded>,
		Option<Duration>,
		Option<Option<u16>>,
		Option<Result<u16, u8>>,
		Option<Step>,
		Option<u16>,
	) {
		(
			o.map(lenses::Seeded),
			n.map(Duration::from_nanos),
			o.map(Some),
			o.map(Ok),
			o.map(Step::Ahead),
			o.map(super::elsewhere::doubled),
		)
	}

	/// `Duration` in `u128`s.
	pub fn nanos(d: Duration) -> (u128, u128, u128) {
		(d.as_nanos(), d.as_micros(), d.as_millis())
	}

	/// `u128`'s bitwise operations, and shifts by an amount of another type, literal or not.
	pub fn wide_bits(a: u128, b: u128, s: u32) -> (u128, u128, u128, u128, u128, u128, u128) {
		(a & b, a | b, a ^ b, !a, a << (s % 128), a >> (s % 128), (a << 1) | (b >> 3u8))
	}

	pub fn wide_order(a: u128, b: u128) -> (Option<u128>, Option<u128>, u128, u128, u128, u128, bool, std::cmp::Ordering) {
		(
			a.checked_add(b),
			a.checked_sub(b),
			a.saturating_add(b),
			a.saturating_sub(b),
			a.min(b),
			a.max(b),
			a < b,
			a.cmp(&b),
		)
	}

	/// Arithmetic whose overflow, or division by zero, panics.
	pub fn wide_arith(a: u128, b: u128, op: u8) -> u128 {
		match op % 5 {
			0 => a + b,
			1 => a - b,
			2 => a * b,
			3 => a / b,
			_ => a % b,
		}
	}

	pub fn signed_arith(x: i128, y: i128, op: u8) -> i128 {
		match op % 6 {
			0 => x + y,
			1 => x - y,
			2 => x * y,
			3 => x / y,
			4 => x % y,
			_ => -x,
		}
	}

	/// An arithmetic shift, and `i128`'s order.
	pub fn signed_bits(x: i128, y: i128, s: u32) -> (i128, i128, i128, i128, bool, std::cmp::Ordering, i128, i128) {
		(
			x >> (s % 128),
			x << (s % 128),
			x.saturating_add(y),
			x.saturating_sub(y),
			x <= y,
			x.cmp(&y),
			x.min(y),
			!x,
		)
	}

	/// Casts, which wrap, and conversions, which fail where the target cannot hold the value.
	#[allow(clippy::cast_possible_truncation, reason = "the casts under test")]
	pub fn wide_casts(
		a: u128,
		x: i128,
	) -> (u64, i64, i128, u128, Option<u64>, Option<i64>, Option<u128>, Option<i128>, u128, i128) {
		(
			a as u64,
			x as i64,
			a as i128,
			x as u128,
			u64::try_from(a).ok(),
			i64::try_from(x).ok(),
			u128::try_from(x).ok(),
			i128::try_from(a).ok(),
			u128::from(a as u64),
			i128::from(x as i64),
		)
	}

	/// Collections changed in place through a field of `&mut self`.
	pub struct Ledger {
		pub m: BTreeMap<Rank, u16>,
		pub s: BTreeSet<u8>,
		pub q: VecDeque<u8>,
	}

	impl Ledger {
		pub fn edit(&mut self, r: Rank, v: u16, k: u8) -> (Option<u16>, Option<(Rank, u16)>, Option<u16>, bool, bool, Option<u8>) {
			let old = self.m.insert(r, v);
			let first = self.m.pop_first();
			let gone = self.m.remove(&r);
			let new = self.s.insert(k);
			let had = self.s.remove(&(k ^ 1));
			let low = self.s.pop_first();
			(old, first, gone, new, had, low)
		}

		pub fn queue(&mut self, x: u8) -> (Option<u8>, bool, usize) {
			self.q.push_back(x);
			let front = self.q.pop_front();
			(front, self.q.is_empty(), self.q.len())
		}
	}

	/// Indexing a map whose keys are references, by a borrow of one.
	pub fn by_ref(m: &BTreeMap<&u8, u8>, k: &u8) -> u8 {
		m[&k]
	}

	pub fn key_list<K: Ord + Copy, V>(m: &BTreeMap<K, V>) -> Vec<K> {
		keys_of(m.keys())
	}

	/// A `Keys<K, V>` lowers to a `List K`, so a call names the `V` it erases.
	fn keys_of<K: Copy, V>(keys: std::collections::btree_map::Keys<'_, K, V>) -> Vec<K> {
		keys.copied().collect()
	}

	/// What a sorted map, a sorted set, and a queue read back, in order; `m[&r]` panics when
	/// `r` is absent.
	pub fn peeks(l: &Ledger, r: Rank) -> (Option<(Rank, u16)>, Vec<Rank>, Vec<u16>, Vec<(Rank, u16)>, Option<u8>, Vec<u8>, Vec<u8>, u16) {
		(
			l.m.get_key_value(&r).map(|(k, v)| (*k, *v)),
			l.m.keys().copied().collect(),
			l.m.values().copied().collect(),
			l.m.iter().map(|(k, v)| (*k, *v)).collect(),
			l.s.first().copied(),
			l.s.iter().copied().collect(),
			l.q.iter().copied().collect(),
			l.m[&r],
		)
	}

	/// `&mut`s into a map or an `Option`, from `get_mut`, `entry`, and `get_or_insert_default`,
	/// which a write through changes in place.
	pub mod lenses {
		use std::collections::BTreeMap;
		use std::collections::btree_map::Entry;

		#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
		pub struct Tally {
			pub hits: u16,
			pub last: u8,
		}

		/// A `Default` written by hand, which `or_default` calls.
		#[derive(Clone, Copy, PartialEq, Eq, Debug)]
		pub struct Seeded(pub u16);

		impl Default for Seeded {
			fn default() -> Self {
				Seeded(7)
			}
		}

		#[derive(Clone, Default, PartialEq, Eq, Debug)]
		pub struct Peer {
			pub sent: BTreeMap<u8, Option<u16>>,
			pub answering: bool,
		}

		#[derive(Clone)]
		pub struct Book {
			pub tallies: BTreeMap<u8, Tally>,
			pub nested: BTreeMap<u8, BTreeMap<u8, u16>>,
			pub seeds: BTreeMap<u8, Seeded>,
			pub log: Option<Vec<u8>>,
			pub peers: BTreeMap<u8, Peer>,
		}

		impl Book {
			/// `?` on `get_mut`, then writes through it, whose overflow panics.
			pub fn bump(&mut self, k: u8, by: u16) -> Option<u16> {
				let t = self.tallies.get_mut(&k)?;
				t.hits += by;
				t.last = k;
				Some(t.hits)
			}

			/// `if let` and `let`-`else` on `get_mut`, `ok_or` and `?`, and `expect`.
			pub fn touch(&mut self, k: u8, j: u8) -> Result<u8, u8> {
				if let Some(t) = self.tallies.get_mut(&k) {
					t.last = j;
				}
				let Some(t) = self.tallies.get_mut(&j) else {
					return Err(0);
				};
				t.hits = t.hits.saturating_add(1);
				let t = self.tallies.get_mut(&k).ok_or(1)?;
				t.hits ^= 1;
				Ok(self.tallies.get_mut(&(k ^ j)).expect("a tally").last)
			}

			/// A key that changes while its `&mut` lives, which keeps the key it was made with.
			pub fn moved_key(&mut self, mut k: u8) -> Option<u8> {
				let t = self.tallies.get_mut(&k)?;
				k ^= 1;
				t.last = k;
				Some(k)
			}

			/// `entry` with `or_default`, nested, `or_insert`, `or_insert_with`, a `Default` written by
			/// hand, and a match on `Entry`.
			pub fn count(&mut self, k: u8, j: u8) -> (u16, u16) {
				*self.nested.entry(k).or_default().entry(j).or_insert(0) += 1;
				let t = self.tallies.entry(k).or_default();
				t.hits = t.hits.saturating_add(1);
				let s = self.seeds.entry(j).or_default();
				s.0 += 1;
				let w = self.tallies.entry(j).or_insert_with(|| Tally { hits: 100, last: j });
				w.last ^= k;
				if let Entry::Vacant(e) = self.seeds.entry(k ^ 1) {
					e.insert(Seeded(k as u16));
				}
				(self.nested[&k][&j], self.seeds[&j].0)
			}

			/// An `Entry` passed by reference, whose value type is not its key's.
			pub fn seed_vacant(&mut self, k: u8) -> bool {
				vacant(&self.seeds.entry(k))
			}

			/// Arguments that may panic, which Rust evaluates whether or not the key is there.
			pub fn eager(&mut self, k: u8, f: Option<u16>, named: bool) -> (u16, u8) {
				let s = self.seed::<3, 2>(k, f);
				let name = if named { Some("a tally") } else { None };
				(s, self.tallies.get_mut(&k).expect(name.unwrap()).last)
			}

			/// Const parameters named as the variables a panicking argument and a loop's result
			/// are bound to, and two locals named as a Lean keyword.
			#[allow(non_upper_case_globals)]
			fn seed<const arg: usize, const r: usize>(&mut self, k: u8, f: Option<u16>) -> u16 {
				let mut s = self.seeds.entry(k).or_insert(Seeded(f.unwrap())).0;
				let mut i = 0;
				while i < arg {
					s ^= 1 << i;
					i += 1;
				}
				let mut by = r;
				while by > 0 {
					s ^= 0x100 << by;
					by -= 1;
				}
				let by = s;
				by
			}

			/// `get_or_insert_default` on an `Option`, `mem::take` through it, `mem::replace`, and
			/// a derived `Default`.
			pub fn logs(&mut self, x: u8) -> (Vec<u8>, Option<Vec<u8>>, Tally) {
				self.log.get_or_insert_default().push(x);
				let taken = std::mem::take(self.log.get_or_insert_default());
				self.log.get_or_insert_default().push(x ^ 1);
				let old = std::mem::replace(&mut self.log, None);
				(taken, old, Tally::default())
			}

			/// A closure returning a `&mut` into what `get_mut` points at, which extends its lens,
			/// then `filter` reading through it.
			pub fn end(&mut self, k: u8, j: u8) -> bool {
				let n = self.nested.get_mut(&k).and_then(|n| n.get_mut(&j));
				let Some(n) = n.filter(|n| **n != 0) else {
					return false;
				};
				*n -= 1;
				true
			}

			/// `ok_or` and `?` on a composed lens whose key the closure computes, panicking only if
			/// it runs, and writes through it in a loop, whose overflow panics.
			pub fn raise(&mut self, k: u8, j: u8, by: &[u16]) -> Result<u16, u8> {
				let n = self.nested.get_mut(&k).and_then(|n| n.get_mut(&(j + 1))).ok_or(0)?;
				for &b in by {
					*n += b;
				}
				Ok(*n)
			}

			/// Closures that write through the `&mut` an option holds: removing through a field,
			/// `Option::take` passed by name and called, and a write returning `()`.
			pub fn unsend(&mut self, k: u8, j: u8) -> (Option<u16>, Option<u16>, Option<()>, Option<u8>) {
				let mut taken = self.peers.get_mut(&k).and_then(|p| p.sent.get_mut(&j)).and_then(Option::take);
				if taken.is_none() {
					taken = self.peers.get_mut(&j).and_then(|p| p.sent.get_mut(&j)).and_then(|s| s.take());
				}
				let removed = self.peers.get_mut(&j).and_then(|p| p.sent.remove(&k));
				let flipped = self.peers.get_mut(&k).map(|p| p.answering = !p.answering);
				let hit = self.tallies.get_mut(&k).map(|t| {
					t.hits += 1;
					t.last
				});
				(taken, removed.flatten(), flipped, hit)
			}

			/// A composed lens from a `&mut` that `expect` took out, written through `expect`, and
			/// `filter` on `get_mut` by a flag beside the map.
			pub fn retell(&mut self, k: u8, j: u8, x: u16) -> Result<bool, u8> {
				let p = self.peers.get_mut(&k).expect("a peer");
				if p.sent.contains_key(&j) {
					let s = p.sent.get_mut(&j).and_then(|s| s.as_mut());
					*s.expect("sent") = x;
				}
				let p = self.peers.get_mut(&j).ok_or(0)?;
				let s = p.sent.get_mut(&k).filter(|_| p.answering).ok_or(1)?;
				*s = None;
				Ok(self.tallies.get_mut(&k).as_ref().is_some_and(|t| t.hits > 1))
			}

			/// `as_mut` and `mem::take` passed by name, of a `Default` written by hand too, and
			/// `retain` whose closure writes each value and may panic partway.
			pub fn drain(&mut self, k: u8) -> ((Vec<u8>, Option<Seeded>), (Option<u8>, Option<u8>)) {
				let log = self.log.as_mut().map(std::mem::take).unwrap_or_default();
				let seed = self.seeds.get_mut(&k).map(std::mem::take);
				let mut primed = Some(Primed(k));
				let was = primed.as_mut().map(std::mem::take).map(|p| p.0);
				self.peers.retain(|&j, p| {
					p.answering = !p.answering;
					j * 90 + p.sent.len() as u8 > k
				});
				((log, seed), (was, primed.map(|p| p.0)))
			}
		}

		fn vacant(e: &Entry<'_, u8, Seeded>) -> bool {
			matches!(e, Entry::Vacant(_))
		}

		/// A `Default` written by hand that only a `mem::take` passed by name makes, after
		/// its caller so that only that call orders it first.
		pub struct Primed(pub u8);

		impl Default for Primed {
			fn default() -> Self {
				Primed(9)
			}
		}
	}

	/// `str`'s models, and `for` loops over each iterator source.
	pub mod text {
		use std::collections::{BTreeMap, BTreeSet, VecDeque};

		/// Its length in bytes, whether it is empty, and its bytes.
		pub fn measure(s: &str) -> (usize, bool, &[u8]) {
			(s.len(), s.is_empty(), s.as_bytes())
		}

		/// Slicing by each kind of range, panicking where Rust does, inside a character too.
		pub fn cut(s: &str, b: usize, e: usize, how: u8) -> &str {
			match how % 4 {
				0 => &s[..e],
				1 => &s[b..],
				2 => &s[b..e],
				_ => &s[..],
			}
		}

		/// Where `c` first is, whether `s` starts with `p` or with `c`, and its byte at `i`.
		pub fn search(s: &str, c: char, p: &str, i: usize) -> (Option<usize>, bool, bool, Option<u8>) {
			(
				s.find(c),
				s.starts_with(p),
				s.starts_with(c),
				s.as_bytes().get(i).copied(),
			)
		}

		/// How many `x` end `v`, and how many items a map whose closure may panic counts, which
		/// makes every one.
		pub fn tails(v: &[u8], x: u8) -> (usize, usize) {
			(
				v.iter().rev().take_while(|&&b| b == x).count(),
				v.iter().map(|b| b + 1).count(),
			)
		}

		/// The last item of a map whose closure may panic, which makes only that one.
		pub fn last_bumped(v: &[u8]) -> Option<u8> {
			let mut it = v.iter().map(|b| b + 1).rev();
			it.next()
		}

		/// Where `x` is among `v`'s items plus one, making them only up to it.
		pub fn find_bumped(v: &[u8], x: u8) -> Option<u8> {
			let mut n = 0;
			for b in v.iter().map(|b| b + 1) {
				if b == x {
					return Some(n);
				}
				n += 1;
			}
			None
		}

		/// A `for` loop over each source: a range, a `Vec` and a slice, a map by value and by
		/// reference, its keys, a set, an `Option`, and a `VecDeque`.
		#[allow(for_loops_over_fallibles)]
		pub fn loops(
			n: u8,
			v: Vec<u8>,
			m: &BTreeMap<u8, u16>,
			s: BTreeSet<u8>,
			o: Option<u8>,
			q: &VecDeque<u8>,
		) -> (u16, u16, u16, u16, u16) {
			let mut range = 0u16;
			for i in 0..n {
				range += i as u16;
			}
			let mut items = 0u16;
			for x in v.iter() {
				items = (items * 3 + *x as u16) % 1000;
			}
			for x in &v {
				items ^= *x as u16;
			}
			for x in v {
				items = (items + x as u16) % 1000;
			}
			let mut map = 0u16;
			for (k, x) in m {
				map = (map * 7 ^ *k as u16 ^ *x) % 1000;
			}
			for k in m.keys() {
				map += *k as u16;
			}
			for (k, x) in m.clone() {
				map = (map ^ x) % 1000 + k as u16;
			}
			for k in m.clone().into_keys() {
				map ^= k as u16;
			}
			let mut set = 0u16;
			for k in &s {
				set = (set * 5 + *k as u16) % 1000;
			}
			for k in s {
				set ^= k as u16;
			}
			for x in o {
				set += x as u16;
			}
			for x in &o {
				set ^= *x as u16;
			}
			for x in q {
				set = (set * 3 ^ *x as u16) % 1000;
			}
			(range, items, map, set, q.len() as u16)
		}

		/// Which class a character's `match` puts it in, by ASCII and non-ASCII patterns, and its
		/// code point cast to each width, truncated and sign-extended as Rust does, and its low
		/// byte cast back to a `char`.
		pub fn classify(c: char) -> (u8, u32, u8, i8, i64, char) {
			let class = match c {
				'a' => 1,
				'/' | '\\' => 2,
				'é' => 3,
				'\u{10ffff}' => 4,
				_ => 0,
			};
			(class, c as u32, c as u8, c as i8, c as i64, c as u8 as char)
		}

		/// Type parameters named as Lean types the output uses, beside a byte cast to a `char`,
		/// one named as the crate's `Int`, which is named as a Lean type too, and one named as
		/// the crate's `Sub`, which only the crate names.
		#[allow(clippy::too_many_arguments)]
		pub fn shadowed<Char, UInt8, Int, Sub>(
			s: &str,
			b: u8,
			_: Char,
			_: UInt8,
			_: Int,
			x: crate::Int,
			_: Sub,
			y: crate::Sub,
		) -> (bool, char, u8, u8) {
			(s.starts_with(b as char), b as char, x.0, y.turn)
		}

		/// An iterator written here, which a `for` loop drives through its translated `next`.
		pub struct Countdown(pub u8);

		impl Iterator for Countdown {
			type Item = u8;

			fn next(&mut self) -> Option<u8> {
				self.0 = self.0.checked_sub(1)?;
				Some(self.0)
			}
		}

		pub fn countdown(n: u8) -> u16 {
			let mut t = 0;
			for x in Countdown(n) {
				t += x as u16 * 2;
			}
			t
		}
	}

	/// Iterator adaptors and consumers past `map`, over items that cannot panic, and over lazy
	/// ones, which a closure that may panic makes: each is made only when a consumer reaches
	/// it, so a later item's panic never happens once `any`, `find`, or `next` stops before it.
	pub mod adaptors {
		use std::collections::{BTreeMap, BTreeSet};

		/// Filtering, mapping to options, a flat map, and searching, every closure pure.
		pub fn sift(v: &[u8], x: u8) -> (Vec<u8>, Vec<u8>, Vec<u8>, Option<u8>, Option<u8>) {
			(
				v.iter().filter(|&&b| b > x).copied().collect(),
				v.iter().filter_map(|&b| b.checked_add(x)).collect(),
				v.iter().flat_map(|&b| [b, x]).collect(),
				v.iter().copied().find(|&b| b == x),
				v.iter().find_map(|&b| b.checked_sub(x)),
			)
		}

		// Where a closure may panic, each alone, so its panic hides no other's laziness.

		pub fn filtered(v: &[u8], x: u8) -> Vec<u8> {
			v.iter().map(|&b| b + x).filter(|&b| b % 2 == 0).collect()
		}

		pub fn any_filtered(v: &[u8], x: u8) -> bool {
			v.iter().filter(|&&b| b + x > 200).any(|&b| b == 0)
		}

		pub fn find_filter_mapped(v: &[u8], x: u8) -> Option<u8> {
			v.iter().filter_map(|&b| (b + 1).checked_sub(x)).find(|&p| p > 100)
		}

		pub fn find_mapped(v: &[u8], x: u8) -> Option<u8> {
			v.iter().find_map(|&b| (b + x).checked_sub(100))
		}

		pub fn found(v: &[u8], x: u8) -> Option<u8> {
			v.iter().copied().find(|&b| b + x == 255)
		}

		/// A flat map of lazy items by a pure closure, which makes each item's run together.
		pub fn flat_runs(v: &[u8], x: u8) -> Vec<u8> {
			v.iter().map(|&b| b + x).flat_map(|b| [b, b / 2]).collect()
		}

		/// A flat map by a closure that may panic, from the back.
		pub fn flat_back(v: &[u8], x: u8) -> (Vec<u8>, Option<u8>) {
			(
				v.iter().flat_map(|&b| [b + x, b]).rev().collect(),
				v.iter().flat_map(|&b| [b, b - x]).rev().next(),
			)
		}

		pub fn flat_first(v: &[u8], x: u8) -> Option<u8> {
			v.iter().map(|&b| (b + 1).checked_sub(x)).flatten().next()
		}

		/// Flat maps of items into lazy ones.
		pub fn flat_inner(v: &[u8], w: &[u8]) -> (usize, bool) {
			(
				v.iter().flat_map(|&b| w.iter().map(move |&c| c + b)).count(),
				v.iter().flat_map(|&b| w.iter().map(move |&c| c * b)).any(|c| c == 0),
			)
		}

		/// Sums, which panic on overflow, the least item, and the first of the least key.
		pub fn least(v: &[u8], x: u8) -> (u8, u16, Option<u8>, Option<u8>) {
			(
				v.iter().sum(),
				v.iter().map(|&b| b as u16 * 200).sum(),
				v.iter().map(|&b| b ^ x).min(),
				v.iter().copied().min_by_key(|&b| b % 4),
			)
		}

		/// A sum whose items may panic, which panics at whichever comes first.
		pub fn sum_lazy(v: &[u8], x: u8) -> u8 {
			v.iter().map(|&b| b - x).sum()
		}

		/// The least key, where an item's and a key's panics interleave.
		pub fn least_lazy(v: &[u8], x: u8) -> Option<u8> {
			v.iter().map(|&b| b - x).min_by_key(|&b| (b * 3, b / 50))
		}

		/// Sources: one item, a range up to before an end and one up to it, and an iterator
		/// written in the crate, counted.
		pub fn sources(m: &BTreeMap<u8, u16>, a: u8, b: u8) -> (Vec<u8>, Vec<u8>, Vec<u16>, usize) {
			(
				std::iter::once(a).chain((a..b).map(|i| i / 2)).collect(),
				(a..=b).filter(|&i| i % 3 == 0).rev().collect(),
				(0..=a).filter_map(|i| m.get(&i).copied()).collect(),
				super::text::Countdown(a).count(),
			)
		}

		/// Collecting into and extending sets and vectors, a set from an array, and `std`
		/// methods passed by name.
		pub fn gather(
			v: &[u8],
			s: &BTreeSet<u8>,
			ms: &[BTreeMap<u8, u16>],
		) -> (BTreeSet<u8>, BTreeSet<u8>, Vec<u8>, Vec<usize>, (Vec<u8>, Vec<u16>, bool)) {
			let mut t = BTreeSet::from([v.len() as u8, 7, 7]);
			t.extend(v.iter().map(|&b| b / 2));
			t.extend(v.iter().map(|&b| b + 1));
			let mut u: Vec<u8> = Vec::new();
			u.extend(v.iter().map(|&b| b * 2));
			u.extend(s);
			(
				t,
				v.iter().map(|&b| b % 5).collect(),
				u,
				ms.iter().map(BTreeMap::len).collect(),
				(
					ms.iter().flat_map(BTreeMap::keys).copied().collect(),
					ms.iter().flat_map(BTreeMap::values).copied().collect(),
					ms.first().is_some_and(BTreeMap::is_empty),
				),
			)
		}

		/// A peek, then the items read whole.
		pub fn peeked(v: &[u8], x: u8) -> (Option<u8>, Vec<u8>) {
			let mut it = v.iter().copied().filter(|&b| b != x).peekable();
			let first = it.peek().copied();
			(first, it.collect())
		}

		/// A peek at lazy items, which makes only the first.
		pub fn peeked_lazy(v: &[u8], x: u8) -> Option<u8> {
			let mut it = v.iter().map(|&b| b + x).peekable();
			it.peek().copied()
		}

		/// A peek at lazy items, which keeps the first it made, then the items read whole.
		pub fn peeked_rest(v: &[u8], x: u8) -> (Option<u8>, Vec<u8>) {
			let mut it = v.iter().map(|&b| b + x).peekable();
			let first = it.peek().copied();
			(first, it.collect())
		}

		/// An inclusive range's even items, which a caller may pass already stepped past its last.
		pub fn evens(r: std::ops::RangeInclusive<u8>) -> usize {
			r.filter(|&i| i % 2 == 0).count()
		}

		/// An iterator written here that makes `step` until `left` runs out, and panics on
		/// subtracting past zero where `step` does not divide it.
		pub struct Fall {
			pub left: u16,
			pub step: u8,
		}

		impl Iterator for Fall {
			type Item = u8;

			fn next(&mut self) -> Option<u8> {
				if self.left == 0 {
					return None;
				}
				self.left -= self.step as u16;
				Some(self.step)
			}
		}

		/// `Fall`'s items summed, each added before the next is made, so an overflow panics
		/// before `Fall` does.
		pub fn fall_sum(left: u16, step: u8) -> u8 {
			Fall { left, step }.sum()
		}

		/// `Fall`'s least item by a key that may panic, each key made before the next item.
		pub fn fall_least(left: u16, step: u8, x: u8) -> Option<u8> {
			Fall { left, step }.min_by_key(|&b| b + x)
		}

		/// `Fall`'s least item and its count, each folded in without a list.
		pub fn fall_min(left: u16, step: u8) -> (Option<u8>, usize) {
			(Fall { left, step }.min(), Fall { left, step }.count())
		}

		/// The first of some ranges, which iterating the slice never steps.
		pub fn first_range(rs: &[std::ops::Range<u64>]) -> Option<u64> {
			rs.iter().next().map(|r| r.start)
		}

		/// A `clone` that does not copy, which extending by references to it never calls.
		pub struct Kept(pub u8);

		impl Clone for Kept {
			fn clone(&self) -> Self {
				Kept(0)
			}
		}

		/// Extending a vector of references by one more.
		pub fn held(v: &[Kept], x: &Kept) -> Vec<u8> {
			let mut r: Vec<&Kept> = v.iter().collect();
			r.extend(std::iter::once(x));
			r.iter().map(|k| k.0).collect()
		}
	}

	/// `Option`'s and `bool`'s methods that take a closure, and the collection methods beside
	/// them.
	pub mod options {
		use std::collections::BTreeSet;

		/// Each with a closure that cannot panic.
		pub fn chained(o: Option<u8>, p: Option<u8>, x: u8) -> (Option<u8>, bool, u16, Option<u8>, Option<u8>) {
			(
				o.and_then(|a| a.checked_add(x)),
				o.is_none_or(|a| a > x),
				o.map_or(7, |a| a as u16 * 3),
				o.or_else(|| p),
				(x > 9).then(|| x / 2),
			)
		}

		/// Each with a closure that may panic, which runs only where Rust runs it.
		pub fn chained_panics(o: Option<u8>, p: Option<u8>, x: u8, op: u8) -> Option<u8> {
			match op % 5 {
				0 => o.and_then(|a| Some(a + x)),
				1 => Some(o.is_none_or(|a| a + x > 9) as u8),
				2 => Some(o.map_or(x, |a| a + x)),
				3 => o.or_else(|| p.map(|b| b + x)),
				_ => (x > 9).then(|| x + 200),
			}
		}

		/// `Option::is_some` and `Option::as_ref` passed by name, and `as_ref` called.
		pub fn nested(o: Option<Option<u8>>) -> (bool, Option<u8>, Option<u8>) {
			let first = o.as_ref().and_then(|i| i.as_ref()).copied();
			(o.as_ref().is_none_or(Option::is_some), o.as_ref().and_then(Option::as_ref).copied(), first)
		}

		/// A closure value from a call that may panic, which Rust makes before `then` decides
		/// whether to call it.
		pub fn made_then(b: bool, ready: bool, n: u8) -> Option<u8> {
			b.then(ready.then_some(move || n).unwrap())
		}

		/// The same before `or_else` decides.
		pub fn made_or_else(o: Option<u8>, ready: bool, n: u8) -> Option<u8> {
			o.or_else(ready.then_some(move || Some(n)).unwrap())
		}

		/// `filter`, `zip`, and `flatten`.
		pub fn paired(o: Option<u8>, p: Option<u8>, x: u8) -> (Option<u8>, Option<(u8, u8)>, Option<u8>) {
			(o.filter(|a| *a > x), o.zip(p), Some(o).filter(|_| x > 5).flatten())
		}

		pub fn filter_panics(o: Option<u8>, x: u8) -> Option<u8> {
			o.filter(|a| a + x > 100)
		}

		/// `position` by a closure that cannot panic, by one that may, and over items that may,
		/// which it makes only until one passes.
		pub fn positions(v: &[u8], x: u8, op: u8) -> Option<usize> {
			match op % 3 {
				0 => v.iter().position(|a| *a == x),
				1 => v.iter().position(|a| a + x > 200),
				_ => v.iter().flat_map(|a| [*a, a + x]).position(|a| a > 200),
			}
		}

		/// `retain`, by a closure that cannot panic and one that may, `is_empty`, and the item a
		/// set holds equal to a key.
		pub fn kept(mut v: Vec<u8>, w: &[u8], s: &BTreeSet<u8>, x: u8) -> (Vec<u8>, bool, bool, Option<u8>) {
			v.retain(|a| *a != x);
			let empty = v.is_empty();
			if x == 3 {
				v.retain(|a| a + x > 100);
			}
			(v, empty, w.is_empty(), s.get(&x).copied())
		}

		/// Closures that change what they capture, which `all` and `any` thread from item to
		/// item: a set captured by `&mut` and read after, a count kept by value, and a sum over
		/// items a closure that may panic makes, whose own overflow may panic.
		pub fn distinct(v: &[(u8, u8)], x: u8) -> (bool, usize, bool, bool, u8) {
			let mut seen = BTreeSet::new();
			let fresh = v.iter().all(|(a, b)| *b < 200 && seen.insert(a));
			let mut n = 0u8;
			let found = v.iter().any(move |&(a, _)| {
				n += 1;
				a == x && n > 1
			});
			let mut hits = 0u8;
			let summed = v.iter().map(|&(a, b)| a + b).any(|s| {
				hits += s;
				s == x
			});
			(fresh, seen.len(), found, summed, hits)
		}
	}

	/// Closures called directly, and parameters bounded by `Fn`, which take a closure or a
	/// function as a Lean function.
	pub mod calls {
		use std::collections::BTreeMap;

		#[derive(Clone, Default, PartialEq, Eq, Debug)]
		pub struct Held {
			pub n: u8,
			pub seen: Vec<u8>,
		}

		/// A closure that may panic, called twice and from inside another closure that captures
		/// it, which `filter` calls item by item, and a thunk called only on one branch.
		pub fn direct(v: &[u8], a: u8, b: u8) -> (bool, u8, usize) {
			let c = b / 2;
			let above = |x: u8, y: &u8| x + *y > c;
			let near = |x: u8| above(x, &a);
			let first = v.first().copied();
			let thunk = || first.map_or(0, |f| f + 1);
			let made = if above(b, &a) { thunk() } else { 0 };
			(above(a, &b), made, v.iter().filter(|x| near(**x)).count())
		}

		/// A closure called with a `&mut` of a local, a field, and a value a map's `get_mut`
		/// points at, each written back after, returning a value or `()`.
		pub fn bumped(mut x: u8, mut h: Held, mut m: BTreeMap<u8, u8>, k: u8, by: u8) -> (u8, Held, BTreeMap<u8, u8>, u8) {
			let bump = |n: &mut u8, k: u8| {
				*n += k;
				*n
			};
			let r = bump(&mut x, by);
			let push = |h: &mut Held| h.seen.push(h.n);
			push(&mut h);
			bump(&mut h.n, 1);
			if let Some(v) = m.get_mut(&k) {
				bump(v, by);
			}
			(x, h, m, r)
		}

		/// `release` on each value through `retain`, which keeps those left nonzero, then once
		/// directly on the value at `k`, through `get_mut`'s lens.
		pub fn unhold(m: &mut BTreeMap<u8, Held>, k: u8, release: impl Fn(u8, &mut Held)) -> bool {
			m.retain(|j, h| {
				release(*j, h);
				h.n != 0
			});
			match m.get_mut(&k) {
				Some(h) => {
					release(k, h);
					true
				}
				None => false,
			}
		}

		fn cleared(_: u8, h: &mut Held) {
			h.n = 0;
		}

		/// `unhold` with a closure that cannot panic, one that may, and a function by name.
		pub fn released(mut m: BTreeMap<u8, Held>, k: u8, by: u8) -> (BTreeMap<u8, Held>, bool, bool, bool) {
			let a = unhold(&mut m, k, |j, h| {
				if j >= by {
					h.n = h.n.saturating_sub(1);
				}
			});
			let b = unhold(&mut m, k, |j, h| h.n += j * by);
			let c = unhold(&mut m, by, cleared);
			(m, a, b, c)
		}

		/// A parameter bounded by `Fn` passed on by reference, and one of no inputs, called on one
		/// branch only.
		pub fn twice<F>(f: F, x: u8) -> u8
		where
			F: Fn(u8) -> u8,
		{
			again(&f, x) + f(x)
		}

		fn again<G: Fn(u8) -> u8>(g: &G, x: u8) -> u8 {
			g(g(x))
		}

		pub fn made(make: impl Fn() -> u8, n: u8) -> u8 {
			if n > 3 { make() + n } else { n }
		}

		fn halved(x: u8) -> u8 {
			x / 2
		}

		/// `twice` and `made` with closures that may panic, one that cannot, and a function.
		pub fn applied(x: u8, k: u8) -> (u8, u8, u8, u8) {
			(twice(|y| y / 2 + k, x), twice(halved, x), made(|| x * 2, k), made(|| k / 3, x))
		}

		/// A callback whose result is generic, which a closure returning `()` beside the `&mut`
		/// it writes makes `()`.
		pub fn run<R>(f: impl Fn(&mut u8) -> R, x: u8) -> (R, u8) {
			let mut y = x;
			let r = f(&mut y);
			(r, y)
		}

		/// A type a callback's bound names before anything else reaches it.
		pub struct Wrap<T>(pub T);

		pub fn wrapped<F: Fn(Wrap<u8>) -> u8>(f: F, x: u8) -> u8 {
			f(Wrap(x))
		}

		/// `run` with a closure returning `()` and one returning a value, `again` given a borrowed
		/// closure, and `wrapped`.
		pub fn adapted(x: u8, k: u8) -> (u8, (u8, u8), u8, u8) {
			let inc = |y: u8| y + k;
			let set = run(|y| *y = k / 2 + 1, x).1;
			let added = run(
				|y| {
					*y += k;
					*y / 2
				},
				x,
			);
			(set, added, again(&inc, x), wrapped(|w| w.0 / 2 + k, x))
		}

		/// Writes `x` and returns `r`, its own result generic.
		fn echo<R>(x: &mut u8, r: R) -> R {
			*x += 1;
			r
		}

		fn relay<R>(f: impl Fn(&mut u8, R) -> R, x: u8, r: R) -> (R, u8) {
			let mut y = x;
			let r = f(&mut y, r);
			(r, y)
		}

		fn poke(f: impl Fn(&mut u8, ()), x: u8) -> u8 {
			let mut y = x;
			f(&mut y, ());
			y
		}

		/// Its own callback, returning `()`, passed on where `run` keeps a generic result.
		fn forward(g: impl Fn(&mut u8), x: u8) -> u8 {
			run(&g, x).1
		}

		/// A generic function passed where its result is `()`, kept and left out, and a callback
		/// passed on.
		pub fn layouts(x: u8, k: u8) -> (u8, (u8, u8), u8, u8) {
			(poke(echo, x), relay(echo, x, k), relay(echo::<()>, k, ()).1, forward(|y| *y += k, x))
		}

		/// `t`, after a check that may panic.
		fn checked<T>(t: T, n: u8) -> T {
			let m = n + 1;
			if m > 1 { t } else { t }
		}

		fn skip<R>(_f: impl Fn(&mut u8) -> R) -> u8 {
			7
		}

		/// Its own callback, made by a call that may panic, passed where `skip` keeps a generic
		/// result and never calls it.
		fn forwarded(g: impl Fn(&mut u8), n: u8) -> u8 {
			skip(checked(g, n))
		}

		pub fn guarded(n: u8, k: u8) -> u8 {
			forwarded(|y| *y += k, n)
		}

		/// A callback bounded by another trait too, which stays a type parameter.
		pub fn same<F: Fn() -> u8 + PartialEq>(a: F, b: F) -> bool {
			a == b
		}

		/// A callback returning its own type, which stays a type parameter.
		pub fn keep<F: Fn() -> F>(_f: F) {}
	}

	/// Iterators over integer ranges wider than 16 bits, which Rust steps only as far as a
	/// consumer reads. Every item past the 256th panics, so a bound near `usize::MAX` costs only
	/// the items read.
	pub mod steps {
		/// `next`, which steps once.
		pub fn first(n: u64) -> Option<u64> {
			(0..n).map(|x| x ^ 1).next()
		}

		/// A checked sum, which panics on the second item.
		pub fn sum(n: u64) -> u8 {
			(0..n).map(|_| 255u8).sum()
		}

		/// Item `i`, from 1 to 128, which overflows past index 255.
		fn item(i: usize, x: u8) -> u8 {
			let past = if i > 255 { 255 } else { 0 };
			(i as u8 ^ x) / 2 + 1 + past
		}

		/// An item at each index up to `n` not divisible by 3, through a function returning it,
		/// as moq-net's `ancestors` does.
		fn heads(n: usize, x: u8) -> impl DoubleEndedIterator<Item = u8> {
			(0..=n).filter_map(move |i| if i % 3 != 0 { Some(item(i, x)) } else { None })
		}

		/// `any`, and `filter` then `all`, through `heads`.
		pub fn any_all(n: usize, x: u8, y: u8) -> (bool, bool) {
			let found = heads(n, x).any(|a| a == y);
			(found, heads(n, x).filter(|a| *a != y).all(|a| a < 100))
		}

		/// A closure that changes what it captures, and `position`, `find`, and `find_map`, the
		/// last over a 32-bit range from the back.
		pub fn searched(n: usize, x: u8, y: u8) -> ((bool, u8), Option<usize>, Option<u8>, Option<u32>) {
			let mut seen = 0u8;
			let found = (0..n).map(|i| item(i, x)).any(|a| {
				seen += 1;
				a == y
			});
			(
				(found, seen),
				(0..n).map(|i| item(i, x)).position(|a| a == y),
				(0..n).map(|i| item(i, x)).find(|a| *a > y),
				(0..n as u32).rev().find_map(|i| if i % 7 == y as u32 % 7 { Some(i / 7) } else { None }),
			)
		}

		/// `rev` through `heads`, read by a `for` loop that stops after two, and from the back of
		/// a range whose odd indices make nothing.
		pub fn backwards(n: usize, x: u8) -> (Vec<u8>, Vec<u8>) {
			let mut last = Vec::new();
			for a in heads(n, x).rev() {
				last.push(a);
				if last.len() == 2 {
					break;
				}
			}
			let evens = (0..=n).rev().filter_map(|i| if i % 2 == 0 { Some(item(i, x)) } else { None });
			(last, evens.collect())
		}

		/// `chain` with a list on either side, `flat_map` to a pair per index, and `flatten`,
		/// each collected after something that hints no least size, which a `Vec` would reserve.
		pub fn gathered(n: usize, x: u8, w: &[u8]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
			let chained = w.iter().copied().chain((0..n).map(|i| item(i, x))).chain(w.iter().copied());
			let chained = chained.filter(|a| *a != x);
			let runs = (0..n).flat_map(|i| [item(i, x), i as u8]).filter(|a| *a != 1);
			let flat = (0..n).map(|i| if i % 2 == 0 { Some(item(i, x)) } else { None }).flatten();
			(chained.collect(), runs.collect(), flat.collect())
		}

		/// A set extended by each item as it is stepped.
		pub fn kept(n: usize, x: u8) -> std::collections::BTreeSet<u8> {
			let mut s = std::collections::BTreeSet::new();
			s.extend(heads(n, x));
			s
		}

		/// `peek` then `next`, and the consumers that read every item: `count`, `min`,
		/// `min_by_key`, and a checked `sum`, which may overflow partway.
		pub fn read(n: usize, x: u8) -> ((Option<u8>, Option<u8>), usize, Option<u8>, Option<u8>, u8) {
			let mut it = (0..n).map(|i| item(i, x)).peekable();
			let peeked = (it.peek().copied(), it.next());
			(
				peeked,
				(0..n).map(|i| item(i, x)).count(),
				(0..n).map(|i| item(i, x)).min(),
				(0..n).map(|i| item(i, x)).min_by_key(|a| *a ^ 3),
				(0..n).map(|i| item(i, x)).sum(),
			)
		}
	}

	/// `scan`, whose closure decides where its items end as a consumer steps it, and adaptors
	/// over an iterator written here, which only its `next` steps: each item is made when a
	/// consumer asks, so a later panic never happens once `any` stops before it.
	pub mod scans {
		pub(crate) fn running(v: &[u8]) -> impl Iterator<Item = u8> {
			v.iter().scan(0u8, |t, b| {
				*t ^= *b;
				Some(*t)
			})
		}

		/// A scan counted, which reads every item.
		pub fn scan_counted(v: &[u8]) -> usize {
			running(v).count()
		}

		/// A scan stepped by a `for` loop.
		pub fn scan_looped(v: &[u8]) -> u8 {
			let mut last = 0;
			for t in running(v) {
				last = t;
			}
			last
		}

		use super::adaptors::Fall;

		/// The segments between `/`s, as moq-pattern's `Parts` walks a path.
		pub struct Split<'a> {
			pub rest: Option<&'a str>,
		}

		impl<'a> Iterator for Split<'a> {
			type Item = &'a str;

			fn next(&mut self) -> Option<&'a str> {
				let s = self.rest?;
				match s.find('/') {
					Some(i) => {
						self.rest = Some(&s[i + 1..]);
						Some(&s[..i])
					}
					None => {
						self.rest = None;
						Some(s)
					}
				}
			}
		}

		/// `s` and each prefix of it ending before a `/`, the shortest first, as moq-net's
		/// `route::heads` makes them.
		fn heads(s: &str) -> impl Iterator<Item = &str> {
			let ends = Split {
				rest: (!s.is_empty()).then_some(s),
			}
			.scan(0, |end, part| {
				*end += part.len() + usize::from(*end > 0);
				Some(*end)
			});
			std::iter::once(0).chain(ends).map(move |end| &s[..end])
		}

		/// Whether a prefix of `s` that `heads` makes is `n` bytes long.
		pub fn within(s: &str, n: usize) -> bool {
			heads(s).any(|h| h.len() == n)
		}

		/// `Fall`'s items plus `x`, which may overflow, until the 20th, where the scan stops, so a
		/// `Fall` that never ends ends here.
		fn plus(left: u16, step: u8, x: u8) -> impl Iterator<Item = u8> {
			Fall { left, step }.scan(0u8, move |n, b| {
				*n += 1;
				if *n > 20 { None } else { Some(b + x) }
			})
		}

		/// `plus`'s items searched, then behind a first item and doubled, which may overflow, and
		/// before a last, which `chain` reaches once the scan stops.
		pub fn fallen(left: u16, step: u8, x: u8, y: u8) -> (bool, bool, bool) {
			(
				plus(left, step, x).any(|b| b == y),
				std::iter::once(y).chain(plus(left, step, x)).map(|b| b * 2).any(|b| b == x),
				plus(left, step, x).chain(std::iter::once(y)).any(|b| b == y),
			)
		}

		/// A scan over items a closure that may panic makes, and over a wide range, which it
		/// stops once the total passes 1000.
		pub fn totals(v: &[u8], d: u8, n: u64, y: u64) -> (bool, bool) {
			let mut shares = v.iter().map(|&b| b / d).scan(0u8, |t, b| {
				*t += b;
				Some(*t)
			});
			let mut sums = (0..n).scan(0u64, |t, i| {
				*t += i;
				(*t <= 1000).then_some(*t)
			});
			(shares.any(|t| t == d), sums.any(|t| t == y))
		}

		/// A first item before a scan over a wide range whose filter keeps only its last index,
		/// which `chain` steps only once the first item is past, as Rust does.
		pub fn first_before(n: u64, y: u64) -> bool {
			std::iter::once(y)
				.chain((0..n).filter(|i| n - *i == 1).scan(0u64, |t, i| {
					*t += i;
					Some(*t)
				}))
				.any(|x| x == y)
		}

		/// A scan's closure made by a call that may panic, before any item is stepped.
		fn stepper(d: u8) -> impl Fn(&mut u8, &u8) -> Option<u8> {
			let k = 100 / d;
			move |t, b| {
				*t += *b / k;
				Some(*t)
			}
		}

		pub fn stepped(v: &[u8], d: u8, y: u8) -> bool {
			v.iter().scan(0u8, stepper(d)).any(|t| t == y)
		}

		/// A scan of `v` or of `w`, picked on a branch, then searched.
		pub fn picked(v: &[u8], w: &[u8], up: bool, y: u8) -> bool {
			let f = |t: &mut u8, b: &u8| {
				*t += *b;
				Some(*t)
			};
			let mut it = if up { v.iter().scan(0u8, f) } else { w.iter().scan(1u8, f) };
			it.any(|t| t == y)
		}
	}

	/// Whether a map or set has ever held an item, which only `range`'s panic on bounds out of
	/// order shows: each function readies one a way, then ranges over `a..=b`.
	pub mod roots {
		use std::cmp::{Ordering, Reverse};
		use std::collections::btree_map::Entry;
		use std::collections::{BTreeMap, BTreeSet, VecDeque};

		/// A map in a type whose `==` and order are derived, which skip the flag as the map's do.
		#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
		pub struct Rooted {
			pub m: BTreeMap<u8, u8>,
		}

		/// The keys within `a..=b` of `m`, and within `a..b` of `s`.
		pub fn ranged(m: &BTreeMap<u8, u8>, s: &BTreeSet<u8>, a: u8, b: u8) -> (Vec<u8>, Vec<u8>) {
			(m.range(a..=b).map(|(k, _)| *k).collect(), s.range(a..b).copied().collect())
		}

		pub fn new_map(a: u8, b: u8) -> usize {
			BTreeMap::<u8, u8>::new().range(a..=b).count()
		}

		pub fn default_map(a: u8, b: u8) -> usize {
			let r = Rooted::default();
			r.m.range(a..=b).count()
		}

		/// What `mem::take` leaves, and what it takes.
		pub fn taken(mut m: BTreeMap<u8, u8>, a: u8, b: u8) -> (usize, usize) {
			let t = std::mem::take(&mut m);
			(m.range(a..=b).count(), t.range(a..=b).count())
		}

		pub fn removed(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> usize {
			m.insert(k, 1);
			m.remove(&k);
			m.range(a..=b).count()
		}

		pub fn popped(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> usize {
			m.insert(k, 1);
			m.pop_first();
			m.range(a..=b).count()
		}

		pub fn retained(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> usize {
			m.insert(k, 1);
			m.retain(|_, v| *v > 1);
			m.range(a..=b).count()
		}

		/// A clone, which of an empty map is a fresh one.
		pub fn cloned(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> usize {
			m.insert(k, 1);
			m.remove(&k);
			m.clone().range(a..=b).count()
		}

		/// An entry matched, which inserts nothing.
		pub fn entered(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> (bool, usize) {
			let vacant = match m.entry(k) {
				Entry::Vacant(_) => true,
				Entry::Occupied(_) => false,
			};
			(vacant, m.range(a..=b).count())
		}

		pub fn or_inserted(mut m: BTreeMap<u8, u8>, k: u8, a: u8, b: u8) -> usize {
			*m.entry(k).or_insert(0) += 1;
			m.remove(&k);
			m.range(a..=b).count()
		}

		/// An emptied map against a fresh one, alone and in a type that derives `==` and `Ord`.
		pub fn compared(k: u8) -> ((bool, Ordering), (bool, Ordering)) {
			let mut e = BTreeMap::new();
			e.insert(k, 1u8);
			e.remove(&k);
			let f = BTreeMap::new();
			let (re, rf) = (Rooted { m: e.clone() }, Rooted { m: f.clone() });
			((e == f, e.cmp(&f)), (re == rf, re.cmp(&rf)))
		}

		pub fn new_set(a: u8, b: u8) -> usize {
			BTreeSet::<u8>::new().range(a..=b).count()
		}

		pub fn from_none(a: u8, b: u8) -> usize {
			BTreeSet::<u8>::from([]).range(a..=b).count()
		}

		/// A set collected from what a filter keeps, which may be nothing.
		pub fn collected(v: &[u8], a: u8, b: u8) -> usize {
			let s: BTreeSet<u8> = v.iter().copied().filter(|x| *x > 200).collect();
			s.range(a..=b).count()
		}

		pub fn extended(v: &[u8], a: u8, b: u8) -> usize {
			let mut s = BTreeSet::new();
			s.extend(v.iter().copied().filter(|x| *x > 200));
			s.range(a..=b).count()
		}

		pub fn set_removed(mut s: BTreeSet<u8>, k: u8, a: u8, b: u8) -> usize {
			s.insert(k);
			s.remove(&k);
			s.range(a..=b).count()
		}

		pub fn set_popped(mut s: BTreeSet<u8>, k: u8, a: u8, b: u8) -> usize {
			s.insert(k);
			s.pop_first();
			s.range(a..=b).count()
		}

		pub fn set_cloned(mut s: BTreeSet<u8>, k: u8, a: u8, b: u8) -> usize {
			s.insert(k);
			s.remove(&k);
			s.clone().range(a..=b).count()
		}

		/// A map of sets cloned, which clones each set: an emptied one to a fresh one.
		pub fn nested_cloned(mut s: BTreeSet<u8>, k: u8, a: u8, b: u8) -> usize {
			s.insert(k);
			s.remove(&k);
			let mut m = BTreeMap::new();
			m.insert(k, s);
			m.clone()[&k].range(a..=b).count()
		}

		/// A range a caller may have stepped past its last item, which then holds nothing.
		pub fn range_by(m: &BTreeMap<u8, u8>, r: std::ops::RangeInclusive<u8>) -> usize {
			m.range(r).count()
		}

		/// A set built from equal maps keeps the last, here the one that held an entry.
		pub fn last_kept(k: u8, a: u8, b: u8) -> usize {
			let mut e = BTreeMap::new();
			e.insert(k, 1u8);
			e.remove(&k);
			let s = BTreeSet::from([BTreeMap::new(), e]);
			s.first().map_or(0, BTreeMap::len) + s.first().expect("one item").range(a..=b).count()
		}

		pub trait HasMap {
			type Map;
		}

		pub struct Marker;

		impl HasMap for Marker {
			type Map = BTreeMap<u8, u8>;
		}

		/// A map an associated type names, which Lean holds as a map, with no `DecidableEq`.
		pub struct Projected {
			pub m: <Marker as HasMap>::Map,
		}

		pub fn projected(k: u8) -> usize {
			let mut p = Projected { m: BTreeMap::new() };
			p.m.insert(k, 1);
			p.m.len()
		}

		/// `cloned` over references to maps, which copies each reference.
		pub fn cloned_refs(ms: &[&BTreeMap<u8, u8>]) -> usize {
			ms.iter().cloned().filter(|m| m.is_empty()).count()
		}

		/// An emptied set against a fresh one, in an `Option`, a `VecDeque`, and a `Reverse`.
		pub fn set_compared(k: u8) -> (bool, (bool, bool)) {
			let mut e = BTreeSet::new();
			e.insert(k);
			e.remove(&k);
			let (mut q, mut r) = (VecDeque::new(), VecDeque::new());
			q.push_back(e.clone());
			r.push_back(BTreeSet::new());
			let o = Some(e.clone()) == Some(BTreeSet::new());
			(o, (q == r, Reverse(e) == Reverse(BTreeSet::new())))
		}
	}

	/// `format!` and `write!` through `Display`, `range` by a `RangeBounds` written here, and
	/// `String` keys looked up by `str`, whose order `String`'s `Borrow` keeps.
	pub mod formats {
		use std::collections::{BTreeMap, BTreeSet};
		use std::fmt;
		use std::ops::{Bound, RangeBounds};

		/// Writes `#`, its count, and a `/`, through `write!` and `write_str`.
		pub struct Count(pub u8);

		impl fmt::Display for Count {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				write!(f, "#{}", self.0)?;
				f.write_str("/")
			}
		}

		/// Fails past 200, and panics on overflow past 155.
		pub struct Picky(pub u8);

		impl fmt::Display for Picky {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				if self.0 > 200 {
					return Err(fmt::Error);
				}
				write!(f, "{}", self.0 + 100)
			}
		}

		/// Another translated `Display` inside its own, whose failure it passes on.
		pub struct Wrap(pub Picky);

		impl fmt::Display for Wrap {
			fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
				write!(f, "<{}>", self.0)
			}
		}

		/// Each `Display` the model writes: text, a `String`, a `char`, a `bool`, integers of each
		/// sign and width, and a translated type.
		pub fn shown(s: &str, c: char, b: bool, x: u8, y: i64, z: i128, w: u128) -> String {
			let t = format!("{s}");
			format!("[{t}|{c}|{b}|{x}|{y}|{z}|{w}|{}]", Count(x))
		}

		/// A first argument that fails stops the rest, which would panic, and `format!` panics.
		pub fn picky(a: u8, b: u8) -> String {
			format!("{}-{}", Picky(a), Wrap(Picky(b)))
		}

		/// A piece past 127 bytes, which the template holds behind a 16-bit length.
		pub fn long(s: &str) -> String {
			format!(
				"{s}0123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789"
			)
		}

		/// No placeholder, and arguments `format!` inlines into its text.
		pub fn plain() -> (String, String) {
			(format!("plain"), format!("{}-{}", 5, "x"))
		}

		/// The keys from `lo`, excluded if `open`, up to `hi` if there is one, as moq-net's
		/// `Descendants` bounds a `Path`.
		#[derive(Clone)]
		pub struct Span {
			pub lo: String,
			pub hi: Option<String>,
			pub open: bool,
		}

		impl RangeBounds<str> for Span {
			fn start_bound(&self) -> Bound<&str> {
				if self.open {
					Bound::Excluded(&self.lo)
				} else {
					Bound::Included(&self.lo)
				}
			}

			fn end_bound(&self) -> Bound<&str> {
				self.hi.as_deref().map_or(Bound::Unbounded, Bound::Excluded)
			}
		}

		/// A `String`-keyed map's and set's keys within a span, looked up by `str`.
		pub fn spanned(
			m: &BTreeMap<String, u8>,
			s: &BTreeSet<String>,
			lo: String,
			hi: Option<String>,
			open: bool,
		) -> (Vec<u8>, usize) {
			let span = Span { lo, hi, open };
			(m.range::<str, _>(span.clone()).map(|(_, v)| *v).collect(), s.range::<str, _>(span).count())
		}

		/// Panics of each kind: `assert!`'s, `debug_assert!`'s literal, `panic!`'s formatted, and
		/// `unreachable!`'s.
		pub fn checked(x: u8, s: &str) -> u8 {
			assert!(x != 1);
			debug_assert!(x != 2, "two");
			if x == 3 {
				panic!("three {x} {s}");
			}
			assert!(x != 4, "four: {}", x as i64 - 5);
			if x == 5 {
				unreachable!();
			}
			if x == 6 {
				panic!("{}", x);
			}
			x
		}

		/// A translated `Display` formatted before an assertion whose message writes only an
		/// integer.
		pub fn labeled(x: u8) -> String {
			let s = format!("{}", Count(x));
			assert!(x != 7, "seven: {x}");
			s
		}

		/// A key looked up, then removed, by `str`.
		pub fn named(mut m: BTreeMap<String, u8>, k: &str) -> (Option<u8>, Option<u8>, usize) {
			let got = m.get(k).copied();
			(got, m.remove(k), m.len())
		}

		/// Bounds of each kind, out of order now and then: 0 includes, 1 excludes, else none.
		#[derive(Clone, Copy)]
		pub struct Window {
			pub lo: u8,
			pub hi: u8,
			pub kinds: (u8, u8),
		}

		fn bound(kind: u8, at: &u8) -> Bound<&u8> {
			match kind {
				0 => Bound::Included(at),
				1 => Bound::Excluded(at),
				_ => Bound::Unbounded,
			}
		}

		impl RangeBounds<u8> for Window {
			fn start_bound(&self) -> Bound<&u8> {
				bound(self.kinds.0, &self.lo)
			}

			fn end_bound(&self) -> Bound<&u8> {
				bound(self.kinds.1, &self.hi)
			}
		}

		/// A bound read back by a match.
		fn at(b: Bound<&u8>) -> Option<u8> {
			match b {
				Bound::Included(x) | Bound::Excluded(x) => Some(*x),
				Bound::Unbounded => None,
			}
		}

		/// The keys within a window of a map and of one that has held a key since removed,
		/// whose bounds out of order panic, and the window's bounds read directly.
		pub fn windowed(m: &BTreeMap<u8, u8>, w: Window, k: u8) -> (Vec<u8>, usize, (Option<u8>, Option<u8>)) {
			let mut e = BTreeSet::new();
			e.insert(k);
			e.remove(&k);
			let read = (at(w.start_bound()), at(w.end_bound()));
			(m.range(w).map(|(k, _)| *k).collect(), e.range(w).count(), read)
		}
	}

	/// The dependency's `Short`, held as moq-net's `Path` is: compared by its hand-written
	/// `PartialEq` and `Ord`, which types deriving theirs over it call, and a key looked up
	/// by `str` through its `Borrow`.
	pub mod short {
		use std::cmp::Ordering;
		use std::collections::{BTreeMap, BTreeSet};
		use std::ops::{Bound, RangeBounds};

		use fixture_dep::short::{Named, Short, Tag};

		/// The `str`s from `lo` up to `hi`, as moq-net's `Descendants` bounds its paths.
		struct Span<'a> {
			lo: &'a str,
			hi: &'a str,
		}

		impl RangeBounds<str> for Span<'_> {
			fn start_bound(&self) -> Bound<&str> {
				Bound::Included(self.lo)
			}

			fn end_bound(&self) -> Bound<&str> {
				Bound::Excluded(self.hi)
			}
		}

		/// `a` held inline when it fits, as a shared suffix, or joined to `b`.
		pub fn made(a: &str, b: &str, how: u8) -> Short {
			match how {
				0 => Short::new(a),
				1 => Short::new(a).shared(),
				_ => Short::join(a, b),
			}
		}

		fn tagged(x: &Short) -> Tag {
			let mut v = Vec::new();
			v.push(x.clone());
			Tag::Of(v)
		}

		/// The order and equality of two, the first's string, and those of types deriving theirs.
		pub fn compared(x: &Short, y: &Short, n: u8) -> ((Ordering, bool), (String, (bool, (Ordering, bool)))) {
			let (nx, ny) = (Named { name: x.clone(), n }, Named { name: y.clone(), n });
			let (tx, ty) = (tagged(x), tagged(y));
			let s = format!("{}", x.as_str());
			((x.cmp(y), x == y), (s, (nx == ny, (nx.cmp(&ny), tx < ty || Tag::Bare == tx))))
		}

		/// Comparisons through references and `Ord`'s own `min` and `max`, which call `cmp`.
		pub fn picked(x: &Short, y: &Short) -> ((bool, bool), (Ordering, (String, String))) {
			let (lo, hi) = (x.clone().min(y.clone()), x.clone().max(y.clone()));
			((x < y, x >= y), ((&x).cmp(&y), (format!("{}", lo.as_str()), format!("{}", hi.as_str()))))
		}

		/// An order written by hand, reversed, beside a derived `PartialEq`.
		#[derive(Clone, Copy, PartialEq, Eq)]
		pub struct Rev(pub u8);

		impl PartialOrd for Rev {
			fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
				Some(self.cmp(other))
			}
		}

		impl Ord for Rev {
			fn cmp(&self, other: &Self) -> Ordering {
				other.0.cmp(&self.0)
			}
		}

		/// A type deriving `PartialEq` over a `Rev`.
		#[derive(PartialEq)]
		pub struct Wrapped(pub Rev);

		/// Both written by hand, `eq` by the order.
		#[derive(Clone, Copy)]
		pub struct Id(pub u8);

		impl PartialEq for Id {
			fn eq(&self, other: &Self) -> bool {
				self <= other && other <= self
			}
		}

		impl Eq for Id {}

		impl PartialOrd for Id {
			fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
				Some(self.cmp(other))
			}
		}

		impl Ord for Id {
			fn cmp(&self, other: &Self) -> Ordering {
				(self.0 / 2).cmp(&(other.0 / 2))
			}
		}

		/// A set ordered by `Rev`'s reversed order, `==` derived over it, and `Id`s compared
		/// and pushed, which compares nothing.
		pub fn mixed(v: &[u8], k: u8) -> ((Vec<u8>, bool), (bool, (bool, (Ordering, usize)))) {
			let mut s = BTreeSet::new();
			let mut ids = Vec::new();
			for x in v {
				s.insert(Rev(*x));
				ids.push(Id(*x));
			}
			let items = s.iter().map(|r| r.0).collect();
			let first = v.first().copied().unwrap_or(0);
			(
				(items, s.contains(&Rev(k))),
				(Wrapped(Rev(k)) == Wrapped(Rev(first)), (Id(k) == Id(first), (Id(k).cmp(&Id(first)), ids.len()))),
			)
		}

		/// A map and a set of `keys`, looked up by a `str` and by a key, and spanned by `str`s.
		pub fn keyed(keys: &[Short], q: &str, lo: &str, hi: &str) -> ((Option<u8>, bool), (bool, (Vec<u8>, usize))) {
			let mut m = BTreeMap::new();
			let mut s = BTreeSet::new();
			for (i, k) in keys.iter().enumerate() {
				m.insert(k.clone(), i as u8);
				s.insert(k.clone());
			}
			let found = (m.get(q).copied(), s.contains(q));
			let by_key = m.contains_key(&Short::new(q));
			let span = || Span { lo, hi };
			let spanned = m.range::<str, _>(span()).map(|(_, v)| *v).collect();
			(found, (by_key, (spanned, s.range::<str, _>(span()).count())))
		}

		/// A map of `keys` written, indexed, and emptied by a `str`, and a set emptied by one.
		pub fn keyed_mut(keys: &[Short], q: &str, by: u8) -> ((Option<u8>, Option<u8>), (Option<u8>, (bool, usize))) {
			let mut m = BTreeMap::new();
			for (i, k) in keys.iter().enumerate() {
				m.insert(k.clone(), i as u8);
			}
			let mut s: BTreeSet<Short> = keys.iter().cloned().collect();
			if let Some(v) = m.get_mut(q) {
				*v ^= by;
			}
			let seen = m.get_mut(q).map(|v| {
				*v = v.saturating_add(1);
				*v
			});
			let at = if m.contains_key(q) { Some(m[q]) } else { None };
			((seen, at), (m.remove(q), (s.remove(q), m.len() + s.len())))
		}

		use crate::sorted::{Extended, Gathered, Holder, Made};

		/// Sets built by `collect`, `extend`, and `From`, in each's reversed order.
		pub fn gathered(v: &[u8], k: u8) -> (Vec<u8>, (Vec<u8>, Vec<u8>)) {
			let a: BTreeSet<Gathered> = v.iter().map(|x| Gathered(*x)).collect();
			let mut b = BTreeSet::new();
			b.extend(v.iter().map(|x| Extended(*x)));
			let c = BTreeSet::from([Made(k), Made(k / 2), Made(k / 3)]);
			(
				a.iter().map(|x| x.0).collect(),
				(b.iter().map(|x| x.0).collect(), c.iter().map(|x| x.0).collect()),
			)
		}

		/// An array of any length.
		pub struct Buf<const N: usize>(pub [u8; N]);

		impl<const N: usize> Buf<N> {
			/// `s` copied in from `at` on, which panics as Rust's range index and
			/// `copy_from_slice` do.
			fn put_from(&mut self, at: usize, s: &[u8]) {
				self.0[at..].copy_from_slice(s);
			}
		}

		/// `Buf::put_from` on an array of four.
		pub fn put(a: [u8; 4], at: u8, s: &[u8]) -> Vec<u8> {
			let mut b = Buf(a);
			b.put_from(at as usize, s);
			b.0.iter().copied().collect()
		}

		/// `==` on `Holder`s, and their `Low`s' order, after a call that reaches `Holder` first.
		pub fn held(a: u8, b: u8) -> (bool, Ordering) {
			let (x, y) = (crate::sorted::holder(a), crate::sorted::holder(b));
			(x == y, x.0.cmp(&y.0))
		}
	}
}

/// A type named as a Lean type the output uses.
pub struct Int(pub u8);

/// An inherent `impl` outside its type's module, which `--start-from crate::cases` reaches.
/// Types with an order written by hand beside a derived `PartialEq`, outside `cases` so only
/// the calls `cases::short` makes reach their impls, each by one kind of call.
pub mod sorted {
	use std::cmp::Ordering;

	/// A newtype ordered in reverse by hand.
	macro_rules! down {
		($($name:ident),*) => {$(
			#[derive(Clone, Copy, PartialEq, Eq)]
			pub struct $name(pub u8);

			impl PartialOrd for $name {
				fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
					Some(self.cmp(other))
				}
			}

			impl Ord for $name {
				fn cmp(&self, other: &Self) -> Ordering {
					other.0.cmp(&self.0)
				}
			}
		)*};
	}

	down!(Gathered, Extended, Made, Low);

	/// A type deriving `PartialEq` over `Low`, which derives its own.
	#[derive(Clone, Copy, PartialEq)]
	pub struct Holder(pub Low);

	/// A `Holder` of `x`, whose signature reaches `Holder` before `Low`'s order is lowered.
	pub fn holder(x: u8) -> Holder {
		Holder(Low(x))
	}
}

mod elsewhere {
	impl super::cases::Cost {
		pub fn raw(self) -> u64 {
			self.0
		}
	}

	/// Twice `x`, which `cases::passed` reaches only by passing it, panicking on overflow.
	pub fn doubled(x: u16) -> u16 {
		x * 2
	}
}

/// An allocator other than `Global`, outside `refused` so the census skips its own body.
#[derive(Clone, Copy)]
pub struct Arena;

unsafe impl std::alloc::Allocator for Arena {
	fn allocate(&self, layout: std::alloc::Layout) -> Result<std::ptr::NonNull<[u8]>, std::alloc::AllocError> {
		std::alloc::Global.allocate(layout)
	}

	unsafe fn deallocate(&self, ptr: std::ptr::NonNull<u8>, layout: std::alloc::Layout) {
		unsafe { std::alloc::Global.deallocate(ptr, layout) }
	}
}

/// Outside the subset, each refused at its span.
pub mod refused {
	struct Guard<'a>(&'a u8);

	impl Drop for Guard<'_> {
		fn drop(&mut self) {
			let _ = *self.0 + 1;
		}
	}

	/// `unwrap_or` drops an unused default inside the standard library.
	pub fn drop_unused(a: u8, b: u8) -> u8 {
		*Some(Guard(&a)).unwrap_or(Guard(&b)).0
	}

	/// An `Arc<[T]>` of a `&[T]` clones each item, which a hand-written `Clone` may change.
	pub fn shared_fresh(v: &[crate::cases::cloning::Fresh]) -> std::sync::Arc<[crate::cases::cloning::Fresh]> {
		std::sync::Arc::from(v)
	}

	use super::Arena;
	use std::cell::Cell;
	use std::collections::BTreeSet;

	pub struct Loose(pub u8);

	impl PartialEq for Loose {
		fn eq(&self, _: &Self) -> bool {
			true
		}
	}

	#[derive(PartialEq)]
	pub struct Holder {
		pub loose: Loose,
	}

	pub fn holder_eq(a: &Holder, b: &Holder) -> bool {
		a == b
	}

	#[derive(PartialEq)]
	pub struct Reset(pub u8);

	impl Clone for Reset {
		fn clone(&self) -> Self {
			Reset(0)
		}
	}

	/// The iterator is made before the loop, so each pass's `any` resumes where the last
	/// stopped, which a list read again does not.
	pub fn any_in_loop(v: &[u8]) -> u8 {
		let mut it = v.iter();
		let mut n = 0;
		while n < 2 && it.any(|_| true) {
			n += 1;
		}
		n
	}

	/// Lean's `Except` has no `Ord`.
	pub fn result_key(s: &BTreeSet<Result<u8, u8>>, k: Result<u8, u8>) -> bool {
		s.contains(&k)
	}

	/// A derived `Ord` puts `Low` first by discriminant; Lean's would put `High` first.
	#[derive(PartialEq, Eq, PartialOrd, Ord)]
	pub enum Backwards {
		High = 2,
		Low = 1,
	}

	pub fn backwards_key(s: &BTreeSet<Backwards>, k: Backwards) -> bool {
		s.contains(&k)
	}

	pub trait Light {
		fn light(&self) -> u64;
	}

	impl<T: Copy + Into<u64>> Light for T {
		fn light(&self) -> u64 {
			(*self).into()
		}
	}

	pub fn light_of<L: Light>(l: &L) -> u64 {
		l.light()
	}

	/// The selected blanket impl would require translating `Into::into` through its bound.
	pub fn copy_light<T: Copy + Into<u64>>(t: &T) -> u64 {
		light_of(t)
	}

	pub fn has<K: Ord>(s: &BTreeSet<K>, k: &K) -> bool {
		s.contains(k)
	}

	/// `has` orders `Backwards` as Lean's derived `Ord` would not.
	pub fn has_backwards(s: &BTreeSet<Backwards>, k: &Backwards) -> bool {
		has(s, k)
	}

	/// `Option<T>: Ord` gives this function no `Ord T`, which Lean's `Ord (Option T)` needs.
	pub fn has_some<T>(s: &BTreeSet<Option<T>>, k: &Option<T>) -> bool
	where
		Option<T>: Ord,
	{
		has(s, k)
	}

	/// The same bound, at a lookup the model translates directly.
	pub fn contains_some<T>(s: &BTreeSet<Option<T>>, k: &Option<T>) -> bool
	where
		Option<T>: Ord,
	{
		s.contains(k)
	}

	/// The same bound, through another crate's trait with `Ord` above it.
	pub fn contains_ordered<T>(s: &BTreeSet<Option<T>>, k: &Option<T>) -> bool
	where
		Option<T>: fixture_dep::Ordered,
	{
		s.contains(k)
	}

	/// The mapper is a function pointer, whose panics the list cannot hold.
	pub fn mapped(mut it: std::iter::Map<std::slice::Iter<'_, u8>, fn(&u8) -> bool>) -> bool {
		it.any(|x| x)
	}

	/// The `..` comes from an `unwrap`, which may panic.
	pub fn whole(s: &[u8], o: Option<std::ops::RangeFull>) -> usize {
		s[o.unwrap()].len()
	}

	/// A list cannot hold an endless iterator.
	pub fn endless(mut it: std::iter::Repeat<u8>) -> bool {
		it.any(|x| x == 0)
	}

	#[derive(Clone)]
	pub struct Tree {
		pub children: Vec<Tree>,
	}

	pub fn grow(v: &mut Vec<Tree>, s: &[Tree]) {
		v.extend_from_slice(s)
	}

	/// An iterator written here whose `next` clones its `T`, which only `Skipped`'s
	/// `FromIterator` reads at a `T` that may not copy, and never calls it, so `next` translates.
	pub struct Twice<T> {
		pub item: T,
		pub left: u8,
	}

	impl<T: Clone> Iterator for Twice<T> {
		type Item = T;

		fn next(&mut self) -> Option<T> {
			self.left = self.left.checked_sub(1)?;
			Some(self.item.clone())
		}
	}

	pub struct Skipped;

	impl FromIterator<Reset> for Skipped {
		fn from_iter<I: IntoIterator<Item = Reset>>(_: I) -> Self {
			Skipped
		}
	}

	pub fn twice_skipped(r: Reset) -> Skipped {
		Twice { item: r, left: 2 }.collect()
	}

	/// `Option`'s `FromIterator` hands a lazy adaptor to `Skipped`'s, which never reads it.
	pub fn twice_optional(r: Reset) -> Option<Skipped> {
		Twice { item: Some(r), left: 2 }.collect()
	}

	pub fn twice_bytes(b: u8) -> Vec<u8> {
		Twice { item: b, left: 2 }.collect()
	}

	/// A checked sum over ranges a flat map makes, each 16 bits, which panics on the second
	/// item where the list makes up to 65,536 of them per source item first.
	pub fn flat_small_ranges(xs: &[u8]) -> u8 {
		xs.iter().flat_map(|_| 0u16..=u16::MAX).map(|_| 255u8).sum()
	}

	/// `take_while` over a wide range, which decides as a consumer steps it.
	pub fn range_while(n: u64) -> usize {
		(0..n).take_while(|x| *x < 3).count()
	}

	/// `enumerate` over a wide range, which counts as a consumer steps it.
	pub fn range_enumerated(n: u64) -> Option<(usize, u64)> {
		(0..n).enumerate().find(|(i, _)| *i > 2)
	}

	/// Two wide ranges chained.
	pub fn ranges_chained(n: u64) -> Option<u64> {
		(0..n).chain(0..n).find(|x| *x > 2)
	}

	/// A wide range collected, whose length Rust reserves first, failing before the first item.
	pub fn range_collected(n: u64) -> Vec<u64> {
		(0..n).map(|x| x + 1).collect()
	}

	/// A `Vec` extended by a wide range, whose length Rust reserves first.
	pub fn range_extended(mut v: Vec<u64>, n: u64) -> Vec<u64> {
		v.extend((0..n).rev());
		v
	}

	/// A panic over the run a flat map makes per wide-range index, where Lean would make the
	/// whole run first.
	pub fn range_runs(n: u64) -> Option<u8> {
		(0..n).flat_map(|_| [1u8, 0]).map(|x| 1 / x).next()
	}

	/// An array per wide-range index collected, whose total length Rust reserves first.
	pub fn range_arrays(n: u64) -> Vec<u64> {
		(0..n).flat_map(|i| [i, 0]).collect()
	}

	/// A wide range collected into a set, through a `Vec` Rust reserves first.
	pub fn range_set(n: u64) -> std::collections::BTreeSet<u64> {
		(0..n).map(|i| i + 1).collect()
	}

	/// A wide range per item, flattened.
	pub fn ranges_flattened(v: &[u64]) -> Option<u64> {
		v.iter().flat_map(|n| (0..*n).map(|x| x + 1)).find(|x| *x > 2)
	}

	/// An iterator whose own `fold`, which `count` calls, never calls `next`.
	pub struct Folded;

	impl Iterator for Folded {
		type Item = u8;

		fn next(&mut self) -> Option<u8> {
			None
		}

		fn fold<B, F: FnMut(B, u8) -> B>(self, init: B, _: F) -> B {
			init
		}
	}

	pub fn count_folded() -> usize {
		Folded.count()
	}

	pub enum Shade {
		Dark,
		Light,
	}

	/// An enum cast to its discriminant.
	pub fn shade_code(s: Shade) -> u8 {
		s as u8
	}

	/// An iterator stepped by its `next`, held in a field.
	pub struct Falls {
		pub it: std::iter::Chain<super::cases::adaptors::Fall, super::cases::adaptors::Fall>,
	}

	pub fn falls_any(f: Falls) -> bool {
		let mut it = f.it;
		it.any(|b| b == 3)
	}

	pub trait HasIter {
		type Iter;
	}

	pub struct Marker;

	impl HasIter for Marker {
		type Iter = std::iter::Chain<super::cases::adaptors::Fall, super::cases::adaptors::Fall>;
	}

	/// The same iterator, named in a field by an associated type.
	pub struct FallsVia {
		pub it: <Marker as HasIter>::Iter,
	}

	pub fn falls_via(f: FallsVia) -> bool {
		let mut it = f.it;
		it.any(|b| b == 3)
	}

	/// `Folded` mapped, whose own `fold` an adaptor's `try_fold` may call instead of `next`.
	pub fn map_folded() -> bool {
		Folded.map(|x| x + 1).any(|x| x == 2)
	}

	/// A scan filtered.
	pub fn scan_filtered(v: &[u8]) -> bool {
		super::cases::scans::running(v).filter(|t| *t > 3).any(|t| t == 9)
	}

	/// A scan by a closure that changes what it captures.
	pub fn scan_stateful(v: &[u8]) -> (bool, u8) {
		let mut seen = 0u8;
		let found = v
			.iter()
			.scan(0u8, |t, b| {
				seen ^= 1;
				*t ^= *b;
				Some(*t)
			})
			.any(|t| t == 9);
		(found, seen)
	}

	/// An integer summed from items of another type, by an impl written here.
	pub struct Reading(pub u8);

	impl std::iter::Sum<Reading> for u8 {
		fn sum<I: Iterator<Item = Reading>>(_: I) -> u8 {
			0
		}
	}

	pub struct Readings(pub u8);

	impl Iterator for Readings {
		type Item = Reading;

		fn next(&mut self) -> Option<Reading> {
			self.0 = self.0.checked_sub(1)?;
			Some(Reading(self.0))
		}
	}

	pub fn sum_readings(n: u8) -> u8 {
		Readings(n).sum()
	}

	pub struct Packet {
		pub name: String,
	}

	pub fn pass(x: &Packet) -> &Packet {
		x
	}

	pub fn interior(c: &Cell<u8>) -> u8 {
		c.get()
	}

	pub fn recursive(n: u8) -> u8 {
		if n == 0 { 0 } else { recursive(n - 1) }
	}

	/// Each of two functions calling the other, which neither translates without.
	pub fn ping(n: u8) -> u8 {
		if n == 0 { 0 } else { pong(n - 1) }
	}

	fn pong(n: u8) -> u8 {
		ping(n)
	}

	/// A caller of a refused function.
	pub fn calls_recursive(n: u8) -> u8 {
		recursive(n) + 1
	}

	pub fn reborrow(v: &mut [u8]) -> &mut u8 {
		&mut v[0]
	}

	/// A custom allocator's `Clone` may panic, so cloning its `Vec` is not a copy.
	pub fn arena_clone(v: &Vec<u8, Arena>) -> Vec<u8, Arena> {
		v.clone()
	}

	#[derive(PartialEq)]
	pub struct Left(pub u8);

	#[derive(PartialEq)]
	pub struct Right(pub u8);

	impl PartialEq<Right> for Left {
		fn eq(&self, other: &Right) -> bool {
			self.0 == other.0
		}
	}

	/// Lean's `=` cannot compare an `Array Left` with an `Array Right`.
	pub fn cross_eq(a: &Vec<Left>, b: &Vec<Right>) -> bool {
		a == b
	}

	/// A closure that changes what it holds, called directly.
	pub fn counted(a: u8, b: u8) -> u8 {
		let mut n = 0;
		let mut add = move |k: u8| {
			n += k;
			n
		};
		add(a);
		add(b)
	}

	/// A parameter that may change what it captures.
	pub fn each(v: &[u8], mut f: impl FnMut(u8)) {
		for &x in v {
			f(x);
		}
	}

	/// A parameter bounded by `Fn` that the function takes inside an `Option`, where a caller's
	/// closure arrives as what it captures.
	pub fn first_of(f: Option<impl Fn(u8) -> u8>, x: u8) -> u8 {
		match f {
			Some(f) => f(x),
			None => x,
		}
	}

	/// A closure that changes what it captures, passed where no model threads it.
	pub fn counts(v: &[u8]) -> usize {
		let mut n = 0;
		v.iter()
			.filter(|_| {
				n += 1;
				true
			})
			.count()
			+ n
	}

	/// `any` consumes what it reads, which the next `any` then skips.
	pub fn twice(v: &[u8]) -> bool {
		let mut it = v.iter();
		it.any(|&x| x == 0) && it.any(|&x| x == 1)
	}

	#[derive(PartialEq, Eq)]
	pub struct Odd(pub u8);

	impl PartialOrd for Odd {
		fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
			Some(self.cmp(other))
		}
	}

	impl Ord for Odd {
		fn cmp(&self, other: &Self) -> std::cmp::Ordering {
			other.0.cmp(&self.0)
		}
	}

	/// A `partial_cmp` that is not `Some(self.cmp(other))`, so `<` and a map's order differ.
	#[derive(PartialEq, Eq)]
	pub struct Skewed(pub u8);

	impl PartialOrd for Skewed {
		fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
			Some(other.cmp(self))
		}
	}

	impl Ord for Skewed {
		fn cmp(&self, other: &Self) -> std::cmp::Ordering {
			self.0.cmp(&other.0)
		}
	}

	pub fn skewed(s: &std::collections::BTreeSet<Skewed>, k: &Skewed) -> bool {
		s.contains(k)
	}

	pub fn odd(s: &std::collections::BTreeSet<Odd>, k: &Odd) -> bool {
		s.contains(k)
	}

	pub trait Source {
		type Out;
		fn pull(&self) -> Self::Out;
	}

	pub fn pull<S: Source<Out = u8>>(s: &S) -> u8 {
		s.pull()
	}

	pub fn numbered(v: &[u8]) -> Vec<(usize, u8)> {
		v.iter().map(|y| y + 1).enumerate().collect()
	}

	/// A parameter with no `Ord` bound, whose Lean type has no order to compare by.
	pub fn below<T: PartialOrd>(a: &T, b: &T) -> bool {
		a < b
	}

	pub fn oddest(a: Odd, b: Odd) -> Odd {
		a.max(b)
	}

	/// A `u128` method without a model.
	pub fn spread(a: u128) -> u32 {
		a.count_ones()
	}

	/// A closure writing through its `&mut` argument before returning a `&mut` into it, which
	/// its caller would write back before the lens.
	pub fn nested_mut(m: &mut std::collections::BTreeMap<u8, std::collections::BTreeMap<u8, u8>>, a: u8, b: u8) {
		let n = m.get_mut(&a).and_then(|n| {
			n.remove(&a);
			n.get_mut(&b)
		});
		if let Some(v) = n {
			*v = 0;
		}
	}

	/// A closure returning a bare `&mut`, which no model composes.
	pub fn field_mut(m: &mut std::collections::BTreeMap<u8, (u8, u8)>, a: u8) {
		if let Some(v) = m.get_mut(&a).map(|n| &mut n.0) {
			*v = 0;
		}
	}

	/// A type parameter's `Default`, which Lean's `Inhabited` need not match.
	pub fn fresh<T: Default>(m: &mut std::collections::BTreeMap<u8, T>, k: u8) {
		m.entry(k).or_default();
	}

	/// `?` converting its error through `From`.
	pub fn widened(m: &std::collections::BTreeMap<u8, u8>) -> Result<u8, u16> {
		Ok(*m.get(&0).ok_or(0u8)?)
	}

	/// A closure that writes through the `&mut` it is passed, where no model writes it back.
	pub fn map_mut(m: &mut std::collections::BTreeMap<u8, u8>, k: u8) -> bool {
		m.get_mut(&k).is_some_and(|v| {
			*v = 0;
			true
		})
	}

	/// A value holding a `&mut` from either of two `get_mut`s, whose lens differs by path.
	pub fn either_mut(m: &mut std::collections::BTreeMap<u8, u8>, c: bool) {
		let o = if c { m.get_mut(&0) } else { m.get_mut(&1) };
		if let Some(v) = o {
			*v = 0;
		}
	}

	/// A write through a `&mut` that replaces the lens a value holds.
	pub fn swap_lens(
		a: &mut std::collections::BTreeMap<u8, u8>,
		b: &mut std::collections::BTreeMap<u8, u8>,
	) {
		let mut slot = a.get_mut(&0);
		let _ = std::mem::replace(&mut slot, b.get_mut(&0));
		if let Some(v) = slot {
			*v = 1;
		}
	}

	/// An entry's handle passed to a function, which receives no lens with it.
	pub fn vacate(e: std::collections::btree_map::VacantEntry<'_, u8, u8>) {
		e.insert(0);
	}

	/// A `&mut` that no lens model makes.
	pub fn last_mut(v: &mut Vec<u8>) {
		if let Some(x) = v.last_mut() {
			*x = 0;
		}
	}

	/// Which items `take_while` keeps is decided as they are made, which may panic here.
	pub fn take_bumped(v: &[u8]) -> usize {
		v.iter().map(|b| b + 1).take_while(|b| *b > 1).count()
	}

	/// A closure that may panic over a flat map's lazy items, which makes each one's run at once.
	pub fn flat_then_bump(v: &[u8]) -> Vec<u8> {
		v.iter().map(|&b| b + 1).flat_map(|b| [b, b]).map(|c| c + 1).collect()
	}

	/// A range unbounded on one side, which has no model.
	pub fn range_from(m: &std::collections::BTreeMap<u8, u8>, a: u8) -> usize {
		m.range(a..).count()
	}

	/// A start bound that may panic, which Rust calls only once the map has held a key.
	pub struct Bumped(pub u8);

	impl std::ops::RangeBounds<u8> for Bumped {
		fn start_bound(&self) -> std::ops::Bound<&u8> {
			if self.0 + 1 > 3 {
				std::ops::Bound::Included(&self.0)
			} else {
				std::ops::Bound::Unbounded
			}
		}

		fn end_bound(&self) -> std::ops::Bound<&u8> {
			std::ops::Bound::Unbounded
		}
	}

	pub fn range_bumped(m: &std::collections::BTreeMap<u8, u8>, b: Bumped) -> usize {
		m.range(b).count()
	}

	/// A placeholder with options, which the `Formatter` holds.
	pub fn padded(x: u8) -> String {
		format!("{x:>4}")
	}

	/// One argument written twice, which the template names by its position.
	pub fn written_twice(x: u8) -> String {
		format!("{x}{x}")
	}

	/// `Debug`, which has no model.
	pub fn debugged(x: u8) -> String {
		format!("{x:?}")
	}

	/// A panic's message written by a translated `Display`, which could panic while panicking.
	pub fn panic_shown(x: u8) {
		panic!("count {}", crate::cases::formats::Count(x));
	}

	/// The `fmt::Arguments` `panic_passed` panics with, whose formatters the panic's trace cannot see.
	fn handed(a: core::fmt::Arguments<'_>) -> core::fmt::Arguments<'_> {
		a
	}

	/// A panic's message by `core`'s own `panic_fmt`, of arguments another call returns.
	pub fn panic_passed(x: u8) {
		core::panicking::panic_fmt(handed(format_args!("count {}", crate::cases::formats::Count(x))));
	}

	/// `panic!("{}", x)` of a translated `Display`, which writes `x` alone.
	pub fn panic_displayed(x: u8) {
		panic!("{}", crate::cases::formats::Count(x));
	}

	/// A field holding `fmt::Arguments`, which Lean holds as a function.
	pub struct Message<'a>(pub std::fmt::Arguments<'a>);

	pub fn message(m: Message<'_>) -> Message<'_> {
		m
	}

	/// A `Deref` written here, which `as_deref` would call.
	pub struct Boxed(pub u8);

	impl std::ops::Deref for Boxed {
		type Target = u8;

		fn deref(&self) -> &u8 {
			&self.0
		}
	}

	pub fn unboxed(o: Option<Boxed>) -> Option<u8> {
		o.as_deref().copied()
	}

	/// A type parameter's `Display`, which Rust selects for each type it is given.
	pub fn displayed<T: std::fmt::Display>(t: T) -> String {
		format!("{t}")
	}

	fn count_cloned<T: Clone>(it: std::iter::Cloned<std::slice::Iter<'_, T>>) -> usize {
		it.count()
	}

	/// Cloned items a generic callee declares lazy, since its `T` may clone with effects, and
	/// the caller's `u8` makes at once.
	pub fn cloned_through(v: &[u8]) -> usize {
		count_cloned(v.iter().cloned())
	}

	fn make_cloned<T: Clone>(v: &[T]) -> std::iter::Cloned<std::slice::Iter<'_, T>> {
		v.iter().cloned()
	}

	/// Cloned items a generic callee returns lazy, while the caller's `u8` would make them at once.
	pub fn cloned_back(v: &[u8]) -> Option<u8> {
		make_cloned(v).next()
	}

	/// A set passed where `PartialEq` is bound, whose Lean instance is a `DecidableEq`, which a
	/// set has none of.
	pub fn same_sets(a: &BTreeSet<u8>, b: &BTreeSet<u8>) -> bool {
		same(a, b)
	}

	fn same<T: PartialEq>(a: &T, b: &T) -> bool {
		a == b
	}

	/// Stepping a `RangeInclusive`, which keeps whether it is exhausted.
	pub fn step_inclusive() -> Option<u8> {
		(0..=3u8).next()
	}

	/// A range of characters, whose stepping skips the surrogates.
	pub fn char_range() -> Option<char> {
		('a'..'d').next()
	}

	/// A string pattern, where only a character's has a model.
	pub fn find_str(s: &str) -> Option<usize> {
		s.find("ab")
	}

	pub fn cut_inclusive(s: &str) -> &str {
		&s[0..=1]
	}

	pub fn get_range(v: &[u8]) -> Option<&[u8]> {
		v.get(0..1)
	}

	/// A lens paired with another value.
	pub fn zip_mut(m: &mut std::collections::BTreeMap<u8, u8>, k: u8) -> bool {
		m.get_mut(&k).zip(Some(k)).is_some()
	}

	/// `from_utf8_unchecked` of bytes the translation cannot show are UTF-8, refused at the
	/// call, each read from a type of its own, whose second variant makes each read a `match`
	/// as moq-net's is.
	#[expect(dead_code, reason = "no case makes the second variants")]
	pub mod unchecked {
		/// A variant whose fields any crate can set.
		pub enum Open {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		pub fn open(o: &Open) -> &str {
			match o {
				Open::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) },
				Open::Empty => "",
			}
		}

		enum Wide {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		fn wide_str(w: &Wide) -> usize {
			match w {
				Wide::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) }.len(),
				Wide::Empty => 0,
			}
		}

		/// A byte stored that is not ASCII.
		pub fn wide() -> usize {
			let mut buf = [0; 4];
			buf[0] = 0xc3;
			wide_str(&Wide::Inline { len: 1, buf })
		}

		enum Cut {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		fn cut_str(c: &Cut) -> usize {
			match c {
				Cut::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) }.len(),
				Cut::Empty => 0,
			}
		}

		/// A length set again after the bytes are written, which may cut a character.
		pub fn cut(s: &str) -> usize {
			let mut buf = [0; 4];
			let mut n = s.len();
			buf[..n].copy_from_slice(s.as_bytes());
			n -= 1;
			cut_str(&Cut::Inline { len: n as u8, buf })
		}

		enum Short {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		fn short_str(c: &Short) -> usize {
			match c {
				Short::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) }.len(),
				Short::Empty => 0,
			}
		}

		/// A length short of where the bytes end.
		pub fn short(s: &str) -> usize {
			let mut buf = [0; 4];
			buf[..s.len()].copy_from_slice(s.as_bytes());
			short_str(&Short::Inline { len: 1, buf })
		}

		enum Made {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		fn made_str(c: &Made) -> usize {
			match c {
				Made::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) }.len(),
				Made::Empty => 0,
			}
		}

		/// Bytes a call makes.
		pub fn made(b: [u8; 4]) -> usize {
			made_str(&Made::Inline { len: 4, buf: b })
		}

		pub struct Poked(Repr);

		enum Repr {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		impl Poked {
			pub fn new() -> Self {
				Poked(Repr::Inline { len: 0, buf: [0; 4] })
			}

			/// A byte written in place.
			pub fn poke(&mut self) {
				if let Repr::Inline { buf, .. } = &mut self.0 {
					buf[0] = 0xff;
				}
			}

			pub fn as_str(&self) -> &str {
				match &self.0 {
					Repr::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) },
					Repr::Empty => "",
				}
			}
		}

		enum Turned {
			Inline { len: u8, buf: [u8; 4] },
			Empty,
		}

		fn turned_str(c: &Turned) -> usize {
			match c {
				Turned::Inline { len, buf } => unsafe { std::str::from_utf8_unchecked(&buf[..*len as usize]) }.len(),
				Turned::Empty => 0,
			}
		}

		/// Bytes written through a `&mut` cast to a slice, which reverses a character's bytes.
		pub fn turned(s: &str) -> usize {
			let mut buf = [0; 4];
			buf[..s.len()].copy_from_slice(s.as_bytes());
			let t: &mut [u8] = &mut buf;
			t.reverse();
			turned_str(&Turned::Inline { len: s.len() as u8, buf })
		}

		/// Bytes that are no `str`'s.
		pub fn raw(b: &[u8]) -> &str {
			unsafe { std::str::from_utf8_unchecked(b) }
		}
	}

	/// A dependency's function, refused at its span in the dependency.
	pub fn elapsed(a: kio::clock::instant::Instant, b: kio::clock::instant::Instant) -> std::time::Duration {
		fixture_dep::Sub::sub(a, b)
	}

	/// A closure `Option::map` takes as an `FnOnce`, whose environment arrives by value, writing
	/// through the `&mut` it captures, which nothing would write back.
	pub fn map_into(o: Option<u8>, t: &mut u8) {
		o.map(|x| *t += x);
	}

	/// An entry's handle taken out of an `Option`, which holds no lens for it.
	pub fn fill(o: Option<std::collections::btree_map::VacantEntry<'_, u8, u8>>) {
		o.unwrap().insert(1);
	}

	fn items<T: Clone>(v: &[T]) -> impl Iterator<Item = T> + '_ {
		v.iter().cloned()
	}

	/// As `cloned_back`, through an `impl Iterator`.
	pub fn cloned_opaque(v: &[u8]) -> Vec<u8> {
		items(v).collect()
	}

	/// The items of `maker`'s closure, called here, which it makes lazy for a `T` that may clone
	/// with effects, and the caller's `u8` would make at once.
	pub fn made_items(v: &[u8]) -> Vec<u8> {
		let f = crate::cases::cloning::maker(v).unwrap();
		f().collect()
	}

	/// `maker`'s closure called by `bool::then`'s model rather than directly.
	pub fn made_then(v: &[u8], b: bool) -> Option<std::iter::Cloned<std::slice::Iter<'_, u8>>> {
		b.then(crate::cases::cloning::maker(v).unwrap())
	}
}

