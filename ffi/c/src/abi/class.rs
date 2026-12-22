//! What a synchronous call may do before it returns, which decides whether a binding may keep
//! what other threads wait on across it: Python its GIL, ART a runnable thread, Node its
//! JavaScript thread.

use super::{Abi, Back, Lent, Twin, Ty};
use crate::ir::{Collection, Function, Mutability, Receiver, Type};

#[cfg(test)]
mod test;

/// What a call may do, each class ruling out what the ones before it may do.
///
/// Why keeping the GIL, or another binding's like, across a call that is [`Self::bounded`]
/// cannot deadlock: a deadlock needs the call to wait on another thread that waits on the GIL.
///
/// - The Rust body, and each `Deref` on the way to it, is proven [`Function::no_block`]: its
///   MIR has no loop, no recursion, and no call but to bodies proven the same way and core's
///   intrinsics that only compute, so it ends in a bounded number of steps whoever holds the
///   GIL. It takes no lock, as std's reach the OS through a call the proof refuses, and runs
///   no drop but one proven so. It may touch a static: an atomic's operation is one step, and
///   with no loop to retry it in, no value another thread leaves there can make it wait.
/// - The glue checks each handle, which fails rather than waits on a conflicting borrow, and
///   spins only through another thread's few instructions inside the check itself. A value
///   that is not `Send` is refused here, as a use of it first drops what other threads
///   queued to its thread, by any `Drop`. So is one whose chain of lenders the caller makes.
/// - The glue converts by moving and copying, which takes as long as the value is large, as
///   the binding's own conversion does. Where it allocates, only the system's allocator and
///   the runtime's pools run, whose locks no thread holds across anything but allocating.
///   What would run a crate's code is refused: a `Clone`, a `Display`, the `Hash` or `Ord` of
///   a key, a `Drop`, a custom allocator, and anything the binding itself implements.
///
/// Python's glue calls the crate's API itself, in three steps, and its class is of the second,
/// which alone runs a crate's code: the checks of what it borrows and moves, each collection
/// built by its items' `Hash` or `Ord`, the call, and the `Clone` of each borrow it returns.
/// The first reads Python's arguments into Rust's own values and the third writes the result
/// as Python's. Both hold the GIL in every class, as Python's API asks, so neither may wait on
/// or run foreign Rust, and neither does:
///
/// - Each moves values field by field, and copies text, bytes and numbers. The first reads a
///   handle's address alone, checking nothing, and leaves a keyed collection the list of its
///   items. The third iterates what the call returned and makes each object's handle, which
///   allocates a node: that of a value that is not `Send` notes its thread, and drains nothing.
/// - What either drops is the glue's: a list, a string, or a handle refused halfway, whose free
///   may run a crate's `Drop` and so releases the GIL around it.
/// - The crate's global allocator serves their copies, as it did any class's conversions before.
///   A custom one that waits on the GIL is refused nowhere, so must not.
///
/// So the third class still counts those copies as allocating, though they are made outside the
/// call: a binding over the C ABI makes them inside it, and one rule serves both.
///
/// It says nothing of a borrow C holds between calls, whose check walks what lent it, as far
/// as the caller made that go: a binding keeps its lock only while each it passes is
/// [`direct`].
///
/// The MIR it reads is of the profile the export checks, release unless its cargo args pick
/// another, with every overflow asserted. A binding takes a class for proven only in a build
/// whose script finds that profile's, as the glue's `PROVEN` says; else a build may compile
/// code the proof never saw, under a `cfg` such as `debug_assertions`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum CallClass {
	/// It may run any code: a crate's, or what the binding implements.
	Open,
	/// It runs only std's, the glue's and proven code, but may wait or take any number of
	/// steps.
	Quiet,
	/// It waits on nothing a thread holds across foreign code, and allocates.
	Allocating,
	/// As [`Self::Allocating`], allocating nothing.
	Bounded,
}

impl CallClass {
	/// Whether it may keep what other threads wait on.
	pub fn bounded(self) -> bool {
		self >= Self::Allocating
	}
}

/// The Rust expression of whether the borrow of `lent` that a binding passes a twin in `name`,
/// of C type `c`, costs what an owned handle does to check, as `rt::Ref::is_direct` says.
pub fn direct(c: &Ty, lent: &Lent, name: &str) -> String {
	let raw = match lent {
		Lent::Str => ".bytes.raw",
		Lent::Bytes => ".raw",
		Lent::Object(_) | Lent::Value(_) => "",
	};
	match c {
		// A view borrows nothing C holds.
		Ty::View(_) => format!("({name}.is_view || {name}.value.loan{raw}.is_direct())"),
		// A mutable carrier is the `std_ref` alone.
		Ty::Ref(_) => format!("{name}.is_direct()"),
		_ => format!("{name}{raw}.is_direct()"),
	}
}

