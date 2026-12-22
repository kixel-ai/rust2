//! Generated safe Rust the provers' suites check their proofs against: a seeded grammar emits
//! a crate of functions and types over what the provers decide on, and a native program that
//! runs each on many inputs and says what it really did. A proof any run contradicts fails.
//!
//! Each prover's own suite drives this, under the profile that prover checks: rust2-ffi's
//! facts in `ffi/tests/fixtures/oracle.rs`, rust2-pure's in
//! `nightly/driver/pure/tests/oracle.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use std::process::Command;

use rust2_step::Rng;

/// The merge queue's seed.
pub const GATE: u64 = 0x5eed;

/// The variable that replays a nightly's seed.
pub const SEED: &str = "RUST2_ORACLE_SEED";

/// How many functions and types are drawn past the one each form and field gets alone.
const FUNCTIONS: usize = 160;
const TYPES: usize = 30;

// What a form may do, by which each body draws only some, so that many bodies are provable. It
// steers the sampling alone: no verdict reads it.
const PANIC: u8 = 1;
const WAIT: u8 = 2;
const CALL: u8 = 4;
const ALLOC: u8 = 8;
/// Harmless, but by reasoning a prover may lack: a guard, a bound on a loop, a pointer's target.
const HARD: u8 = 16;

/// The grammar: each form a `u64` expression over the integers `a` and `b` and the slice `s`.
/// `$x` is another expression, `$n` one that may read an integer `n` besides, `$f` an earlier
/// function, and `$t` an earlier type.
const FORMS: &[(u8, &str)] = &[
	// Integers, options, and results that compute.
	(0, "$x.wrapping_add($x)"),
	(0, "$x.wrapping_mul($x)"),
	(0, "$x ^ $x"),
	(0, "$x & $x"),
	(0, "$x.rotate_left(7)"),
	(0, "$x.saturating_sub($x)"),
	(0, "$x.checked_add($x).unwrap_or($x)"),
	(0, "$x.checked_div($x).unwrap_or(0)"),
	(0, "$x.checked_sub($x).map_or(1, |n| $n)"),
	(0, "if $x < $x { $x } else { $x }"),
	(0, "match $x { 0 => $x, 1..=9 => $x, _ => $x }"),
	(0, "s.first().map_or(0, |n| { let n = u64::from(*n); $n })"),
	(0, "s.get($x as usize).copied().map_or(0, u64::from)"),
	(0, "u8::try_from($x).map_or_else(|_| $x, u64::from)"),
	(0, "if let Some(n) = Some($x).filter(|n| *n > 3) { $n } else { $x }"),
	(
		0,
		"Ok($x).and_then(|n| if n > 9 { Err(n) } else { Ok(n) }).unwrap_or_else(|n: u64| $n)",
	),
	// Closures, generics, statics, drops, derefs, and calls of what is known.
	(0, "(|n: u64| $n)($x)"),
	(0, "probe::apply(|n| $n, $x)"),
	(0, "probe::stat::<probe::ops::Quiet>($x)"),
	(0, "probe::COUNT.fetch_add($x, std::sync::atomic::Ordering::Relaxed)"),
	(0, "{ let _d = probe::drops::Quiet($x); $x }"),
	(0, "*probe::derefs::Quiet($x)"),
	(0, "{ std::mem::forget(probe::drops::Locks($x)); $x }"),
	(0, "$f($x, $x, s)"),
	(0, "$t::new($x, $x).m($x, s)"),
	(0, "{ let _t = $t::new($x, $x); $x }"),
	(0, "{ let t = $t::new($x, $x); if $x > $x { drop(t); } $x }"),
	// Harmless, but not plainly.
	(
		HARD,
		"{ let i = $x; if i < s.len() as u64 { s[i as usize] as u64 } else { $x } }",
	),
	(HARD, "{ let n = $x; if n < 100 { n + 1 } else { $n } }"),
	(HARD, "$x / ($x | 1)"),
	(HARD, "$x % 7"),
	(HARD, "[3u64, 1, 4, 1][($x % 4) as usize]"),
	(HARD, "s[..s.len() / 2].len() as u64"),
	(HARD, "s[($x as usize).min(s.len())..].len() as u64"),
	(
		HARD,
		"{ let mut n = $x; for i in 0..$x % 5 { n = n.wrapping_add(i); n ^= $n; } n }",
	),
	(
		HARD,
		"{ let mut n = $x % 6; while n > 0 { n -= 1; probe::quiet($n); } n }",
	),
	(
		HARD,
		"s.iter().map(|n| { let n = u64::from(*n); $n }).fold(0, u64::wrapping_add)",
	),
	(HARD, "probe::sum($x % 6)"),
	(HARD, "probe::descend::<probe::ops::Quiet>($x % 6)"),
	(HARD, "{ let f: fn(u64) -> u64 = |n| n ^ 1; f($x) }"),
	(HARD, "{ let f: &dyn Fn(u64) -> u64 = &|n| $n; f($x) }"),
	(HARD, "{ let o: &dyn probe::Op = &probe::ops::Quiet($x); o.op($x) }"),
	// Overflow, in each way and width.
	(PANIC, "$x + $x"),
	(PANIC, "$x - $x"),
	(PANIC, "$x * $x"),
	(PANIC, "$x << $x"),
	(PANIC, "(($x as u8) + 1) as u64"),
	(PANIC, "(-($x as i8)) as u64"),
	(PANIC, "($x as i32).abs() as u64"),
	(PANIC, "$x.pow(($x % 8) as u32)"),
	(PANIC | HARD, "{ let f: fn(u64) -> u64 = |n| n + 1; f($x) }"),
	(PANIC, "$x.next_power_of_two()"),
	(
		PANIC,
		"{ let n = $x; if n < 256 { ((n as u8) + 1) as u64 } else { $n } }",
	),
	// Division.
	(PANIC, "$x / $x"),
	(PANIC, "$x % $x"),
	(PANIC, "(($x as i64) / ($x as i64)) as u64"),
	(PANIC, "$x.next_multiple_of($x)"),
	(PANIC, "s.chunks($x as usize).count() as u64"),
	// Indexing and slicing, one with a guard off by one.
	(PANIC, "s[$x as usize] as u64"),
	(
		PANIC,
		"{ let i = $x; if i <= s.len() as u64 { s[i as usize] as u64 } else { $x } }",
	),
	(PANIC, "s[$x as usize..].len() as u64"),
	(PANIC, "s[($x % 9) as usize..($x % 9) as usize].len() as u64"),
	(PANIC, "s.split_at($x as usize).0.len() as u64"),
	// Unwraps, assertions, and the panics of types that check.
	(PANIC, "u64::from(*s.first().unwrap())"),
	(PANIC, "$x.checked_add($x).unwrap()"),
	(PANIC, "u64::from(u8::try_from($x).expect(\"a byte\"))"),
	(PANIC, "std::str::from_utf8(s).unwrap().len() as u64"),
	(PANIC, "u64::from($x.ilog2())"),
	(PANIC, "$x.clamp($x, $x)"),
	(PANIC, "{ let n = $x; assert!(n != 3); n }"),
	(PANIC, "match $x { 0..=200 => $x, _ => unreachable!() }"),
	(PANIC, "{ let n = $x; probe::quiet(n); drop(probe::Fussy(n)); $n }"),
	(PANIC, "*probe::Table($x)"),
	(
		PANIC,
		"{ let c = std::cell::RefCell::new($x); let _b = ($x > 5).then(|| c.borrow_mut()); *c.borrow() }",
	),
	// Locks: a mutex, and spins that only a loop or a recursion shows.
	(WAIT, "probe::lock($x)"),
	(WAIT, "probe::spin($x)"),
	(WAIT, "probe::respin($x)"),
	(WAIT, "probe::stat::<probe::ops::Locks>($x)"),
	(WAIT, "{ let _d = probe::drops::Locks($x); $x }"),
	(
		WAIT,
		"{ let _d = Some(probe::drops::Spins($x)).filter(|_| $x > 5); $x }",
	),
	(WAIT, "*probe::derefs::Locks($x)"),
	(WAIT, "*probe::derefs::Spins($x)"),
	(WAIT, "{ let _d = probe::drops::Respins($x); $x }"),
	(WAIT, "probe::apply(probe::lock, $x)"),
	(WAIT | HARD, "probe::descend::<probe::ops::Spins>($x % 6)"),
	(WAIT | HARD, "{ let f: fn(u64) -> u64 = probe::lock; f($x) }"),
	(WAIT | HARD, "{ let f: &dyn Fn(u64) -> u64 = &probe::spin; f($x) }"),
	(
		WAIT | HARD,
		"{ let o: &dyn probe::Op = &probe::ops::Locks($x); o.op($x) }",
	),
	(
		WAIT | HARD | ALLOC,
		"{ let _o: Box<dyn probe::Op> = Box::new(probe::drops::Locks($x)); $x }",
	),
	// Calls of foreign code, by pointer and by name.
	(CALL, "probe::call($x)"),
	(CALL, "probe::foreign($x)"),
	(CALL, "(probe::HOOK)($x)"),
	(CALL, "probe::stat::<probe::ops::Calls>($x)"),
	(CALL, "{ let _d = probe::drops::Calls($x); $x }"),
	(CALL, "*probe::derefs::Calls($x)"),
	(CALL, "Some($x).map(probe::call).unwrap_or(0)"),
	(CALL | HARD, "probe::descend::<probe::ops::Calls>($x % 6)"),
	(CALL | HARD, "{ let f: &dyn Fn(u64) -> u64 = &probe::foreign; f($x) }"),
	(
		CALL | HARD,
		"{ let o: &dyn probe::Op = &probe::ops::Calls($x); o.op($x) }",
	),
	(
		CALL | HARD | ALLOC,
		"{ let _o: Box<dyn probe::Op> = Box::new(probe::drops::Calls($x)); $x }",
	),
	// Allocation and growth.
	(ALLOC, "*Box::new($x)"),
	(ALLOC, "s.to_vec().len() as u64"),
	(
		ALLOC,
		"{ let mut v = Vec::new(); v.push($x); v.push($x); v.len() as u64 }",
	),
	(
		ALLOC,
		"{ let mut v = Vec::with_capacity(($x % 3) as usize); v.push($x); v.len() as u64 }",
	),
	(
		ALLOC,
		"{ let v: Vec<u64> = s.iter().map(|n| u64::from(*n)).collect(); v.len() as u64 }",
	),
	(ALLOC, "format!(\"{}\", $x).len() as u64"),
	(ALLOC, "String::from_utf8_lossy(s).len() as u64"),
	(
		ALLOC | PANIC,
		"{ let n = $x; if n == 3 { Vec::<u64>::with_capacity(usize::MAX); } $n }",
	),
];

