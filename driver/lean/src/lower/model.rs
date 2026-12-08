//! Models of `std` calls that take closures or make iterators, and of the `Option`, slice,
//! integer, `Ord`, `Arc`, `BTreeMap`/`BTreeSet`, `VecDeque`, and `Duration` functions beside
//! them, and of the calls that make a lens.
//!
//! An iterator is the list of its items ([`Cx::iterator`]): pure, or each item the action
//! that makes it when a closure that may panic maps it, so a consumer meets a panic only at
//! the item Rust's laziness meets it at.

use super::*;

/// What a call's model reads of it.
pub(super) struct Call<'a, 'tcx> {
	pub callee: DefId,
	pub gargs: GenericArgsRef<'tcx>,
	pub args: &'a [rustc_span::Spanned<Operand<'tcx>>],
	pub destination: Place<'tcx>,
	pub span: Span,
	/// The block the call ends.
	pub block: BasicBlock,
}

/// A closure as a Lean function: its definition applied to what it captures, and whether
/// it runs in `Rust.M`.
pub(super) struct Lambda {
	pub(super) f: Ex,
	pub(super) monadic: bool,
	/// Whether it takes a `&mut`, so returns the value it wrote there after its result, or alone
	/// when the result is `()`.
	writes: bool,
	/// Whether its definition's own result is `()`, which a generic one is not.
	pub(super) unit: bool,
	/// What it captures, if it changes it: then `f` takes it first and returns it after its
	/// result, as [`Takes::State`] models thread it.
	state: Option<Ex>,
}

/// What a model takes a closure for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Takes {
	/// Values and shared references alone.
	Values,
	/// One `&mut` too, which the closure returns the value of after its result.
	Mut,
	/// A closure returning an `Option<&mut W>` into its `&mut` argument, as the steps between
	/// them, for `Option::and_then` to add to its argument's lens.
	Lens,
	/// Values, by a closure that may change what it captures, which the model threads from
	/// call to call and writes back to each place a `&mut` it captures borrows.
	State,
	/// Any `&mut`s, for a parameter bounded by `Fn`, whose caller writes each back.
	Fn,
}

impl Lambda {
	/// The function as one into `Rust.M`.
	fn action(&self) -> String {
		match self.monadic {
			true => self.f.paren(),
			false => format!("(pure ∘ {})", self.f.paren()),
		}
	}
}

/// An iterator's list, and whether its items are lazy, or the `Rust.Steps` of a wide integer
/// range, whose items are lazy too.
struct List {
	ex: Ex,
	deferred: bool,
	steps: bool,
}

impl List {
	/// The list as lazy items, lifting made ones, or the steps.
	fn lazy(&self) -> String {
		match self.deferred {
			true => self.ex.paren(),
			false => format!("(Rust.lazy {})", self.ex.paren()),
		}
	}

	/// The runtime's function `name` over lazy items of this shape: a list's, or the steps'.
	fn lazy_fn(&self, name: &str) -> String {
		match self.steps {
			true => format!("Rust.Steps.{name}"),
			false => format!("Rust.{name}"),
		}
	}

	fn cloned(&self, f: &str) -> Ex {
		compound(format!("{} {f} {}", self.lazy_fn("lazyMap"), self.lazy()), &[&self.ex])
	}

	/// Every item made, in order, as a consumer that reads each makes them.
	fn made(self) -> Ex {
		match self.deferred {
			true => bound(compound(
				format!("{} {}", self.lazy_fn("run"), self.ex.paren()),
				&[&self.ex],
			)),
			false => self.ex,
		}
	}
}

