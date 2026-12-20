//! Solve the same field graph for ownership and for access through a mutable borrow.
use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Class {
	#[default]
	Plain,
	Access,
	Fields,
	Opaque,
	Root,
}

impl Class {
	pub(super) fn owns(self) -> bool {
		self >= Self::Fields
	}
}

pub(super) struct Types<'tcx> {
	pub(super) tcx: TyCtxt<'tcx>,
	pub(super) env: ty::TypingEnv<'tcx>,
	cache: FxHashMap<Ty<'tcx>, Class>,
}

impl<'tcx> Types<'tcx> {
	pub(super) fn new(tcx: TyCtxt<'tcx>, id: DefId) -> Self {
		Self {
			tcx,
			env: ty::TypingEnv::post_analysis(tcx, id),
			cache: FxHashMap::default(),
		}
	}

	pub(super) fn normalize(&self, t: Ty<'tcx>) -> Ty<'tcx> {
		self.tcx
			.try_normalize_erasing_regions(self.env, ty::set_aliases_to_non_rigid(self.tcx, t))
			.unwrap_or_else(|_| self.tcx.erase_and_anonymize_regions(t))
	}

	pub(super) fn class(&mut self, t: Ty<'tcx>) -> Class {
		let root = self.normalize(t);
		if let Some(&class) = self.cache.get(&root) {
			return class;
		}
		// A back edge contributes bottom until a marker reaches it. Propagate
		// changes to parents, including parents already visited in a cycle.
		let tcx = self.tcx;
		let limit = tcx.recursion_limit();
		let mut parents = FxHashMap::<_, Vec<_>>::default();
		let mut pending = vec![(root, 0)];
		let mut ancestors = Vec::new();
		let mut changed = vec![];
		while let Some((t, depth)) = pending.pop() {
			if self.cache.contains_key(&t) {
				continue;
			}
			// As in rustc's monomorphization collector, limit recursion through
			// one definition. A long path of distinct types is not recursion.
			ancestors.truncate(depth);
			let adt = t.ty_adt_def();
			if !limit.value_within_limit(depth)
				&& let Some(def) = adt
				&& !limit.value_within_limit(ancestors.iter().filter(|&&a| a == adt).count())
			{
				tcx.dcx().span_fatal(
					tcx.def_span(def.did()),
					format!(
						"rust2-pure: recursion limit reached checking linear fields of {}",
						tcx.def_path_str(def.did())
					),
				);
			}
			ancestors.push(adt);
			let copy = tcx.type_is_copy_modulo_regions(self.env, t);
			let mut field = |child, kind| {
				let child = self.normalize(child);
				parents.entry(child).or_default().push((t, kind));
				if self.cache.contains_key(&child) {
					changed.push(child)
				} else {
					pending.push((child, depth + 1))
				}
			};
			match *t.kind() {
				ty::Adt(a, _) if !copy && marker(tcx, a.did()).is_some() => {
					self.cache.insert(t, Class::Root);
					changed.push(t);
					continue;
				}
				ty::Ref(_, inner, m) | ty::RawPtr(inner, m) => {
					if m.is_mut() || !inner.is_freeze(tcx, self.env) {
						field(inner, Class::Access)
					}
				}
				ty::Adt(a, args) if a.is_phantom_data() => {
					// A marker for a borrow (e.g. RefMut) confers access. Only
					// its non-Copy enclosing owner can own a marked T.
					field(args.type_at(0), Class::Plain);
				}
				ty::Adt(a, args) => {
					// rustc owns Box's representation. Its internal BoxRaw<T>
					// pointer is Copy even though moving Box<T> owns the pointee.
					if a.is_box() {
						field(args.type_at(0), Class::Opaque);
					}
					let kind = if copy {
						Class::Access
					} else if a.has_dtor(tcx) || a.is_union() || a.is_manually_drop() {
						Class::Opaque
					} else {
						Class::Fields
					};
					for f in a.all_fields() {
						let child = self.normalize(f.ty(tcx, args).skip_norm_wip());
						if !copy
							&& let ty::Adt(p, args) = *child.kind()
							&& p.is_phantom_data()
						{
							field(args.type_at(0), Class::Opaque);
						} else {
							field(child, kind);
						}
					}
				}
				ty::Tuple(fields) => fields.iter().for_each(|f| field(f, Class::Fields)),
				ty::Closure(_, args) => args
					.as_closure()
					.upvar_tys()
					.iter()
					.for_each(|f| field(f, Class::Fields)),
				ty::Coroutine(_, args) => args
					.as_coroutine()
					.upvar_tys()
					.iter()
					.for_each(|f| field(f, Class::Opaque)),
				ty::CoroutineClosure(_, args) => args
					.as_coroutine_closure()
					.upvar_tys()
					.iter()
					.for_each(|f| field(f, Class::Opaque)),
				ty::Array(f, _) => field(f, Class::Fields),
				ty::Slice(f) => field(f, Class::Opaque),
				_ => {}
			}
			self.cache.insert(t, Class::Plain);
		}
		while let Some(t) = changed.pop() {
			let child = self.cache[&t];
			for &(parent, via) in parents.get(&t).into_iter().flatten() {
				let next = if child.owns() { via } else { child };
				let entry = self.cache.get_mut(&parent).unwrap();
				if next > *entry {
					*entry = next;
					changed.push(parent);
				}
			}
		}
		self.cache[&root]
	}
}