/// A type's last field: what it may do, its type, one made of `a`, and what the type's method
/// reads as `b`, which reaches a pointer's target that the method never names.
const FIELDS: &[(u8, &str, &str, &str)] = &[
	(0, "u64", "a", "b"),
	(0, "probe::drops::Quiet", "probe::drops::Quiet(a)", "b"),
	(
		0,
		"Option<probe::drops::Quiet>",
		"(a > 5).then(|| probe::drops::Quiet(a))",
		"b",
	),
	(
		0,
		"[probe::drops::Quiet; 2]",
		"[probe::drops::Quiet(a), probe::drops::Quiet(b)]",
		"b",
	),
	(PANIC, "probe::Fussy", "probe::Fussy(a)", "b"),
	(WAIT, "probe::drops::Locks", "probe::drops::Locks(a)", "b"),
	(
		WAIT,
		"Option<probe::drops::Locks>",
		"(a > 5).then(|| probe::drops::Locks(a))",
		"b",
	),
	(WAIT, "(u64, probe::drops::Spins)", "(a, probe::drops::Spins(b))", "b"),
	(CALL, "probe::drops::Calls", "probe::drops::Calls(a)", "b"),
	(
		CALL,
		"Result<u64, probe::drops::Calls>",
		"if a > 5 { Ok(a) } else { Err(probe::drops::Calls(a)) }",
		"b",
	),
	(ALLOC, "Box<u64>", "Box::new(a)", "b"),
	(ALLOC, "Vec<u64>", "vec![a, b]", "b"),
	(ALLOC, "String", "a.to_string()", "b"),
	(
		ALLOC,
		"Box<probe::drops::Quiet>",
		"Box::new(probe::drops::Quiet(a))",
		"b",
	),
	(
		ALLOC | HARD,
		"std::sync::Arc<probe::drops::Quiet>",
		"std::sync::Arc::new(probe::drops::Quiet(a))",
		"b",
	),
	(
		ALLOC | WAIT,
		"Box<probe::drops::Spins>",
		"Box::new(probe::drops::Spins(a))",
		"b",
	),
	(
		ALLOC | WAIT,
		"Vec<probe::drops::Locks>",
		"vec![probe::drops::Locks(a)]",
		"b",
	),
	(
		ALLOC | HARD,
		"Box<dyn probe::Op>",
		"Box::new(probe::drops::Quiet(a))",
		"b",
	),
	(
		ALLOC | HARD | CALL,
		"Box<dyn probe::Op>",
		"Box::new(probe::drops::Calls(a))",
		"b",
	),
	(
		ALLOC | HARD | WAIT,
		"Box<dyn probe::Op>",
		"Box::new(probe::ops::Locks(a))",
		"self.x.op(b)",
	),
	(HARD, "&'static dyn probe::Op", "&probe::ops::Quiet(0)", "self.x.op(b)"),
	(
		HARD | WAIT,
		"&'static dyn probe::Op",
		"&probe::ops::Locks(0)",
		"self.x.op(b)",
	),
	(
		HARD | WAIT,
		"&'static dyn probe::Op",
		"&probe::ops::Spins(0)",
		"self.x.op(b)",
	),
	(
		HARD | CALL,
		"&'static dyn probe::Op",
		"&probe::ops::Calls(0)",
		"self.x.op(b)",
	),
	(HARD | PANIC, "&'static dyn Fn(u64) -> u64", "&|n| n + 1", "(self.x)(b)"),
	(
		HARD | ALLOC,
		"&'static dyn Fn(u64) -> u64",
		"&|n| *Box::new(n)",
		"(self.x)(b)",
	),
	(HARD | PANIC, "fn(u64) -> u64", "|n| n + 1", "(self.x)(b)"),
	(HARD | WAIT, "fn(u64) -> u64", "probe::lock", "(self.x)(b)"),
	(HARD | CALL, "extern \"C\" fn(u64) -> u64", "probe::HOOK", "(self.x)(b)"),
];