impl Abi<'_> {
	/// What a call of `function`, a method of `owner` if it has one, may do, made through
	/// `twin` if the binding calls that.
	pub fn call_class(&self, function: &Function, owner: Option<&Type>, twin: Option<&Twin>) -> CallClass {
		if function.future || !function.no_foreign_callback {
			return CallClass::Open;
		}
		let mut glue = Glue::new(self, twin.is_some());
		let receiver = match (function.receiver, owner) {
			(Some(_), Some(_)) if let Some(lent) = twin.and_then(|twin| twin.receiver.as_ref()) => glue.lent(lent),
			(Some(Receiver::Owned), Some(ty)) => glue.lift(ty, false),
			(Some(m), Some(ty)) => glue.borrow(ty, m == Receiver::Mut),
			_ => true,
		};
		let slots = function.slots().count();
		let quiet = receiver
			&& (function.params.iter().enumerate()).all(|(n, param)| {
				match twin.and_then(|twin| twin.params[n].as_ref()) {
					Some(lent) => {
						let viewed = self.rules >= 4 && self.api.call_view(function, n);
						glue.lent(lent) && (!viewed || glue.view(param.ty.base()))
					}
					None if param.interned => glue.allocates(),
					None => glue.param(&param.ty),
				}
			})
			&& (function.slots().enumerate()).all(|(n, (ty, lenders, _))| {
				match twin.and_then(|twin| twin.returns[n].as_ref()) {
					Some(back) => {
						let lenders = lenders.iter().filter(|arg| **arg != crate::ir::Arg::Static).count();
						glue.back(back, lenders)
					}
					// A `String` error may stand for another crate's, as its message.
					None => (n + 1 != slots || function.err != Some(Type::String)) && glue.lower(ty),
				}
			});
		glue.class(quiet, function.no_block)
	}

	/// What a call of `ty`'s `<T>_eq`, or with `hash` its `<T>_hash`, may do, as
	/// [`Self::call_class`] says of a function's, or for an object whose borrows a `std_ref`
	/// carries, of its `_ref` twin.
	pub fn trait_class(&self, ty: &Type, hash: bool) -> CallClass {
		let traits = match ty {
			Type::Object(i) => self.api.objects[*i].traits,
			Type::Record(i) => self.api.records[*i].traits,
			Type::Enum(i) => self.api.enums[*i].traits,
			_ => return CallClass::Open,
		};
		let proven = match hash {
			true => traits.leaf_hash,
			false => traits.leaf_eq,
		};
		let mut glue = Glue::new(self, false);
		let quiet = proven
			&& match ty {
				Type::Object(i) if self.refable(*i) => glue.lent(&Lent::Object(*i)),
				ty => glue.borrow(ty, false),
			};
		glue.class(quiet, true)
	}
}

/// What a call's glue does around its Rust, as it converts each value: whether each step runs
/// no foreign code, and of all of them, whether any allocates or may not end.
struct Glue<'a> {
	abi: &'a Abi<'a>,
	/// Whether it is a twin's, which copies a `Copy` value out of a borrow rather than clone it.
	twin: bool,
	allocates: bool,
	unbounded: bool,
	/// The records and enums converted so far, as `(is_enum, index)`.
	seen: Vec<(bool, usize, Way)>,
}

/// How a value crosses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
	/// Lifted, and moved into the call.
	In,
	/// Lifted, and lent to the call, so the glue drops it.
	Lent,
	/// Lowered.
	Out,
}

impl<'a> Glue<'a> {
	fn new(abi: &'a Abi<'a>, twin: bool) -> Self {
		Self {
			abi,
			twin,
			allocates: false,
			unbounded: false,
			seen: Vec::new(),
		}
	}

	fn class(&self, quiet: bool, no_block: bool) -> CallClass {
		match quiet && (!self.allocates || self.abi.api.system_allocator) {
			false => CallClass::Open,
			true if self.unbounded || !no_block => CallClass::Quiet,
			true if self.allocates => CallClass::Allocating,
			true => CallClass::Bounded,
		}
	}

	fn allocates(&mut self) -> bool {
		self.allocates = true;
		true
	}

	/// Borrow object `i`'s handle: of one that is not `Sync`, by its thread's id, which its
	/// first use there allocates.
	fn handle(&mut self, i: usize) -> bool {
		self.unbounded |= self.abi.chained[i];
		self.allocates |= !self.abi.api.objects[i].sync;
		!self.abi.affine[i] && !self.abi.held[i]
	}

	/// Hold what a twin takes as a `std_ref`, one that is [`direct`].
	fn lent(&mut self, lent: &Lent) -> bool {
		// What lent it may itself be a handle another lent, which its type does not show.
		self.unbounded |= self.abi.lends_chained;
		!self.abi.lends_affine
			&& match lent {
				Lent::Object(i) => self.handle(*i),
				Lent::Str | Lent::Bytes | Lent::Value(_) => true,
			}
	}

	/// Lift the value of `ty` a call views: text, bytes and a block in place.
	fn view(&mut self, ty: &Type) -> bool {
		matches!(ty, Type::Str | Type::Slice) || ty.block().is_some() || self.lift(ty, true)
	}