/// The element type of a `std` collection type.
fn element(ty: Ty<'_>) -> Ty<'_> {
	match ty.kind() {
		ty::Adt(_, args) => args.type_at(0),
		_ => ty,
	}
}

impl<'tcx> Fx<'_, 'tcx> {
	/// Lower `call` if a model here covers it: `false` if none does.
	pub(super) fn model(&mut self, key: &str, call: &Call<'_, 'tcx>, ops: &mut Vec<Op>) -> R<bool> {
		let tcx = self.cx.tcx;
		let span = call.span;
		// A std trait's method by the trait, whichever impl runs it.
		let trait_key = tcx
			.trait_of_assoc(call.callee)
			.filter(|t| self.cx.is_std(*t))
			.map(|t| format!("{}::{}", tcx.item_name(t), tcx.item_name(call.callee)));
		let key = match trait_key.as_deref() {
			Some(t)
				if ["Iterator::", "IntoIterator::", "Ord::", "PartialOrd::"]
					.iter()
					.any(|p| t.starts_with(p)) =>
			{
				t
			}
			_ => key,
		};
		// Bytes the crate's own code made from whole strings, by `utf8.rs`.
		if tcx.is_diagnostic_item(rustc_span::Symbol::intern("str_from_utf8_unchecked"), call.callee) {
			self.cx
				.utf8_established(self.did, self.body, &call.args[0].node, span)?;
			let b = self.operand(&call.args[0].node, span)?;
			let v = compound(format!("Rust.strOfUtf8 {}", b.paren()), &[&b]);
			self.assign(call.destination, v, span, ops)?;
			return Ok(true);
		}
		// `&a + b` on integers, which std forwards to `a + b`, overflow check and all.
		if let Some(op @ ("Add::add" | "Sub::sub" | "Mul::mul")) = trait_key.as_deref()
			&& let [a, b] = call.args
			&& let (ta, tb) = (a.node.ty(self.body, tcx), b.node.ty(self.body, tcx))
			&& ta.peel_refs().is_integral()
			&& ta.peel_refs() == tb.peel_refs()
			&& (ta.is_ref() || tb.is_ref())
		{
			// std checks it as the calling crate's build does, which is the package's alone.
			if !self.did.is_local() {
				return refuse(
					span,
					"`&a + b` in a dependency, whose overflow checks the translation cannot see, is not supported",
				);
			}
			let x = self.operand(&a.node, span)?;
			let y = self.operand(&b.node, span)?;
			let (x, y) = strip_lits(x, y);
			let sym = match op {
				"Add::add" => "+",
				"Sub::sub" => "-",
				_ => "*",
			};
			let value = if tcx.sess.overflow_checks() {
				bound(compound(format!("{} {sym}? {}", x.paren(), y.paren()), &[&x, &y]))
			} else {
				compound(format!("{} {sym} {}", x.paren(), y.paren()), &[&x, &y])
			};
			self.assign(call.destination, value, span, ops)?;
			return Ok(true);
		}
		let dest = call.destination.ty(self.body, tcx).ty;
		let value = match key {
			"Iterator::map" if self.cx.iter_item(dest).is_some() => {
				let it = self.iter_value(&call.args[0].node, span)?;
				let f = self.closure(&call.args[1].node, span)?;
				compound(format!("Rust.Iter.map {} {}", f.action(), it.paren()), &[&it, &f.f])
			}
			"Iterator::chain" if self.cx.iter_item(dest).is_some() => {
				let a = self.iter_value(&call.args[0].node, span)?;
				let b = self.iter_value(&call.args[1].node, span)?;
				compound(format!("Rust.Iter.chain {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			"Iterator::scan" => {
				if self.cx.iter_item(dest).is_none() {
					return refuse(span, format!("`{dest}` has no Lean model"));
				}
				let it = self.iter_value(&call.args[0].node, span)?;
				let init = self.operand(&call.args[1].node, span)?;
				let f = self.closure_in(&call.args[2].node, span, Some(ops), Takes::Mut)?;
				if !f.writes {
					return refuse(span, "`scan` of this closure is not supported");
				}
				let action = match f.monadic {
					true => f.f.paren(),
					false => format!("(fun s x => pure ({} s x))", f.f.text),
				};
				compound(
					format!("Rust.Iter.scan {} {action} {}", init.paren(), it.paren()),
					&[&it, &init, &f.f],
				)
			}
			"Iterator::any" if self.iter_place(call).is_some() => {
				let it = self.iter_mut(call)?;
				let f = self.closure(&call.args[1].node, span)?;
				bound(compound(
					format!("Rust.Iter.any {} {}", f.action(), it.paren()),
					&[&it, &f.f],
				))
			}
			"Iterator::map" | "Iterator::filter" | "Iterator::filter_map" => {
				let it = self.list(call, 0)?;
				let f = self.closure(&call.args[1].node, span)?;
				if f.monadic {
					self.no_runs(call)?;
				}
				let deferred = it.deferred || f.monadic;
				self.same_shape(call, deferred, it.steps)?;
				let (eager, lazy) = match key {
					"Iterator::map" => ("map", "lazyMap"),
					"Iterator::filter" => ("filter", "lazyFilter"),
					_ => ("filterMap", "lazyFilterMap"),
				};
				let text = match deferred {
					false => format!("{}.{eager} {}", it.ex.paren(), f.f.paren()),
					true => format!("{} {} {}", it.lazy_fn(lazy), f.action(), it.lazy()),
				};
				compound(text, &[&it.ex, &f.f])
			}
			"Iterator::flat_map" if self.cx.iter_item(dest).is_some() => {
				let it = self.iter_value(&call.args[0].node, span)?;
				// Made before the call, as Rust makes it, since the `fun` below cannot lift a bind.
				let f = self.closure_in(&call.args[1].node, span, Some(ops), Takes::Values)?;
				let inner = if self.cx.stepped(call.gargs.type_at(1)) {
					"ofSteps"
				} else if self.cx.iterator(call.gargs.type_at(1)).is_some_and(|(_, d)| d) {
					"ofLazy"
				} else {
					"ofList"
				};
				compound(
					format!(
						"Rust.Iter.flatMap (fun a' => Rust.Iter.{inner} <$> {} a') {}",
						f.action(),
						it.paren()
					),
					&[&it, &f.f],
				)
			}
			"Iterator::flat_map" | "Iterator::flatten" => {
				let it = self.list(call, 0)?;
				let (f, made) = match key {
					"Iterator::flat_map" => (Some(self.closure(&call.args[1].node, span)?), call.gargs.type_at(1)),
					_ => {
						let source = call.args[0].node.ty(self.body, tcx);
						let Some((item, _)) = self.cx.iterator(source) else {
							return refuse(span, format!("`{source}` has no Lean model"));
						};
						(None, item)
					}
				};
				let Some((items, inner)) = self.cx.iterable(made) else {
					return refuse(span, format!("iterating `{made}` is not supported"));
				};
				if self.cx.stepped(made) {
					return refuse(
						span,
						"flattening iterators over a wide integer range, one per item, is not supported",
					);
				}
				let monadic = f.as_ref().is_some_and(|f| f.monadic);
				// An item's lazy items would be made in the action that makes the item.
				if inner && (it.deferred || monadic) {
					return refuse(
						span,
						"flattening iterators whose items may panic, from items or a closure that may panic, is not supported",
					);
				}
				if monadic {
					self.no_runs(call)?;
				}
				self.same_shape(call, it.deferred || monadic || inner, it.steps)?;
				let into = match items {
					Items::Same => None,
					Items::Range(into) | Items::Collection(_, into) => Some(into),
				};
				let text = match (&f, into) {
					_ if it.deferred || monadic => {
						let f = f.as_ref().map_or("pure".into(), Lambda::action);
						format!(
							"{} {f} {} {}",
							it.lazy_fn("lazyFlatMap"),
							into.unwrap_or("id"),
							it.lazy()
						)
					}
					(None, None) => format!("{}.flatten", it.ex.paren()),
					(None, Some(into)) => format!("{}.flatMap {into}", it.ex.paren()),
					(Some(f), None) => format!("{}.flatMap {}", it.ex.paren(), f.f.paren()),
					(Some(f), Some(into)) => format!("{}.flatMap ({into} ∘ {})", it.ex.paren(), f.f.paren()),
				};
				match &f {
					Some(f) => compound(text, &[&it.ex, &f.f]),
					None => compound(text, &[&it.ex]),
				}
			}
			"Iterator::peekable" => {
				let it = self.list(call, 0)?;
				self.same_shape(call, it.deferred, it.steps)?;
				it.ex
			}
			"Peekable::peek" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let ty = place.ty(self.body, tcx).ty;
				let Some((_, deferred)) = self.cx.iterator(ty) else {
					return self.unmodeled(ty, span);
				};
				self.whole(ty, span)?;
				let f = match (self.cx.stepped(ty), deferred) {
					(true, _) => "Steps.lazyPeek",
					(false, true) => "lazyPeek",
					(false, false) => "listPeek",
				};
				self.mutate(f, deferred, call, ops)?;
				return Ok(true);
			}
			"Iterator::any" | "Iterator::all" if self.cx.stateful_closure(call.args[1].node.ty(self.body, tcx)) => {
				let it = self.list_mut(call)?;
				let op = &call.args[1].node;
				let f = self.closure_in(op, span, Some(ops), Takes::State)?;
				let state = f.state.clone().expect("a stateful closure");
				let name = if key == "Iterator::any" { "any" } else { "all" };
				let action = match f.monadic {
					true => f.f.paren(),
					false => format!("(fun s x => pure ({} s x))", f.f.text),
				};
				let (text, monadic) = match (it.deferred, f.monadic) {
					(false, false) => (
						format!("Rust.{name}State {} {} {}", f.f.paren(), state.paren(), it.ex.paren()),
						false,
					),
					(false, true) => (
						format!("Rust.{name}StateM {action} {} {}", state.paren(), it.ex.paren()),
						true,
					),
					(true, _) => {
						let lazy = if name == "any" { "lazyAnyState" } else { "lazyAllState" };
						(
							format!("{} {action} {} {}", it.lazy_fn(lazy), state.paren(), it.ex.paren()),
							true,
						)
					}
				};
				let env = self.cx.ty(op.ty(self.body, tcx), span)?;
				let r = self.var("r", format!("(Bool × {env})"), false);
				self.before(ops, None, monadic);
				ops.push(Op::Set {
					var: r,
					value: Ex {
						monadic,
						..compound(text, &[&it.ex, &f.f, &state])
					},
					bind: monadic,
				});
				let name = self.vars[r].name.clone();
				let mut after = atom(format!("{name}.2"));
				after.reads.insert(r);
				self.write_captures(op, after, span, ops)?;
				let mut result = atom(format!("{name}.1"));
				result.reads.insert(r);
				self.assign(call.destination, result, span, ops)?;
				return Ok(true);
			}
			"Iterator::any" | "Iterator::all" | "Iterator::find" | "Iterator::find_map" => {
				let it = self.list_mut(call)?;
				let f = self.closure(&call.args[1].node, span)?;
				let (eager, monadic, lazy) = match key {
					"Iterator::any" => ("any", "List.anyM", "lazyAny"),
					"Iterator::all" => ("all", "List.allM", "lazyAll"),
					"Iterator::find" => ("find?", "List.findM?", "lazyFind"),
					_ => ("findSome?", "List.findSomeM?", "lazyFindMap"),
				};
				let lazy = it.lazy_fn(lazy);
				match (it.deferred, f.monadic) {
					(false, false) => compound(format!("{}.{eager} {}", it.ex.paren(), f.f.paren()), &[&it.ex, &f.f]),
					(false, true) => bound(compound(
						format!("{monadic} {} {}", f.f.paren(), it.ex.paren()),
						&[&it.ex, &f.f],
					)),
					(true, _) => bound(compound(
						format!("{lazy} {} {}", f.action(), it.ex.paren()),
						&[&it.ex, &f.f],
					)),
				}
			}
			"Iterator::position" => {
				let it = self.list_mut(call)?;
				let f = self.closure(&call.args[1].node, span)?;
				match it.deferred || f.monadic {
					false => compound(
						format!("({}.findIdx? {}).map Nat.toUInt64", it.ex.paren(), f.f.paren()),
						&[&it.ex, &f.f],
					),
					true => bound(compound(
						format!("{} {} {}", it.lazy_fn("lazyPosition"), f.action(), it.lazy()),
						&[&it.ex, &f.f],
					)),
				}
			}
			"Iterator::next" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let ty = place.ty(self.body, tcx).ty;
				if self.cx.iterator(ty).is_some() {
					self.whole(ty, span)?;
				}
				if self.cx.iter_item(ty).is_some() {
					self.mutate("Iter.nextItem", true, call, ops)?;
					return Ok(true);
				}
				let (f, monadic) = match self.cx.iterator(ty) {
					Some(_) if self.cx.stepped(ty) => ("Steps.listNextM", true),
					Some((_, false)) => ("listNext", false),
					Some((_, true)) => ("listNextM", true),
					// An integer range; a `char` range's stepping skips the surrogates, which
					// `rangeNext` does not model.
					None if matches!(ty.kind(), ty::Adt(d, a) if self.cx.ops_range(d.did()) == Some("Range")
						&& a.type_at(0).is_integral()) =>
					{
						("rangeNext", false)
					}
					None => return self.unmodeled(ty, span),
				};
				self.mutate(f, monadic, call, ops)?;
				return Ok(true);
			}
			// The blanket impl for an iterator, a range, or a translated iterator, which is itself;
			// a collection's, which is the list of its items.
			"IntoIterator::into_iter" => {
				let op = &call.args[0].node;
				let from = op.ty(self.body, tcx);
				let into = call.destination.ty(self.body, tcx).ty;
				if tcx.erase_and_anonymize_regions(from) == tcx.erase_and_anonymize_regions(into) {
					self.operand(op, span)?
				} else {
					let it = self.iterated(op, span)?;
					self.same_shape(call, it.deferred, it.steps)?;
					it.ex
				}
			}
			"Iterator::rev" => {
				let it = self.list(call, 0)?;
				self.same_shape(call, it.deferred, it.steps)?;
				let text = match it.deferred {
					false => format!("{}.reverse", it.ex.paren()),
					true => format!("{} {}", it.lazy_fn("lazyRev"), it.ex.paren()),
				};
				compound(text, &[&it.ex])
			}
			"Iterator::take_while" => {
				self.whole(call.args[0].node.ty(self.body, tcx), span)?;
				let it = self.list(call, 0)?;
				if it.steps {
					return refuse(span, "`take_while` over a wide integer range is not supported");
				}
				let f = self.closure(&call.args[1].node, span)?;
				// Which items it keeps is decided as a consumer reaches them, which a list of items
				// made ahead cannot wait for when deciding may panic.
				if it.deferred || f.monadic {
					return refuse(
						span,
						"`take_while` where an item or the closure may panic is not supported",
					);
				}
				self.same_list(call, false)?;
				compound(format!("{}.takeWhile {}", it.ex.paren(), f.f.paren()), &[&it.ex, &f.f])
			}
			"Iterator::count" => match self.drain(call)? {
				Some(it) => bound(compound(
					format!("Rust.Iter.fold (fun n _ => pure (n + 1)) (0 : UInt64) {}", it.paren()),
					&[&it],
				)),
				None => {
					let it = self.consumed(call, false)?;
					// Counting makes every item, as Rust's `fold` does, and keeps none of a range's.
					if it.steps {
						bound(compound(
							format!(
								"Rust.Steps.lazyFold (fun n _ => pure (n + 1)) (0 : UInt64) {}",
								it.ex.paren()
							),
							&[&it.ex],
						))
					} else {
						let items = it.made();
						compound(format!("{}.length.toUInt64", items.paren()), &[&items])
					}
				}
			},
			"str::len" | "str::is_empty" | "str::as_bytes" => {
				let s = self.operand(&call.args[0].node, span)?;
				let text = match key {
					"str::len" => format!("Rust.strLen {}", s.paren()),
					"str::is_empty" => format!("{}.isEmpty", s.paren()),
					_ => format!("Rust.asBytes {}", s.paren()),
				};
				compound(text, &[&s])
			}
			"str::find" | "str::starts_with" => {
				let pat = call.gargs.type_at(0);
				let s = self.operand(&call.args[0].node, span)?;
				let p = self.operand(&call.args[1].node, span)?;
				let text = match (key, pat.kind()) {
					("str::find", ty::Char) => format!("Rust.strFind {} {}", s.paren(), p.paren()),
					("str::starts_with", ty::Char) => format!("{}.toList.head? == some {}", s.paren(), p.paren()),
					("str::starts_with", ty::Ref(_, t, _)) if t.is_str() => {
						format!("{}.isPrefixOf {}", p.paren(), s.paren())
					}
					_ => return refuse(span, format!("`{key}` of a `{pat}` pattern has no Lean model")),
				};
				compound(text, &[&s, &p])
			}
			"Index::index for str" => {
				let s = self.operand(&call.args[0].node, span)?;
				let range = call.gargs.type_at(1);
				let r = self.operand(&call.args[1].node, span)?;
				let ty::Adt(def, _) = range.kind() else {
					return refuse(span, format!("indexing a `str` by `{range}` is not supported"));
				};
				let text = match self.cx.ops_range(def.did()).unwrap_or_default() {
					"RangeTo" => format!("Rust.strSliceTo {} {}", s.paren(), r.paren()),
					"RangeFrom" => format!("Rust.strSliceFrom {} {}", s.paren(), r.paren()),
					"Range" => format!("Rust.strSlice {} {}.1 {}.2", s.paren(), r.paren(), r.paren()),
					"RangeFull" if !r.monadic => {
						self.assign(call.destination, s, span, ops)?;
						return Ok(true);
					}
					_ => return refuse(span, format!("indexing a `str` by `{range}` is not supported")),
				};
				bound(compound(text, &[&s, &r]))
			}
			"slice::get" => {
				let index = call.gargs.type_at(1);
				if !matches!(index.kind(), ty::Uint(ty::UintTy::Usize)) {
					return refuse(span, format!("`slice::get` by `{index}` is not supported"));
				}
				let s = self.operand(&call.args[0].node, span)?;
				let i = self.operand(&call.args[1].node, span)?;
				compound(format!("{}[{}.toNat]?", s.paren(), i.paren()), &[&s, &i])
			}
			"Iterator::copied" | "Iterator::cloned" => {
				let it = self.list(call, 0)?;
				if key.ends_with("cloned") {
					let source = call.gargs.type_at(0);
					let Some(item) = self.cx.item(source).and_then(|t| match *t.kind() {
						ty::Ref(_, elem, ty::Mutability::Not) => Some(elem),
						_ => None,
					}) else {
						return refuse(span, "cloned items must be shared references");
					};
					if let Some(f) = self.clone_fn(item, span)? {
						self.no_runs(call)?;
						self.same_shape(call, true, it.steps)?;
						self.assign(call.destination, it.cloned(&f), span, ops)?;
						return Ok(true);
					}
				}
				self.same_shape(call, it.deferred, it.steps)?;
				it.ex
			}
			"Iterator::chain" => {
				let a = self.list(call, 0)?;
				let b = self.iterated(&call.args[1].node, span)?;
				let deferred = a.deferred || b.deferred;
				self.same_shape(call, deferred, a.steps || b.steps)?;
				let lift = |l: &List| if deferred { l.lazy() } else { l.ex.paren() };
				let text = match (a.steps, b.steps) {
					(false, false) => format!("{} ++ {}", lift(&a), lift(&b)),
					(true, false) => format!("Rust.Steps.append {} {}", a.ex.paren(), b.lazy()),
					(false, true) => format!("Rust.Steps.prepend {} {}", a.lazy(), b.ex.paren()),
					(true, true) => {
						return refuse(span, "chaining two iterators over wide integer ranges is not supported");
					}
				};
				compound(text, &[&a.ex, &b.ex])
			}
			"Iterator::enumerate" => {
				let it = self.list(call, 0)?;
				if it.steps {
					return refuse(
						span,
						"enumerating an iterator over a wide integer range is not supported",
					);
				}
				if it.deferred {
					return refuse(span, "enumerating items that may panic is not supported");
				}
				self.same_list(call, false)?;
				compound(format!("Rust.enumerate {}", it.ex.paren()), &[&it.ex])
			}
			"Iterator::collect" => {
				let it = self.drained(call)?;
				let into = call.gargs.type_at(1);
				let ty::Adt(def, args) = into.kind() else {
					return refuse(span, format!("collecting into `{into}` is not supported"));
				};
				let set = match self.cx.std_name(def.did()).as_str() {
					"Vec" | "Arc" => {
						self.unreserved(call.args[0].node.ty(self.body, tcx), span)?;
						false
					}
					// It collects into a `Vec` first.
					"BTreeSet" => {
						self.unreserved(call.args[0].node.ty(self.body, tcx), span)?;
						self.ordered(args.type_at(0), span)?;
						true
					}
					_ => return refuse(span, format!("collecting into `{into}` is not supported")),
				};
				self.cx.ty(into, span)?;
				let items = it.made();
				match set {
					false => compound(format!("{}.toArray", items.paren()), &[&items]),
					true => compound(format!("Rust.BTreeSet.ofList {}", items.paren()), &[&items]),
				}
			}
			"Iterator::sum" => {
				let sum = call.gargs.type_at(1);
				// An integer's own `Sum`, of itself or references to it, which std writes.
				let item = self.cx.item(call.gargs.type_at(0));
				if !sum.is_integral() || item.is_none_or(|t| t.peel_refs() != sum) {
					return refuse(span, format!("summing into `{sum}` is not supported"));
				}
				// std checks it as the calling crate's build does, which is the package's alone.
				if !self.did.is_local() {
					return refuse(
						span,
						"`sum` in a dependency, whose overflow checks the translation cannot see, is not supported",
					);
				}
				let checked = tcx.sess.overflow_checks();
				let add = match checked {
					true => "(· +? ·)",
					false => "(fun a b => pure (a + b))",
				};
				match self.drain(call)? {
					Some(it) => bound(compound(
						format!("Rust.Iter.fold {add} (Rust.Scalar.ofInt 0) {}", it.paren()),
						&[&it],
					)),
					None => {
						let it = self.consumed(call, checked)?;
						match (it.deferred, checked) {
							(false, true) => bound(compound(format!("Rust.sum {}", it.ex.paren()), &[&it.ex])),
							(false, false) => compound(format!("Rust.sumWrapping {}", it.ex.paren()), &[&it.ex]),
							(true, _) => bound(compound(
								format!(
									"{} {add} (Rust.Scalar.ofInt 0) {}",
									it.lazy_fn("lazyFold"),
									it.ex.paren()
								),
								&[&it.ex],
							)),
						}
					}
				}
			}
			"Iterator::min_by_key" => {
				let f = self.closure(&call.args[1].node, span)?;
				self.ordered(call.gargs.type_at(1), span)?;
				match self.drain(call)? {
					Some(it) => bound(compound(
						format!("Rust.Iter.minByKey {} {}", f.action(), it.paren()),
						&[&it, &f.f],
					)),
					None => {
						let it = self.consumed(call, f.monadic)?;
						match it.deferred || f.monadic {
							false => compound(
								format!("Rust.minByKey {} {}", f.f.paren(), it.ex.paren()),
								&[&it.ex, &f.f],
							),
							true => bound(compound(
								format!("{} {} {}", it.lazy_fn("lazyMinByKey"), f.action(), it.lazy()),
								&[&it.ex, &f.f],
							)),
						}
					}
				}
			}
			"Iterator::min" => {
				let Some(item) = self.cx.item(call.gargs.type_at(0)) else {
					return refuse(span, "`min` of this iterator is not supported");
				};
				self.ordered(item, span)?;
				match self.drain(call)? {
					Some(it) => bound(compound(format!("Rust.Iter.minByKey pure {}", it.paren()), &[&it])),
					None => {
						let it = self.consumed(call, false)?;
						match it.deferred {
							false => compound(format!("Rust.minByKey id {}", it.ex.paren()), &[&it.ex]),
							true => bound(compound(
								format!("{} pure {}", it.lazy_fn("lazyMinByKey"), it.ex.paren()),
								&[&it.ex],
							)),
						}
					}
				}
			}
			"std::iter::once" | "core::iter::once" => {
				let x = self.operand(&call.args[0].node, span)?;
				self.same_list(call, false)?;
				atom_of(format!("[{}]", x.text), &[&x])
			}
			"RangeInclusive::new" => {
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				self.cx.ty(call.destination.ty(self.body, tcx).ty, span)?;
				atom_of(format!("({}, {}, false)", a.text, b.text), &[&a, &b])
			}
			// Out-of-order bounds panic once the collection has held an item, even one since
			// removed, which its model records.
			"BTreeMap::range" | "BTreeSet::range" => {
				let n = call.gargs.len();
				let (k, q, r) = (
					call.gargs.type_at(0),
					call.gargs.type_at(n - 2),
					call.gargs.type_at(n - 1),
				);
				let by = self.lookup(k, q, span)?;
				let bounds = match r.kind() {
					ty::Adt(def, _) => match self.cx.ops_range(def.did()) {
						Some("Range") => Some("Rust.Bound.range"),
						Some("RangeInclusive") => Some("Rust.Bound.rangeInclusive"),
						_ => None,
					},
					_ => None,
				};
				self.same_list(call, false)?;
				let m = self.operand(&call.args[0].node, span)?;
				let bounds = match bounds {
					Some(f) => {
						let x = self.operand(&call.args[1].node, span)?;
						compound(format!("{f} {}", x.paren()), &[&x])
					}
					None => self.range_bounds(call, key, r, span, ops)?,
				};
				let ns = key.split_once("::").expect("keys have a method").0;
				let f = match by {
					None => "range".into(),
					Some(by) => format!("rangeBy {by}"),
				};
				bound(compound(
					format!("Rust.{ns}.{f} {} {}", m.paren(), bounds.paren()),
					&[&m, &bounds],
				))
			}
			"Extend::extend for BTreeSet" | "Extend::extend for Vec" => {
				// Both impls for references delegate to `cloned`; the Vec's slice
				// specialization on `TrivialClone` copies directly.
				let item = call.gargs.type_at(1);
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let source = &call.args[1].node;
				self.through(source.ty(self.body, tcx), span, false)?;
				if key == "Extend::extend for Vec" {
					self.unreserved(source.ty(self.body, tcx), span)?;
				}
				let mut it = self.iterated(source, span)?;
				if let ty::Ref(_, t, _) = item.kind()
					&& element(call.gargs.type_at(0)) != item
					&& let Some(f) = self.clone_fn(*t, span)?
				{
					self.through(source.ty(self.body, tcx), span, true)?;
					if self.cx.runs(source.ty(self.body, tcx)) {
						return refuse(span, "cloning items made in runs may panic out of order");
					}
					it.ex = it.cloned(&f);
					it.deferred = true;
				}
				let cur = self.read_place(place, span)?;
				let new = match key {
					"Extend::extend for Vec" => {
						let items = it.made();
						compound(format!("{} ++ {}.toArray", cur.paren(), items.paren()), &[&cur, &items])
					}
					// Each item inserted as it is stepped, as Rust's are, rather than all made first.
					_ if it.steps => {
						self.ordered(element(call.gargs.type_at(0)), span)?;
						bound(compound(
							format!(
								"Rust.Steps.lazyFold (fun s k => pure (s.insert k).1) {} {}",
								cur.paren(),
								it.ex.paren()
							),
							&[&cur, &it.ex],
						))
					}
					_ => {
						self.ordered(element(call.gargs.type_at(0)), span)?;
						let items = it.made();
						compound(format!("{}.extend {}", cur.paren(), items.paren()), &[&cur, &items])
					}
				};
				self.assign(place, new, span, ops)?;
				return Ok(true);
			}
			"From::from for BTreeSet" if matches!(call.args[0].node.ty(self.body, tcx).kind(), ty::Array(..)) => {
				self.ordered(element(call.gargs.type_at(0)), span)?;
				let a = self.operand(&call.args[0].node, span)?;
				compound(format!("Rust.BTreeSet.ofList {}.toList", a.paren()), &[&a])
			}
			"slice::iter" => {
				let s = self.operand(&call.args[0].node, span)?;
				self.same_list(call, false)?;
				compound(format!("{}.toList", s.paren()), &[&s])
			}
			"slice::windows" => {
				let s = self.operand(&call.args[0].node, span)?;
				let n = self.operand(&call.args[1].node, span)?;
				self.same_list(call, false)?;
				bound(compound(format!("Rust.windows {} {}", s.paren(), n.paren()), &[&s, &n]))
			}
			"slice::first" => {
				let s = self.operand(&call.args[0].node, span)?;
				compound(format!("{}[0]?", s.paren()), &[&s])
			}
			"slice::last" => {
				let s = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.back?", s.paren()), &[&s])
			}
			"slice::contains" => {
				let t = call.gargs.type_at(0);
				if !self.cx.structural_eq(t) {
					return refuse(span, format!("`PartialEq` of `{t}` is not structural equality"));
				}
				let s = self.operand(&call.args[0].node, span)?;
				let x = self.operand(&call.args[1].node, span)?;
				compound(format!("{}.contains {}", s.paren(), x.paren()), &[&s, &x])
			}
			"Index::index for Vec" | "Index::index for slice" | "Index::index for array" => {
				let s = self.operand(&call.args[0].node, span)?;
				let s = match key {
					"Index::index for array" => compound(format!("{}.toArray", s.paren()), &[&s]),
					_ => s,
				};
				let range = call.gargs.type_at(1);
				let ty::Adt(def, _) = range.kind() else {
					return refuse(span, format!("indexing by `{range}` is not supported"));
				};
				let r = self.operand(&call.args[1].node, span)?;
				let text = match self.cx.ops_range(def.did()).unwrap_or_default() {
					"RangeTo" => format!("Rust.sliceTo {} {}", s.paren(), r.paren()),
					"RangeFrom" => format!("Rust.sliceFrom {} {}", s.paren(), r.paren()),
					"Range" => format!("Rust.slice {} {}.1 {}.2", s.paren(), r.paren(), r.paren()),
					"RangeFull" => {
						if r.monadic {
							return refuse(span, "a `..` index that may panic is not supported");
						}
						self.assign(call.destination, s, span, ops)?;
						return Ok(true);
					}
					_ => return refuse(span, format!("indexing by `{range}` is not supported")),
				};
				bound(compound(text, &[&s, &r]))
			}
			"Option::is_some_and" => {
				let o = self.operand(&call.args[0].node, span)?;
				let f = self.closure(&call.args[1].node, span)?;
				if f.monadic {
					bound(compound(
						format!("Rust.isSomeAndM {} {}", o.paren(), f.f.paren()),
						&[&o, &f.f],
					))
				} else {
					compound(format!("Option.any {} {}", f.f.paren(), o.paren()), &[&o, &f.f])
				}
			}
			"Option::map" => {
				let (o, f) = self.option_closure(call, Takes::Mut, ops)?;
				if f.writes {
					return self.through_lens(key, call, o, f, ops);
				}
				if f.monadic {
					bound(compound(
						format!("Rust.mapM {} {}", o.paren(), f.f.paren()),
						&[&o, &f.f],
					))
				} else {
					compound(format!("{}.map {}", o.paren(), f.f.paren()), &[&o, &f.f])
				}
			}
			"Option::and_then" | "Option::is_none_or" => {
				let takes = if key == "Option::and_then" {
					Takes::Mut
				} else {
					Takes::Values
				};
				let (o, f) = self.option_closure(call, takes, ops)?;
				if f.writes {
					return self.through_lens(key, call, o, f, ops);
				}
				let text = match (key, f.monadic) {
					("Option::and_then", false) => format!("{}.bind {}", o.paren(), f.f.paren()),
					("Option::and_then", true) => format!("Rust.bindM {} {}", o.paren(), f.f.paren()),
					(_, false) => format!("Option.all {} {}", f.f.paren(), o.paren()),
					(_, true) => format!("Rust.isNoneOrM {} {}", o.paren(), f.f.paren()),
				};
				let ex = compound(text, &[&o, &f.f]);
				if f.monadic { bound(ex) } else { ex }
			}
			"Option::filter" => {
				let o = self.operand(&call.args[0].node, span)?;
				let f = self.closure(&call.args[1].node, span)?;
				match f.monadic {
					true => bound(compound(
						format!("Rust.filterM {} {}", o.paren(), f.f.paren()),
						&[&o, &f.f],
					)),
					false => compound(format!("{}.filter {}", o.paren(), f.f.paren()), &[&o, &f.f]),
				}
			}
			"Option::zip" | "Option::flatten" if self.cx.holds_mut(call.destination.ty(self.body, tcx).ty) => {
				return refuse(
					span,
					"an `Option` holding a mutable reference through `zip` or `flatten` is not supported",
				);
			}
			"Option::zip" => {
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				compound(format!("Rust.zip {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			"Option::flatten" => {
				let o = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.join", o.paren()), &[&o])
			}
			"Option::map_or" => {
				// The default is an argument, so Rust makes it whatever the option holds.
				let o = self.operand(&call.args[0].node, span)?;
				let d = self.operand(&call.args[1].node, span)?;
				let f = self.closure(&call.args[2].node, span)?;
				let text = match f.monadic {
					true => format!("Rust.mapOrM {} {} {}", o.paren(), d.paren(), f.f.paren()),
					false => format!("{}.elim {} {}", o.paren(), d.paren(), f.f.paren()),
				};
				let ex = compound(text, &[&o, &d, &f.f]);
				if f.monadic { bound(ex) } else { ex }
			}
			// A closure of no arguments is its definition applied to what it captures: a thunk
			// makes it only on the branch that calls it.
			"Option::or_else" | "bool::then" => {
				let x = self.operand(&call.args[0].node, span)?;
				let f = self.thunk(&call.args[1].node, span, ops)?;
				let text = match (key, f.monadic) {
					("Option::or_else", false) => format!("{}.orElse (fun _ => {})", x.paren(), f.f.text),
					("Option::or_else", true) => format!("Rust.orElseM {} (fun _ => {})", x.paren(), f.f.text),
					(_, false) => format!("if {} then some {} else none", x.text, f.f.paren()),
					(_, true) => format!("Rust.thenM {} (fun _ => {})", x.paren(), f.f.text),
				};
				let ex = compound(text, &[&x, &f.f]);
				if f.monadic { bound(ex) } else { ex }
			}
			// What a `String` or `Vec` dereferences to, a `str` or slice, which Lean holds as the
			// same value.
			"Option::as_deref" => {
				let t = call.gargs.type_at(0);
				let identity =
					matches!(t.kind(), ty::Adt(d, _) if matches!(self.cx.std_name(d.did()).as_str(), "String" | "Vec"));
				if !identity {
					return refuse(span, format!("`Option::as_deref` of `{t}` is not supported"));
				}
				self.operand(&call.args[0].node, span)?
			}
			// A reference to what the option holds is that value, as `&T` is.
			"Option::as_ref" => {
				let t = call.gargs.type_at(0);
				// A `&mut`'s copy, which only a shared reference reads now.
				if self.cx.holds_mut(t) && !matches!(t.kind(), ty::Ref(_, inner, _) if !self.cx.holds_mut(*inner)) {
					return refuse(span, format!("borrowing `{t}` inside an `Option` is not supported"));
				}
				self.operand(&call.args[0].node, span)?
			}
			"Vec::is_empty" | "slice::is_empty" => {
				let v = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.isEmpty", v.paren()), &[&v])
			}
			// Each entry once, in ascending order, its value as the closure wrote it.
			"BTreeMap::retain" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let f = self.closure_in(&call.args[1].node, span, None, Takes::Mut)?;
				if !f.writes {
					return refuse(span, "`BTreeMap::retain` of this closure is not supported");
				}
				let cur = self.read_place(place, span)?;
				let m = if f.monadic { "M" } else { "" };
				let new = compound(
					format!("Rust.BTreeMap.retain{m} {} {}", cur.paren(), f.f.paren()),
					&[&cur, &f.f],
				);
				let new = if f.monadic { bound(new) } else { new };
				self.assign(place, new, span, ops)?;
				return Ok(true);
			}
			"Option::take" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let cur = self.read_place(place, span)?;
				let ty = self.cx.ty(call.destination.ty(self.body, tcx).ty, span)?;
				self.assign(call.destination, cur, span, ops)?;
				self.assign(place, atom(format!("(none : {ty})")), span, ops)?;
				return Ok(true);
			}
			"Vec::retain" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let f = self.closure(&call.args[1].node, span)?;
				let cur = self.read_place(place, span)?;
				// Each item once, in order, as Rust's `retain` calls its closure.
				let new = compound(
					format!(
						"{}.filter{} {}",
						cur.paren(),
						if f.monadic { "M" } else { "" },
						f.f.paren()
					),
					&[&cur, &f.f],
				);
				let new = if f.monadic { bound(new) } else { new };
				self.assign(place, new, span, ops)?;
				return Ok(true);
			}
			"Option::expect" | "Option::unwrap" => {
				let o = self.operand(&call.args[0].node, span)?;
				let msg = if key == "Option::unwrap" {
					atom(lean_string("called `Option::unwrap()` on a `None` value"))
				} else {
					self.operand(&call.args[1].node, span)?
				};
				bound(compound(
					format!("Rust.expect {} {}", o.paren(), msg.paren()),
					&[&o, &msg],
				))
			}
			"Option::unwrap_or" => {
				let o = self.operand(&call.args[0].node, span)?;
				let v = self.operand(&call.args[1].node, span)?;
				compound(format!("{}.getD {}", o.paren(), v.paren()), &[&o, &v])
			}
			"Option::ok_or" => {
				let o = self.operand(&call.args[0].node, span)?;
				let e = self.operand(&call.args[1].node, span)?;
				compound(format!("Rust.okOr {} {}", o.paren(), e.paren()), &[&o, &e])
			}
			"Option::unwrap_or_default" => {
				let o = self.operand(&call.args[0].node, span)?;
				let d = self.default_value(call.gargs.type_at(0), span)?;
				if d.monadic {
					bound(compound(
						format!("Rust.getDM {} (fun _ => do pure {})", o.paren(), d.text),
						&[&o, &d],
					))
				} else {
					compound(format!("{}.getD {}", o.paren(), d.paren()), &[&o, &d])
				}
			}
			"std::mem::replace" | "core::mem::replace" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let cur = self.read_place(place, span)?;
				let v = self.operand(&call.args[1].node, span)?;
				self.assign(call.destination, cur, span, ops)?;
				self.assign(place, v, span, ops)?;
				return Ok(true);
			}
			"std::mem::take" | "core::mem::take" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let cur = self.read_place(place, span)?;
				let d = self.default_value(call.gargs.type_at(0), span)?;
				self.assign(call.destination, cur, span, ops)?;
				self.assign(place, d, span, ops)?;
				return Ok(true);
			}
			"Option::copied" => self.operand(&call.args[0].node, span)?,
			"Result::ok" => {
				let r = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.toOption", r.paren()), &[&r])
			}
			// Between integers, failing with a `TryFromIntError`, which holds nothing.
			k if k.starts_with("TryFrom::try_from for ")
				&& call.args[0].node.ty(self.body, tcx).is_integral()
				&& matches!(call.destination.ty(self.body, tcx).ty.kind(),
					ty::Adt(_, a) if a.type_at(0).is_integral()
						&& matches!(a.type_at(1).kind(), ty::Adt(e, _) if self.cx.std_name(e.did()) == "TryFromIntError")) =>
			{
				let ty::Adt(_, a) = call.destination.ty(self.body, tcx).ty.kind() else {
					unreachable!("matched")
				};
				let to = self.cx.ty(a.type_at(0), span)?;
				let v = self.operand(&call.args[0].node, span)?;
				compound(format!("Rust.tryFrom {to} {}", v.paren()), &[&v])
			}
			"Option::cloned" => {
				let t = call.gargs.type_at(0);
				let value = self.operand(&call.args[0].node, span)?;
				match self.clone_fn(t, span)? {
					Some(f) => bound(compound(format!("Option.mapM {f} {}", value.paren()), &[&value])),
					None => value,
				}
			}
			"bool::then_some" => {
				let b = self.operand(&call.args[0].node, span)?;
				let v = self.operand(&call.args[1].node, span)?;
				// A bind in `v` runs whatever `b` is, as Rust evaluates `v` first, so it is an
				// argument rather than inside a branch, where Lean cannot lift it.
				let text = match v.monadic {
					true => format!("(if {} then some · else none) {}", b.text, v.paren()),
					false => format!("if {} then some {} else none", b.text, v.paren()),
				};
				compound(text, &[&b, &v])
			}
			"Ord::cmp" if call.gargs.type_at(0).is_integral() || call.gargs.type_at(0).is_bool() => {
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let (a, b) = strip_lits(a, b);
				compound(format!("compare {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			"Ord::min" | "Ord::max" if call.gargs.type_at(0).is_integral() => {
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let (a, b) = strip_lits(a, b);
				let f = if key == "Ord::min" { "min" } else { "max" };
				compound(format!("{f} {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			// A hand-written `cmp`, called itself; `min` and `max` as their defaults pick by it,
			// the second unless the first is less, or greater.
			"Ord::cmp" | "Ord::min" | "Ord::max" | "PartialOrd::lt" | "PartialOrd::le" | "PartialOrd::gt"
			| "PartialOrd::ge"
				if self.cx.hand_cmp(call.gargs.type_at(0)).is_some() =>
			{
				let (t, rhs) = (call.gargs.type_at(0), call.gargs.type_at(1.min(call.gargs.len() - 1)));
				if tcx.erase_and_anonymize_regions(t) != tcx.erase_and_anonymize_regions(rhs) {
					return refuse(span, format!("comparing `{t}` with `{rhs}` is not supported"));
				}
				let f = self.cx.hand_cmp(t).expect("the guard found it");
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let c = self.hand_compare(f, &a, &b, span)?;
				match key {
					"Ord::cmp" => c,
					"Ord::min" | "Ord::max" => {
						let (on_gt, other) = if key == "Ord::max" { (&a, &b) } else { (&b, &a) };
						compound(
							format!("if {} == .gt then {} else {}", c.paren(), on_gt.paren(), other.paren()),
							&[&c, &a, &b],
						)
					}
					_ => {
						let rel = match key {
							"PartialOrd::lt" => "== .lt",
							"PartialOrd::le" => "!= .gt",
							"PartialOrd::gt" => "== .gt",
							_ => "!= .lt",
						};
						compound(format!("{} {rel}", c.paren()), &[&c])
					}
				}
			}
			// On any other type whose order Lean derives alike.
			"Ord::cmp" | "Ord::min" | "Ord::max" => {
				self.ordered(call.gargs.type_at(0), span)?;
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let f = match key {
					"Ord::cmp" => "compare",
					"Ord::min" => "Rust.ordMin",
					_ => "Rust.ordMax",
				};
				compound(format!("{f} {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			"PartialOrd::lt" | "PartialOrd::le" | "PartialOrd::gt" | "PartialOrd::ge" => {
				let (t, rhs) = (call.gargs.type_at(0), call.gargs.type_at(1));
				if tcx.erase_and_anonymize_regions(t) != tcx.erase_and_anonymize_regions(rhs) {
					return refuse(span, format!("comparing `{t}` with `{rhs}` is not supported"));
				}
				self.ordered(t, span)?;
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let (a, b) = strip_lits(a, b);
				let rel = match key {
					"PartialOrd::lt" => "= .lt",
					"PartialOrd::le" => "≠ .gt",
					"PartialOrd::gt" => "= .gt",
					_ => "≠ .lt",
				};
				let prop = format!("compare {} {} {rel}", a.paren(), b.paren());
				let mut ex = compound(format!("decide ({prop})"), &[&a, &b]);
				ex.prop = Some(prop);
				ex
			}
			// On an integer: `Duration`'s have models of their own.
			k if (k.ends_with("::saturating_add") || k.ends_with("::saturating_sub"))
				&& call.args[0].node.ty(self.body, tcx).is_integral() =>
			{
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let (a, b) = strip_lits(a, b);
				let f = if k.ends_with("add") {
					"saturatingAdd"
				} else {
					"saturatingSub"
				};
				compound(format!("Rust.{f} {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			k if k.starts_with("From::from for ") => {
				let to = self
					.cx
					.tcx
					.fn_sig(call.callee)
					.instantiate(tcx, call.gargs)
					.skip_norm_wip();
				let to = to.skip_binder().output();
				let from = call.args[0].node.ty(self.body, tcx);
				let v = self.operand(&call.args[0].node, span)?;
				let to_lean = self.cx.ty(to, span)?;
				if from.is_bool() && to.is_integral() {
					compound(format!("if {} then (1 : {to_lean}) else 0", v.text), &[&v])
				} else if from.is_integral() && to.is_integral() {
					// `From` between integers only widens, so a cast is exact.
					compound(format!("Rust.cast {to_lean} {}", v.paren()), &[&v])
				} else {
					return Ok(false);
				}
			}
			"Arc::new" | "Deref::deref for Arc" => self.operand(&call.args[0].node, span)?,
			// An `Arc<str>` of a `&str` is the same Lean value, since an `Arc` is what it holds.
			// Others, such as an `Arc<[T]>` of a `&[T]`, clone each item, which may run user code.
			"From::from for Arc" | "Into::into for ?"
				if {
					let to = call.destination.ty(self.body, tcx).ty;
					let from = call.args[0].node.ty(self.body, tcx);
					matches!(to.kind(), ty::Adt(def, args) if self.cx.std_name(def.did()) == "Arc"
						&& args.type_at(0).is_str())
						&& matches!(from.kind(), ty::Ref(_, t, _) if t.is_str())
				} =>
			{
				self.operand(&call.args[0].node, span)?
			}
			"slice::copy_from_slice" => {
				let (Operand::Copy(dst) | Operand::Move(dst)) = call.args[0].node else {
					unreachable!("a lens is a local");
				};
				let dst = tcx.mk_place_deref(dst);
				let cur = self.read_place(dst, span)?;
				let src = self.operand(&call.args[1].node, span)?;
				let new = bound(compound(
					format!("Rust.copyFromSlice {} {}", cur.paren(), src.paren()),
					&[&cur, &src],
				));
				self.assign(dst, new, span, ops)?;
				atom("()".into())
			}
			"BTreeMap::new" | "BTreeSet::new" => {
				let ty = self.cx.ty(call.destination.ty(self.body, tcx).ty, span)?;
				let ns = if key.starts_with("BTreeMap") {
					"BTreeMap"
				} else {
					"BTreeSet"
				};
				atom(format!("(Rust.{ns}.empty : {ty})"))
			}
			"BTreeMap::get"
			| "BTreeMap::get_key_value"
			| "BTreeMap::contains_key"
			| "BTreeSet::contains"
			| "BTreeSet::get" => {
				let n = call.gargs.len();
				let (k, q) = (call.gargs.type_at(0), call.gargs.type_at(n - 1));
				let by = self.lookup(k, q, span)?;
				let m = self.operand(&call.args[0].node, span)?;
				let x = self.operand(&call.args[1].node, span)?;
				let f = match key {
					"BTreeMap::get" | "BTreeSet::get" => "get",
					"BTreeMap::get_key_value" => "getKeyValue",
					"BTreeMap::contains_key" => "containsKey",
					_ => "contains",
				};
				match by {
					None => compound(format!("{}.{f} {}", m.paren(), x.paren()), &[&m, &x]),
					Some(by) => {
						let ns = key.split_once("::").expect("keys have a method").0;
						compound(format!("Rust.{ns}.{f}By {by} {} {}", m.paren(), x.paren()), &[&m, &x])
					}
				}
			}
			"Index::index for BTreeMap" => {
				let ty::Adt(_, margs) = call.gargs.type_at(0).kind() else {
					return refuse(span, "indexing this map is not supported");
				};
				// `&Q`: only the lookup's own borrow comes off, since a key may be a reference too.
				let q = match call.gargs.type_at(1).kind() {
					ty::Ref(_, q, _) => *q,
					_ => call.gargs.type_at(1),
				};
				let by = self.lookup(margs.type_at(0), q, span)?;
				let m = self.operand(&call.args[0].node, span)?;
				let x = self.operand(&call.args[1].node, span)?;
				let f = match by {
					None => "index".to_string(),
					Some(by) => format!("indexBy {by}"),
				};
				bound(compound(
					format!("Rust.BTreeMap.{f} {} {}", m.paren(), x.paren()),
					&[&m, &x],
				))
			}
			"BTreeMap::insert"
			| "BTreeMap::remove"
			| "BTreeMap::pop_first"
			| "BTreeSet::insert"
			| "BTreeSet::remove"
			| "BTreeSet::pop_first" => {
				let (ns, method) = key.split_once("::").expect("keys have a method");
				let k = call.gargs.type_at(0);
				let f = match method {
					"insert" => {
						self.ordered(k, span)?;
						"insert".to_string()
					}
					"remove" => match self.lookup(k, call.gargs.type_at(call.gargs.len() - 1), span)? {
						None => "remove".to_string(),
						Some(by) => format!("removeBy {by}"),
					},
					_ => "popFirst".to_string(),
				};
				self.mutate(&format!("{ns}.{f}"), false, call, ops)?;
				return Ok(true);
			}
			"VecDeque::pop_front" => {
				self.mutate("VecDeque.popFront", false, call, ops)?;
				return Ok(true);
			}
			"VecDeque::new" => {
				let ty = self.cx.ty(call.destination.ty(self.body, tcx).ty, span)?;
				atom(format!("(Rust.VecDeque.empty : {ty})"))
			}
			"VecDeque::push_back" => {
				let place = self.mutable_arg(&call.args[0].node, span)?;
				let x = self.operand(&call.args[1].node, span)?;
				let cur = self.read_place(place, span)?;
				let new = compound(format!("{}.pushBack {}", cur.paren(), x.paren()), &[&cur, &x]);
				self.assign(place, new, span, ops)?;
				return Ok(true);
			}
			"VecDeque::is_empty" | "VecDeque::len" | "VecDeque::iter" => {
				let d = self.operand(&call.args[0].node, span)?;
				let text = match key {
					"VecDeque::is_empty" => format!("{}.items.isEmpty", d.paren()),
					"VecDeque::len" => format!("{}.items.length.toUInt64", d.paren()),
					_ => {
						self.same_list(call, false)?;
						format!("{}.items", d.paren())
					}
				};
				compound(text, &[&d])
			}
			"BTreeSet::first" => {
				let s = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.items.head?", s.paren()), &[&s])
			}
			"BTreeMap::keys"
			| "BTreeMap::values"
			| "BTreeMap::into_keys"
			| "BTreeMap::into_values"
			| "BTreeMap::iter"
			| "BTreeSet::iter" => {
				let m = self.operand(&call.args[0].node, span)?;
				self.same_list(call, false)?;
				let text = match key {
					"BTreeMap::keys" | "BTreeMap::into_keys" => format!("{}.entries.map (·.1)", m.paren()),
					"BTreeMap::values" | "BTreeMap::into_values" => format!("{}.entries.map (·.2)", m.paren()),
					"BTreeMap::iter" => format!("{}.entries", m.paren()),
					_ => format!("{}.items", m.paren()),
				};
				compound(text, &[&m])
			}
			k if unary_model(k).is_some() => {
				let n = self.operand(&call.args[0].node, span)?;
				let f = unary_model(k).expect("matched");
				compound(format!("{f} {}", n.paren()), &[&n])
			}
			k if duration_model(k).is_some() => {
				let a = self.operand(&call.args[0].node, span)?;
				let b = self.operand(&call.args[1].node, span)?;
				let f = duration_model(k).expect("matched");
				compound(format!("Rust.{f} {} {}", a.paren(), b.paren()), &[&a, &b])
			}
			"BTreeMap::len" | "BTreeSet::len" => {
				let m = self.operand(&call.args[0].node, span)?;
				compound(format!("{}.len", m.paren()), &[&m])
			}
			"BTreeMap::is_empty" | "BTreeSet::is_empty" => {
				let m = self.operand(&call.args[0].node, span)?;
				let field = if key.starts_with("BTreeMap") {
					"entries"
				} else {
					"items"
				};
				compound(format!("{}.{field}.isEmpty", m.paren()), &[&m])
			}
			_ => return Ok(false),
		};
		self.assign(call.destination, value, span, ops)?;
		Ok(true)
	}

	/// Lower `call` if it makes a lens, or a value holding one: `false` if no model does.
	/// `get_mut` and `entry` point at the value at a key of a map, and `get_or_insert_default`
	/// at what an `Option` holds; `expect` and `unwrap` take the `&mut` out of an `Option`.
	pub(super) fn lens_model(&mut self, key: &str, call: &Call<'_, 'tcx>, ops: &mut Vec<Op>) -> R<bool> {
		let tcx = self.cx.tcx;
		let span = call.span;
		let dest = call.destination;
		if !dest.projection.is_empty() {
			return Ok(false);
		}
		match key {
			"BTreeMap::get_mut" | "BTreeMap::entry" => {
				let k = call.gargs.type_at(0);
				// `get_mut` may look up by a borrowed form of the key, which the lens keeps.
				let (q, by) = match key {
					"BTreeMap::get_mut" => {
						let q = call.gargs.type_at(call.gargs.len() - 1);
						(q, self.lookup(k, q, span)?)
					}
					_ => {
						self.ordered(k, span)?;
						(k, None)
					}
				};
				let base = self.mutable_arg(&call.args[0].node, span)?;
				let lean_q = self.cx.ty(q, span)?;
				let x = self.operand(&call.args[1].node, span)?;
				let x = self.capture(x, lean_q.clone(), ops);
				let m = self.read_place(base, span)?;
				let get = match &by {
					None => format!("{}.get {}", m.paren(), x.paren()),
					Some(by) => format!("Rust.BTreeMap.getBy {by} {} {}", m.paren(), x.paren()),
				};
				let value = compound(get, &[&m, &x]);
				self.hold(
					dest.local,
					Lens {
						base,
						steps: vec![Proj::At(x, lean_q, by)],
					},
					span,
				)?;
				self.assign(dest, value, span, ops)?;
			}
			"Entry::or_default" | "Entry::or_insert" | "Entry::or_insert_with" | "VacantEntry::insert" => {
				let Some(lens) = self.carrier_arg(&call.args[0].node) else {
					return refuse(span, "this map entry is not supported");
				};
				let [Proj::At(k, _, None)] = lens.steps.as_slice() else {
					return refuse(span, "this map entry is not supported");
				};
				let k = k.clone();
				let m = self.read_place(lens.base, span)?;
				// The value an absent key gets, as a thunk, since Rust makes it only then.
				let (v, monadic) = match key {
					"Entry::or_default" => {
						let ty = dest.ty(self.body, tcx).ty.peel_refs();
						let d = self.default_value(ty, span)?;
						let m = d.monadic;
						(
							if m {
								compound(format!("do pure {}", d.text), &[&d])
							} else {
								d
							},
							m,
						)
					}
					"Entry::or_insert_with" => {
						let f = self.thunk(&call.args[1].node, span, ops)?;
						(f.f, f.monadic)
					}
					// Made whether the key is there or not, as Rust evaluates it first.
					_ => {
						let v = self.operand(&call.args[1].node, span)?;
						let ty = call.args[1].node.ty(self.body, tcx);
						(self.eager(v, ty, span, ops)?, false)
					}
				};
				let new = match (key, monadic) {
					("VacantEntry::insert", _) => compound(
						format!("{}.setAt {} {}", m.paren(), k.paren(), v.paren()),
						&[&m, &k, &v],
					),
					(_, true) => bound(compound(
						format!(
							"Rust.BTreeMap.orInsertWithM {} {} (fun _ => {})",
							m.paren(),
							k.paren(),
							v.text
						),
						&[&m, &k, &v],
					)),
					(_, false) => compound(
						format!("{}.orInsertWith {} (fun _ => {})", m.paren(), k.paren(), v.text),
						&[&m, &k, &v],
					),
				};
				self.assign(lens.base, new, span, ops)?;
				self.lenses.insert(dest.local, lens);
			}
			"Option::as_mut" => {
				let base = self.mutable_arg(&call.args[0].node, span)?;
				let o = self.read_place(base, span)?;
				self.hold(
					dest.local,
					Lens {
						base,
						steps: vec![Proj::Some],
					},
					span,
				)?;
				self.assign(dest, o, span, ops)?;
			}
			// A closure returning a `&mut` into what the option points at: its lens is the
			// option's, then the closure's steps, whose keys the closure returns after its value.
			"Option::and_then" if self.cx.holds_mut(dest.ty(self.body, tcx).ty) => {
				let Some(mut lens) = self.carrier_arg(&call.args[0].node) else {
					return refuse(span, "this mutable reference is not supported");
				};
				let ty::Closure(did, _) = *call.args[1].node.ty(self.body, tcx).kind() else {
					return refuse(
						span,
						"passing a function returning a mutable reference is not supported",
					);
				};
				let (o, f) = self.option_closure(call, Takes::Lens, ops)?;
				// A closure that failed has no steps, and its refusal fails this function too.
				let steps = self.cx.lens_closures.get(&did).cloned().unwrap_or_default();
				let n = 1 + steps.iter().filter(|p| matches!(p, Proj::At(..))).count();
				let text = match (n, f.monadic) {
					(1, false) => format!("{}.bind {}", o.paren(), f.f.paren()),
					(1, true) => format!("Rust.bindM {} {}", o.paren(), f.f.paren()),
					(_, false) => format!("({}.map {}).getD default", o.paren(), f.f.paren()),
					(_, true) => format!("Rust.lensM {} {}", o.paren(), f.f.paren()),
				};
				let value = compound(text, &[&o, &f.f]);
				if n == 1 {
					lens.steps.extend(steps);
					self.hold(dest.local, lens, span)?;
					let value = if f.monadic { bound(value) } else { value };
					self.assign(dest, value, span, ops)?;
					return Ok(true);
				}
				let mut tys = vec![self.cx.ty(dest.ty(self.body, tcx).ty, span)?];
				tys.extend(steps.iter().filter_map(|p| match p {
					Proj::At(_, ty, _) => Some(ty.clone()),
					_ => None,
				}));
				let r = self.var("r", format!("({})", tys.join(" × ")), false);
				self.before(ops, None, f.monadic);
				ops.push(Op::Set {
					var: r,
					value: Ex {
						monadic: f.monadic,
						..value
					},
					bind: f.monadic,
				});
				let name = self.vars[r].name.clone();
				let field = |i: usize| {
					let mut ex = atom(tuple_field(&name, i, n));
					ex.reads.insert(r);
					ex
				};
				let mut i = 0;
				lens.steps.extend(steps.into_iter().map(|p| match p {
					Proj::At(_, ty, by) => {
						i += 1;
						Proj::At(field(i), ty, by)
					}
					p => p,
				}));
				self.hold(dest.local, lens, span)?;
				self.assign(dest, field(0), span, ops)?;
			}
			"IndexMut::index_mut for array" => {
				let base = self.mutable_arg(&call.args[0].node, span)?;
				let ty::Array(elem, n) = *base.ty(self.body, tcx).ty.kind() else {
					return refuse(span, "indexing this array mutably is not supported");
				};
				let range = call.gargs.type_at(1);
				let unsupported = || refuse(span, format!("indexing an array mutably by `{range}` is not supported"));
				let ty::Adt(def, _) = range.kind() else {
					return unsupported();
				};
				let r = self.operand(&call.args[1].node, span)?;
				// A length parameter is a `usize` already; `len` gives it as a `Nat`.
				let n = match n.kind() {
					ty::ConstKind::Param(_) => self.cx.const_value(n, span)?,
					_ => self.cx.len(n, span)?,
				};
				let n = lit(n, "UInt64");
				let (b, e) = match self.cx.ops_range(def.did()).unwrap_or_default() {
					"RangeTo" => (lit("0".into(), "UInt64"), r),
					"RangeFrom" => (r, n),
					"Range" => (
						atom_of(format!("{}.1", r.paren()), &[&r]),
						atom_of(format!("{}.2", r.paren()), &[&r]),
					),
					_ => return unsupported(),
				};
				let usize = self.cx.ty(tcx.types.usize, span)?;
				let b = self.capture(b, usize.clone(), ops);
				let e = self.capture(e, usize, ops);
				let v = self.read_place(base, span)?;
				// The panic Rust's range index has, on the items as a slice.
				let check = bound(compound(
					format!("Rust.slice {}.toArray {} {}", v.paren(), b.paren(), e.paren()),
					&[&v, &b, &e],
				));
				let items = format!("(Array {})", self.cx.ty(elem, span)?);
				let checked = self.var("range", items, false);
				self.before(ops, Some(checked), true);
				push_set(ops, checked, check);
				self.written.insert(checked);
				self.lenses.insert(
					dest.local,
					Lens {
						base,
						steps: vec![Proj::Range(b, e)],
					},
				);
			}
			"Option::get_or_insert_default" => {
				let base = self.mutable_arg(&call.args[0].node, span)?;
				let ty = dest.ty(self.body, tcx).ty.peel_refs();
				let d = self.default_value(ty, span)?;
				let o = self.read_place(base, span)?;
				let new = if d.monadic {
					bound(compound(
						format!("Rust.getOrInsertWithM {} (fun _ => do pure {})", o.paren(), d.text),
						&[&o, &d],
					))
				} else {
					compound(format!("some ({}.getD {})", o.paren(), d.paren()), &[&o, &d])
				};
				self.assign(base, new, span, ops)?;
				self.lenses.insert(
					dest.local,
					Lens {
						base,
						steps: vec![Proj::Some],
					},
				);
			}
			"Option::expect" | "Option::unwrap" if matches!(self.mutable.get(&dest.local), Some(Mutable::Lens)) => {
				let Some(lens) = self.carrier_arg(&call.args[0].node) else {
					return refuse(span, "this mutable reference is not supported");
				};
				let o = self.operand(&call.args[0].node, span)?;
				let msg = if key == "Option::unwrap" {
					atom(lean_string("called `Option::unwrap()` on a `None` value"))
				} else {
					// Made whether the value is there or not, as Rust evaluates it first.
					let m = self.operand(&call.args[1].node, span)?;
					let ty = call.args[1].node.ty(self.body, tcx);
					self.eager(m, ty, span, ops)?
				};
				let cond = compound(format!("{}.isSome", o.paren()), &[&o, &msg]);
				self.before(ops, None, true);
				ops.push(Op::Check { cond, msg: msg.text });
				self.lenses.insert(dest.local, lens);
			}
			_ => return Ok(false),
		}
		Ok(true)
	}

	/// Lower a collection's method that changes it through `&mut self` as the runtime's `f`,
	/// which returns the new collection and the result, for the borrowed place and the
	/// destination, in `Rust.M` if `monadic`.
	fn mutate(&mut self, f: &str, monadic: bool, call: &Call<'_, 'tcx>, ops: &mut Vec<Op>) -> R<()> {
		let span = call.span;
		let place = self.mutable_arg(&call.args[0].node, span)?;
		let cur = self.read_place(place, span)?;
		let mut reads = vec![cur];
		for a in &call.args[1..] {
			reads.push(self.operand(&a.node, span)?);
		}
		let mut text = format!("Rust.{f}");
		for r in &reads {
			text += &format!(" {}", r.paren());
		}
		let refs: Vec<&Ex> = reads.iter().collect();
		let r = self.var("r", String::new(), false);
		self.before(ops, None, monadic);
		let value = compound(text, &refs);
		ops.push(Op::Set {
			var: r,
			value: Ex { monadic, ..value },
			bind: monadic,
		});
		for (i, target) in [place, call.destination].into_iter().enumerate() {
			let mut ex = atom(tuple_field(&self.vars[r].name, i, 2));
			ex.reads.insert(r);
			let (var, update) = self.write(target, ex, span)?;
			self.before(ops, Some(var), false);
			push_set(ops, var, update);
			self.written.insert(var);
		}
		Ok(())
	}

	/// `Option::map` or `and_then` of `f`, which writes through the `&mut` the option holds, as
	/// that `&mut`'s lens: `f` returns the value it wrote after its result, which is written back
	/// at the lens if the option held one.
	fn through_lens(&mut self, key: &str, call: &Call<'_, 'tcx>, o: Ex, f: Lambda, ops: &mut Vec<Op>) -> R<bool> {
		let span = call.span;
		let Some(lens) = self.carrier_arg(&call.args[0].node) else {
			return refuse(span, "this mutable reference is not supported");
		};
		let value = match f.monadic {
			true => compound(format!("Rust.mapM {} {}", o.paren(), f.f.paren()), &[&o, &f.f]),
			false => compound(format!("{}.map {}", o.paren(), f.f.paren()), &[&o, &f.f]),
		};
		// What `f` returns: its result unless `()`, then the value it wrote.
		let tcx = self.cx.tcx;
		let pointee = |ty: Ty<'tcx>| match ty.kind() {
			ty::Adt(_, args) => args.type_at(0).peel_refs(),
			_ => ty,
		};
		let wrote = self.cx.ty(pointee(call.args[0].node.ty(self.body, tcx)), span)?;
		let dest = call.destination.ty(self.body, tcx).ty;
		let ty = match (key, f.unit) {
			(_, true) => format!("Option {wrote}"),
			("Option::map", false) => format!("Option ({} × {wrote})", self.cx.ty(pointee(dest), span)?),
			_ => format!("Option ({} × {wrote})", self.cx.ty(dest, span)?),
		};
		let r = self.var("r", ty, false);
		self.before(ops, None, f.monadic);
		ops.push(Op::Set {
			var: r,
			value: Ex {
				monadic: f.monadic,
				..value
			},
			bind: f.monadic,
		});
		let name = self.vars[r].name.clone();
		let (result, wrote) = match (key, f.unit) {
			("Option::map", true) => (format!("{name}.map (fun _ => ())"), format!("{name}.get!")),
			("Option::map", false) => (format!("{name}.map Prod.fst"), format!("{name}.get!.2")),
			(_, false) => (format!("{name}.bind Prod.fst"), format!("{name}.get!.2")),
			_ => unreachable!("`and_then`'s closure returns an `Option`"),
		};
		let mut wrote = atom(wrote);
		wrote.reads.insert(r);
		let (b, mut projs, _) = self.resolve(lens.base, span, true)?;
		projs.extend(lens.steps);
		let update = self.update_at(b, projs, wrote);
		let base = var_ex(&self.vars, b);
		let mut guarded = compound(
			format!("if {name}.isSome then {} else {}", update.text, base.text),
			&[&update, &base],
		);
		guarded.reads.insert(r);
		self.before(ops, Some(b), false);
		push_set(ops, b, guarded);
		self.written.insert(b);
		let mut result = compound(result, &[]);
		result.reads.insert(r);
		self.assign(call.destination, result, span, ops)?;
		Ok(true)
	}

	/// How a lookup of a `K` key by a `Q` compares: as a lookup by the same key does, when `Q`
	/// is `K` or `str` for a `String`, or by the borrowed form `K`'s hand-written `Borrow<Q>`
	/// lends, whose Lean function this returns.
	fn lookup(&mut self, k: Ty<'tcx>, q: Ty<'tcx>, span: Span) -> R<Option<String>> {
		if self.same_key(k, q) {
			self.ordered(k, span)?;
			return Ok(None);
		}
		let unsupported = || refuse(span, format!("looking up `{k}` by `{q}` is not supported"));
		let ty::Adt(def, _) = k.kind() else {
			return unsupported();
		};
		let Some(borrow) = self.cx.custom_borrow(def.did(), q) else {
			return unsupported();
		};
		// Rust requires the borrowed form to order as the key does, and the map orders by it.
		self.ordered(k, span)?;
		self.ordered(q, span)?;
		self.implementation(borrow, span)?;
		let name = self.cx.fn_name(borrow);
		Ok(Some(match self.cx.shapes.get(&borrow).is_none_or(|s| s.monadic) {
			true => format!("(fun k => Rust.compared ({name} k))"),
			false => name,
		}))
	}

	/// Whether a lookup of a `K` key by a `Q` finds what a lookup by the same key does: `Q` is
	/// `K`, or `str` for a `String`.
	fn same_key(&self, k: Ty<'tcx>, q: Ty<'tcx>) -> bool {
		let tcx = self.cx.tcx;
		tcx.erase_and_anonymize_regions(k) == tcx.erase_and_anonymize_regions(q) || (self.cx.string(k) && q.is_str())
	}

	/// The bounds of `range`'s argument, of type `r`, by a `RangeBounds` impl written in a
	/// translated crate: its `start_bound` and `end_bound`, which Rust calls only once the
	/// collection has held an item, so each must not panic, as the model calls both first.
	fn range_bounds(&mut self, call: &Call<'_, 'tcx>, key: &str, r: Ty<'tcx>, span: Span, ops: &mut Vec<Op>) -> R<Ex> {
		let tcx = self.cx.tcx;
		let unsupported = || refuse(span, format!("`{key}` by `{r}` is not supported"));
		// `R: RangeBounds<T>`, from the callee's own bounds.
		let r_index = call.gargs.len() - 1;
		let Some(tr) = self
			.cx
			.param_bounds(call.callee, r_index as u32)
			.into_iter()
			.find(|t| tcx.item_name(*t).as_str() == "RangeBounds")
		else {
			return unsupported();
		};
		let args = tcx.mk_args(&[r.into(), call.gargs[r_index - 1]]);
		let mut parts = Vec::new();
		// Made once, before the call, as Rust makes its argument, and read by both.
		let mut x = self.operand(&call.args[1].node, span)?;
		if x.monadic || !x.atom || x.text.starts_with('(') {
			let lean = self.cx.ty(r, span)?;
			let v = self.var("range", lean, false);
			self.before(ops, Some(v), x.monadic);
			push_set(ops, v, x);
			self.written.insert(v);
			x = var_ex(&self.vars, v);
		}
		for name in ["start_bound", "end_bound"] {
			let Some(method) = tcx
				.associated_items(tr)
				.filter_by_name_unhygienic(rustc_span::Symbol::intern(name))
				.next()
			else {
				return unsupported();
			};
			let Some((did, gargs)) = resolve_local(tcx, self.env, method.def_id, args) else {
				return unsupported();
			};
			self.implementation(did, span)?;
			if self.cx.shapes.get(&did).is_none_or(|s| s.monadic || s.failed) {
				return refuse(
					span,
					format!(
						"`{key}` by `{r}`, whose `{name}` may panic, is not supported, since Rust calls it only once the collection has held an item"
					),
				);
			}
			let f = self.callee_text(did, gargs, span)?;
			parts.push(format!("{f} {}", x.paren()));
		}
		Ok(atom_of(format!("({})", parts.join(", ")), &[&x]))
	}

	/// Refuse a key type whose `Ord` the translation's `Ord` may not match.
	fn ordered(&self, ty: Ty<'tcx>, span: Span) -> R<()> {
		if !self.cx.structural_ord(ty) {
			return refuse(span, format!("`Ord` of `{ty}` may not match a Lean order"));
		}
		// A parameter's Lean instance comes from its own `Ord` bound.
		let ord = self.cx.tcx.get_diagnostic_item(rustc_span::sym::Ord);
		let unbound = ty.walk().filter_map(|a| a.as_type()).find(
			|t| matches!(t.kind(), ty::Param(p) if !ord.is_some_and(|o| self.cx.param_bounds(self.did, p.index).contains(&o))),
		);
		match unbound {
			Some(t) => refuse(span, format!("ordering `{t}` needs an `Ord` bound on it")),
			None => Ok(()),
		}
	}

	/// An `Option` method's receiver and closure, each made here, in Rust's order, so that only
	/// the closure's own body decides whether the call binds.
	fn option_closure(&mut self, call: &Call<'_, 'tcx>, takes: Takes, ops: &mut Vec<Op>) -> R<(Ex, Lambda)> {
		let arg = &call.args[0].node;
		let o = self.operand(arg, call.span)?;
		let o = self.eager(o, arg.ty(self.body, self.cx.tcx), call.span, ops)?;
		let f = self.closure_in(&call.args[1].node, call.span, Some(ops), takes)?;
		Ok((o, f))
	}

	/// The closure operand `op` as a Lean function, or a function item passed in its place.
	fn closure(&mut self, op: &Operand<'tcx>, span: Span) -> R<Lambda> {
		self.closure_in(op, span, None, Takes::Values)
	}

	/// The closure operand `op` of no arguments as a thunk's body. What it captures is made
	/// here, before the call, as Rust makes it, so a bind in it never sits in the branch or
	/// `fun` that calls it, where Lean cannot lift it.
	fn thunk(&mut self, op: &Operand<'tcx>, span: Span, ops: &mut Vec<Op>) -> R<Lambda> {
		self.closure_in(op, span, Some(ops), Takes::Values)
	}

	pub(super) fn closure_in(
		&mut self,
		op: &Operand<'tcx>,
		span: Span,
		ops: Option<&mut Vec<Op>>,
		takes: Takes,
	) -> R<Lambda> {
		let tcx = self.cx.tcx;
		let ty = op.ty(self.body, tcx);
		// A parameter bounded by `Fn` may take a shared reference to a closure or function, which
		// is the value it borrows.
		let ty = match *ty.kind() {
			ty::Ref(_, inner, ty::Mutability::Not) if takes == Takes::Fn => inner,
			_ => ty,
		};
		if let ty::FnDef(f, args) = *ty.kind() {
			return self.fn_value(f, args.skip_binder(), span, takes);
		}
		let ty::Closure(did, cargs) = *ty.kind() else {
			return refuse(
				span,
				format!("passing `{ty}` where a closure is taken is not supported"),
			);
		};
		self.cx.ty(ty, span)?;
		self.closure_laziness(did, cargs, span)?;
		let stateful = self.cx.stateful.contains(&did);
		if stateful && takes != Takes::State {
			return refuse(span, "a closure that changes what it captures is not supported");
		}
		let sig = cargs.as_closure().sig().skip_binder();
		// A `&mut` argument, which the closure's definition returns the value of after its result,
		// as a function's: only a model that writes it back takes one. Behind a shared reference,
		// a `&mut` is only read.
		let mut writes = 0;
		for input in sig.inputs()[0].tuple_fields() {
			match input.kind() {
				ty::Ref(_, inner, ty::Mutability::Mut) if !self.cx.holds_mut(*inner) => writes += 1,
				_ if self.mut_by_value(input) => {
					return refuse(
						span,
						"a closure taking a value that holds a mutable reference is not supported",
					);
				}
				_ => {}
			}
		}
		if writes > 0 && (matches!(takes, Takes::Values | Takes::State) || (writes > 1 && takes != Takes::Fn)) {
			return refuse(span, "a closure taking a mutable reference is not supported");
		}
		if self.cx.holds_mut(sig.output()) && takes != Takes::Lens {
			return refuse(span, "a closure returning a mutable reference is not supported");
		}
		let env = self.operand(op, span)?;
		let env = match ops {
			Some(ops) => self.eager(env, ty, span, ops)?,
			None => env,
		};
		let monadic = self.cx.shapes.get(&did).is_none_or(|s| s.monadic || s.failed);
		let mut text = self.closure_name(did, cargs, span)?;
		if stateful {
			return Ok(Lambda {
				f: atom(format!("({text})")),
				monadic,
				writes: false,
				unit: false,
				state: Some(env),
			});
		}
		text += &format!(" {}", env.paren());
		Ok(Lambda {
			f: atom_of(format!("({text})"), &[&env]),
			monadic,
			writes: writes > 0,
			unit: sig.output().is_unit(),
			state: None,
		})
	}

	/// The Lean name of closure `did`'s definition, with its function's generic arguments, which
	/// Lean cannot infer from what it captures.
	pub(super) fn closure_name(&mut self, did: DefId, cargs: GenericArgsRef<'tcx>, span: Span) -> R<String> {
		let mut text = self.cx.fn_name(did);
		for (param, arg) in all_params(self.cx.tcx, did)
			.iter()
			.zip(cargs.as_closure().parent_args())
		{
			if self.cx.fn_param(did, param) {
				continue;
			}
			let value = match (&param.kind, arg.as_type(), arg.as_const()) {
				(ty::GenericParamDefKind::Type { .. }, Some(t), _) => self.cx.ty(t, span)?,
				(ty::GenericParamDefKind::Const { .. }, _, Some(c)) => self.cx.const_value(c, span)?,
				_ => continue,
			};
			text += &format!(" ({} := {value})", self.cx.param(did.krate, param.name));
		}
		text += &self.clone_args(did, cargs, span)?;
		Ok(text)
	}

	/// Write each `&mut` that the closure `op` captures back from `state`, what it captures after
	/// its last call: to the place the `&mut` borrows, which the closure's own value names.
	fn write_captures(&mut self, op: &Operand<'tcx>, state: Ex, span: Span, ops: &mut Vec<Op>) -> R<()> {
		let tcx = self.cx.tcx;
		let ty::Closure(_, cargs) = *op.ty(self.body, tcx).kind() else {
			return refuse(span, "this closure is not supported");
		};
		let n = cargs.as_closure().upvar_tys().len();
		if !cargs
			.as_closure()
			.upvar_tys()
			.iter()
			.any(|u| matches!(u.kind(), ty::Ref(_, _, ty::Mutability::Mut)))
		{
			return Ok(());
		}
		let made = match op {
			Operand::Move(p) | Operand::Copy(p) if p.projection.is_empty() => {
				let local = self.copies.get(&p.local).copied().unwrap_or(p.local);
				self.body
					.basic_blocks
					.iter()
					.flat_map(|bb| &bb.statements)
					.find_map(|s| match &s.kind {
						StatementKind::Assign(a) if a.0.local == local && a.0.projection.is_empty() => match &a.1 {
							Rvalue::Aggregate(kind, ops) if matches!(**kind, AggregateKind::Closure(..)) => {
								Some(ops.clone())
							}
							_ => None,
						},
						_ => None,
					})
			}
			_ => None,
		};
		let Some(captures) = made else {
			return refuse(
				span,
				"a closure capturing a mutable reference made elsewhere is not supported",
			);
		};
		for (i, capture) in captures.iter().enumerate() {
			if !matches!(capture.ty(self.body, tcx).kind(), ty::Ref(_, _, ty::Mutability::Mut)) {
				continue;
			}
			let place = self.mutable_arg(capture, span)?;
			let mut value = atom_of(tuple_field(&state.paren(), i, n), &[&state]);
			value.atom = true;
			self.assign(place, value, span, ops)?;
		}
		Ok(())
	}

	/// Whether `ty` holds a `&mut` other than behind a shared reference, which a copy of it
	/// would have to write through.
	fn mut_by_value(&self, ty: Ty<'tcx>) -> bool {
		let mut walk = ty.walk();
		while let Some(arg) = walk.next() {
			let Some(t) = arg.as_type() else { continue };
			match t.kind() {
				ty::Ref(_, _, ty::Mutability::Not) => walk.skip_current_subtree(),
				ty::Ref(_, _, ty::Mutability::Mut) => return true,
				ty::Closure(..) => {
					walk.skip_current_subtree();
					if self.cx.holds_mut(t) {
						return true;
					}
				}
				// A map's entry, which is a `&mut` itself.
				ty::Adt(_, args) if self.cx.holds_mut(t) && !args.types().any(|a| self.cx.holds_mut(a)) => {
					return true;
				}
				_ => {}
			}
		}
		false
	}

	/// Function item `f` passed as a value, as a Lean function: a translated function, a
	/// constructor, or a `std` function a model applies alike.
	fn fn_value(&mut self, f: DefId, args: GenericArgsRef<'tcx>, span: Span, takes: Takes) -> R<Lambda> {
		let tcx = self.cx.tcx;
		let sig = tcx.instantiate_bound_regions_with_erased(tcx.fn_sig(f).instantiate(tcx, args).skip_norm_wip());
		if self.cx.is_clone_method(f) && tcx.trait_of_assoc(f).is_some() {
			let clone = self.clone_fn(args.type_at(0), span)?;
			return Ok(Lambda {
				monadic: clone.is_some(),
				f: atom(clone.unwrap_or_else(|| "id".into())),
				writes: false,
				unit: false,
				state: None,
			});
		}
		// A translated function's definition returns what it wrote through each `&mut` after its
		// result, as a parameter bounded by `Fn` returns it.
		let lone_mut =
			|t: &Ty<'tcx>| matches!(t.kind(), ty::Ref(_, inner, ty::Mutability::Mut) if !self.cx.holds_mut(*inner));
		// Its own type takes each `&mut` as one, rather than as a type parameter made one here.
		let own = |callee: DefId| tcx.fn_sig(callee).instantiate_identity().skip_norm_wip().skip_binder();
		let written = takes == Takes::Fn
			&& resolve_local(tcx, self.env, f, args).is_some_and(|(callee, _)| {
				sig.inputs().iter().zip(own(callee).inputs()).all(|(t, d)| {
					(lone_mut(t) && matches!(d.kind(), ty::Ref(_, _, ty::Mutability::Mut))) || !self.cx.holds_mut(*t)
				})
			});
		if !written && sig.inputs().iter().any(|t| self.cx.holds_mut(*t)) {
			// `Option::take` and `mem::take`, which leave `None` or the `Default` behind.
			let key = self.cx.std_key(f);
			let left = match (takes, sig.inputs(), key.as_str()) {
				(Takes::Mut, [t], "Option::take") => {
					let ty = self.cx.ty(t.peel_refs(), span)?;
					atom(format!("(none : {ty})"))
				}
				(Takes::Mut, [t], "std::mem::take" | "core::mem::take") => self.default_value(t.peel_refs(), span)?,
				_ => return refuse(span, "passing a function taking a mutable reference is not supported"),
			};
			let (text, monadic) = match left.monadic {
				true => (format!("(fun x => do pure (x, {}))", left.text), true),
				false => (format!("(fun x => (x, {}))", left.text), false),
			};
			return Ok(Lambda {
				f: atom(text),
				monadic,
				writes: true,
				unit: false,
				state: None,
			});
		}
		// What it returns, refused if it has no model, and queued if it is translated.
		self.cx.ty(sig.output(), span)?;
		if let DefKind::Ctor(of, rustc_hir::def::CtorKind::Fn) = tcx.def_kind(f) {
			let variant = tcx.parent(f);
			let adt = match of {
				rustc_hir::def::CtorOf::Struct => variant,
				rustc_hir::def::CtorOf::Variant => tcx.parent(variant),
			};
			let name = tcx.item_name(variant);
			let ctor = match (self.cx.translated(adt), self.cx.std_name(adt).as_str(), name.as_str()) {
				(true, _, _) if tcx.adt_def(adt).is_struct() => format!("{}.mk", self.cx.adt_name(adt)),
				(true, _, name) => format!("{}.{}", self.cx.adt_name(adt), structure::ident(name)),
				(false, "Option", "Some") => "some".into(),
				(false, "Result", "Ok") => "Except.ok".into(),
				(false, "Result", "Err") => "Except.error".into(),
				(false, "Bound", name) if self.cx.ops_bound(adt) => format!("Rust.Bound.{}", name.to_lowercase()),
				_ => {
					return refuse(
						span,
						format!("passing `{}` as a function has no Lean model", tcx.def_path_str(f)),
					);
				}
			};
			return Ok(Lambda {
				f: atom(ctor),
				monadic: false,
				writes: false,
				unit: false,
				state: None,
			});
		}
		if let Some((callee, gargs)) = resolve_local(tcx, self.env, f, args) {
			let text = self.callee_text(callee, gargs, span)?;
			return Ok(Lambda {
				f: atom(format!("({text})")),
				monadic: self.cx.shapes.get(&callee).is_none_or(|s| s.monadic || s.failed),
				writes: false,
				// As its definition's type has it, which a generic result keeps.
				unit: own(callee).output().is_unit(),
				state: None,
			});
		}
		let did = ty::Instance::try_resolve(tcx, self.env, f, args)
			.ok()
			.flatten()
			.map_or(f, |i| i.def_id());
		let key = self.cx.std_key(did);
		match unary_model(&key).or_else(|| passed_model(&key)) {
			Some(model) => Ok(Lambda {
				f: atom(model.into()),
				monadic: false,
				writes: false,
				unit: false,
				state: None,
			}),
			None => refuse(
				span,
				format!("passing `{}` as a function has no Lean model", tcx.def_path_str(f)),
			),
		}
	}

	/// Argument `i` of `call`, an iterator taken by value: a list, or an integer range, which
	/// becomes the list of its items.
	fn list(&mut self, call: &Call<'_, 'tcx>, i: usize) -> R<List> {
		let op = &call.args[i].node;
		let ty = op.ty(self.body, self.cx.tcx);
		match self.cx.iterable(ty) {
			Some((items @ (Items::Same | Items::Range(_)), deferred)) => {
				let v = self.operand(op, call.span)?;
				let steps = self.cx.stepped(ty);
				Ok(List {
					ex: items_of(items, steps, v),
					deferred: deferred || steps,
					steps,
				})
			}
			_ => self.unmodeled(ty, call.span),
		}
	}

	/// Refuse iterator type `ty` where a model takes a list: why it has no model there.
	fn unmodeled<T>(&self, ty: Ty<'tcx>, span: Span) -> R<T> {
		let tcx = self.cx.tcx;
		let ty = ty.peel_refs();
		if self.cx.iter_item(ty).is_some() {
			return refuse(
				span,
				format!("`{ty}`, stepped by its `next`, is unsupported by this operation"),
			);
		}
		if let Some((next, _)) = super::own_next(tcx, self.env, ty)
			&& let Some(other) = super::beside_next(tcx, next)
		{
			return refuse(
				span,
				format!("an iterator whose impl writes `{other}` beside `next` is not supported"),
			);
		}
		refuse(span, format!("`{ty}` has no Lean model"))
	}

	/// The iterator a consumer that reads every item takes as its first argument: a list, or
	/// an iterator written in a translated crate, whose `next` makes them.
	fn drained(&mut self, call: &Call<'_, 'tcx>) -> R<List> {
		match self.drain(call)? {
			Some(it) => Ok(List {
				ex: bound(compound(format!("Rust.Iter.items {}", it.paren()), &[&it])),
				deferred: false,
				steps: false,
			}),
			None => self.consumed(call, false),
		}
	}

	/// The list of the iterator a consumer that reads every item takes as its first argument,
	/// where the consumer `panics` partway if it may.
	fn consumed(&mut self, call: &Call<'_, 'tcx>, panics: bool) -> R<List> {
		self.through(call.args[0].node.ty(self.body, self.cx.tcx), call.span, panics)?;
		self.list(call, 0)
	}

	/// A stepped iterator a consumer reads to exhaustion.
	fn drain(&mut self, call: &Call<'_, 'tcx>) -> R<Option<Ex>> {
		let tcx = self.cx.tcx;
		let op = &call.args[0].node;
		if self.cx.iter_item(op.ty(self.body, tcx)).is_some() {
			return self.operand(op, call.span).map(Some);
		}
		let Some((next, _)) = super::drained_next(tcx, self.env, call.callee, call.gargs) else {
			return Ok(None);
		};
		// The consumer reaches `next` through `fold`, `size_hint`, and the like, so it calls
		// only `next` where the impl writes nothing else.
		if let Some(other) = super::beside_next(tcx, next) {
			return refuse(
				call.span,
				format!("an iterator whose impl writes `{other}` beside `next` is not supported"),
			);
		}
		self.iter_value(op, call.span).map(Some)
	}

	/// Refuse a closure that may panic over `call`'s iterator, if that may make several items
	/// at once.
	fn no_runs(&self, call: &Call<'_, 'tcx>) -> R<()> {
		let ty = call.args[0].node.ty(self.body, self.cx.tcx);
		match self.cx.runs(ty) {
			true => refuse(
				call.span,
				"a closure that may panic over a flat map's items, which may panic, is not supported",
			),
			false => Ok(()),
		}
	}

	/// The iterator `call` borrows mutably as its first argument, which nothing reads after.
	fn list_mut(&mut self, call: &Call<'_, 'tcx>) -> R<List> {
		let place = self.mutable_arg(&call.args[0].node, call.span)?;
		let ty = place.ty(self.body, self.cx.tcx).ty;
		let Some((_, deferred)) = self.cx.iterator(ty) else {
			return self.unmodeled(ty, call.span);
		};
		self.whole(ty, call.span)?;
		self.consumed_whole(call, place)?;
		Ok(List {
			ex: self.read_place(place, call.span)?,
			deferred,
			steps: self.cx.stepped(ty),
		})
	}

	/// The `Rust.Iter` that `call` borrows mutably as its first argument, if it is one.
	fn iter_place(&self, call: &Call<'_, 'tcx>) -> Option<Place<'tcx>> {
		let (Operand::Move(p) | Operand::Copy(p)) = &call.args[0].node else {
			return None;
		};
		let ty = p.ty(self.body, self.cx.tcx).ty;
		let ty::Ref(_, inner, ty::Mutability::Mut) = ty.kind() else {
			return None;
		};
		self.cx.iter_item(*inner).map(|_| *p)
	}

	/// The `Rust.Iter` that `call` borrows mutably as its first argument, which nothing reads after.
	fn iter_mut(&mut self, call: &Call<'_, 'tcx>) -> R<Ex> {
		let place = self.mutable_arg(&call.args[0].node, call.span)?;
		self.consumed_whole(call, place)?;
		self.read_place(place, call.span)
	}

	/// Refuse consuming iterator `place` partly where it is read after, as a loop would read it.
	fn consumed_whole(&self, call: &Call<'_, 'tcx>, place: Place<'tcx>) -> R<()> {
		match !place.projection.is_empty()
			|| self.uses[place.local.as_usize()] != 1
			|| self.reruns(call.block, place.local)
		{
			true => refuse(
				call.span,
				"an iterator read after it is partly consumed is not supported",
			),
			false => Ok(()),
		}
	}

	/// What `op` iterates as a `Rust.Iter`: itself, an iterator written in a translated crate,
	/// stepped by its `next`, or a list or steps, as for `IntoIterator`.
	fn iter_value(&mut self, op: &Operand<'tcx>, span: Span) -> R<Ex> {
		let tcx = self.cx.tcx;
		let ty = op.ty(self.body, tcx);
		if self.cx.iter_item(ty).is_some() {
			return self.operand(op, span);
		}
		if self.cx.own_iter(ty) {
			let (next, args) = super::own_next(tcx, self.env, ty).expect("checked");
			let v = self.operand(op, span)?;
			let text = self.callee_text(next, args, span)?;
			let step = match self.cx.shapes.get(&next).is_none_or(|s| s.monadic || s.failed) {
				true => format!("({text})"),
				false => format!("(pure ∘ ({text}))"),
			};
			return Ok(compound(format!("Rust.Iter.mk {} {step}", v.paren()), &[&v]));
		}
		// `any` may stop early, before a flat map's range ends.
		self.whole(ty, span)?;
		let it = self.iterated(op, span)?;
		let of = match (it.steps, it.deferred) {
			(true, _) => "ofSteps",
			(false, true) => "ofLazy",
			(false, false) => "ofList",
		};
		Ok(compound(format!("Rust.Iter.{of} {}", it.ex.paren()), &[&it.ex]))
	}

	/// Refuse a consumer that may stop before the end of an iterator of type `ty` over integer
	/// ranges a flat map makes, whose list makes every item however far Rust steps it.
	fn whole(&self, ty: Ty<'tcx>, span: Span) -> R<()> {
		match self.cx.ranged(ty) {
			true => refuse(
				span,
				"stopping early in an iterator over integer ranges a flat map makes is not supported, since its list makes every item",
			),
			false => Ok(()),
		}
	}

	/// Refuse filling a `Vec` from an iterator of type `ty` that hints a wide range's length as
	/// its least size, which Rust reserves first.
	fn unreserved(&self, ty: Ty<'tcx>, span: Span) -> R<()> {
		match self.cx.reserves(ty) {
			true => refuse(
				span,
				"filling a `Vec` from an iterator over a wide integer range is not supported, since Rust reserves its length first",
			),
			false => Ok(()),
		}
	}

	/// Refuse a consumer that reads every item of an iterator of type `ty` over integer ranges a
	/// flat map makes where an item, or the consumer itself if it `panics`, may panic partway, which its
	/// list would reach only after making every item.
	fn through(&self, ty: Ty<'tcx>, span: Span, panics: bool) -> R<()> {
		let deferred = self.cx.iterator(ty).is_some_and(|(_, d)| d);
		match self.cx.ranged(ty) && (deferred || panics) {
			true => refuse(
				span,
				"a panic partway through an iterator over integer ranges a flat map makes is not supported, since its list makes every item first",
			),
			false => Ok(()),
		}
	}

	/// Whether block `bb` can run again before `local` is set anew, as in a loop consuming an
	/// iterator made before it.
	fn reruns(&self, bb: BasicBlock, local: Local) -> bool {
		let blocks = &self.body.basic_blocks;
		let mut seen = HashSet::new();
		let mut stack: Vec<BasicBlock> = blocks[bb].terminator().successors().collect();
		while let Some(b) = stack.pop() {
			if b == bb {
				return true;
			}
			if !seen.insert(b) {
				continue;
			}
			let data = &blocks[b];
			let sets = data.statements.iter().any(|s| match &s.kind {
				StatementKind::Assign(a) => a.0.local == local && a.0.projection.is_empty(),
				StatementKind::StorageLive(l) | StatementKind::StorageDead(l) => *l == local,
				_ => false,
			}) || matches!(&data.terminator().kind,
				TerminatorKind::Call { destination, .. } if destination.local == local && destination.projection.is_empty());
			if !sets {
				stack.extend(data.terminator().successors());
			}
		}
		false
	}

	/// What `op` iterates as a list, for `IntoIterator`: an iterator, or an integer range, an
	/// array, a slice, a `Vec`, an `Option`, a `VecDeque`, a `BTreeMap`, or a `BTreeSet`, or a
	/// reference to one.
	fn iterated(&mut self, op: &Operand<'tcx>, span: Span) -> R<List> {
		let ty = op.ty(self.body, self.cx.tcx);
		let Some((items, deferred)) = self.cx.iterable(ty) else {
			if self.cx.iter_item(ty.peel_refs()).is_some() || self.cx.own_iter(ty.peel_refs()) {
				return self.unmodeled(ty, span);
			}
			return refuse(span, format!("iterating `{ty}` is not supported"));
		};
		let v = self.operand(op, span)?;
		let steps = self.cx.stepped(ty);
		Ok(List {
			ex: items_of(items, steps, v),
			deferred: deferred || steps,
			steps,
		})
	}

	/// Refuse a call whose result is an iterator of another shape than the model makes: a list.
	fn same_list(&mut self, call: &Call<'_, 'tcx>, deferred: bool) -> R<()> {
		self.same_shape(call, deferred, false)
	}

	/// Refuse a call whose result is an iterator of another shape than the model makes: a list,
	/// its items lazy if `deferred`, or steps.
	fn same_shape(&mut self, call: &Call<'_, 'tcx>, deferred: bool, steps: bool) -> R<()> {
		let ty = call.destination.ty(self.body, self.cx.tcx).ty;
		match self.cx.iterator(ty) {
			Some((_, d)) if self.cx.stepped(ty) == steps && (steps || d == deferred) => Ok(()),
			_ => refuse(call.span, format!("`{ty}` has no Lean model")),
		}
	}
}

/// The list of the items of `v`, which `items` iterates, or, for a wide integer range, its
/// `steps`.
fn items_of(items: Items, steps: bool, v: Ex) -> Ex {
	match items {
		Items::Same => v,
		Items::Range("Rust.rangeItems") if steps => compound(format!("Rust.Steps.ofRange {}", v.paren()), &[&v]),
		Items::Range(_) if steps => compound(format!("Rust.Steps.ofRangeInclusive {}", v.paren()), &[&v]),
		Items::Range(f) => compound(format!("{f} {}", v.paren()), &[&v]),
		Items::Collection(method, _) => compound(format!("{}{method}", v.paren()), &[&v]),
	}
}

/// The runtime's model of a two-argument `Duration` method.
fn duration_model(key: &str) -> Option<&'static str> {
	Some(match key {
		"Duration::checked_add" => "Duration.checkedAdd",
		"Duration::checked_sub" => "Duration.checkedSub",
		"Duration::checked_mul" => "Duration.checkedMul",
		"Duration::saturating_add" => "Duration.saturatingAdd",
		"Duration::saturating_sub" => "Duration.saturatingSub",
		"Duration::saturating_mul" => "Duration.saturatingMul",
		_ => return None,
	})
}

/// The runtime's model of a one-argument `std` function that cannot panic, as a Lean function,
/// which a call applies and a function argument passes as it is.
pub(super) fn unary_model(key: &str) -> Option<&'static str> {
	Some(match key {
		"Duration::from_secs" => "Rust.Duration.fromSecs",
		"Duration::from_millis" => "Rust.Duration.fromMillis",
		"Duration::from_nanos" => "Rust.Duration.fromNanos",
		"Duration::as_nanos" => "Rust.Duration.asNanos",
		"Duration::as_micros" => "Rust.Duration.asMicros",
		"Duration::as_millis" => "Rust.Duration.asMillis",
		_ => return None,
	})
}

/// The runtime's model of a one-argument `std` method that cannot panic, as a Lean function a
/// function argument passes, such as `flat_map(BTreeMap::keys)`; a call has a model of its own.
pub(super) fn passed_model(key: &str) -> Option<&'static str> {
	Some(match key {
		"BTreeMap::keys" => "Rust.BTreeMap.keys",
		"BTreeMap::values" => "Rust.BTreeMap.values",
		"BTreeMap::len" => "Rust.BTreeMap.len",
		"BTreeMap::is_empty" => "Rust.BTreeMap.isEmpty",
		"Option::is_some" => "Option.isSome",
		"Option::as_ref" => "id",
		_ => return None,
	})
}

/// `s` as a Lean string literal.
pub(super) fn lean_string(s: &str) -> String {
	let mut out = String::from("\"");
	for c in s.chars() {
		match c {
			'"' => out += "\\\"",
			'\\' => out += "\\\\",
			'\n' => out += "\\n",
			'\t' => out += "\\t",
			c if (c as u32) < 0x20 || c == '\u{7f}' => out += &format!("\\x{:02x}", c as u32),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}