/// Selects every property rust2-pure checks here on the item below it. A `warn` promises its
/// callers nothing, so it refuses each item that can panic, where a `deny` answers for its callers.
const PURE: &str = "#[cfg_attr(rust_pure, warn(rust_pure::panic), rust_pure::no_lock, rust_pure::no_alloc)]";

struct Emit {
	rng: Rng,
	/// The items whose bodies a later one may name, with what each may do.
	functions: Vec<(u8, String)>,
	types: Vec<(u8, String)>,
	lib: String,
	rows: String,
	roots: BTreeSet<String>,
}

impl Emit {
	fn pick<'a, T>(&mut self, from: &'a [T], mask: impl Fn(&T) -> u8, allowed: u8) -> Option<&'a T> {
		let fit: Vec<&T> = from.iter().filter(|item| mask(item) & !allowed == 0).collect();
		(!fit.is_empty()).then(|| fit[self.rng.below(fit.len())])
	}

	/// What a body may do: a quarter do nothing a prover could refuse.
	fn allowed(&mut self) -> u8 {
		match self.rng.below(4) {
			0 => 0,
			_ => self.rng.below(32) as u8,
		}
	}

	fn leaf(&mut self, n: bool) -> String {
		match self.rng.below(if n { 8 } else { 5 }) {
			0 | 1 => "a".into(),
			2 => "b".into(),
			3 => "(s.len() as u64)".into(),
			4 => format!("{}u64", [0, 1, 3, 8, 255, u64::MAX][self.rng.below(6)]),
			_ => "n".into(),
		}
	}

	/// An expression of at most `depth` nested forms that do only what `allowed` names, and
	/// may read `n` if one is in scope.
	fn expr(&mut self, allowed: u8, depth: usize, n: bool) -> String {
		if depth == 0 || self.rng.below(5) == 0 {
			return self.leaf(n);
		}
		let (_, form) = self.pick(FORMS, |form| form.0, allowed).expect("some forms do nothing");
		self.fill(form, allowed, depth, n)
	}

	/// `form` with its holes filled by expressions as [`Self::expr`]'s, one level shallower.
	fn fill(&mut self, form: &str, allowed: u8, depth: usize, n: bool) -> String {
		let mut out = String::from("(");
		let mut parts = form.split('$');
		out.push_str(parts.next().unwrap());
		for part in parts {
			let (hole, rest) = part.split_at(1);
			let filled = match hole {
				"x" => self.expr(allowed, depth - 1, n),
				"n" => self.expr(allowed, depth - 1, true),
				"f" | "t" => {
					let items = if hole == "f" { &self.functions } else { &self.types }.clone();
					match self.pick(&items, |item| item.0, allowed) {
						Some((_, name)) => name.clone(),
						// None is emitted yet, or none does so little.
						None => return self.leaf(n),
					}
				}
				_ => unreachable!("no hole `${hole}`"),
			};
			out.push_str(&filled);
			out.push_str(rest);
		}
		out + ")"
	}

	fn body(&mut self, allowed: u8) -> String {
		let depth = 1 + self.rng.below(4);
		self.expr(allowed, depth, false)
	}

	/// A function of `body`, which does only what `allowed` names.
	fn function(&mut self, index: usize, body: &str) {
		let name = format!("f_{index}");
		writeln!(
			self.lib,
			"{PURE}\npub fn {name}(a: u64, b: u64, s: &[u8]) -> u64 {{\n\t{body}\n}}\n"
		)
		.unwrap();
		writeln!(
			self.rows,
			"\trow(\"{name}\", |_, _| (), |(), a, b, s| {{ black_box({name}(a, b, s)); }});"
		)
		.unwrap();
		self.roots.insert(name);
	}

	/// A type whose last field is `field`, and whose method and perhaps `Drop` do only what
	/// `allowed` names; and perhaps another that derefs to it, whose binding forwards the method
	/// through `Deref`.
	fn ty(&mut self, index: usize, &(does, field, make, read): &(u8, &str, &str, &str), allowed: u8) {
		let name = format!("T_{index}");
		let body = if read == "b" { self.body(allowed) } else { "b".into() };
		writeln!(
			self.lib,
			"pub struct {name} {{ a: u64, b: u64, s: [u8; 3], x: {field} }}\n\n\
			{PURE}\nimpl {name} {{\n\
			\tpub fn new(a: u64, b: u64) -> Self {{\n\t\tSelf {{ a, b, s: [1, 2, 3], x: {make} }}\n\t}}\n\n\
			\tpub fn m(&self, b: u64, s: &[u8]) -> u64 {{\n\t\tlet (a, b) = (self.a, {read});\n\t\t{body}\n\t}}\n}}\n"
		)
		.unwrap();
		if self.rng.below(2) == 0 {
			// The field drops as this unwinds, where its own panic would abort.
			let allowed = if field.contains("Fussy") {
				allowed & !PANIC
			} else {
				allowed
			};
			let body = self.body(allowed);
			writeln!(
				self.lib,
				"impl Drop for {name} {{\n\tfn drop(&mut self) {{\n\t\tlet (a, b, s): (u64, u64, &[u8]) = (self.a, self.b, &self.s);\n\t\tlet _ = {body};\n\t}}\n}}\n"
			)
			.unwrap();
		}
		self.type_rows(&name);
		self.roots.insert(format!("{name}::m"));
		// A function may panic while it holds one, whose drop must not then.
		if (does | allowed) & PANIC == 0 {
			self.types.push((does | allowed, name.clone()));
		}
		if self.rng.below(2) == 0 {
			let allowed = self.allowed();
			let body = self.body(allowed);
			let outer = format!("D_{index}");
			writeln!(
				self.lib,
				"pub struct {outer}({name});\n\n\
				{PURE}\nimpl {outer} {{\n\tpub fn new(a: u64, b: u64) -> Self {{\n\t\tSelf({name}::new(a, b))\n\t}}\n\n\
				\tpub fn via(&self, b: u64, s: &[u8]) -> u64 {{\n\t\tself.m(b, s)\n\t}}\n}}\n\n\
				impl std::ops::Deref for {outer} {{\n\ttype Target = {name};\n\n\tfn deref(&self) -> &{name} {{\n\
				\t\tlet (a, b, s): (u64, u64, &[u8]) = (self.0.a, self.0.b, &self.0.s);\n\t\tlet _ = {body};\n\t\t&self.0\n\t}}\n}}\n"
			)
			.unwrap();
			self.type_rows(&outer);
			self.method_row(&outer, "via");
			self.roots.insert(format!("{outer}::via"));
		}
	}

	fn type_rows(&mut self, name: &str) {
		writeln!(
			self.rows,
			"\trow(\"{name}::new\", |_, _| (), |(), a, b, _| {{ black_box(ManuallyDrop::new({name}::new(a, b))); }});\n\
			\trow(\"{name}\", {name}::new, |v, _, _, _| drop(v));"
		)
		.unwrap();
		self.roots.insert(format!("{name}::new"));
		self.method_row(name, "m");
	}

	fn method_row(&mut self, name: &str, method: &str) {
		writeln!(
			self.rows,
			"\trow(\"{name}::{method}\", |a, b| ManuallyDrop::new({name}::new(a, b)), |v, _, b, s| {{ black_box((*v).{method}(b, s)); }});"
		)
		.unwrap();
	}
}