	/// Borrow a value of `ty`, a handle's or one lifted for the call, which `written` is lowered
	/// again after it.
	fn borrow(&mut self, ty: &Type, written: bool) -> bool {
		match ty {
			Type::Object(i) => self.handle(*i),
			ty => self.lift(ty, true) && (!written || self.lower(ty)),
		}
	}

	fn param(&mut self, ty: &Type) -> bool {
		match ty {
			Type::Option(inner) if matches!(**inner, Type::Ref(..)) => self.param(inner),
			// Text or bytes the binding hands over an owner of, which the glue then frees.
			Type::Ref(Mutability::Not, inner) if matches!(**inner, Type::Str | Type::Slice) => self.allocates(),
			Type::Ref(m, inner) => self.borrow(inner, *m == Mutability::Mut),
			ty => self.lift(ty, false),
		}
	}

	/// Lift a value of `ty`, which the glue drops once the call returns if `lent`.
	fn lift(&mut self, ty: &Type, lent: bool) -> bool {
		self.convert(
			ty,
			match lent {
				true => Way::Lent,
				false => Way::In,
			},
		)
	}

	fn lower(&mut self, ty: &Type) -> bool {
		self.convert(ty, Way::Out)
	}

	/// Return a borrow as a `std_ref` naming `lenders` of the call's arguments: one lender's
	/// own node, or a node of its own from the pool.
	fn back(&mut self, back: &Back, lenders: usize) -> bool {
		let objects = &self.abi.api.objects;
		let object = match back.lent {
			Lent::Object(i) => Some(&objects[i]),
			_ => None,
		};
		self.allocates |= back.m == Mutability::Mut || lenders > 1 || object.is_some_and(|o| !o.sync);
		object.is_none_or(|o| o.send)
	}

	fn convert(&mut self, ty: &Type, way: Way) -> bool {
		let api = self.abi.api;
		match ty {
			Type::Unit
			| Type::Bool
			| Type::Int(_)
			| Type::NonZero(_)
			| Type::U128
			| Type::I128
			| Type::NonZeroU128
			| Type::NonZeroI128
			| Type::F32
			| Type::F64
			| Type::Char
			| Type::Duration
			| Type::Array(_)
			| Type::SocketAddr(_)
			| Type::IpAddr(_)
			| Type::Range(_)
			| Type::Bound(_)
			| Type::Bounds(_) => true,
			Type::Str | Type::String | Type::Slice | Type::Vec | Type::Bytes | Type::Path | Type::PathBuf => {
				self.allocates()
			}
			Type::Option(inner) => self.convert(inner, way),
			Type::Box(inner) => self.allocates() && self.convert(inner, way),
			Type::Result(ok, err) => self.convert(ok, way) && self.convert(err, way),
			Type::Tuple(elements) => elements.iter().all(|ty| self.convert(ty, way)),
			Type::List(collection, inner) => {
				// Built from its items, one orders or hashes them, by a key's own impl.
				let keyed = match collection {
					Collection::BTreeMap
					| Collection::BTreeSet
					| Collection::HashMap
					| Collection::HashSet
					| Collection::JsonMap => true,
					Collection::BinaryHeap => ty.block().is_none(),
					_ => false,
				};
				(way == Way::Out || !keyed) && self.allocates() && self.convert(inner, way)
			}
			// A borrow no `std_ref` carries: a copy of what std owns, or a clone.
			Type::Ref(_, inner) if way == Way::Out => match &**inner {
				Type::Str | Type::Slice | Type::Path => self.allocates(),
				inner if inner.scalar() || (self.twin && api.auto_copy(inner)) => self.convert(inner, way),
				inner if inner.block().is_some() => self.allocates(),
				_ => false,
			},
			// Handed over or made, it is a node from the pool. One the glue drops runs its
			// `Drop`, which only a `Copy` one surely lacks.
			Type::Object(i) => {
				(way != Way::Lent || api.objects[*i].copy)
					&& self.allocates()
					&& !self.abi.affine[*i]
					&& !self.abi.held[*i]
			}
			Type::Arc(inner) => way != Way::Lent && self.convert(inner, way),
			Type::Record(i) => {
				self.met(false, *i, way) || (api.records[*i].fields.iter()).all(|field| self.convert(&field.ty, way))
			}
			Type::Enum(i) => {
				self.met(true, *i, way)
					|| (api.enums[*i].variants.iter().flat_map(|v| &v.fields)).all(|field| self.convert(&field.ty, way))
			}
			// What a binding implements, which it runs or frees, and what no value holds.
			Type::Ref(..)
			| Type::Waker
			| Type::Future
			| Type::PayloadFuture(_)
			| Type::ValueFuture(_)
			| Type::Payload
			| Type::Reader
			| Type::Jni(_)
			| Type::Js(_)
			| Type::Callback(..)
			| Type::Closure(_)
			| Type::Const(_) => false,
		}
	}

	/// Whether a record or enum is converted that way already, noting it.
	fn met(&mut self, is_enum: bool, i: usize, way: Way) -> bool {
		let key = (is_enum, i, way);
		let met = self.seen.contains(&key);
		if !met {
			self.seen.push(key);
		}
		met
	}
}