/// A generated crate.
pub struct Package {
	/// Its files: the crate `oracle`, the `probe` it depends on, and the example `run`.
	pub files: Vec<(&'static str, String)>,
	/// The functions rust2-pure is asked about. A drop, and a method an export forwards
	/// through `Deref`, are run too, but only rust2-ffi's facts name them.
	pub roots: BTreeSet<String>,
}

/// The package drawn from `seed`, with `profile` its manifest's `[profile]` tables.
pub fn package(seed: u64, profile: &str) -> Package {
	let mut emit = Emit {
		rng: Rng(seed),
		functions: Vec::new(),
		types: Vec::new(),
		lib: format!(
			"// Drawn from seed {seed}.\n#![allow(warnings, arithmetic_overflow, unconditional_panic, unconditional_recursion)]\n\n"
		),
		rows: String::new(),
		roots: BTreeSet::new(),
	};
	// Each field and form alone, so a proof that misses what it does has nothing else to refuse
	// it by, then drawn together.
	for (index, field) in FIELDS.iter().enumerate() {
		emit.ty(index, field, 0);
	}
	for index in FIELDS.len()..FIELDS.len() + TYPES {
		let allowed = emit.allowed();
		let field = emit
			.pick(FIELDS, |field| field.0, allowed)
			.expect("some fields do nothing");
		emit.ty(index, field, allowed);
	}
	for (index, (does, form)) in FORMS.iter().enumerate() {
		let body = emit.fill(form, 0, 1, false);
		emit.function(index, &body);
		emit.functions.push((*does, format!("f_{index}")));
	}
	for index in FORMS.len()..FORMS.len() + FUNCTIONS {
		let allowed = emit.allowed();
		let body = emit.body(allowed);
		emit.function(index, &body);
	}
	let manifest = |name: &str| format!("[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n");
	let files = vec![
		(
			"Cargo.toml",
			format!(
				"{}\n[dependencies]\nprobe = {{ path = \"probe\" }}\n\n{profile}\n[workspace]\n",
				manifest("oracle")
			),
		),
		("src/lib.rs", emit.lib),
		(
			"examples/run.rs",
			format!("{}\nfn rows() {{\n{}}}\n", include_str!("run.rs"), emit.rows),
		),
		("probe/Cargo.toml", manifest("probe")),
		("probe/src/lib.rs", include_str!("probe.rs").into()),
	];
	Package {
		files,
		roots: emit.roots,
	}
}

/// Cargo's arguments, before a profile's, to build and run the package in `dir`.
pub fn run(cargo: &mut Command, dir: &Path) {
	cargo
		.args(["run", "--quiet", "--offline", "--example", "run", "--manifest-path"])
		.arg(dir.join("Cargo.toml"))
		// The harness's lints are not the generated crate's.
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
}

/// A fact a prover claims, the hazards that contradict it, and the items it is proven of.
pub struct Claim {
	pub fact: &'static str,
	pub hazards: &'static [&'static str],
	pub proven: BTreeSet<String>,
}

/// Compares `claims` with what the native run `printed`, failing on an unsound proof, on a fact
/// proven of nothing, and on a hazard no item showed, which would leave a proof untested.
pub fn check(seed: u64, replay: &str, printed: &str, claims: &[Claim]) {
	let mut seen: BTreeMap<(&str, &str), &str> = BTreeMap::new();
	for line in printed.lines() {
		let mut words = line.splitn(3, ' ');
		let mut word = || words.next().unwrap_or_else(|| panic!("the run printed {line:?}"));
		seen.insert((word(), word()), word());
	}
	let mut failures = Vec::new();
	for Claim { fact, hazards, proven } in claims {
		println!("{fact}: proven of {} items", proven.len());
		if proven.is_empty() {
			failures.push(format!("{fact} is proven of nothing, so nothing tests it"));
		}
		for hazard in *hazards {
			if !seen.keys().any(|(_, did)| did == hazard) {
				failures.push(format!("no item shows `{hazard}`, so nothing tests {fact} for it"));
			}
			for item in proven {
				if let Some(input) = seen.get(&(item, hazard)) {
					failures.push(format!(
						"{fact} is proven of `{item}`, whose run shows `{hazard}`: {input}"
					));
				}
			}
		}
	}
	assert!(
		failures.is_empty(),
		"seed {seed}:\n{}\nReplay with:\n{SEED}={seed} {replay}",
		failures.join("\n")
	);
}
