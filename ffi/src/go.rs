//! Go over the C ABI through cgo: a package per crate whose items the facade exports,
//! `go/<package>/`, and the runtime they share, `go/rt/`, each including the C header the
//! runtime holds, so `go/` is a module of its own. The runtime links each exported target's
//! static library, `rt/lib<prefix>_<goos>_<goarch>.a`, with the system libraries it needs, by
//! a `#cgo` line of that platform, and fails to compile on any other. A crate's package is its name without the prefix and its `_`
//! (moq-mux's is `mux`), so callers write `mux.CodecOpusConfig_`. Cargo keeps crates from
//! depending on each other in a cycle, so their packages import none in one either, as Go
//! requires; Rust's modules may, and so cannot each be a package. An instance of a generic
//! type, or a function naming one, belongs to the last of its own and its arguments'
//! crates, which can name them all. The import path of `go/` is the module of its own
//! `go.mod` or one above it, or else the module `<prefix>` of the `go.mod` the export writes there.
//!
//! What every export shares, whatever its prefix, is rust2-std's pure-Go package `std`, of
//! [`std_module`], [`runtime/go/std`](../runtime/go/std/std.go): the errors a call
//! returns, the bytes Rust returns, and Rust's standard types, so two exports in one program
//! agree on `std.Bytes` and the rest. It reaches C only through what the first runtime to load
//! registers, which frees and shares a buffer through its owner's vtable, any library's alike.
//!
//! Each name is its C name without the prefix and the segments outside its crate, in
//! Pascal case, kept [`apart`](abi::apart) from another type's of the package that would
//! match: `moq_track_producer` is `TrackProducer`, and its method
//! `moq_track_producer_append_group` is `TrackProducer.AppendGroup`. A function of a type
//! that takes no receiver is a function of the package, named through its type
//! (`CounterSeeded`), but `new`, which is `NewCounter`. An object is a pointer to a struct
//! owning its handle, freed by `Close` or else once the GC collects it, and a call that
//! meets it closed returns an error matching `std.ErrClosed`, so every call that takes one,
//! at any depth, returns an `error`; a record a struct; a plain enum an integer type and its
//! constants; an enum with data an interface each variant's struct implements; a trait an
//! interface; a closure a function; a reader an `io.ReadSeeker`; a future a call taking a
//! `context.Context` that blocks until the future is ready; a `Result` an `error`. A `Copy`
//! type with private fields is a struct over its bytes, which only Rust makes or reads,
//! and a zero one panics where Rust would read it. The
//! runtime they share,
//! [`runtime/rt.go`](../runtime/rt.go), holds the handles and the wakers Rust returns, and
//! each package's copy of [`runtime/ffi_cgo.go`](../runtime/ffi_cgo.go) the arena a call lowers
//! nested values into, and the wait of a future: cgo gives each package C types of its
//! own, so packages reach each other only through Go's.
//!
//! A call passes bytes and text as views of Go's own memory, pinned where C reads them
//! through other memory, so neither is copied in. Bytes Rust returns, or a record holds,
//! are a `std.Bytes`, which from 512 bytes reads Rust's buffer in place and frees it only once
//! the GC finds it unreachable, so no Go code reads freed memory, and below copies it,
//! which costs less than the GC's cleanup. An object instead frees at `Close`, since what
//! it holds, such as a session, must end promptly. Text Rust returns is copied once into a
//! `string`, and Rust's freed at once.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

use crate::ir::{
	Access, Closure, Collection, Function, FutureOutput, Home, Int, Literal, On, Order, Param, Receiver, Traits, Type,
	Variant,
};
use rust2_c::abi::{self, Abi, Ty, pascal};
use rust2_c::doc;
use rust2_c::header::{c_int, indent, strip_nested_refs};

const RUNTIME: &str = include_str!("../runtime/rt.go");
const CONVERSIONS: &str = include_str!("../runtime/ffi_cgo.go");

/// rust2-std's Go module, the `std` package every export's packages import. Its major version
/// is the std ABI, at `/vN` past 1 as Go's semantic import versioning has it, so no `go get -u`
/// moves a binding onto another ABI's.
pub(crate) fn std_module() -> String {
	std_module_of(rust2_c::glue::STD_ABI)
}

/// rust2-std's Go module at std ABI `abi`.
pub(crate) fn std_module_of(abi: u32) -> String {
	match abi {
		1 => "rust2.kixel.ai/std".to_string(),
		abi => format!("rust2.kixel.ai/std/v{abi}"),
	}
}

/// The version of [`std_module`] this checkout's `ffi/release/std.json` holds, `v<ABI>.<patch>.0`,
/// which an export's `go.mod` requires at least.
pub(crate) fn std_version() -> String {
	format!("v{}", rust2_c::glue::std_version("go"))
}

/// The standard library's packages the generated items name.
const STD: &[(&str, &str)] = &[
	("context", "context"),
	("errors", "errors"),
	("cgo", "runtime/cgo"),
	("io", "io"),
	("iter", "iter"),
	("runtime", "runtime"),
	("unsafe", "unsafe"),
];

/// The Go package of each crate the export's items belong to, and of the runtime, which
/// [`Packages::RT`] keys.
struct Packages {
	/// By crate: its Go name, and its import path.
	by_crate: BTreeMap<String, (String, String)>,
}

impl Packages {
	const RT: &'static str = "";
	/// rust2-std's package, which no crate's name, starting `#`, matches.
	const STD: &'static str = "#std";

	/// Each package, with rust2-std's if `std`, which a crate's package then never takes.
	fn new(abi: &Abi<'_>, module: &str, std: bool) -> Self {
		let mut by_crate = BTreeMap::from([(Self::RT.to_string(), ("rt".to_string(), format!("{module}/rt")))]);
		if std {
			by_crate.insert(Self::STD.to_string(), ("std".to_string(), std_module()));
		}
		let strip = format!("{}_", abi.prefix);
		for krate in &abi.api.crates {
			// A later crate of an earlier one's name takes its count after it.
			let (base, count) = krate.split_once('#').unwrap_or((krate, ""));
			// A package's name is an identifier: a crate the prefix's strip leaves no leading
			// letter, such as `moq_2d` or a lib `moq_` beside `moq`, keeps the prefix, and a
			// name whose first digit no letter precedes, such as `_2d`, follows `crate`.
			let letter = |name: &String| name.starts_with(|c: char| c.is_alphabetic());
			let mut name = Some(base.strip_prefix(&strip).unwrap_or(base).replace('_', ""))
				.filter(letter)
				.unwrap_or_else(|| base.replace('_', ""));
			if !letter(&name) {
				name.insert_str(0, "crate");
			}
			name += count;
			// A name Go, cgo, or the runtime takes, or one an earlier crate's matches ignoring
			// case, as a case-insensitive filesystem would, takes a trailing `_`, which no
			// crate's name keeps.
			while ["C", "main"].contains(&name.as_str())
				|| keyword(&name)
				|| by_crate.values().any(|(n, _)| n.eq_ignore_ascii_case(&name))
			{
				name.push('_');
			}
			by_crate.insert(krate.clone(), (name.clone(), format!("{module}/{name}")));
		}
		Self { by_crate }
	}

	fn name(&self, krate: &str) -> &str {
		&self.by_crate[krate].0
	}
}

/// The generated Go files and their public names.
pub(crate) struct Output {
	pub(crate) files: Vec<(String, String)>,
	pub(crate) names: BTreeMap<String, String>,
}

/// Each crate's package name, by crate, which names its C++ header: its Go package's, but
/// for a crate `std`, whose Go package rust2-std's takes.
pub(crate) fn packages(abi: &Abi<'_>) -> BTreeMap<String, String> {
	// C++ has no std package to keep apart from.
	let mut by_crate = Packages::new(abi, "", false).by_crate;
	by_crate.remove(Packages::RT);
	by_crate.into_iter().map(|(krate, (name, _))| (krate, name)).collect()
}

/// The Go for `abi`, whose header's contract is `contract`, as each file under `go/` by its
/// path there, for the module path `module` of `go/`; or the names two items claim alike.
pub(crate) fn generate(abi: &Abi<'_>, packages: &str, contract: u64, module: &str) -> Result<Output, String> {
	let set = Packages::new(abi, module, true);
	let types = abi.classes(|home| (home.krate.clone(), home.outside - 1), |_| false);
	let mut locked = rust2_c::keys::types(abi, &types);
	let classes = classes(abi, &types);
	let thrown = thrown(abi, &classes);
	// Every error a function returns, or a future it takes fails with, under each spelling
	// that shares its exception.
	let api = abi.api;
	let errors = (api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods))
		.chain(&api.functions)
		.flat_map(Function::errors);
	for err in errors {
		let key = error_key(abi, err);
		if let Some((name, (home, _))) = thrown.iter().find(|(_, (_, ty))| error_key(abi, ty) == key) {
			locked.insert(rust2_c::keys::error_key(abi, err), format!("{home}::{name}"));
		}
	}
	let variants = variants(abi, &types, &classes, &thrown);
	rust2_c::keys::variants(abi, &mut locked, |c, v| {
		variants.get(&(c.to_string(), v.to_string())).cloned()
	});
	// What each package's types, their variants and tables, and its errors take.
	let mut taken: BTreeMap<String, BTreeSet<String>> = classes.clone();
	for ((c, _), name) in &variants {
		let krate = (0..abi.api.enums.len())
			.find(|&i| abi.enumeration(i) == *c)
			.map(|i| &abi.api.enums[i].home.krate);
		taken
			.entry(krate.expect("a variant's enum").clone())
			.or_default()
			.insert(name.clone());
	}
	for (name, (home, _)) in &thrown {
		taken.entry(home.clone()).or_default().insert(name.clone());
	}
	// Each callback's table, `<name>Vtable_`, unless a name of its package takes that.
	let mut vtables = HashMap::new();
	for i in 0..abi.api.callbacks.len() {
		let krate = &abi.api.callbacks[i].home.krate;
		let names = taken.entry(krate.clone()).or_default();
		let mut vtable = format!("{}Vtable_", types[&abi.callback(i)]);
		while !names.insert(vtable.clone()) {
			vtable.push('_');
		}
		vtables.insert(abi.callback(i), vtable);
	}
	let shared = Shared {
		thrown,
		type_names: types,
		classes,
		variants,
		vtables,
		taken,
	};
	let mut files = Vec::new();
	let mut errors = Vec::new();
	let mut tuples = BTreeSet::new();
	let mut api_files = Vec::new();
	let mut rt = Gen::new(abi, &set, Packages::RT, &shared);
	rt.write_rt();
	for krate in &abi.api.crates {
		let mut g = Gen::new(abi, &set, krate, &shared);
		g.write();
		locked.append(&mut g.locked);
		errors.append(&mut g.errors);
		rt.holders.append(&mut g.holders);
		tuples.extend(g.tuples.iter().copied());
		let name = set.name(krate);
		locked.insert(format!("crate {krate}"), name.to_string());
		let doc = format!(
			"// Package {name} is the pub API of the crate {krate} in {packages}, over its C ABI\n\
			// through cgo, whose runtime links the static library rt/lib{p}_<goos>_<goarch>.a.\n",
			p = abi.prefix
		);
		api_files.push((files.len(), krate));
		files.push((format!("{name}/{name}.go"), g.file(&doc)));
		// Named so that no suffix is a `GOOS` or `GOARCH`, which would constrain it too.
		for (n, (condition, code)) in g.gated.iter().enumerate() {
			api_files.push((files.len(), krate));
			let code = code.trim_end();
			let file = format!(
				"// Code generated by rust2-ffi. DO NOT EDIT.\n\n//go:build {condition}\n\npackage {name}\n\n{code}\n"
			);
			files.push((format!("{name}/ffi_gated{n}.go"), file));
		}
		// No package name holds a `_` but at its end, so the helpers never take the API's file.
		files.push((format!("{name}/ffi_cgo.go"), g.conversions()));
	}
	errors.append(&mut rt.errors);
	if !errors.is_empty() {
		return Err(errors.join("\n"));
	}
	// Each link once every name is final; Go's show only the item's own name.
	for (at, krate) in api_files {
		files[at].1 = doc::links(&files[at].1, abi, |link| match link.text {
			Some(_) => None,
			None => doc_link(abi, &set, &shared, &locked, krate, link.target),
		});
	}
	for n in tuples {
		let params: Vec<String> = (0..n).map(|k| format!("T{k}")).collect();
		let fields: String = (0..n).map(|k| format!("\tV{k} T{k}\n")).collect();
		let _ = write!(
			rt.types,
			"// Tuple{n} is a Rust tuple of {n} elements.\ntype Tuple{n}[{} any] struct {{\n{fields}}}\n\n",
			params.join(", ")
		);
	}
	let (links, platform) = link(abi)?;
	files.push(("rt/rt.go".to_string(), rt.runtime(packages, contract, &links, module)));
	// `rt/rust2/std.h`, which `rt/<prefix>.h` includes, in a package `rt` imports, since
	// `go mod vendor` copies only the directories of imported packages.
	files.push((
		"rt/rust2/rust2.go".to_string(),
		"// Code generated by rust2-ffi. DO NOT EDIT.\n\n\
		// Package rust2 holds rust2/std.h, the C types every rust2 export's header includes.\n\
		package rust2\n"
			.to_string(),
	));
	files.push(("rt/platform.go".to_string(), platform));
	files.push(("rt/types.go".to_string(), rt.file("")));
	Ok(Output { files, names: locked })
}

/// The `#cgo LDFLAGS` lines linking each exported target's library, `rt/lib<prefix>_<goos>_<goarch>.a`,
/// and the system libraries it needs, and `rt/platform.go`, which fails to compile on any
/// other platform, so no build links without a library.
fn link(abi: &Abi<'_>) -> Result<(String, String), String> {
	let p = &abi.prefix;
	let mut lines = String::new();
	let mut constraints = Vec::new();
	for &(target, goos, goarch, not) in rust2_c::gate::GO_PLATFORMS {
		if !abi.api.targets.iter().any(|t| t == target) {
			continue;
		}
		let Some(libs) = abi.api.links.get(target) else {
			return Err(format!(
				"the staged API of {target} names no system libraries: stage it again with this rust2-ffi"
			));
		};
		let not = not.map(|os| format!(",!{os}")).unwrap_or_default();
		let mut flags = vec![format!("${{SRCDIR}}/lib{p}_{goos}_{goarch}.a")];
		flags.extend(libs.iter().cloned());
		// Then the glue's own, which rustc lists after its dependencies', dropping one that
		// repeats the last: on Android, the log the runtime's abort writes to (`std/android.rs`), which the
		// glue crate links.
		if goos == "android" && flags.last().map(String::as_str) != Some("-llog") {
			flags.push("-llog".to_string());
		}
		let _ = writeln!(lines, "#cgo {goos}{not},{goarch} LDFLAGS: {}", flags.join(" "));
		let not = not.replace(",!", " && !");
		constraints.push(format!("{goos}{not} && {goarch}"));
	}
	let only = match constraints.is_empty() {
		true => String::new(),
		false => format!("//go:build !({})\n\n", constraints.join(" || ")),
	};
	let platform = format!(
		"// Code generated by rust2-ffi. DO NOT EDIT.\n\n{only}package rt\n\n\
		// The export has no library for this platform, so nothing it declares would link.\n\
		var _ int = \"rust2-ffi exported no library of {p} for this GOOS and GOARCH\"\n"
	);
	Ok((lines, platform))
}

/// A call holding `object`'s handle as `h`, in the slot `s`, until it returns: through
/// `Count`, inlined, then `Contend` once calls contend for it, running `failed` once closed.
/// `slot` is the runtime's `Slot_`, as the package names it.
fn hold(slot: &str, object: &str, h: &str, s: &str, failed: &str) -> String {
	let failed = failed.replace('\n', "\n\t\t");
	format!(
		"{h}, {s} := {object}.Handle_.Count(), {slot}{{}}\nif {h} == nil {{\n\tif {h}, {s} = {object}.Handle_.Contend(); {h} == nil {{\n\t\t{failed}\n\t}}\n}}\ndefer unhold_({object}.Handle_, {s}, {object})"
	)
}

/// Each error type that is no exported type, named by its key as its C structs are, so two
/// types never share one, with its type and the crate it belongs to: the last of those
/// its types do, or the runtime for none. A name its package's types or runtime take
/// takes a trailing `_`.
fn thrown(abi: &Abi<'_>, classes: &BTreeMap<String, BTreeSet<String>>) -> BTreeMap<String, (String, Type)> {
	let api = abi.api;
	let all = (api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods))
		.chain(&api.functions);
	let mut keys = BTreeMap::new();
	for err in all.flat_map(Function::errors).map(strip_nested_refs) {
		// `()` is `std.ErrUnit`, and an exported type its own error.
		if matches!(
			err.base(),
			Type::Unit | Type::Record(_) | Type::Enum(_) | Type::Object(_)
		) {
			continue;
		}
		keys.entry(error_key(abi, &err)).or_insert(err);
	}
	let mut thrown = BTreeMap::new();
	let mut names = BTreeMap::new();
	for (key, err) in keys {
		let home = last(abi, &err);
		let types = classes.get(&home);
		let taken =
			|name: &str| types.is_some_and(|types| types.contains(name)) || (home == Packages::RT && taken(name));
		let name = abi::claim(
			names.entry(home.clone()).or_default(),
			taken,
			&format!("{}Error", pascal(&key)),
			key,
		);
		thrown.insert(name, (home, err));
	}
	thrown
}

/// The Go name of each variant of each enum, by its C name and the variant's: the enum's
/// name then the variant's, unless another type, error, or variant of its package takes it.
fn variants(
	abi: &Abi<'_>,
	types: &HashMap<String, String>,
	classes: &BTreeMap<String, BTreeSet<String>>,
	thrown: &BTreeMap<String, (String, Type)>,
) -> HashMap<(String, String), String> {
	let api = abi.api;
	let mut variants = HashMap::new();
	for krate in &api.crates {
		let enums = (0..api.enums.len()).filter(|&i| api.enums[i].home.krate == *krate);
		let mut keys: Vec<(String, String)> = (enums)
			.flat_map(|i| {
				api.enums[i]
					.variants
					.iter()
					.map(move |v| (abi.enumeration(i), v.name.clone()))
			})
			.collect();
		keys.sort();
		let names = (keys.iter())
			.map(|(c, variant)| format!("{}{}", types[c], pascal(variant)))
			.collect();
		let taken = classes.get(krate);
		let names = abi::unique(names, |name| {
			taken.is_some_and(|taken| taken.contains(name)) || thrown.get(name).is_some_and(|(home, _)| home == krate)
		});
		variants.extend(keys.into_iter().zip(names));
	}
	variants
}

/// The last crate, in dependency order, any type within `ty` belongs to, or the runtime's
/// key for none.
fn last(abi: &Abi<'_>, ty: &Type) -> String {
	let api = abi.api;
	let rank = |k: &str| api.crates.iter().position(|c| c == k);
	let mut last = Packages::RT.to_string();
	crate::ir::each(ty, &mut |ty| {
		let krate = match ty {
			Type::Record(i) => &api.records[*i].home.krate,
			Type::Enum(i) => &api.enums[*i].home.krate,
			Type::Object(i) => &api.objects[*i].home.krate,
			Type::Callback(i, _) => &api.callbacks[*i].home.krate,
			_ => return,
		};
		if rank(krate) > rank(&last) {
			last = krate.clone();
		}
	});
	last
}

/// Each exported type's Go name, of those by C name in `types`, by package.
fn classes(abi: &Abi<'_>, types: &HashMap<String, String>) -> BTreeMap<String, BTreeSet<String>> {
	let api = abi.api;
	let mut classes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
	let names = (0..api.records.len()).map(|i| (abi.record(i), &api.records[i].home));
	let names = names.chain((0..api.enums.len()).map(|i| (abi.enumeration(i), &api.enums[i].home)));
	let names = names.chain((0..api.objects.len()).map(|i| (abi.object(i), &api.objects[i].home)));
	let names = names.chain((0..api.callbacks.len()).map(|i| (abi.callback(i), &api.callbacks[i].home)));
	for (c, home) in names {
		classes.entry(home.krate.clone()).or_default().insert(types[&c].clone());
	}
	classes
}

/// The C name `c` of an item shown as `shown`, belonging to `home`, without the prefix and
/// the segments outside its crate.
fn rest<'c>(prefix: &str, c: &'c str, shown: &[String], home: &Home) -> &'c str {
	let bare = &c[prefix.len() + 1..];
	let outside = shown[1..home.outside].join("_");
	match outside.is_empty() {
		true => bare,
		false => (bare.strip_prefix(&outside))
			.and_then(|rest| rest.strip_prefix('_'))
			.unwrap_or_else(|| panic!("`{c}` starts with `{outside}`")),
	}
}

/// The name the generated code imports the generated package `name` by, which no local,
/// predeclared name, or other import takes: no parameter's name holds a `_` but at its
/// end, and no other local starts `p_`.
fn alias(name: &str) -> String {
	format!("p_{name}")
}

/// Whether Go reads `name` as a keyword.
fn keyword(name: &str) -> bool {
	KEYWORDS.contains(&name)
}

/// The names the runtime's package declares, besides its `Tuple<N>` generics, which a type
/// of its own would clash with.
const TAKEN: &[&str] = &[
	"Bound",
	"BoundUnbounded",
	"BoundIncluded",
	"BoundExcluded",
	"Handle_",
	"Slot_",
	"GoCall_",
	"GoRelease_",
];

/// Whether the runtime's package takes the Go name `name`: one of [`TAKEN`], or a tuple's
/// generic, `Tuple<N>`.
fn taken(name: &str) -> bool {
	abi::is_tuple_name(name) || TAKEN.contains(&name)
}

/// Whether the Go code `code` names the package `name`.
fn uses(code: &str, name: &str) -> bool {
	let needle = format!("{name}.");
	code.match_indices(&needle).any(|(at, _)| {
		!code[..at]
			.chars()
			.next_back()
			.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
	})
}

/// A Go function: its doc comment, receiver, name, parameters, results, and body.
struct Method {
	key: Option<String>,
	docs: String,
	receiver: Option<String>,
	name: String,
	/// Its type parameters, as `[T any]`, or empty for none.
	generics: String,
	params: Vec<(String, String)>,
	results: Vec<String>,
	body: String,
	/// The name its failed checks' errors and its holder give it, as `Type.Member`, which a
	/// method its type renames then follows.
	host: Option<Host>,
}

/// A method's name in what a failed check reports: its type's and its own, and the C name
/// `<prefix>_status_holder` gives a borrow it holds, if it has one.
struct Host {
	ty: String,
	member: String,
	held: Option<String>,
}

impl Method {
	fn signature(&self) -> String {
		let params: Vec<String> = self.params.iter().map(|(n, ty)| format!("{n} {ty}")).collect();
		let results = match &self.results[..] {
			[] => String::new(),
			[one] => format!(" {one}"),
			many => format!(" ({})", many.join(", ")),
		};
		format!("{}{}({}){results}", self.name, self.generics, params.join(", "))
	}

	/// Whether go vet reports it, as [`vetted`] says, on a type that is an `error` or not.
	fn vetted(&self, error: bool) -> bool {
		let params: Vec<&str> = self.params.iter().map(|(_, ty)| ty.as_str()).collect();
		let results: Vec<&str> = self.results.iter().map(String::as_str).collect();
		vetted(&self.name, &params, &results, error)
	}

	fn write(&self) -> String {
		let receiver = match &self.receiver {
			Some(r) => format!("({r}) "),
			None => String::new(),
		};
		format!(
			"{}func {receiver}{} {{\n{}\n}}\n\n",
			docs(self.docs.trim(), None, ""),
			self.signature(),
			indent(&self.body)
		)
	}
}

struct Gen<'a> {
	locked: BTreeMap<String, String>,
	abi: &'a Abi<'a>,
	set: &'a Packages,
	/// The crate whose package this is, or [`Packages::RT`].
	pkg: &'a str,
	/// The types, then the package's functions and constants, then the helpers by name,
	/// then the functions Go exports to C.
	types: String,
	top: String,
	/// The constants only some of the targets Go links have, by the build constraint of the
	/// file holding them, which compiles only for those.
	gated: BTreeMap<String, String>,
	helpers: BTreeMap<String, String>,
	exports: String,
	/// The C declarations of what Go exports, and the definitions of the calls' shims, for
	/// the preamble.
	decls: Vec<String>,
	/// The name of each call's shim the preamble defines.
	shims: BTreeSet<String>,
	/// Each closure type's trampoline, by its Go type.
	closures: HashMap<Closure, String>,
	/// The arity of each tuple type the package names.
	tuples: BTreeSet<usize>,
	/// Each package-level Go name, with what claimed it.
	names: BTreeMap<String, String>,
	/// Each exported type's Go name, by its C name.
	type_names: &'a HashMap<String, String>,
	/// Each exported type's Go name, by package.
	classes: &'a BTreeMap<String, BTreeSet<String>>,
	/// Each enum's variant's Go name, by the enum's C name and the variant's.
	variants: &'a HashMap<(String, String), String>,
	/// Each callback's table's Go name, by the callback's C name.
	vtables: &'a HashMap<String, String>,
	/// The other packages the package's items name, by crate.
	imports: BTreeSet<String>,
	errors: Vec<String>,
	/// What holds a borrow each function's call takes past it, as an error names it, by
	/// the function's C name, which `<prefix>_status_holder` gives: the runtime's package
	/// gathers every package's.
	holders: BTreeMap<String, String>,
	/// The struct each error type that is no exported type returns as, by name, with the
	/// crate it belongs to.
	thrown: &'a BTreeMap<String, (String, Type)>,
	/// The Go type a [`Type::Payload`] stands for in the function being written: its type
	/// parameter, or `any` in a method, which Go gives none.
	payload: String,
}

/// The names every package's generator shares.
struct Shared {
	thrown: BTreeMap<String, (String, Type)>,
	type_names: HashMap<String, String>,
	classes: BTreeMap<String, BTreeSet<String>>,
	variants: HashMap<(String, String), String>,
	/// Each callback's table's Go name, by the callback's C name.
	vtables: HashMap<String, String>,
	/// The names each package's types, their variants and tables, and its errors take.
	taken: BTreeMap<String, BTreeSet<String>>,
}

impl<'a> Gen<'a> {
	fn new(abi: &'a Abi<'a>, set: &'a Packages, pkg: &'a str, shared: &'a Shared) -> Self {
		let names = (shared.taken.get(pkg).into_iter().flatten())
			.map(|name| (name.clone(), "a type".to_string()))
			.collect();
		Self {
			locked: BTreeMap::new(),
			abi,
			set,
			pkg,
			types: String::new(),
			top: String::new(),
			gated: BTreeMap::new(),
			helpers: BTreeMap::new(),
			exports: String::new(),
			decls: Vec::new(),
			shims: BTreeSet::new(),
			closures: HashMap::new(),
			tuples: BTreeSet::new(),
			names,
			type_names: &shared.type_names,
			classes: &shared.classes,
			variants: &shared.variants,
			vtables: &shared.vtables,
			imports: BTreeSet::new(),
			errors: Vec::new(),
			holders: BTreeMap::new(),
			thrown: &shared.thrown,
			payload: String::new(),
		}
	}

	/// The package's file of its items, opening with `doc`.
	fn file(&self, doc: &str) -> String {
		let name = self.set.name(self.pkg);
		let mut body = String::new();
		body.push_str(&self.types);
		body.push_str(&self.top);
		for helper in self.helpers.values() {
			body.push_str(helper);
		}
		body.push_str(&self.exports);
		let mut out = format!("// Code generated by rust2-ffi. DO NOT EDIT.\n\n{doc}package {name}\n\n");
		// The runtime's types need no C.
		if self.pkg != Packages::RT {
			let p = &self.abi.prefix;
			let _ = write!(
				out,
				"/*\n#cgo CFLAGS: -I${{SRCDIR}}/../rt\n#include <stdlib.h>\n#include \"{p}.h\"\n\n"
			);
			for decl in &self.decls {
				out.push_str(decl);
				out.push('\n');
			}
			out.push_str("*/\nimport \"C\"\n\n");
		}
		let code: String = (body.lines())
			.filter(|line| !line.trim_start().starts_with("//"))
			.collect::<Vec<_>>()
			.join("\n");
		let mut imports: Vec<String> = (STD.iter())
			.filter(|(name, _)| uses(&code, name))
			.map(|(_, path)| format!("\t\"{path}\""))
			.collect();
		imports.sort();
		let mut ours: Vec<String> = (self.imports.iter())
			.map(|krate| {
				let (name, path) = &self.set.by_crate[krate];
				format!("\t{} \"{path}\"", alias(name))
			})
			.collect();
		ours.sort();
		if !imports.is_empty() && !ours.is_empty() {
			imports.push(String::new());
		}
		imports.extend(ours);
		if !imports.is_empty() {
			let _ = write!(out, "import (\n{}\n)\n\n", imports.join("\n"));
		}
		out.push_str(&body);
		while out.ends_with("\n\n") {
			out.pop();
		}
		out
	}

	/// The package's copy of what converts the export's C types, which cgo makes its own.
	fn conversions(&self) -> String {
		let name = self.set.name(self.pkg);
		let rt = &self.set.by_crate[Packages::RT].1;
		let std = &self.set.by_crate[Packages::STD].1;
		let p = &self.abi.prefix;
		let mut out = format!(
			"// Code generated by rust2-ffi. DO NOT EDIT.\n\n\
			package {name}\n\n\
			/*\n#cgo CFLAGS: -I${{SRCDIR}}/../rt\n#include <stdlib.h>\n#include \"{p}.h\"\n*/\nimport \"C\"\n\n\
			import (\n\t\"context\"\n\t\"runtime\"\n\t\"runtime/cgo\"\n\t\"unicode/utf8\"\n\t\"unsafe\"\n\n\t\"{rt}\"\n\tstd \"{std}\"\n)\n\n\
			// The runtime's names for the export's C types and functions.\n\
			type (\n\tcBuf           = C.std_buf\n\tcWaker         = C.std_waker\n\tcForeignFuture = C.std_foreign_future\n\tcForeignReader = C.std_foreign_reader\n\tcU128          = C.std_u128\n\tcDuration      = C.std_duration\n\tcIpv4Addr      = C.std_ipv4_addr\n\tcIpv6Addr      = C.std_ipv6_addr\n\tcIpAddr        = C.std_ip_addr\n\tcSocketAddrV4  = C.std_socket_addr_v4\n\tcSocketAddrV6  = C.std_socket_addr_v6\n\tcSocketAddr    = C.std_socket_addr\n)\n\n\
			var (\n\tgoCall     = (*[0]byte)(rt.GoCall_())\n\tgoRelease  = (*[0]byte)(rt.GoRelease_())\n\tgoPoll     = (*[0]byte)(rt.GoPoll_())\n\tgoPollSlot = (*[0]byte)(rt.GoPollSlot_())\n\tgoRead     = (*[0]byte)(rt.GoRead_())\n\tgoSeek     = (*[0]byte)(rt.GoSeek_())\n)\n\n\
			func cBufFree(buf cBuf) {{\n\tC.{p}_buf_free(buf)\n}}\n\n\
			// cBufCopy is a copy of s Rust owns, as a closure returns it.\n\
			func cBufCopy(s string) cBuf {{\n\treturn C.{p}_buf_copy(bufString_(s))\n}}\n\n"
		);
		out.push_str(CONVERSIONS);
		if self.abi.api.payloads() {
			let _ = write!(
				out,
				"\n// payloadFuture_ is run as a future Rust polls, as future_ is, whose payload is its result,\n\
				// or the panic that took its place.\n\
				func payloadFuture_[T any](ctx context.Context, run func(context.Context) T) C.{p}_payload_future {{\n\
				\treturn C.{p}_payload_future{{poll: goPollPayload, free: goRelease, data: give_(rt.PayloadPollable_(ctx, run))}}\n}}\n\n\
				// payloadOut_ is the result of a payload Rust handed back, which a Go function made: the\n\
				// panic that took its place raised again.\n\
				func payloadOut_[T any](p C.{p}_payload) T {{\n\treturn rt.PayloadOut_[T](p.data, p.tag)\n}}\n\n\
				var goPollPayload = (*[0]byte)(rt.GoPollPayload_())\n"
			);
		}
		out
	}

	/// The runtime's package, which checks the library's contract once it loads.
	fn runtime(&self, packages: &str, contract: u64, links: &str, module: &str) -> String {
		let p = &self.abi.prefix;
		let upper = p.to_uppercase();
		let go = format!("{p}Go");
		let std_abi = rust2_c::glue::STD_ABI;
		// What a future of a payload, which only an export taking one declares, polls and
		// hands back. Its tag is a byte of C memory this package allocates once, so each
		// export's runtime has its own: a Go pointer may not be stored in Rust's memory, and a
		// preamble beside an `//export` may define no C static.
		let (payload_c, payload_go) = match self.abi.api.payloads() {
			false => (String::new(), String::new()),
			true => (
				format!("extern bool {go}_poll_payload(void *data, std_waker waker, {p}_payload *out);\n"),
				format!(
					"\n// GoPollPayload_ is the C function polling what PayloadPollable_ made, for the generated\n\
					// packages' futures of a payload.\n\
					func GoPollPayload_() unsafe.Pointer {{\n\treturn unsafe.Pointer(C.{go}_poll_payload)\n}}\n\n\
					// PayloadOut_ is the result of the payload of data and tag, which Rust handed back and\n\
					// the caller now owns, released here: the panic that took its place raised again. A\n\
					// payload Go did not make, or of another type, panics. For the generated packages.\n\
					func PayloadOut_[T any](data, tag unsafe.Pointer) T {{\n\
					\tif data == nil || tag != payloadTag_ {{\n\t\tpanic(\"a payload Rust handed back is not one Go made\")\n\t}}\n\
					\toutcome, ok := given_(data).(*outcome_[T])\n\trelease_(data)\n\
					\tif !ok {{\n\t\tpanic(\"a payload Rust handed back is not of the type the call returns\")\n\t}}\n\
					\treturn outcome.result()\n}}\n\n\
					//export {go}_poll_payload\nfunc {go}_poll_payload(data unsafe.Pointer, waker cWaker, out *C.{p}_payload) C.bool {{\n\
					\tp := given_(data).(*pollable_)\n\tif !p.poll(waker) {{\n\t\treturn false\n\t}}\n\
					\t*out = C.{p}_payload{{data: give_(p.outcome), free: goRelease, tag: payloadTag_}}\n\treturn true\n}}\n\n\
					// payloadTag_ tells the payloads this runtime made from others' before their data is read.\n\
					var payloadTag_ = C.malloc(1)\n"
				),
			),
		};
		let std = std_module();
		let holder_cases: String = (self.holders.iter())
			.map(|(c, holder)| format!("\tcase \"{c}\":\n\t\treturn \"{holder}\"\n"))
			.collect();
		let mut out = format!(
			"// Code generated by rust2-ffi. DO NOT EDIT.\n\n\
			// Package rt is what the Go packages of the pub API of {packages} share: the handles\n\
			// objects own, the library they link, and the types of no crate's.\n\
			package rt\n\n\
			/*\n#cgo CFLAGS: -I${{SRCDIR}}\n{links}#include <stdlib.h>\n#include \"{p}.h\"\n\n\
			extern void {go}_call(void *data);\nextern void {go}_release(void *data);\nextern bool {go}_poll(void *data, std_waker waker);\nextern bool {go}_poll_slot(void *data, std_waker waker, void *slot);\n\
			extern bool {go}_read(void *data, uint8_t *buf, size_t len, size_t *n, std_buf *err);\n\
			extern bool {go}_seek(void *data, int whence, int64_t offset, uint64_t *position, std_buf *err);\n\
			extern bool {p}_close_drain(const void *handle);\n{payload_c}\n\
			// What frees and shares a buffer of any export's library, through its owner's vtable,\n\
			// for the std package, which serves every export's.\n\
			static void {go}_owners_free(std_buf *bufs, size_t n) {{\n\tfor (size_t i = 0; i < n; i++) {{\n\t\tvoid *owner = bufs[i].owner;\n\t\t(*(const std_vtable *const *)owner)->free(owner);\n\t}}\n}}\n\n\
			static void *{go}_owner_share(void *owner) {{\n\treturn (*(const std_vtable *const *)owner)->share(owner);\n}}\n\n\
			// The header's contract, read through C: cgo built by clang reads a uint64_t macro\n\
			// with its top bit set as a negative constant.\n\
			static uint64_t {go}_header_contract(void) {{\n\treturn {upper}_CONTRACT;\n}}\n\n\
			static void {go}_waker_wake(std_waker w) {{\n\tif (w.wake != NULL) {{\n\t\tw.wake(w.data);\n\t}}\n}}\n\n\
			static void {go}_waker_drop(std_waker w) {{\n\tif (w.drop != NULL) {{\n\t\tw.drop(w.data);\n\t}}\n}}\n\
			*/\nimport \"C\"\n\n\
			import (\n\t\"context\"\n\t\"errors\"\n\t\"io\"\n\t\"runtime\"\n\t\"runtime/cgo\"\n\t\"sync\"\n\t\"sync/atomic\"\n\t\"unsafe\"\n\n\t_ \"{module}/rt/rust2\"\n\tstd \"{std}\"\n)\n\n\
			type (\n\tcBuf   = C.std_buf\n\tcWaker = C.std_waker\n)\n\n\
			var (\n\tgoCall    = (*[0]byte)(C.{go}_call)\n\tgoRelease = (*[0]byte)(C.{go}_release)\n\tgoPoll    = (*[0]byte)(C.{go}_poll)\n\tgoRead    = (*[0]byte)(C.{go}_read)\n\tgoSeek    = (*[0]byte)(C.{go}_seek)\n)\n\n\
			func cBufFree(buf cBuf) {{\n\tC.{p}_buf_free(buf)\n}}\n\n\
			// cBufCopy is a copy of s Rust owns, as a reader's error returns it.\n\
			func cBufCopy(s string) cBuf {{\n\tif len(s) == 0 {{\n\t\treturn C.{p}_buf_copy(cBuf{{}})\n\t}}\n\treturn C.{p}_buf_copy(cBuf{{ptr: (*C.uint8_t)(unsafe.Pointer(unsafe.StringData(s))), len: C.size_t(len(s))}})\n}}\n\n\
			func cWakerWake(w cWaker) {{\n\tC.{go}_waker_wake(w)\n}}\n\n\
			func cWakerDrop(w cWaker) {{\n\tC.{go}_waker_drop(w)\n}}\n\n\
			// cCloseDrain runs what other threads left this thread, for a Close waiting on another's\n\
			// undecided drop, given nil, or for one of raw refused: whether to try again.\n\
			func cCloseDrain(raw unsafe.Pointer) bool {{\n\treturn bool(C.{p}_close_drain(raw))\n}}\n\n\
			// Go packages and a library from different builds must not mix: checked when the\n\
			// runtime loads, before any other call.\n\
			func init() {{\n\tif C.{p}_contract() != 0x{contract:016x} || C.{go}_header_contract() != 0x{contract:016x} {{\n\t\tpanic(\"the Go of {p} and the library are from different builds\")\n\t}}\n\tif C.{p}_std_abi() != {std_abi} || C.{upper}_STD_ABI != {std_abi} || std.ABI != {std_abi} {{\n\t\tpanic(\"the Go of {p} and the library use different std ABIs\")\n\t}}\n\ttarget_ = uint64(C.{p}_target())\n\
			\tstd.Owners_(func(bufs unsafe.Pointer, n int) {{\n\t\tC.{go}_owners_free((*C.std_buf)(bufs), C.size_t(n))\n\t}}, func(owner unsafe.Pointer) unsafe.Pointer {{\n\t\treturn C.{go}_owner_share(owner)\n\t}})\n}}\n\n\
			// target_ is the index of the library's target among those the packages serve.\n\
			var target_ uint64\n\n\
			// On_ panics unless the library's target is among those of on, as the item what is.\n\
			func On_(on uint64, what string) {{\n\tif on>>target_&1 == 0 {{\n\t\tpanic(what + \": it is not on this library's target\")\n\t}}\n}}\n\n\
			// Supported_ is the error a call of what returns, matching errors.ErrUnsupported,\n\
			// unless the library's target is among those of on, as the item what is.\n\
			func Supported_(on uint64, what string) error {{\n\tif on>>target_&1 == 0 {{\n\t\treturn std.Check_(what, \"it is not on this library's target\", 0)\n\t}}\n\treturn nil\n}}\n\n\
			// Status_ is the error a call of what returns, given the status it wrote and the C\n\
			// name of what holds the borrow it met, if any, which its shim read in the same\n\
			// crossing, as the goroutine may run on another thread after: nil for no status.\n\
			func Status_(status int32, holder string, what string) error {{\n\tif status == 0 {{\n\t\treturn nil\n\t}}\n\tmessage := C.GoString(C.{p}_status_message(C.std_status(status)))\n\tif holder != \"\" {{\n\t\tmessage += \" by \" + holder_(holder)\n\t}}\n\treturn std.Check_(what, message, status)\n}}\n\n\
			// holder_ is what holds the borrow a failed check met, by the C function\n\
			// <prefix>_status_holder names: the call Go made, or for one Go names no other way,\n\
			// its C name.\n\
			func holder_(c string) string {{\n\tswitch c {{\n{holder_cases}\t}}\n\treturn c\n}}\n\n\
			//export {go}_call\nfunc {go}_call(data unsafe.Pointer) {{\n\tgiven_(data).(func())()\n}}\n\n\
			//export {go}_release\nfunc {go}_release(data unsafe.Pointer) {{\n\trelease_(data)\n}}\n\n\
			//export {go}_poll\nfunc {go}_poll(data unsafe.Pointer, waker cWaker) C.bool {{\n\treturn C.bool(given_(data).(*pollable_).poll(waker))\n}}\n\n\
			// {go}_poll_slot polls what SlotPollable_ made, for every future of a value: each C struct\n\
			// of one differs only in the type its slot points to.\n\
			//export {go}_poll_slot\nfunc {go}_poll_slot(data unsafe.Pointer, waker cWaker, slot unsafe.Pointer) C.bool {{\n\
			\tp := given_(data).(*pollable_)\n\tif !p.poll(waker) {{\n\t\treturn false\n\t}}\n\tp.deliver(slot)\n\treturn true\n}}\n\n\
			// GoPollSlot_ is the C function polling what SlotPollable_ made, for the generated packages.\n\
			func GoPollSlot_() unsafe.Pointer {{\n\treturn unsafe.Pointer(C.{go}_poll_slot)\n}}\n\n\
			//export {go}_read\nfunc {go}_read(data unsafe.Pointer, buf *C.uint8_t, n C.size_t, read *C.size_t, err *cBuf) C.bool {{\n\
			\tgot, e := given_(data).(*reader_).read(unsafe.Slice((*byte)(unsafe.Pointer(buf)), int(n)))\n\
			\tif e != nil {{\n\t\t*err = cBufCopy(e.Error())\n\t\treturn false\n\t}}\n\
			\t*read = C.size_t(got)\n\treturn true\n}}\n\n\
			//export {go}_seek\nfunc {go}_seek(data unsafe.Pointer, whence C.int, offset C.int64_t, position *C.uint64_t, err *cBuf) C.bool {{\n\
			\tat, e := given_(data).(*reader_).seek(int64(offset), int(whence))\n\
			\tif e != nil {{\n\t\t*err = cBufCopy(e.Error())\n\t\treturn false\n\t}}\n\
			\t*position = C.uint64_t(at)\n\treturn true\n}}\n\n"
		);
		out.push_str(RUNTIME);
		out.push_str(&payload_go);
		out
	}

	/// The statement that panics unless the library's target is among those of `on`, as the
	/// item `what` is, or none if it is on every target.
	fn on(&mut self, on: On, what: &str) -> Option<String> {
		let api = self.abi.api;
		if api.everywhere(on) {
			return None;
		}
		let check = self.qualify(Packages::RT, "On_");
		Some(format!("{check}({}, \"{what}\")", on.0 & api.all().0))
	}

	/// The Go name of `name`, an item of `krate`'s package, from this package: imported, or
	/// its own.
	fn qualify(&mut self, krate: &str, name: &str) -> String {
		if krate == self.pkg {
			return name.to_string();
		}
		self.imports.insert(krate.to_string());
		format!("{}.{name}", alias(self.set.name(krate)))
	}

	/// The crate an exported type belongs to, and its Go name there.
	fn named(&self, ty: &Type) -> (&'a str, String) {
		let abi = self.abi;
		let api = abi.api;
		let (krate, c) = match ty {
			Type::Record(i) => (&api.records[*i].home.krate, abi.record(*i)),
			Type::Enum(i) => (&api.enums[*i].home.krate, abi.enumeration(*i)),
			Type::Object(i) => (&api.objects[*i].home.krate, abi.object(*i)),
			Type::Callback(i, _) => (&api.callbacks[*i].home.krate, abi.callback(*i)),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => return (Packages::RT, self.class(&abi.range(ty))),
			other => unreachable!("{other:?} is no exported type"),
		};
		(krate, self.type_names[&c].clone())
	}

	/// The Go name of an exported type from this package.
	fn qualified(&mut self, ty: &Type) -> String {
		let (krate, name) = self.named(ty);
		self.qualify(krate, &name)
	}

	/// A C name without the prefix.
	fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// The call of the C function `c` with `args`, an argument for each parameter in `params`
	/// but an out: the statements making it, and the expression of its value, empty for none.
	///
	/// A Go pointer passed to C moves to the heap, as C may call back into Go and grow the
	/// stack it pointed into. So a call passing one goes through a shim the preamble adds,
	/// which takes each value C reads by value and passes C a pointer to its own copy, and
	/// returns what C writes: a C local never moves, and cgo returns a value into the moved
	/// stack. The statements bind each out `n` to `c_<n>_`, the status to `c_status_`, and a
	/// future's handle to `f_`, and write a value C writes back to `c_<n>_`.
	fn call(&mut self, c: &str, params: &[(String, Ty)], ret: &Ty, args: &[String]) -> (String, String) {
		let args = args.join(", ");
		if !params
			.iter()
			.any(|(_, ty)| matches!(ty, Ty::In(_) | Ty::Out(_) | Ty::InOut(_)))
		{
			return (String::new(), format!("C.{c}({args})"));
		}
		let p = &self.abi.prefix;
		let bare = self.bare(c);
		let name = format!("{p}GoCall_{bare}");
		let returned = format!("{p}GoReturned_{bare}");
		// What the shim returns: C's value as `value`, then what each parameter writes, as
		// `status` or by its position, with the Go statement binding it.
		let mut fields: Vec<(String, Ty, Option<String>)> = Vec::new();
		if !matches!(ret, Ty::Void) {
			fields.push(("value".to_string(), ret.clone(), None));
		}
		for (i, (n, ty)) in params.iter().enumerate() {
			let (field, inner, bind) = match ty {
				Ty::Out(inner) => match **inner {
					Ty::Status => ("status".to_string(), inner, "c_status_ :=".to_string()),
					Ty::Future(_) => (format!("p{i}"), inner, "f_ =".to_string()),
					_ => (format!("p{i}"), inner, format!("c_{n}_ :=")),
				},
				Ty::InOut(inner) => (format!("p{i}"), inner, format!("c_{n}_ =")),
				_ => continue,
			};
			fields.push((field, (**inner).clone(), Some(bind)));
		}
		// A status comes with the C name of what holds the borrow its check met, read in the
		// same crossing, since `<prefix>_status_holder` is the thread's, and the goroutine may
		// run on another thread once the call returns.
		let checked = fields.iter().any(|(field, _, _)| field == "status");
		// No result returns nothing, and a lone one returns by itself, as `r`; more return in a
		// struct.
		let lone = fields.len() == 1 && !checked;
		let place = |field: &str| match lone {
			true => "r".to_string(),
			false => format!("r.{field}"),
		};
		let shim = format!("C.{name}({args})");
		let (stmts, value) = match &fields[..] {
			[] | [(_, _, None)] => (String::new(), shim),
			[(_, _, Some(bind))] if !checked => (format!("{bind} {shim}"), String::new()),
			fields => {
				let mut stmts = vec![format!("c_ret_ := {shim}")];
				let mut value = String::new();
				for (field, _, bind) in fields {
					match bind {
						Some(bind) => stmts.push(format!("{bind} c_ret_.{field}")),
						None => value = format!("c_ret_.{field}"),
					}
				}
				(stmts.join("\n"), value)
			}
		};
		if !self.shims.insert(name.clone()) {
			return (stmts, value);
		}
		// The shim's parameters and C's arguments, by position, since a Rust name may be a C
		// name the shim uses, such as `c`'s own.
		let mut decls = Vec::new();
		let mut passed = Vec::new();
		let mut back = String::new();
		for (i, (_, ty)) in params.iter().enumerate() {
			match ty {
				Ty::Out(inner) if matches!(**inner, Ty::Status) => passed.push(format!("&{}", place("status"))),
				Ty::Out(_) => passed.push(format!("&{}", place(&format!("p{i}")))),
				Ty::In(inner) | Ty::InOut(inner) => {
					decls.push(rust2_c::header::decl(self.abi, inner, &format!("arg{i}")));
					passed.push(format!("&arg{i}"));
					if matches!(ty, Ty::InOut(_)) {
						back.push_str(&format!("\t{} = arg{i};\n", place(&format!("p{i}"))));
					}
				}
				ty => {
					decls.push(rust2_c::header::decl(self.abi, ty, &format!("arg{i}")));
					passed.push(format!("arg{i}"));
				}
			}
		}
		let decls = match decls.is_empty() {
			true => "void".to_string(),
			false => decls.join(", "),
		};
		let made = format!("{c}({});", passed.join(", "));
		let made = match matches!(ret, Ty::Void) {
			true => made,
			false => format!("{} = {made}", place("value")),
		};
		if fields.is_empty() {
			self.decls
				.push(format!("static inline void {name}({decls}) {{\n\t{made}\n}}\n"));
			return (stmts, value);
		}
		let (r, typedef) = match lone {
			true => (rust2_c::header::decl(self.abi, &fields[0].1, ""), String::new()),
			false => {
				let mut members: String = (fields.iter())
					.map(|(field, ty, _)| format!("\t{};\n", rust2_c::header::decl(self.abi, ty, field)))
					.collect();
				if checked {
					members.push_str("\tconst char *holder;\n");
				}
				(
					returned.clone(),
					format!("typedef struct {{\n{members}}} {returned};\n\n"),
				)
			}
		};
		let held = match checked {
			true => format!("\tif (r.status != 0) {{\n\t\tr.holder = {p}_status_holder();\n\t}}\n"),
			false => String::new(),
		};
		// Zeroed, so Go never reads a stale pointer from what C left unwritten.
		self.decls.push(format!(
			"{typedef}static inline {r} {name}({decls}) {{\n\t{r} r = {{0}};\n\t{made}\n{back}{held}\treturn r;\n}}\n"
		));
		(stmts, value)
	}

	/// The C shim dropping the value of the object `c`'s handle, which Rust checks, then,
	/// given the handle's state, freeing the handle if the drop passed: a close in one
	/// crossing, which stores closed to the state as the drop commits, so a close waiting on
	/// it returns before any `Drop` runs.
	fn close_c(&mut self, c: &str) -> String {
		let c_ = rust2_c::abi::stem(c);
		let p = &self.abi.prefix;
		let name = format!("{p}GoClose_{}", self.bare(c));
		let handle = Ty::Handle {
			name: c.to_string(),
			constant: false,
		};
		let decl = rust2_c::header::decl(self.abi, &handle, "self");
		let status = rust2_c::header::decl(self.abi, &Ty::Status, "");
		let committed = format!("{p}GoCommitted");
		if self.shims.insert(committed.clone()) {
			self.decls.push(format!(
				"static void {committed}(void *state) {{\n\t__atomic_store_n((int64_t *)state, 1, __ATOMIC_RELEASE);\n}}\n"
			));
		}
		// The status and holder come back by value, as a call's do, so Go's locals stay on its
		// stack: passing the address of one to cgo would put it on the heap at every close.
		let closed = format!("{p}GoClosed");
		if self.shims.insert(closed.clone()) {
			self.decls.push(format!(
				"typedef struct {{\n\t{status} status;\n\tconst char *holder;\n}} {closed};\n"
			));
		}
		self.decls.push(format!(
			"extern void {c_}_drop_signal({decl}, {status} *status, void (*commit)(void *), void *data);\n\
			static inline {closed} {name}({decl}, int64_t *state) {{\n\t{closed} r = {{0}};\n\t{c_}_drop_signal(self, &r.status, state ? {committed} : NULL, state);\n\tif (r.status != 0) {{\n\t\tr.holder = {p}_status_holder();\n\t}} else if (state) {{\n\t\t{c_}_free(self);\n\t}}\n\treturn r;\n}}\n"
		));
		name
	}

	/// The call of `sig` with `args`, as [`Self::call`] makes it.
	fn call_sig(&mut self, sig: &abi::Sig, args: &[String]) -> (String, String) {
		self.call(&sig.name, &sig.params, &sig.ret, args)
	}

	/// The Go name of the runtime's C type `c`, such as a range's.
	fn class(&self, c: &str) -> String {
		pascal(self.bare(c))
	}

	/// The Go names of parameters, each [`local`], kept apart as [`abi::distinct`] keeps them.
	fn locals(&self, params: &[Param]) -> Vec<String> {
		abi::distinct(params, local, |_| false)
	}

	/// The package-level Go name `what` takes, `name` unless that is taken.
	fn claim(&mut self, name: &str, what: String) -> String {
		let rt = self.pkg == Packages::RT;
		abi::claim(&mut self.names, |name| rt && taken(name), name, what)
	}

	/// Asserts that no two members of the type `rust` share a Go name, as
	/// [`abi::assert_apart`] does.
	fn distinct(&self, rust: &str, members: &[String]) {
		abi::assert_apart(rust, "Go", members, |a, b| a == b);
	}

	/// The Go type of `ty`, as a value, a parameter, or a result.
	fn go(&mut self, ty: &Type) -> String {
		match ty {
			Type::I128 => self.qualify(Packages::STD, "I128"),
			Type::NonZeroU128 => self.qualify(Packages::STD, "NonZeroU128"),
			Type::NonZeroI128 => self.qualify(Packages::STD, "NonZeroI128"),
			Type::Result(ok, err) => {
				let (ok, err) = (self.go_held(ok), self.go_held(err));
				format!("{}[{ok}, {err}]", self.qualify(Packages::STD, "Result"))
			}
			// Its error, for a `Result`, is any error that unwraps to the `Result`'s.
			Type::ValueFuture(output) => match (&output.err, &output.ok) {
				(Some(_), Type::Unit) => "func(context.Context) error".to_string(),
				(None, ok) => format!("func(context.Context) {}", self.go(ok)),
				(Some(_), ok) => format!("func(context.Context) ({}, error)", self.go(ok)),
			},
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Array(n) => format!("[{n}]byte"),
			Type::Unit => unreachable!("no value is unit"),
			Type::Payload => self.payload.clone(),
			Type::Bool => "bool".to_string(),
			Type::Int(int) => go_int(*int).to_string(),
			Type::NonZero(int) => format!("{}[{}]", self.qualify(Packages::STD, "NonZero"), go_int(*int)),
			Type::F32 => "float32".to_string(),
			Type::F64 => "float64".to_string(),
			Type::Char => self.qualify(Packages::STD, "Scalar"),
			Type::Str | Type::String => self.qualify(Packages::STD, "Str"),
			Type::Path | Type::PathBuf => "string".to_string(),
			Type::Slice | Type::Vec | Type::Bytes => self.qualify(Packages::STD, "Bytes"),
			Type::U128 => self.qualify(Packages::STD, "U128"),
			Type::Duration => self.qualify(Packages::STD, "Duration"),
			Type::SocketAddr(family) => self.qualify(Packages::STD, &pascal(abi::addr(true, *family))),
			Type::IpAddr(family) => self.qualify(Packages::STD, &pascal(abi::addr(false, *family))),
			Type::List(_, inner) => match native(ty) {
				Some((key, Some(value))) => format!("map[{}]{}", self.go(key), self.go(value)),
				Some((key, None)) => format!("map[{}]struct{{}}", self.go(key)),
				None => format!("[]{}", self.go(inner)),
			},
			Type::Waker => "func()".to_string(),
			Type::Reader => "io.ReadSeeker".to_string(),
			Type::Future => "func(context.Context)".to_string(),
			Type::PayloadFuture(true) => format!("func(context.Context) {}", self.payload),
			// Only a method's: a function's has a type parameter of its own.
			Type::PayloadFuture(false) => "func(context.Context) any".to_string(),
			Type::Option(inner) => match inner.base() {
				// Already a pointer, nil for none.
				Type::Object(_) => self.go(inner),
				// A nil for the outer `None`, so only the inner level wraps.
				Type::Option(item) => format!("*{}[{}]", self.qualify(Packages::STD, "Option"), self.go(item)),
				_ => format!("*{}", self.go(inner)),
			},
			// An `Arc` of an object is its handle.
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.go(inner),
			Type::Record(_) | Type::Enum(_) | Type::Callback(..) => self.qualified(ty),
			Type::Object(_) => format!("*{}", self.qualified(ty)),
			// A `Result` returns an `error` beside its value, whose message crosses.
			Type::Closure(closure) => {
				let params: Vec<String> = closure.params.iter().map(|p| self.go_param(p)).collect();
				let params = params.join(", ");
				match (&closure.ok, closure.err.is_some()) {
					(Type::Unit, false) => format!("func({params})"),
					(Type::Unit, true) => format!("func({params}) error"),
					(ok, false) => format!("func({params}) {}", self.go(ok)),
					(ok, true) => format!("func({params}) ({}, error)", self.go(ok)),
				}
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => self.qualified(ty),
			Type::Tuple(elements) => match &elements[..] {
				// Go has no tuple of one: it is its element, which loses nothing.
				[element] => self.go(element),
				elements => {
					self.tuples.insert(elements.len());
					let elements: Vec<String> = elements.iter().map(|e| self.go(e)).collect();
					let tuple = self.qualify(Packages::RT, &format!("Tuple{}", elements.len()));
					format!("{tuple}[{}]", elements.join(", "))
				}
			},
		}
	}

	/// The Go type of a `Result`'s value or error, `()`'s an empty struct.
	fn go_held(&mut self, ty: &Type) -> String {
		match ty {
			Type::Unit => "struct{}".to_string(),
			ty => self.go(ty),
		}
	}

	/// The Go type of a parameter of a function Go calls: as [`Self::go`] has it, so bytes
	/// Rust returned pass back without a copy.
	fn go_arg(&mut self, ty: &Type) -> String {
		match ty.buffer() {
			Some(Type::Bytes) => self.go(&Type::Bytes),
			Some(Type::Option(inner)) if *inner == Type::Bytes => format!("*{}", self.go(&Type::Bytes)),
			_ => self.go_param(ty),
		}
	}

	/// The Go type of a parameter Rust lends a callback or closure: bytes alone or in an
	/// `Option`, which C passes as a buffer, are a `[]byte`, copied, and anything else as
	/// [`Self::go`] has it.
	fn go_param(&mut self, ty: &Type) -> String {
		match ty.buffer() {
			Some(Type::Bytes) => "[]byte".to_string(),
			Some(Type::Option(inner)) if *inner == Type::Bytes => "*[]byte".to_string(),
			_ => self.go(ty),
		}
	}

	/// The zero value of the Go type of `ty`, which a call returns beside an error.
	fn zero(&mut self, ty: &Type) -> String {
		match ty {
			Type::Bool => "false".to_string(),
			Type::Int(_) | Type::F32 | Type::F64 => "0".to_string(),
			Type::Path | Type::PathBuf => "\"\"".to_string(),
			Type::Slice | Type::Vec | Type::Bytes => format!("{}{{}}", self.qualify(Packages::STD, "Bytes")),
			Type::Enum(i) if self.abi.api.enums[*i].plain() => "0".to_string(),
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.zero(inner),
			Type::Tuple(elements) if elements.len() == 1 => self.zero(&elements[0]),
			Type::Payload => format!("*new({})", self.payload),
			Type::Record(_)
			| Type::Array(_)
			| Type::Str
			| Type::String
			| Type::Char
			| Type::NonZero(_)
			| Type::U128
			| Type::I128
			| Type::NonZeroU128
			| Type::NonZeroI128
			| Type::Result(..)
			| Type::Duration
			| Type::SocketAddr(_)
			| Type::IpAddr(_)
			| Type::Range(_)
			| Type::Bound(_)
			| Type::Bounds(_)
			| Type::Tuple(_) => {
				format!("{}{{}}", self.go(ty))
			}
			_ => "nil".to_string(),
		}
	}

	/// The Go spelling of a C type, for a local the call writes.
	fn c_go(&self, ty: &Ty) -> String {
		match ty {
			Ty::Bool => "C.bool".to_string(),
			Ty::Int(int) => format!("C.{}", c_int(*int)),
			Ty::F32 => "C.float".to_string(),
			Ty::F64 => "C.double".to_string(),
			Ty::Char => "C.uint32_t".to_string(),
			Ty::Buf => "cBuf".to_string(),
			Ty::U128 => "cU128".to_string(),
			Ty::Duration => "cDuration".to_string(),
			Ty::SocketAddr(family) => format!("c{}", pascal(abi::addr(true, *family))),
			Ty::IpAddr(family) => format!("c{}", pascal(abi::addr(false, *family))),
			Ty::Struct(n) | Ty::Enum(n) => format!("C.{n}"),
			Ty::Handle { name, .. } | Ty::Future(name) => format!("*C.{name}"),
			Ty::Waker => "cWaker".to_string(),
			Ty::ForeignFuture => "cForeignFuture".to_string(),
			Ty::Payload => format!("C.{}", self.abi.rt("payload")),
			// What a closure Go implements writes its value and error through.
			Ty::Out(inner) => format!("*{}", self.c_go(inner)),
			other => unreachable!("no local is {other:?}"),
		}
	}

	/// Whether lowering a `ty` needs the call's arena: to pin bytes, build an array, or hold
	/// a handle.
	fn arena(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		match ty {
			ty if Abi::is_buf(ty) => true,
			Type::List(..) | Type::Object(_) => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.arena(inner),
			Type::Result(ok, err) => self.arena(ok) || self.arena(err),
			Type::Tuple(elements) => elements.iter().any(|e| self.arena(e)),
			Type::Record(i) => api.records[*i].fields.iter().any(|f| self.arena(&f.ty)),
			Type::Enum(i) => (api.enums[*i].variants.iter()).any(|v| v.fields.iter().any(|f| self.arena(&f.ty))),
			_ => false,
		}
	}

	/// Whether a value of `ty` holds an object, whose handle a call holds through the arena
	/// and which may be closed.
	fn holds(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		match ty {
			Type::Object(_) => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) | Type::Arc(inner) => {
				self.holds(inner)
			}
			Type::Result(ok, err) => self.holds(ok) || self.holds(err),
			Type::Tuple(elements) => elements.iter().any(|e| self.holds(e)),
			Type::Record(i) => api.records[*i].fields.iter().any(|f| self.holds(&f.ty)),
			Type::Enum(i) => (api.enums[*i].variants.iter()).any(|v| v.fields.iter().any(|f| self.holds(&f.ty))),
			_ => false,
		}
	}

	/// Whether lowering a `ty` can fail the call before it is made, which then returns an
	/// error: it holds an object, which may be closed, a path, whose Go string holds what a
	/// Windows path does not, or an array, whose slice may be of another length. Text, a
	/// char, and a `NonZero` are the std package's types, checked as they are made.
	fn fails(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		match ty {
			Type::Object(_) | Type::Path | Type::PathBuf => true,
			Type::List(Collection::Array(_), _) => true,
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) | Type::Arc(inner) => {
				self.fails(inner)
			}
			Type::Result(ok, err) => self.fails(ok) || self.fails(err),
			Type::Tuple(elements) => elements.iter().any(|e| self.fails(e)),
			Type::Record(i) => api.records[*i].fields.iter().any(|f| self.fails(&f.ty)),
			Type::Enum(i) => (api.enums[*i].variants.iter()).any(|v| v.fields.iter().any(|f| self.fails(&f.ty))),
			_ => false,
		}
	}

	/// The arena argument, and its comma, a helper lowering `ty` takes, if it needs one.
	fn arena_arg(&self, ty: &Type) -> &'static str {
		match self.arena(ty) {
			true => "a_, ",
			false => "",
		}
	}

	/// The arena parameter, and its comma, a helper lowering `ty` takes, if it needs one.
	fn arena_param(&self, ty: &Type) -> &'static str {
		match self.arena(ty) {
			true => "a_ *arena_, ",
			false => "",
		}
	}

	/// Add the helper `name` once, writing it with `write` the first time.
	fn helper(&mut self, name: &str, write: impl FnOnce(&mut Self) -> String) {
		if self.helpers.contains_key(name) {
			return;
		}
		// Claimed first, so a helper that names itself in its body is written once.
		self.helpers.insert(name.to_string(), String::new());
		let code = write(self);
		self.helpers.insert(name.to_string(), code);
	}

	/// The C value of the Go value `e` of type `ty`, which the arena `a_` pins and holds
	/// what it needs of until the call returns.
	fn lower(&mut self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		match ty {
			Type::I128 => format!("lowerI128_({e})"),
			// Checked where it was made, so never zero.
			Type::NonZeroU128 => format!("lowerU128_(({e}).Get())"),
			Type::NonZeroI128 => format!("lowerI128_(({e}).Get())"),
			Type::Result(ok, err) => {
				let c = abi.result(ok, err);
				let name = format!("lower_{c}{}", shape(ty));
				let arena = self.arena(ty);
				let (ok, err, ty) = ((**ok).clone(), (**err).clone(), ty.clone());
				self.helper(&name, |g| {
					let go = g.go(&ty);
					let param = g.arena_param(&ty);
					let side = |g: &mut Self, held: &Type, field: &str, v: &str| match held {
						Type::Unit => String::new(),
						held => format!("{}: {}", cgo_field(field), g.lower(held, v)),
					};
					let ok = match side(g, &ok, "value", "x") {
						value if value.is_empty() => format!("if v.IsOk() {{\n\t\treturn C.{c}{{ok: true}}\n\t}}"),
						value => format!("if x, ok := v.Value(); ok {{\n\t\treturn C.{c}{{ok: true, {value}}}\n\t}}"),
					};
					let err = match side(g, &err, "error", "x") {
						error if error.is_empty() => format!("return C.{c}{{}}"),
						error => format!("x, _ := v.Err()\n\treturn C.{c}{{{error}}}"),
					};
					format!("func {name}({param}v {go}) C.{c} {{\n\t{ok}\n\t{err}\n}}\n\n")
				});
				match arena {
					true => format!("{name}(a_, {e})"),
					false => format!("{name}({e})"),
				}
			}
			Type::ValueFuture(_) => unreachable!("a future of a value crosses only as a parameter"),
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Array(n) => {
				self.array(*n);
				format!("lower_{}({e})", abi.array(*n))
			}
			Type::Str | Type::String => format!("a_.bufStr({e})"),
			Type::Path | Type::PathBuf => format!("a_.bufPath({e})"),
			Type::Slice | Type::Vec | Type::Bytes => format!("a_.bufView({e})"),
			Type::Unit | Type::Payload => unreachable!("no value is unit"),
			Type::Bool => format!("C.bool({e})"),
			Type::Int(int) => format!("C.{}({e})", c_int(*int)),
			Type::NonZero(int) => format!("C.{}({}.Get())", c_int(*int), receiver(e)),
			Type::F32 => format!("C.float({e})"),
			Type::F64 => format!("C.double({e})"),
			Type::Char => format!("C.uint32_t({}.Rune())", receiver(e)),
			Type::U128 => format!("lowerU128_({e})"),
			Type::Duration => format!("lowerDuration_({e})"),
			Type::SocketAddr(family) => format!("lower{}_({e})", pascal(abi::addr(true, *family))),
			Type::IpAddr(family) => format!("lower{}_({e})", pascal(abi::addr(false, *family))),
			Type::Waker => format!("waker_({e})"),
			Type::Reader | Type::Future | Type::PayloadFuture(_) => {
				unreachable!("{ty:?} crosses only as a parameter")
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				self.convert(ty);
				format!("lower_{}({e})", abi.range(ty))
			}
			// A slice for an array, failing the call unless it holds the array's count, which
			// the slice's own helper then need not check.
			Type::List(Collection::Array(n), inner) => {
				let name = self.lower_list(&Type::List(Collection::Vec, inner.clone()));
				format!("{name}(a_, fixed_(a_, {e}, {n}))")
			}
			Type::List(..) => {
				let name = self.lower_list(ty);
				format!("{name}(a_, {e})")
			}
			Type::Option(inner) => match inner.base() {
				object @ Type::Object(i) => {
					self.convert(object);
					format!("holdOption_{}(a_, {e})", abi.object(*i))
				}
				// The inner level is a `std.Option`, whose `None` C holds as a zero.
				Type::Option(item) => {
					let c = abi.option(inner);
					let name = format!("lower_{c}{}", shape(inner));
					let arena = self.arena(inner);
					let (inner, item) = ((**inner).clone(), (**item).clone());
					self.helper(&name, |g| {
						let go = g.go(&Type::Option(Box::new(inner.clone())));
						let param = g.arena_param(&inner);
						let some = g.some(&item, "x");
						format!(
							"func {name}({param}v {go}) C.{c} {{\n\tif v == nil {{\n\t\treturn C.{c}{{}}\n\t}}\n\tx, ok := v.Get()\n\tif !ok {{\n\t\treturn C.{c}{{some: true}}\n\t}}\n\treturn C.{c}{{some: true, value: {some}}}\n}}\n\n"
						)
					});
					match arena {
						true => format!("{name}(a_, {e})"),
						false => format!("{name}({e})"),
					}
				}
				Type::Str | Type::String => format!("a_.bufStrOption({e})"),
				Type::Path | Type::PathBuf => format!("a_.bufPathOption({e})"),
				Type::Slice | Type::Vec | Type::Bytes => format!("a_.bufViewOption({e})"),
				list @ Type::List(_, elem) => {
					let c = abi.list(elem);
					// An array's helper checks its count, so each count has its own.
					let name = format!("lower_option_{c}{}", shape(inner));
					let go = self.go(inner);
					let value = self.lower(list, "*v");
					self.helper(&name, |_| {
						format!(
							"func {name}(a_ *arena_, v *{go}) C.{c} {{\n\tif v == nil {{\n\t\treturn C.{c}{{}}\n\t}}\n\treturn {value}\n}}\n\n"
						)
					});
					format!("{name}(a_, {e})")
				}
				_ => {
					let c = abi.option(inner);
					let name = format!("lower_{c}{}", shape(inner));
					let arena = self.arena(inner);
					let inner = (**inner).clone();
					self.helper(&name, |g| {
						let (go, value) = (format!("*{}", g.go(&inner)), g.lower(&inner, "*v"));
						let param = g.arena_param(&inner);
						format!(
							"func {name}({param}v {go}) C.{c} {{\n\tif v == nil {{\n\t\treturn C.{c}{{}}\n\t}}\n\treturn C.{c}{{some: true, value: {value}}}\n}}\n\n"
						)
					});
					match arena {
						true => format!("{name}(a_, {e})"),
						false => format!("{name}({e})"),
					}
				}
			},
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lower(inner, e),
			Type::Record(_) | Type::Enum(_) => {
				self.convert(ty);
				let c = match abi.ty(ty) {
					Ty::Struct(c) | Ty::Enum(c) => c,
					other => unreachable!("a value is a struct or enum, not {other:?}"),
				};
				format!("lower_{c}({}{e})", self.arena_arg(ty))
			}
			Type::Object(i) => {
				let e = match e.starts_with('*') {
					true => format!("({e})"),
					false => e.to_string(),
				};
				format!("(*C.{})(a_.hold({e}.Handle_, {e}))", abi.object(*i))
			}
			Type::Callback(i, _) => {
				self.convert(ty);
				format!("lower_{}({e})", abi.callback(*i))
			}
			Type::Tuple(elements) => match &elements[..] {
				[element] => {
					let c = abi.tuple(elements);
					let value = self.lower(element, e);
					format!("C.{c}{{_0: {value}}}")
				}
				elements => {
					let c = abi.tuple(elements);
					let name = format!("lower_{c}{}", shape(ty));
					let arena = self.arena(ty);
					let elements = elements.to_vec();
					let ty = ty.clone();
					self.helper(&name, |g| {
						let go = g.go(&ty);
						let fields: Vec<String> = (elements.iter().enumerate())
							.map(|(k, el)| format!("_{k}: {}", g.lower(el, &format!("v.V{k}"))))
							.collect();
						let param = g.arena_param(&ty);
						format!(
							"func {name}({param}v {go}) C.{c} {{\n\treturn C.{c}{{{}}}\n}}\n\n",
							fields.join(", ")
						)
					});
					match arena {
						true => format!("{name}(a_, {e})"),
						false => format!("{name}({e})"),
					}
				}
			},
			Type::Closure(..) => unreachable!("a closure lowers to its trampoline"),
		}
	}

	/// The C value of `Some(x)` of an `Option<item>` an outer `Option` holds, of the
	/// Go value `x` of `item`: the item itself where C holds `None` as a null.
	fn some(&mut self, item: &Type, x: &str) -> String {
		let value = self.lower(item, x);
		match Abi::nullable(item) {
			true => value,
			false => format!("C.{}{{some: true, value: {value}}}", self.abi.option(item)),
		}
	}

	/// Whether the C value `e` of `Option<item>` is `Some`, and the C value of its item.
	fn is_some(&self, item: &Type, e: &str) -> (String, String) {
		match (Abi::nullable(item), item.base()) {
			(true, Type::Object(_)) => (format!("{e} != nil"), e.to_string()),
			(true, _) => (format!("{e}.ptr != nil"), e.to_string()),
			(false, _) => (format!("{e}.some"), format!("{e}.value")),
		}
	}

	/// The name of the helper lowering the Go value of `list` into its C array struct: a
	/// block of numbers lent in place, pinned, as bytes are, and a native map or set entry by
	/// entry.
	fn lower_list(&mut self, list: &Type) -> String {
		let Type::List(_, elem) = list else {
			unreachable!("{list:?} is no list")
		};
		let c = self.abi.list(elem);
		let name = format!("lower_{c}{}", shape(list));
		let (list, elem) = (list.clone(), (**elem).clone());
		self.helper(&name, |g| {
			if let Some((key, value)) = native(&list) {
				let go = g.go(&list);
				let elem_c = g.c_go(&g.abi.ty(&elem));
				let (key_go, k) = (g.go(key), g.lower(key, "k"));
				let (value_go, item) = match value {
					Some(value) => (g.go(value), format!("{elem_c}{{_0: {k}, _1: {}}}", g.lower(value, "x"))),
					None => ("struct{}".to_string(), k),
				};
				// Its keys are distinct, as Rust's are, so Rust's map or set holds each entry.
				return format!(
					"func {name}(a_ *arena_, v {go}) C.{c} {{\n\tptr, n := map_(a_, v, func(k {key_go}, x {value_go}) {elem_c} {{\n\t\treturn {item}\n\t}})\n\treturn C.{c}{{ptr: ptr, len: n}}\n}}\n\n"
				);
			}
			let go = g.go(&elem);
			if block(&elem) {
				let elem_c = g.c_go(&g.abi.ty(&elem));
				return format!(
					"func {name}(a_ *arena_, v []{go}) C.{c} {{\n\tptr, n := block_[{go}, {elem_c}](a_, v)\n\treturn C.{c}{{ptr: ptr, len: n}}\n}}\n\n"
				);
			}
			let item = g.lower(&elem, "x");
			let elem_c = g.c_go(&g.abi.ty(&elem));
			format!(
				"func {name}(a_ *arena_, v []{go}) C.{c} {{\n\tptr, n := list_(a_, v, func(x {go}) {elem_c} {{\n\t\treturn {item}\n\t}})\n\treturn C.{c}{{ptr: ptr, len: n}}\n}}\n\n"
			)
		});
		name
	}

	/// The Go value of the C value `e` of type `ty`, which it takes ownership of.
	fn lift(&mut self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		match ty {
			// Its result, or the panic that took its place, raised again.
			Type::Payload => format!("payloadOut_[{}]({e})", self.payload),
			Type::Str | Type::String => format!("liftStr_({e})"),
			Type::Path | Type::PathBuf => format!("liftString_({e})"),
			Type::Slice | Type::Vec | Type::Bytes => format!("liftBytes_({e})"),
			Type::Bool => format!("bool({e})"),
			Type::Int(int) => format!("{}({e})", go_int(*int)),
			Type::NonZero(int) => format!("{}({}({e}))", self.qualify(Packages::STD, "NonZero_"), go_int(*int)),
			Type::F32 => format!("float32({e})"),
			Type::F64 => format!("float64({e})"),
			Type::Char => format!("{}(rune({e}))", self.qualify(Packages::STD, "Scalar_")),
			Type::U128 => format!("liftU128_({e})"),
			Type::I128 => format!("liftI128_({e})"),
			// Rust's, so never zero.
			Type::NonZeroU128 => format!(
				"{}(liftU128_({e}))",
				self.qualify(Packages::STD, "NonZeroU128Unchecked_")
			),
			Type::NonZeroI128 => format!(
				"{}(liftI128_({e}))",
				self.qualify(Packages::STD, "NonZeroI128Unchecked_")
			),
			Type::Result(ok, err) => {
				let c = abi.result(ok, err);
				let name = format!("lift_{c}{}", shape(ty));
				let (ok, err, ty) = ((**ok).clone(), (**err).clone(), ty.clone());
				self.helper(&name, |g| {
					let go = g.go(&ty);
					let (held_ok, held_err) = (g.go_held(&ok), g.go_held(&err));
					let side = |g: &mut Self, held: &Type, field: &str| match held {
						Type::Unit => "struct{}{}".to_string(),
						held => g.lift(held, &format!("c.{}", cgo_field(field))),
					};
					let (value, error) = (side(g, &ok, "value"), side(g, &err, "error"));
					let (made_ok, made_err) = (g.qualify(Packages::STD, "Ok"), g.qualify(Packages::STD, "Err"));
					format!(
						"func {name}(c C.{c}) {go} {{\n\tif c.ok {{\n\t\treturn {made_ok}[{held_ok}, {held_err}]({value})\n\t}}\n\treturn {made_err}[{held_ok}, {held_err}]({error})\n}}\n\n"
					)
				});
				format!("{name}({e})")
			}
			Type::Duration => format!("liftDuration_({e})"),
			Type::Array(n) => {
				self.array(*n);
				format!("lift_{}({e})", abi.array(*n))
			}
			Type::SocketAddr(family) => format!("lift{}_({e})", pascal(abi::addr(true, *family))),
			Type::IpAddr(family) => format!("lift{}_({e})", pascal(abi::addr(false, *family))),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => {
				self.convert(ty);
				format!("lift_{}({e})", abi.range(ty))
			}
			Type::List(..) => {
				let name = self.lift_list(ty);
				format!("{name}({e})")
			}
			Type::Option(inner) => match inner.base() {
				object @ Type::Object(i) => {
					self.convert(object);
					format!("own_{}({e})", abi.object(*i))
				}
				Type::Str | Type::String => format!("liftStrOption_({e})"),
				Type::Path | Type::PathBuf => format!("liftStringOption_({e})"),
				Type::Slice | Type::Vec | Type::Bytes => format!("liftBytesOption_({e})"),
				Type::List(_, elem) => {
					let c = abi.list(elem);
					let lift = self.lift_list(inner);
					let name = format!("lift_option_{c}{}", shape(inner));
					let go = self.go(inner);
					self.helper(&name, |_| {
						format!(
							"func {name}(c C.{c}) *{go} {{\n\tif c.ptr == nil {{\n\t\treturn nil\n\t}}\n\tv := {lift}(c)\n\treturn &v\n}}\n\n"
						)
					});
					format!("{name}({e})")
				}
				// The inner level is a `std.Option`, whose `None` C holds as a zero.
				Type::Option(item) => {
					let c = abi.option(inner);
					let name = format!("lift_{c}{}", shape(inner));
					let (inner, item) = ((**inner).clone(), (**item).clone());
					self.helper(&name, |g| {
						let go = g.go(&Type::Option(Box::new(inner.clone())));
						let held = g.go(&item);
						let (some, value) = g.is_some(&item, "c.value");
						let value = g.lift(&item, &value);
						let option = g.qualify(Packages::STD, "Some");
						format!(
							"func {name}(c C.{c}) {go} {{\n\tif !c.some {{\n\t\treturn nil\n\t}}\n\tvar v {}\n\tif {some} {{\n\t\tv = {option}[{held}]({value})\n\t}}\n\treturn &v\n}}\n\n",
							&go[1..]
						)
					});
					format!("{name}({e})")
				}
				_ => {
					let c = abi.option(inner);
					let name = format!("lift_{c}{}", shape(inner));
					let inner = (**inner).clone();
					self.helper(&name, |g| {
						let value = g.lift(&inner, "c.value");
						let go = g.go(&inner);
						format!(
							"func {name}(c C.{c}) *{go} {{\n\tif !c.some {{\n\t\treturn nil\n\t}}\n\tv := {value}\n\treturn &v\n}}\n\n"
						)
					});
					format!("{name}({e})")
				}
			},
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lift(inner, e),
			Type::Record(_) | Type::Enum(_) => {
				self.convert(ty);
				let c = match abi.ty(ty) {
					Ty::Struct(c) | Ty::Enum(c) => c,
					other => unreachable!("a value is a struct or enum, not {other:?}"),
				};
				format!("lift_{c}({e})")
			}
			Type::Object(i) => {
				self.convert(ty);
				format!("own_{}({e})", abi.object(*i))
			}
			Type::Waker => format!("liftWaker_({e})"),
			Type::Tuple(elements) => match &elements[..] {
				[element] => self.lift(element, &format!("{e}._0")),
				elements => {
					let c = abi.tuple(elements);
					let name = format!("lift_{c}{}", shape(ty));
					let elements = elements.to_vec();
					let ty = ty.clone();
					self.helper(&name, |g| {
						let go = g.go(&ty);
						let fields: Vec<String> = (elements.iter().enumerate())
							.map(|(k, el)| format!("V{k}: {}", g.lift(el, &format!("c._{k}"))))
							.collect();
						format!(
							"func {name}(c C.{c}) {go} {{\n\treturn {go}{{{}}}\n}}\n\n",
							fields.join(", ")
						)
					});
					format!("{name}({e})")
				}
			},
			other => unreachable!("{other:?} is never returned"),
		}
	}

	/// The name of the helper lifting the C array struct of `list`, a native map or set entry
	/// by entry, then freeing the array alone.
	fn lift_list(&mut self, list: &Type) -> String {
		let Type::List(_, elem) = list else {
			unreachable!("{list:?} is no list")
		};
		let c = self.abi.list(elem);
		let c_ = rust2_c::abi::stem(&c).to_string();
		let name = format!("lift_{c}{}", shape(list));
		let (list, elem) = (list.clone(), (**elem).clone());
		self.helper(&name, |g| {
			let elem_c = g.c_go(&g.abi.ty(&elem));
			if let Some((key, value)) = native(&list) {
				let go = g.go(&list);
				let key_go = g.go(key);
				let (value_go, entry) = match value {
					Some(value) => (
						g.go(value),
						format!("{}, {}", g.lift(key, "x._0"), g.lift(value, "x._1")),
					),
					None => ("struct{}".to_string(), format!("{}, struct{{}}{{}}", g.lift(key, "x"))),
				};
				return format!(
					"func {name}(c C.{c}) {go} {{\n\tv := liftMap_(c.ptr, c.len, func(x {elem_c}) ({key_go}, {value_go}) {{\n\t\treturn {entry}\n\t}})\n\tc.len = 0\n\tC.{c_}_free(c)\n\treturn v\n}}\n\n"
				);
			}
			let go = g.go(&elem);
			// A block of numbers is copied out whole.
			if block(&elem) {
				return format!(
					"func {name}(c C.{c}) []{go} {{\n\tv := liftBlock_[{go}](c.ptr, c.len)\n\tC.{c_}_free(c)\n\treturn v\n}}\n\n"
				);
			}
			let item = g.lift(&elem, "x");
			format!(
				"func {name}(c C.{c}) []{go} {{\n\tv := liftList_(c.ptr, c.len, func(x {elem_c}) {go} {{\n\t\treturn {item}\n\t}})\n\tc.len = 0\n\tC.{c_}_free(c)\n\treturn v\n}}\n\n"
			)
		});
		name
	}

	/// The Go value of the C value `e` of type `ty`, which C lends a callback or closure
	/// for its call: bytes and text copied, and a scalar as it is.
	fn lift_lent(&mut self, ty: &Type, e: &str) -> String {
		match (ty.buffer(), ty) {
			(Some(Type::Bytes), _) => format!("lentBytes_({e})"),
			(Some(Type::Option(inner)), _) if *inner == Type::Bytes => format!("lentBytesOption_({e})"),
			(Some(Type::Option(inner)), _) if *inner == Type::String => format!("lentStrOption_({e})"),
			(Some(Type::Option(_)), _) => format!("lentStringOption_({e})"),
			(Some(Type::String), _) => format!("lentStr_({e})"),
			(Some(_), _) => format!("lentString_({e})"),
			(None, Type::Ref(_, inner)) => self.lift_lent(inner, e),
			// The glue lends bytes in an inner option as a view with no owner, which
			// `LiftBytes_` copies rather than lends.
			(None, ty) => self.lift(ty, e),
		}
	}

	/// The package's items: those of its crate.
	fn write(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		let pkg = self.pkg;
		let mine = |home: &Home| home.krate == pkg;
		for constant in &api.constants {
			if !mine(&constant.home) {
				continue;
			}
			let c = abi.name(&constant.path);
			let name = rest(&abi.prefix, &c, &constant.path, &constant.home).to_uppercase();
			let name = self.claim(&name, format!("const `{}`", constant.path.join("::")));
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			let (ty, value) = match constant.value {
				Literal::Bool(b) => ("bool", b.to_string()),
				Literal::Int(int, v) => (go_int(int), v.to_string()),
			};
			let code = format!(
				"{}const {name} {ty} = {value}\n\n",
				docs(&constant.docs, constant.deprecated.as_deref(), "")
			);
			let gate = rust2_c::gate::gate(api, rust2_c::gate::Lang::Go, constant.on);
			match gate.expect("the export refuses a constant Go cannot gate") {
				rust2_c::gate::Gate::Everywhere => self.top.push_str(&code),
				rust2_c::gate::Gate::Nowhere => {}
				rust2_c::gate::Gate::If(condition) => self.gated.entry(condition).or_default().push_str(&code),
			}
		}
		for i in (0..api.records.len()).filter(|&i| mine(&api.records[i].home)) {
			self.record(i);
		}
		for i in (0..api.enums.len()).filter(|&i| mine(&api.enums[i].home)) {
			self.enumeration(i);
		}
		for i in (0..api.objects.len()).filter(|&i| mine(&api.objects[i].home)) {
			self.object(i);
		}
		for i in (0..api.callbacks.len()).filter(|&i| mine(&api.callbacks[i].home)) {
			self.callback(i);
		}
		// Named apart from each other as [`abi::named`] keeps a scope's, then from the rest.
		let functions: Vec<&Function> = api.functions.iter().filter(|f| mine(&f.home)).collect();
		let mut methods: Vec<Method> = functions.iter().map(|f| self.function(f, None, None)).collect();
		let rust: Vec<String> = (functions.iter())
			.map(|f| rest(&abi.prefix, &abi.export(f, None).on_home().named, &f.shown, &f.home).to_string())
			.collect();
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let spelled = methods.iter().map(|method| method.name.clone()).collect();
		let rt = self.pkg == Packages::RT;
		let own = |rust: &str, name: &str| abi::snake(name) == rust || name == rust.to_uppercase();
		let free = |_: usize, name: &str| rt && taken(name) || self.names.contains_key(name);
		let names = abi::named(&rust, spelled, own, free, abi::underscored);
		for ((function, method), name) in functions.into_iter().zip(&mut methods).zip(names) {
			method.name = self.claim(&name, format!("fn `{}`", function.path.join("::")));
			rust2_c::keys::function(&mut self.locked, function, &method.name);
			self.top.push_str(&method.write());
		}

		self.moved();
		self.errors_of();
	}

	/// Each method of another package's type whose instance names a type of this one's,
	/// which Go keeps from that package, as Go keeps a type's methods in its own: a function
	/// of this one, named through its type and taking its receiver first.
	fn moved(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		let records = (0..api.records.len()).map(|i| {
			let c = abi.record(i);
			(
				Type::Record(i),
				Ty::Struct(c),
				&api.records[i].home,
				&api.records[i].methods,
			)
		});
		let enums = (0..api.enums.len()).map(|i| {
			let c = abi.enumeration(i);
			let owner = match api.enums[i].plain() {
				true => Ty::Enum(c),
				false => Ty::Struct(c),
			};
			(Type::Enum(i), owner, &api.enums[i].home, &api.enums[i].methods)
		});
		let objects = (0..api.objects.len()).map(|i| {
			let owner = Ty::Handle {
				name: abi.object(i),
				constant: false,
			};
			(Type::Object(i), owner, &api.objects[i].home, &api.objects[i].methods)
		});
		let pkg = self.pkg;
		for (ty, owner, home, methods) in records.chain(enums).chain(objects) {
			if home.krate == pkg {
				continue;
			}
			let mut streams = Vec::new();
			for function in methods.iter().filter(|f| f.home.krate == pkg) {
				let mut method = self.function(function, Some(&owner), Some(&ty));
				if let Some(receiver) = method.receiver.take() {
					let go = receiver
						.strip_prefix("self ")
						.expect("a receiver is `self`")
						.to_string();
					method.params.insert(0, ("self".to_string(), go));
					method.name = format!("{}{}", self.named(&ty).1, method.name);
				}
				method.name = self.claim(&method.name, format!("fn `{}`", function.path.join("::")));
				rust2_c::keys::function(&mut self.locked, function, &method.name);
				self.top.push_str(&method.write());
				if let (Some(item), Type::Object(_), Some((_, go))) = (function.stream(), &ty, method.params.first()) {
					streams.push((function, item, method.name.clone(), go.clone()));
				}
			}
			// A stream's adapter, named after every method of Rust's, so a clash renames the adapter.
			for (function, item, next, go) in streams {
				let mut adapter = self.stream(function, item, &next, &format!("{next}(self, "));
				adapter.params.insert(0, ("self".to_string(), go));
				adapter.name = format!("{}{}", self.named(&ty).1, adapter.name);
				adapter.name = self.claim(&adapter.name, format!("`{}`'s stream", function.path.join("::")));
				let key = format!("{} / stream", rust2_c::keys::function_key(function));
				self.locked.insert(key, adapter.name.clone());
				self.top.push_str(&adapter.write());
			}
		}
	}

	/// The adapter ranging over the stream `function`'s items of type `item`, calling `next`,
	/// its Go name, as `call` begins, with ctx: an `iter.Seq2` named `All`, deprecated as
	/// `function` is.
	fn stream(&mut self, function: &Function, item: &Type, next: &str, call: &str) -> Method {
		let item = strip_nested_refs(item);
		let go = self.go(&item);
		// An object is already a pointer, nil for none; any other item is one's target.
		let value = match item.base() {
			Type::Object(_) => "item_",
			_ => "*item_",
		};
		let call = match call.ends_with(", ") {
			true => format!("{call}ctx)"),
			false => format!("{call}(ctx)"),
		};
		Method {
			key: None,
			host: None,
			docs: deprecation(
				&format!(
					"All ranges over the items {next} returns, calling it once for each, until it returns none\n\
				 or an error, which All yields last. It reads no item ahead, so a loop that breaks\n\
				 leaves the next item to the next call. Once ctx is done, the pending {next} cancels its\n\
				 future in Rust, as dropping it there would, and All yields ctx's error: an item is lost\n\
				 only where Rust's future loses one when dropped, and the stream stays usable."
				),
				function.deprecated.as_deref(),
			),
			receiver: None,
			name: "All".to_string(),
			generics: String::new(),
			params: vec![("ctx".to_string(), "context.Context".to_string())],
			results: vec![format!("iter.Seq2[{go}, error]")],
			body: format!(
				"return func(yield_ func({go}, error) bool) {{\n\
				 \tfor {{\n\
				 \t\titem_, err_ := {call}\n\
				 \t\tif err_ != nil {{\n\
				 \t\t\tvar zero_ {go}\n\
				 \t\t\tyield_(zero_, err_)\n\
				 \t\t\treturn\n\
				 \t\t}}\n\
				 \t\tif item_ == nil || !yield_({value}, nil) {{\n\
				 \t\t\treturn\n\
				 \t\t}}\n\
				 \t}}\n\
				 }}"
			),
		}
	}

	/// The runtime's types: each range's and bound's, and each error's of no crate's.
	fn write_rt(&mut self) {
		let abi = self.abi;
		for name in TAKEN {
			self.names.insert(name.to_string(), "the runtime".to_string());
		}
		if abi
			.ranges
			.values()
			.any(|ty| matches!(ty, Type::Bound(_) | Type::Bounds(_)))
		{
			self.bound();
		}
		for (c, ty) in &abi.ranges.clone() {
			self.range(c, ty);
		}
		self.errors_of();
	}

	/// The struct of each error of no exported type the package's crate returns.
	fn errors_of(&mut self) {
		for (name, (home, ty)) in self.thrown.iter() {
			if home != self.pkg {
				continue;
			}
			let go = self.go(ty);
			let message = match ty {
				Type::String => "e.Value.String()".to_string(),
				_ => format!("\"{}\"", self.describe(ty)),
			};
			let _ = write!(
				self.types,
				"// {name} is a `{}` Rust returned as an error.\ntype {name} struct {{\n\tValue {go}\n}}\n\nfunc (e {name}) Error() string {{\n\treturn {message}\n}}\n\n",
				self.describe(ty)
			);
		}
	}

	/// How `ty` reads in Rust, for a doc comment.
	fn describe(&self, ty: &Type) -> String {
		let abi = self.abi;
		match ty {
			Type::Record(i) => abi.api.rust(&abi.api.records[*i].path, &abi.api.records[*i].args),
			Type::Enum(i) => abi.api.rust(&abi.api.enums[*i].path, &abi.api.enums[*i].args),
			Type::Object(i) => abi.api.rust(&abi.api.objects[*i].path, &abi.api.objects[*i].args),
			Type::String => "String".to_string(),
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.describe(e)).collect();
				format!("({})", elements.join(", "))
			}
			Type::Bound(int) => format!("Bound<{}>", int.rust()),
			Type::Range(int) => format!("Range<{}>", int.rust()),
			Type::Bounds(int) => format!("(Bound<{0}>, Bound<{0}>)", int.rust()),
			Type::Option(inner) => format!("Option<{}>", self.describe(inner)),
			Type::List(_, inner) => format!("Vec<{}>", self.describe(inner)),
			Type::Int(int) | Type::NonZero(int) => int.rust().to_string(),
			Type::Ref(_, inner) | Type::Box(inner) => self.describe(inner),
			other => format!("{other:?}"),
		}
	}

	/// A struct for a range or pair of bounds, or one of a kind and a value for a bound.
	fn range(&mut self, c: &str, ty: &Type) {
		let name = self.class(c);
		self.names.insert(name.clone(), format!("`{c}`"));
		let code = match ty {
			Type::Range(int) => {
				let go = go_int(*int);
				format!(
					"// {name} is Rust's Range: from Start, up to but not including End.\ntype {name} struct {{\n\tStart {go}\n\tEnd   {go}\n}}\n\n"
				)
			}
			Type::Bound(int) => {
				let go = go_int(*int);
				format!(
					"// {name} is Rust's Bound: what a range's start or end bound does with Value.\ntype {name} struct {{\n\tKind  Bound\n\tValue {go}\n}}\n\n"
				)
			}
			Type::Bounds(int) => {
				let bound = self.class(&self.abi.range(&Type::Bound(*int)));
				format!(
					"// {name} is a range's start and end bounds, as Rust's RangeBounds gives them.\ntype {name} struct {{\n\tStart {bound}\n\tEnd   {bound}\n}}\n\n"
				)
			}
			other => unreachable!("{other:?} is no range"),
		};
		self.types.push_str(&code);
	}

	/// The conversions of a range, bound, or pair of bounds, whose C struct is `c`.
	/// The conversions of `[u8; n]` between Go's array and C's struct of the same bytes.
	fn array(&mut self, n: usize) {
		let c = self.abi.array(n);
		self.helper(&format!("convert_{c}"), |_| {
			format!(
				"func lift_{c}(c C.{c}) [{n}]byte {{\n\treturn *(*[{n}]byte)(unsafe.Pointer(&c.items))\n}}\n\n\
				func lower_{c}(v [{n}]byte) C.{c} {{\n\treturn *(*C.{c})(unsafe.Pointer(&v))\n}}\n\n"
			)
		});
	}

	fn range_conv(&mut self, c: &str, ty: &Type) -> String {
		let name = self.qualified(ty);
		match ty {
			Type::Range(int) => {
				let go = go_int(*int);
				let cint = c_int(*int);
				format!(
					"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}{{Start: {go}(c.start), End: {go}(c.end)}}\n}}\n\n\
					func lower_{c}(v {name}) C.{c} {{\n\treturn C.{c}{{start: C.{cint}(v.Start), end: C.{cint}(v.End)}}\n}}\n\n"
				)
			}
			Type::Bound(int) => {
				let go = go_int(*int);
				let cint = c_int(*int);
				let kind = rust2_c::abi::std_c("bound");
				let bound = self.qualify(Packages::RT, "Bound");
				format!(
					"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}{{Kind: {bound}(c.kind), Value: {go}(c.value)}}\n}}\n\n\
					func lower_{c}(v {name}) C.{c} {{\n\treturn C.{c}{{kind: C.{kind}(v.Kind), value: C.{cint}(v.Value)}}\n}}\n\n"
				)
			}
			Type::Bounds(int) => {
				let bound = Type::Bound(*int);
				self.convert(&bound);
				let bound_c = self.abi.range(&bound);
				format!(
					"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}{{Start: lift_{bound_c}(c.start), End: lift_{bound_c}(c.end)}}\n}}\n\n\
					func lower_{c}(v {name}) C.{c} {{\n\treturn C.{c}{{start: lower_{bound_c}(v.Start), end: lower_{bound_c}(v.End)}}\n}}\n\n"
				)
			}
			other => unreachable!("{other:?} is no range"),
		}
	}

	/// The kind of a bound, which the runtime's names claim.
	fn bound(&mut self) {
		self.types.push_str(
			"// Bound is what a range's start or end bound does: nothing, include its value, or\n// exclude it.\ntype Bound int32\n\nconst (\n\tBoundUnbounded Bound = 0\n\tBoundIncluded  Bound = 1\n\tBoundExcluded  Bound = 2\n)\n\n",
		);
	}

	/// Add the conversions of the exported type `ty` to the package, once: its lift and
	/// lower, an object's own and lend, a callback's lower.
	fn convert(&mut self, ty: &Type) {
		let abi = self.abi;
		let (key, ty) = match ty {
			Type::Record(i) => (abi.record(*i), ty.clone()),
			Type::Enum(i) => (abi.enumeration(*i), ty.clone()),
			Type::Object(i) => (abi.object(*i), ty.clone()),
			Type::Callback(i, _) => (abi.callback(*i), Type::Callback(*i, crate::ir::Dyn::Impl)),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => (abi.range(ty), ty.clone()),
			other => unreachable!("{other:?} converts as it is"),
		};
		self.helper(&format!("convert_{key}"), |g| match &ty {
			Type::Record(i) => g.record_conv(*i),
			Type::Enum(i) => g.enum_conv(*i),
			Type::Object(i) => g.object_conv(*i),
			Type::Callback(i, _) => g.callback_conv(*i),
			ty => g.range_conv(&key, ty),
		});
	}

	/// The methods a type's std traits export: `Display` is `String`, `Debug` `GoString`,
	/// `PartialEq` `Equal`, and `Clone` an object's `Clone`; and the package's function for
	/// `Default`.
	fn traits(&mut self, ty: &Type, c: &str, t: Traits) -> (Vec<Method>, Option<Method>) {
		let c_ = rust2_c::abi::stem(c);
		let name = self.go(ty);
		let object = matches!(ty, Type::Object(_));
		let arena = self.arena(ty);
		// A value's conversion lowers its receiver, and an object's lifts a clone.
		if !object || t.clone || t.default {
			self.convert(ty);
		}
		// A value holding an object fails once that object is closed, as an object does, and
		// one holding a path fails on Windows where it is not WTF-8.
		let closable = object || self.fails(ty);
		// On a target the type is not on, only the binding makes a value of it, and each
		// trait fails as a function the target lacks does.
		let limited = !self.abi.api.everywhere(self.abi.on(ty));
		// Qualified only where a call holds a handle, which imports the runtime's package.
		let slot = match object {
			true => self.qualify(Packages::RT, "Slot_"),
			false => String::new(),
		};
		// The receiver, a held handle or the value lowered, and the return of `failed`, an
		// expression of the error, once a closed object fails the call.
		let open = |failed: &dyn Fn(&str) -> String| match (object, arena) {
			(true, _) => {
				let closed = format!("return {}", failed("self.Handle_.Closed()"));
				(
					format!("{}\n", hold(&slot, "self", "h_", "s_", &closed)),
					format!("(*C.{c})(h_)"),
				)
			}
			(false, true) if closable => (
				format!(
					"a_ := &arena_{{}}\ndefer a_.finish()\nc_self_ := lower_{c}(a_, self)\nif a_.err != nil {{\n\treturn {}\n}}\n",
					failed("a_.err")
				),
				"c_self_".to_string(),
			),
			(false, true) => (
				format!("a_ := &arena_{{}}\ndefer a_.finish()\nc_self_ := lower_{c}(a_, self)\n"),
				"c_self_".to_string(),
			),
			(false, false) => (format!("c_self_ := lower_{c}(self)\n"), "c_self_".to_string()),
		};
		let method =
			|docs: &str, member: &str, params: Vec<(String, String)>, results: Vec<String>, body: String| Method {
				key: None,
				host: None,
				docs: docs.to_string(),
				receiver: Some(format!("self {name}")),
				name: member.to_string(),
				generics: String::new(),
				params,
				results,
				body,
			};
		// A check each trait's borrow can fail.
		let status = self.abi.value_status(ty);
		let status_error = match status {
			true => self.qualify(Packages::RT, "Status_"),
			false => String::new(),
		};
		// Each trait's C function, its status last if a check can fail it.
		let this_ty = match object {
			true => Ty::Handle {
				name: c.to_string(),
				constant: true,
			},
			false => Ty::In(Box::new(self.abi.ty(ty))),
		};
		let sig = |what: &str, n: usize, ret: Ty| abi::Sig {
			name: format!("{c_}_{what}"),
			params: (0..n)
				.map(|k| (format!("p{k}"), this_ty.clone()))
				.chain(status.then(|| ("status".to_string(), Ty::Out(Box::new(Ty::Status)))))
				.collect(),
			ret,
		};
		let clone_ret = Ty::Handle {
			name: c.to_string(),
			constant: false,
		};
		// The call of `sig` with `args`, binding its result to `r_` after returning `failed`
		// of its status's error, if it takes a status.
		// The Go method a trait's C function serves, which its error names the call by.
		let member_of = |sig: &str| match sig.strip_prefix(c_).and_then(|s| s.strip_prefix('_')) {
			Some("to_string") => "String",
			Some("debug") => "GoString",
			Some("clone") => "Clone",
			Some("eq") => "Equal",
			Some("cmp") => "Compare",
			Some("partial_cmp") => "PartialCompare",
			Some("hash") => "Hash",
			_ => unreachable!("a trait's C function is one of these"),
		};
		let mut checked = |sig: abi::Sig, args: &[String], failed: &dyn Fn(&str) -> String| {
			let (call, value) = self.call_sig(&sig, args);
			let fail = match status {
				true => format!(
					"if c_status_ != 0 {{\n\treturn {}\n}}\n",
					failed(&format!(
						"{status_error}(int32(c_status_), C.GoString(c_ret_.holder), \"{}.{}\")",
						name.trim_start_matches('*'),
						member_of(&sig.name)
					))
				),
				false => String::new(),
			};
			match call.is_empty() {
				true => format!("{fail}r_ := {value}\n"),
				false => format!("{call}\n{fail}r_ := {value}\n"),
			}
		};
		// fmt's String and GoString return no error, so a closed one, or a failed check, reads
		// as the error.
		let text = |e: &str| format!("{e}.Error()");
		let mut methods = Vec::new();
		if t.display {
			let (open, this) = open(&text);
			methods.push(method(
				"String is Rust's Display form.",
				"String",
				Vec::new(),
				vec!["string".to_string()],
				format!(
					"{open}{}return liftString_(r_)",
					checked(sig("to_string", 1, Ty::Buf), &[this], &text)
				),
			));
		}
		if t.debug {
			let (open, this) = open(&text);
			methods.push(method(
				"GoString is Rust's Debug form.",
				"GoString",
				Vec::new(),
				vec!["string".to_string()],
				format!(
					"{open}{}return liftString_(r_)",
					checked(sig("debug", 1, Ty::Buf), &[this], &text)
				),
			));
		}
		if object && t.clone {
			let (open, this) = open(&|e: &str| format!("nil, {e}"));
			methods.push(method(
				"Clone is a new handle to a clone.",
				"Clone",
				Vec::new(),
				vec![name.clone(), "error".to_string()],
				format!(
					"{open}{}return own_{c}(r_), nil",
					checked(sig("clone", 1, clone_ret.clone()), &[this], &|e| format!("nil, {e}"))
				),
			));
		}
		if t.eq {
			let failed = |e: &str| format!("false, {e}");
			let (open, this) = match closable {
				true => open(&failed),
				false => open(&|_: &str| unreachable!("a value holding no object is never closed")),
			};
			let (results, ok) = match closable || limited {
				true => (vec!["bool".to_string(), "error".to_string()], ", nil"),
				false => (vec!["bool".to_string()], ""),
			};
			let closed = format!("return {}", failed("other.Handle_.Closed()"));
			let body = match (object, arena) {
				(true, _) => format!(
					"{open}{}\n{}return bool(r_){ok}",
					hold(&slot, "other", "o_", "os_", &closed),
					checked(sig("eq", 2, Ty::Bool), &[this, format!("(*C.{c})(o_)")], &failed)
				),
				(false, true) if closable => format!(
					"{open}c_other_ := lower_{c}(a_, other)\nif a_.err != nil {{\n\treturn {}\n}}\n{}return bool(r_){ok}",
					failed("a_.err"),
					checked(sig("eq", 2, Ty::Bool), &[this, "c_other_".to_string()], &failed)
				),
				(false, true) => format!(
					"{open}c_other_ := lower_{c}(a_, other)\n{}return bool(r_){ok}",
					checked(sig("eq", 2, Ty::Bool), &[this, "c_other_".to_string()], &failed)
				),
				(false, false) => format!(
					"{open}c_other_ := lower_{c}(other)\n{}return bool(r_){ok}",
					checked(sig("eq", 2, Ty::Bool), &[this, "c_other_".to_string()], &failed)
				),
			};
			methods.push(method(
				"Equal is Rust's PartialEq.",
				"Equal",
				vec![("other".to_string(), name.clone())],
				results,
				body,
			));
		}
		// Rust's `partial_cmp`, -1, 0, 1, or 2 when unordered, as `PartialCompare`, and with
		// `Ord` its `cmp` as `Compare`, the shape `slices.SortFunc` takes.
		for &(_, suffix) in rust2_c::header::comparisons(t.ord) {
			let (member, docs, zero, results, done) = match suffix {
				"cmp" => (
					"Compare",
					"Compare is Rust's Ord: -1, 0, or 1 as self is less than, equal to, or greater than other.",
					"0",
					vec!["int".to_string()],
					"return int(r_)",
				),
				_ => (
					"PartialCompare",
					"PartialCompare is Rust's PartialOrd: -1, 0, or 1 as self is less than, equal to, or greater than\nother, and false when the two are unordered.",
					"0, false",
					vec!["int".to_string(), "bool".to_string()],
					"if r_ == 2 {\n\treturn 0, false{ok}\n}\nreturn int(r_), true",
				),
			};
			let failed = |e: &str| format!("{zero}, {e}");
			let (open, this) = match closable {
				true => open(&failed),
				false => open(&|_: &str| unreachable!("a value holding no object is never closed")),
			};
			let (results, ok) = match closable || limited {
				true => ([results, vec!["error".to_string()]].concat(), ", nil"),
				false => (results, ""),
			};
			let done = format!("{}{ok}", done.replace("{ok}", ok));
			let sig = || sig(suffix, 2, Ty::Int(Int::I8));
			let closed = format!("return {}", failed("other.Handle_.Closed()"));
			let body = match (object, arena) {
				(true, _) => format!(
					"{open}{}\n{}{done}",
					hold(&slot, "other", "o_", "os_", &closed),
					checked(sig(), &[this, format!("(*C.{c})(o_)")], &failed)
				),
				(false, true) if closable => format!(
					"{open}c_other_ := lower_{c}(a_, other)\nif a_.err != nil {{\n\treturn {}\n}}\n{}{done}",
					failed("a_.err"),
					checked(sig(), &[this, "c_other_".to_string()], &failed)
				),
				(false, true) => format!(
					"{open}c_other_ := lower_{c}(a_, other)\n{}{done}",
					checked(sig(), &[this, "c_other_".to_string()], &failed)
				),
				(false, false) => format!(
					"{open}c_other_ := lower_{c}(other)\n{}{done}",
					checked(sig(), &[this, "c_other_".to_string()], &failed)
				),
			};
			methods.push(method(
				docs,
				member,
				vec![("other".to_string(), name.clone())],
				results,
				body,
			));
		}
		let default = t.default.then(|| {
			let func = format!("{}Default", name.trim_start_matches('*'));
			// A value that is not `Send` is made on a home, which its calls then run on.
			let homed = match self.abi.unsent(ty) {
				true => "_homed",
				false => "",
			};
			let lift = match object {
				true => format!("own_{c}(C.{c_}_default{homed}())"),
				false => format!("lift_{c}(C.{c_}_default{homed}())"),
			};
			let (results, ok) = match limited {
				true => (vec![name.clone(), "error".to_string()], ", nil"),
				false => (vec![name.clone()], ""),
			};
			Method {
				key: None,
				host: None,
				docs: format!("{func} is Rust's Default."),
				receiver: None,
				name: func,
				generics: String::new(),
				params: Vec::new(),
				results,
				body: format!("return {lift}{ok}"),
			}
		});
		let (mut methods, mut default) = (methods, default);
		if limited {
			let supported = self.qualify(Packages::RT, "Supported_");
			let on = self.abi.on(ty).0 & self.abi.api.all().0;
			let zero = self.zero(ty);
			for method in methods.iter_mut().chain(default.as_mut()) {
				let (what, failed) = match method.name.as_str() {
					"String" => ("to_string", "err_.Error()".to_string()),
					"GoString" => ("debug", "err_.Error()".to_string()),
					"Clone" => ("clone", "nil, err_".to_string()),
					"Equal" => ("eq", "false, err_".to_string()),
					"Compare" => ("cmp", "0, err_".to_string()),
					"PartialCompare" => ("partial_cmp", "0, false, err_".to_string()),
					_ => ("default", format!("{zero}, err_")),
				};
				method.body = format!(
					"if err_ := {supported}({on}, \"{c_}_{what}\"); err_ != nil {{\n\treturn {failed}\n}}\n{}",
					method.body
				);
			}
		}
		(methods, default)
	}

	fn record(&mut self, i: usize) {
		let abi = self.abi;
		let record = &abi.api.records[i];
		let c = abi.record(i);
		let ty = Type::Record(i);
		let name = self.named(&ty).1;
		let rust = abi.api.rust(&record.path, &record.args);
		if let Some(opaque) = &record.opaque {
			let text = format!(
				"{name} is `{rust}`, its bytes, which only Rust makes or reads: copy it, but never\nmake or change one. A zero {name} panics where Rust would read it, and == is a compile\nerror, since bytes alike need not be equal: Equal, if it has one, is Rust's.\n\n{}",
				record.docs
			);
			let _ = write!(
				self.types,
				"{}type {name} struct {{\n\t_ [0]func()\n\t// Bytes_ is its bytes, for the generated packages: use none of it.\n\tBytes_ [{}]uint{}\n\t// Made_ is whether Rust made it, rather than it being Go's zero value.\n\tMade_ bool\n}}\n\n",
				docs(text.trim(), record.deprecated.as_deref(), ""),
				opaque.units(),
				opaque.unit() * 8
			);
			let mut members = vec!["Bytes_".to_string(), "Made_".to_string()];
			let fields = members.clone();
			members.extend(self.methods_of(
				&ty,
				&c,
				&rust,
				record.traits,
				&record.methods,
				&Ty::Struct(c.clone()),
				&fields,
			));
			self.distinct(&rust, &members);
			return;
		}
		let fields: Vec<(String, String)> = (self.record_fields(i).into_iter().zip(&record.fields))
			.map(|(name, f)| (name, self.go(&f.ty)))
			.collect();
		let mut members: Vec<String> = fields.iter().map(|(f, _)| f.clone()).collect();
		let body: String = (record.fields.iter().zip(&fields))
			.map(|(f, (name, go))| format!("{}\t{name} {go}\n", docs(&f.docs, f.deprecated.as_deref(), "\t")))
			.collect();
		let text = format!("{name} is `{rust}`.\n\n{}", record.docs);
		let _ = write!(
			self.types,
			"{}type {name} struct {{\n{body}}}\n\n",
			docs(text.trim(), record.deprecated.as_deref(), "")
		);
		let fields: Vec<String> = members.clone();
		members.extend(self.methods_of(
			&ty,
			&c,
			&rust,
			record.traits,
			&record.methods,
			&Ty::Struct(c.clone()),
			&fields,
		));
		self.distinct(&rust, &members);
	}

	/// The Go names of a record's fields, kept apart from a method its traits give it, which
	/// an interface requires by name, as [`field_names`] keeps them.
	fn record_fields(&mut self, i: usize) -> Vec<String> {
		let record = &self.abi.api.records[i];
		let taken = self.trait_methods(&Type::Record(i), record.traits);
		let names = field_names(&record.fields, &taken);
		for (f, name) in record.fields.iter().zip(&names) {
			rust2_c::keys::field(&mut self.locked, &record.shown, &f.name, name);
		}
		names
	}

	/// The Go names of a data enum's variant's fields, clear of the methods its traits add.
	fn variant_fields(&mut self, i: usize, variant: &Variant) -> Vec<String> {
		let e = &self.abi.api.enums[i];
		let taken = self.trait_methods(&Type::Enum(i), e.traits);
		let names = field_names(&variant.fields, &taken);
		for (f, name) in variant.fields.iter().zip(&names) {
			rust2_c::keys::variant_field(&mut self.locked, &e.shown, &variant.name, &f.name, name);
		}
		names
	}

	/// The methods the traits `t` of the type `ty` add, which a field's name must clear.
	fn trait_methods(&self, ty: &Type, t: Traits) -> BTreeSet<String> {
		let methods = [
			(t.display, "String"),
			(t.debug, "GoString"),
			(t.eq, "Equal"),
			(t.ord != Order::None, "PartialCompare"),
			(t.ord == Order::Total, "Compare"),
			(self.errored(ty), "Error"),
		];
		(methods.iter())
			.filter(|(has, _)| *has)
			.map(|(_, name)| name.to_string())
			.collect()
	}

	/// A record's lift and lower.
	fn record_conv(&mut self, i: usize) -> String {
		let abi = self.abi;
		let record = &abi.api.records[i];
		let c = abi.record(i);
		let ty = Type::Record(i);
		let name = self.qualified(&ty);
		if let Some(opaque) = &record.opaque {
			let (local, bytes) = (
				self.named(&ty).1,
				format!("[{}]uint{}", opaque.units(), opaque.unit() * 8),
			);
			return format!(
				"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}{{Bytes_: *(*{bytes})(unsafe.Pointer(&c)), Made_: true}}\n}}\n\n\
				func lower_{c}(v {name}) C.{c} {{\n\tif !v.Made_ {{\n\t\tpanic(\"a zero {local}, which only Rust makes\")\n\t}}\n\treturn *(*C.{c})(unsafe.Pointer(&v.Bytes_))\n}}\n\n"
			);
		}
		let names = self.record_fields(i);
		let lifted: Vec<String> = (record.fields.iter().zip(&names))
			.map(|(f, field)| {
				let value = self.lift(&f.ty, &format!("c.{}", cgo_field(&abi::escape(&f.name))));
				format!("{field}: {value}")
			})
			.collect();
		let lowered: Vec<String> = (record.fields.iter().zip(&names))
			.map(|(f, field)| {
				let value = self.lower(&f.ty, &format!("v.{field}"));
				format!("{}: {value}", cgo_field(&abi::escape(&f.name)))
			})
			.collect();
		let param = self.arena_param(&ty);
		format!(
			"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}{{{}}}\n}}\n\nfunc lower_{c}({param}v {name}) C.{c} {{\n\treturn C.{c}{{{}}}\n}}\n\n",
			lifted.join(", "),
			lowered.join(", ")
		)
	}

	/// Make `method`'s failed checks and holder name it by the name its type gave it, if that
	/// renamed it, as a clash with a field or another method does.
	fn rehost(&mut self, method: &mut Method) {
		let Some(host) = method.host.as_mut().filter(|host| host.member != method.name) else {
			return;
		};
		let (old, new) = (
			format!("{}.{}", host.ty, host.member),
			format!("{}.{}", host.ty, method.name),
		);
		method.body = method.body.replace(&format!("\"{old}\")"), &format!("\"{new}\")"));
		// `abi::holder` names the call once, after a space: last, or before " returned".
		if let Some(holder) = host.held.as_ref().and_then(|held| self.holders.get_mut(held)) {
			let renamed = holder.replacen(&format!(" {old}"), &format!(" {new}"), 1);
			assert_ne!(*holder, renamed, "a holder names its call");
			*holder = renamed;
		}
		host.member = method.name.clone();
	}

	/// The methods and functions of a record, plain enum, or object, written after its type,
	/// returning its methods' names. A method named as one of its `fields` or an earlier
	/// method, as its traits' come first, takes a trailing `_`.
	#[allow(
		clippy::too_many_arguments,
		reason = "a type's every part, which its three kinds each pass"
	)]
	fn methods_of(
		&mut self,
		ty: &Type,
		c: &str,
		rust: &str,
		traits: crate::ir::Traits,
		functions: &[Function],
		owner: &Ty,
		fields: &[String],
	) -> Vec<String> {
		let (mut methods, statics) = self.members(ty, c, rust, traits, functions, owner);
		let mut members = Vec::new();
		let mut taken: BTreeSet<String> = fields.iter().cloned().collect();
		let error = self.errored(ty);
		// What its traits make, and `Error`, keep their names, which an interface requires,
		// before Rust's, which keep apart as one scope.
		for method in methods.iter_mut().filter(|m| m.key.is_none()) {
			while method.vetted(error) || !taken.insert(method.name.clone()) {
				method.name.push('_');
			}
		}
		let own: Vec<usize> = (0..methods.len()).filter(|&k| methods[k].key.is_some()).collect();
		let rust: Vec<&str> = (own.iter())
			.map(|&k| {
				let key = methods[k].key.as_deref();
				(functions.iter())
					.find(|f| Some(rust2_c::keys::function_key(f).as_str()) == key)
					.expect("a method is of its type's functions")
					.name()
			})
			.collect();
		for &k in &own {
			while methods[k].vetted(error) {
				methods[k].name.push('_');
			}
		}
		let spelled = own.iter().map(|&k| methods[k].name.clone()).collect();
		let names = abi::named(
			&rust,
			spelled,
			|rust, name| abi::snake(name) == rust,
			|_, name| taken.contains(name),
			abi::underscored,
		);
		for (k, name) in own.into_iter().zip(names) {
			taken.insert(name.clone());
			methods[k].name = name;
		}
		// Each method's final name and receiver, by its lock key, which a stream's adapter calls.
		let mut named = BTreeMap::new();
		for mut method in methods {
			self.rehost(&mut method);
			if let Some(key) = &method.key {
				self.locked.insert(key.clone(), method.name.clone());
				named.insert(key.clone(), (method.name.clone(), method.receiver.clone()));
			}
			members.push(method.name.clone());
			self.types.push_str(&method.write());
		}
		// A stream's adapter, named after every method of Rust's, so a clash renames the adapter.
		let pkg = self.pkg;
		let streams = (functions.iter()).filter(|f| f.home.krate == pkg && matches!(ty, Type::Object(_)));
		for function in streams {
			let Some(item) = function.stream() else { continue };
			let key = rust2_c::keys::function_key(function);
			let Some((next, receiver)) = named.get(&key).cloned() else {
				continue;
			};
			let mut adapter = self.stream(function, item, &next, &format!("self.{next}"));
			adapter.receiver = receiver;
			while !taken.insert(adapter.name.clone()) {
				adapter.name.push('_');
			}
			self.locked.insert(format!("{key} / stream"), adapter.name.clone());
			members.push(adapter.name.clone());
			self.types.push_str(&adapter.write());
		}
		for function in statics {
			self.types.push_str(&function.write());
		}
		members
	}

	/// The methods of a type, and its functions, each of which it claims: its traits', its
	/// own, and `Error` if a function returns it as its error.
	fn members(
		&mut self,
		ty: &Type,
		c: &str,
		rust: &str,
		traits: crate::ir::Traits,
		functions: &[Function],
		owner: &Ty,
	) -> (Vec<Method>, Vec<Method>) {
		let (mut methods, default) = self.traits(ty, c, traits);
		for method in &methods {
			let t = match method.name.as_str() {
				"String" => "Display",
				"GoString" => "Debug",
				"Clone" => "Clone",
				"Equal" => "PartialEq",
				"PartialCompare" => "PartialOrd",
				"Compare" => "Ord",
				name => unreachable!("no trait exports {name}"),
			};
			rust2_c::keys::trait_member(&mut self.locked, self.abi.api.shown(ty), t, &method.name);
		}
		let mut statics = Vec::new();
		if let Some(mut default) = default {
			default.name = self.claim(&default.name, format!("`{rust}`'s Default"));
			rust2_c::keys::trait_member(&mut self.locked, self.abi.api.shown(ty), "Default", &default.name);
			statics.push(default);
		}
		let pkg = self.pkg;
		for function in functions.iter().filter(|f| f.home.krate == pkg) {
			let mut method = self.function(function, Some(owner), Some(ty));
			match method.receiver {
				Some(_) => methods.push(method),
				None => {
					method.name = self.claim(&method.name, format!("fn `{}`", function.path.join("::")));
					rust2_c::keys::function(&mut self.locked, function, &method.name);
					statics.push(method);
				}
			}
		}
		if self.errored(ty) {
			let message = match (traits.display, traits.debug) {
				(true, _) => "self.String()".to_string(),
				(false, true) => "self.GoString()".to_string(),
				(false, false) => format!("{rust:?}"),
			};
			methods.push(Method {
				key: None,
				host: None,
				docs: "Error is its message, as an error Rust returned.".to_string(),
				receiver: Some(format!("self {}", self.go(ty))),
				name: "Error".to_string(),
				generics: String::new(),
				params: Vec::new(),
				results: vec!["string".to_string()],
				body: format!("return {message}"),
			});
		}
		(methods, statics)
	}

	/// Whether a function returns `ty` as its error, which it then implements.
	fn errored(&self, ty: &Type) -> bool {
		let api = self.abi.api;
		let mut all = (api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(&api.functions);
		all.any(|f| f.errors().any(|e| e.base() == ty))
	}

	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		let c = abi.enumeration(i);
		let ty = Type::Enum(i);
		let name = self.named(&ty).1;
		let rust = abi.api.rust(&e.path, &e.args);
		let text = format!("{name} is `{rust}`.\n\n{}", e.docs);
		if e.plain() {
			let consts: String = (e.variants.iter())
				.map(|v| {
					let variant = &self.variants[&(c.clone(), v.name.clone())];
					format!("\t{variant} {name} = {}\n", v.discriminant)
				})
				.collect();
			let _ = write!(
				self.types,
				"{}type {name} int32\n\nconst (\n{consts})\n\n",
				docs(text.trim(), e.deprecated.as_deref(), "")
			);
			let members = self.methods_of(&ty, &c, &rust, e.traits, &e.methods, &Ty::Enum(c.clone()), &[]);
			self.distinct(&rust, &members);
			return;
		}
		// An interface each variant's struct implements, sealed by a method of its own. Each
		// method is a function of the interface, which each variant's forwards to.
		let seal = format!("is_{c}");
		let (methods, mut statics) = self.members(&ty, &c, &rust, e.traits, &e.methods, &Ty::Struct(c.clone()));
		// A `&mut self` method writes back a whole value, perhaps of another variant, which an
		// interface's method cannot: it is a function of the package taking a pointer to it.
		let (written, mut methods): (Vec<Method>, Vec<Method>) = methods
			.into_iter()
			.partition(|m| m.receiver.as_ref().is_some_and(|r| r.starts_with("self *")));
		for mut method in written {
			let receiver = method.receiver.take().expect("a method has its receiver");
			let old = format!("{name}.{}", method.name);
			method.name = self.claim(
				&format!("{name}{}", method.name),
				format!("`{rust}`'s `&mut self` method"),
			);
			method.body = method
				.body
				.replace(&format!("\"{old}\")"), &format!("\"{}\")", method.name));
			if let Some(host) = method.host.take()
				&& let Some(holder) = host.held.as_ref().and_then(|held| self.holders.get_mut(held))
			{
				*holder = holder.replacen(&format!(" {old}"), &format!(" {}", method.name), 1);
			}
			let pointer = receiver.strip_prefix("self ").expect("a receiver is self").to_string();
			method.params.insert(0, ("self".to_string(), pointer));
			if let Some(key) = &method.key {
				self.locked.insert(key.clone(), method.name.clone());
			}
			statics.push(method);
		}
		// Each variant's struct declares its fields beside the methods it forwards, so a method
		// takes a trailing `_` beside one, as a record's does beside its own.
		let mut taken: BTreeSet<String> = (e.variants.iter())
			.flat_map(|variant| self.variant_fields(i, variant))
			.collect();
		taken.insert(seal.clone());
		let error = self.errored(&ty);
		for method in &mut methods {
			while method.vetted(error) || !taken.insert(method.name.clone()) {
				method.name.push('_');
			}
			self.rehost(method);
			if let Some(key) = &method.key {
				self.locked.insert(key.clone(), method.name.clone());
			}
		}
		let mut interface = format!("\t{seal}()\n");
		let mut shared = String::new();
		for method in &methods {
			let _ = writeln!(
				interface,
				"{}\t{}",
				docs(method.docs.trim(), None, "\t"),
				method.signature()
			);
			let mut function = Method {
				key: None,
				host: None,
				docs: String::new(),
				receiver: None,
				name: format!("{c}_{}", abi::snake(&method.name)),
				generics: String::new(),
				params: method.params.clone(),
				results: method.results.clone(),
				body: method.body.clone(),
			};
			function.params.insert(0, ("self".to_string(), name.clone()));
			shared.push_str(&function.write());
		}
		let _ = write!(
			self.types,
			"{}type {name} interface {{\n{interface}}}\n\n{shared}",
			docs(text.trim(), e.deprecated.as_deref(), "")
		);
		for variant in &e.variants {
			let vname = self.variants[&(c.clone(), variant.name.clone())].clone();
			let fields: Vec<(String, String)> = (self.variant_fields(i, variant).into_iter())
				.zip(variant.fields.iter().map(|f| self.go(&f.ty)))
				.collect();
			let mut members: Vec<String> = fields.iter().map(|(f, _)| f.clone()).collect();
			members.extend(methods.iter().map(|m| m.name.clone()));
			self.distinct(&format!("{rust}::{}", variant.name), &members);
			let body: String = fields.iter().map(|(f, go)| format!("\t{f} {go}\n")).collect();
			let _ = write!(
				self.types,
				"// {vname} is `{rust}::{}`.\ntype {vname} struct {{\n{body}}}\n\nfunc ({vname}) {seal}() {{}}\n\n",
				variant.name
			);
			for method in &methods {
				let mut args = vec!["self".to_string()];
				args.extend(method.params.iter().map(|(n, _)| n.clone()));
				let call = format!("{c}_{}({})", abi::snake(&method.name), args.join(", "));
				let forward = Method {
					key: None,
					host: None,
					docs: String::new(),
					receiver: Some(format!("self {vname}")),
					name: method.name.clone(),
					generics: String::new(),
					params: method.params.clone(),
					results: method.results.clone(),
					body: match method.results.is_empty() {
						true => call,
						false => format!("return {call}"),
					},
				};
				self.types.push_str(&forward.write());
			}
		}
		for function in statics {
			self.types.push_str(&function.write());
		}
	}

	/// An enum's lift and lower.
	fn enum_conv(&mut self, i: usize) -> String {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		let c = abi.enumeration(i);
		let ty = Type::Enum(i);
		let name = self.qualified(&ty);
		// A value of a variant the library's target lacks is refused as it crosses.
		let checks: Vec<Option<String>> = (e.variants.iter())
			.map(|v| self.on(v.on, &format!("{c}.{}", v.name)))
			.collect();
		if e.plain() {
			let cases: String = (e.variants.iter().zip(&checks))
				.filter_map(|(v, check)| Some(format!("\tcase {}:\n\t\t{}\n", v.discriminant, check.as_ref()?)))
				.collect();
			let check = match cases.is_empty() {
				true => String::new(),
				false => format!("\tswitch v {{\n{cases}\t}}\n"),
			};
			return format!(
				"func lift_{c}(c C.{c}) {name} {{\n\treturn {name}(c)\n}}\n\nfunc lower_{c}(v {name}) C.{c} {{\n{check}\treturn C.{c}(v)\n}}\n\n"
			);
		}
		let mut lifts = Vec::new();
		let mut lowers = Vec::new();
		let mut derefs = Vec::new();
		let (krate, _) = self.named(&ty);
		for ((n, variant), check) in e.variants.iter().enumerate().zip(checks) {
			let vname = self.qualify(krate, &self.variants[&(c.clone(), variant.name.clone())]);
			derefs.push(format!("\tcase *{vname}:\n\t\tif p != nil {{\n\t\t\tv = *p\n\t\t}}\n"));
			let payload = abi::payload(&c, &variant.name);
			let check = check.map(|check| format!("\t\t{check}\n")).unwrap_or_default();
			if variant.fields.is_empty() {
				lifts.push(format!("\tcase {n}:\n\t\treturn {vname}{{}}\n"));
				lowers.push(format!("\tcase {vname}:\n{check}\t\tc.tag = {n}\n"));
				continue;
			}
			let names = self.variant_fields(i, variant);
			let lifted: Vec<String> = (variant.fields.iter().zip(&names))
				.map(|(f, name)| {
					let value = self.lift(&f.ty, &format!("p.{}", cgo_field(&abi::escape(&f.name))));
					format!("{name}: {value}")
				})
				.collect();
			let lowered: Vec<String> = (variant.fields.iter().zip(&names))
				.map(|(f, name)| {
					let value = self.lower(&f.ty, &format!("v.{name}"));
					format!("{}: {value}", cgo_field(&abi::escape(&f.name)))
				})
				.collect();
			lifts.push(format!(
				"\tcase {n}:\n\t\tp := (*C.{payload})(unsafe.Pointer(&c.anon0))\n\t\treturn {vname}{{{}}}\n",
				lifted.join(", ")
			));
			lowers.push(format!(
				"\tcase {vname}:\n{check}\t\tc.tag = {n}\n\t\t*(*C.{payload})(unsafe.Pointer(&c.anon0)) = C.{payload}{{{}}}\n",
				lowered.join(", ")
			));
		}
		let param = self.arena_param(&ty);
		format!(
			"func lift_{c}(c C.{c}) {name} {{\n\tswitch c.tag {{\n{}\t}}\n\tpanic(\"{c}: an invalid tag\")\n}}\n\n\
			func lower_{c}({param}v {name}) C.{c} {{\n\t// A variant's pointer has its methods too, so it is one, as `errors.As` finds it.\n\tswitch p := v.(type) {{\n{}\t}}\n\tvar c C.{c}\n\tswitch v := v.(type) {{\n{}\tdefault:\n\t\tpanic(\"a nil {name}\")\n\t}}\n\treturn c\n}}\n\n",
			lifts.join(""),
			derefs.join(""),
			lowers.join("")
		)
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		let c = abi.object(i);
		let ty = Type::Object(i);
		let name = self.named(&ty).1;
		let rust = abi.api.rust(&object.path, &object.args);
		let handle = self.qualify(Packages::RT, "Handle_");
		let close = match abi.checked[i] {
			true => {
				"// Close drops the value now, as Rust's drop does, and frees the handle once no call holds\n\
				// it: a call after it fails, and Close fails while a call borrows the value, changing\n\
				// nothing.\n"
			}
			false => {
				"// Close frees the handle now, rather than once the GC collects it: a call after it fails,\n\
				// and Close fails while a call holds it, changing nothing.\n"
			}
		};
		let text = format!(
			"{name} is `{rust}`, a handle Close frees, or else the GC once it collects it.\n\n{}",
			object.docs
		);
		let _ = write!(
			self.types,
			"{}type {name} struct {{\n\t// Handle_ is the handle it owns, for the generated packages: use none of it.\n\tHandle_ *{handle}\n}}\n\n\
			{close}func (self *{name}) Close() error {{\n\treturn self.Handle_.Close()\n}}\n\n",
			docs(text.trim(), object.deprecated.as_deref(), "")
		);
		rust2_c::keys::trait_member(&mut self.locked, &object.shown, "Drop", "Close");
		let mut members = vec!["Close".to_string(), "Handle_".to_string()];
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		let fields = members.clone();
		members.extend(self.methods_of(&ty, &c, &rust, object.traits, &object.methods, &owner, &fields));
		self.distinct(&rust, &members);
	}

	/// An object's free, own, lend, and hold of one that may be nil.
	fn object_conv(&mut self, i: usize) -> String {
		let c = self.abi.object(i);
		let c_ = rust2_c::abi::stem(&c);
		let ty = Type::Object(i);
		let (_, local) = self.named(&ty);
		let name = self.qualified(&ty);
		let handle = self.qualify(Packages::RT, "Handle_");
		let (drop, dropping) = match self.abi.checked[i] {
			true => (
				format!(
					"// drop_{c} drops the value of the handle p, which Rust checks, then, given its state,\n\
					// frees p if the drop passed, storing closed to state once it can no longer fail.\n\
					func drop_{c}(p, state unsafe.Pointer) error {{\n\tclosed := C.{shim}((*C.{c})(p), (*C.int64_t)(state))\n\treturn {status_}(int32(closed.status), C.GoString(closed.holder), \"{local}.Close\")\n}}\n\n",
					shim = self.close_c(&c),
					status_ = self.qualify(Packages::RT, "Status_"),
				),
				format!("drop_{c}"),
			),
			false => (String::new(), "nil".to_string()),
		};
		format!(
			"func free_{c}(p unsafe.Pointer) {{\n\tC.{c_}_free((*C.{c})(p))\n}}\n\n\
			{drop}\
			// own_{c} owns a handle Rust returned, or is nil for none: the object and its handle\n\
			// in one allocation, in the nursery Own puts it in.\n\
			func own_{c}(raw *C.{c}) *{name} {{\n\tif raw == nil {{\n\t\treturn nil\n\t}}\n\to := &struct {{\n\t\tv {name}\n\t\th {handle}\n\t}}{{}}\n\to.h.Init(unsafe.Pointer(raw), free_{c}, {dropping}, \"{local}\")\n\to.v.Handle_ = &o.h\n\to.h.Own()\n\treturn &o.v\n}}\n\n\
			// lend_{c} is a handle Rust lends for a call, which it frees itself.\n\
			func lend_{c}(raw *C.{c}) *{name} {{\n\to := &struct {{\n\t\tv {name}\n\t\th {handle}\n\t}}{{}}\n\to.h.Init(unsafe.Pointer(raw), nil, nil, \"{local}\")\n\to.v.Handle_ = &o.h\n\treturn &o.v\n}}\n\n\
			// holdOption_{c} is v's handle, held until the call returns, or nil for none.\n\
			func holdOption_{c}(a_ *arena_, v *{name}) *C.{c} {{\n\tif v == nil {{\n\t\treturn nil\n\t}}\n\treturn (*C.{c})(a_.hold(v.Handle_, v))\n}}\n\n"
		)
	}

	fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		let c = abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let ty = Type::Callback(i, crate::ir::Dyn::Impl);
		let name = self.named(&ty).1;
		let rust = callback.path.join("::");
		let vtable = self.vtables[&c].clone();
		let p = &abi.prefix;
		let mut body = Vec::new();
		let mut members = Vec::new();
		let mut table = vec!["\tv.free = goRelease\n".to_string()];
		let signatures: Vec<(Vec<String>, Option<String>)> = (callback.methods.iter())
			.map(|method| {
				let types: Vec<String> = method.params.iter().map(|p| self.go_param(&p.ty)).collect();
				let ret = match method.ok {
					Type::Unit => None,
					_ => Some(self.go(&method.ok)),
				};
				(types, ret)
			})
			.collect();
		// An interface's method is vetted too, though never as an `error`'s.
		let spelled = (callback.methods.iter().zip(&signatures))
			.map(|(method, (types, ret))| {
				let ps: Vec<&str> = types.iter().map(String::as_str).collect();
				let rs: Vec<&str> = ret.iter().map(String::as_str).collect();
				let mut member = pascal(method.name());
				while vetted(&member, &ps, &rs, false) {
					member.push('_');
				}
				member
			})
			.collect();
		let methods: Vec<&str> = callback.methods.iter().map(|method| method.name()).collect();
		let named = abi::named(
			&methods,
			spelled,
			|rust, name| abi::snake(name) == rust,
			|_, _| false,
			abi::underscored,
		);
		for ((method, (types, ret)), member) in callback.methods.iter().zip(signatures).zip(named) {
			rust2_c::keys::function(&mut self.locked, method, &member);
			members.push(member.clone());
			let names = self.locals(&method.params);
			let params: Vec<String> = (names.iter().zip(&types))
				.map(|(name, ty)| format!("{name} {ty}"))
				.collect();
			let ret = match &ret {
				None => String::new(),
				Some(ret) => format!(" {ret}"),
			};
			body.push(format!(
				"{}\t{member}({}){ret}",
				docs(
					&self.function_docs(method, doc::sections(&method.docs).body),
					method.deprecated.as_deref(),
					"\t"
				),
				params.join(", ")
			));
			let export = format!("{p}Go_{}_{}", self.bare(&c), method.name());
			let ps: Vec<String> = (0..method.params.len()).map(|k| format!("p{k}")).collect();
			let args: Vec<String> = (method.params.iter().zip(&ps))
				.map(|(p, e)| self.lift_lent(&p.ty, e))
				.collect();
			let call = format!("given_(data).({name}).{member}({})", args.join(", "));
			let ret_ty = abi.ty(&method.ok);
			let c_params: Vec<(String, Ty)> = (method.params.iter().zip(&ps))
				.map(|(param, n)| (n.clone(), abi.ty(&param.ty)))
				.collect();
			let call = match method.ok {
				Type::Unit => format!("\t{call}\n"),
				_ => format!("\treturn {}\n", self.lower_scalar(&method.ok, &call)),
			};
			self.export(&export, &c_params, &ret_ty, &call);
			table.push(format!(
				"\tv.{} = (*[0]byte)(C.{export})\n",
				cgo_field(&abi::member(method))
			));
		}
		self.distinct(&rust, &members);
		let text = format!(
			"{name} is `{rust}`, implemented in Go. Rust calls its methods from any goroutine's\nthread, and lets go of the implementation once it drops it, closing it if it is an\nio.Closer.\n\n{}",
			callback.docs
		);
		let _ = write!(
			self.types,
			"{}type {name} interface {{\n{}\n}}\n\n\
			var vtable_{c} = func() *C.{c_}_vtable {{\n\tv := (*C.{c_}_vtable)(C.malloc(C.size_t(unsafe.Sizeof(C.{c_}_vtable{{}}))))\n{}\treturn v\n}}()\n\n\
			// {vtable} is the table of {name}'s methods Rust calls, for the generated packages.\n\
			func {vtable}() unsafe.Pointer {{\n\treturn unsafe.Pointer(vtable_{c})\n}}\n\n",
			docs(text.trim(), callback.deprecated.as_deref(), ""),
			body.join("\n"),
			table.join("")
		);
	}

	/// A callback's lower: a Go implementation, kept for Rust until it drops it.
	fn callback_conv(&mut self, i: usize) -> String {
		let c = self.abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let ty = Type::Callback(i, crate::ir::Dyn::Impl);
		let (krate, local) = self.named(&ty);
		let name = self.qualify(krate, &local);
		let vtable = self.qualify(krate, &self.vtables[&c]);
		format!(
			"func lower_{c}(v {name}) C.{c} {{\n\tif v == nil {{\n\t\tpanic(\"a nil {local}\")\n\t}}\n\treturn C.{c}{{vtable: (*C.{c_}_vtable)({vtable}()), data: give_(v)}}\n}}\n\n"
		)
	}

	/// The C value of a scalar `e` of type `ty` a callback returns, needing no arena.
	fn lower_scalar(&mut self, ty: &Type, e: &str) -> String {
		match ty {
			Type::Bool | Type::Int(_) | Type::F32 | Type::F64 => self.lower(ty, e),
			Type::NonZero(_) | Type::Char => self.lower(ty, e),
			Type::Enum(i) if self.abi.api.enums[*i].plain() => self.lower(ty, e),
			other => unreachable!("a callback returns a scalar, not {other:?}"),
		}
	}

	/// A function Go exports to C as `name`, taking its data then `params`, returning
	/// `ret`, with `body`, and its declaration for the preamble, whose handles are not
	/// `const`, as cgo declares them.
	fn export(&mut self, name: &str, params: &[(String, Ty)], ret: &Ty, body: &str) {
		let unconst = |ty: &Ty| match ty {
			Ty::Handle { name, .. } => Ty::Handle {
				name: name.clone(),
				constant: false,
			},
			ty => ty.clone(),
		};
		let decls: Vec<String> = std::iter::once("void *data".to_string())
			.chain(
				params
					.iter()
					.map(|(n, ty)| rust2_c::header::decl(self.abi, &unconst(ty), n)),
			)
			.collect();
		self.decls.push(format!(
			"extern {};",
			rust2_c::header::decl(self.abi, &unconst(ret), &format!("{name}({})", decls.join(", ")))
		));
		let go_params: Vec<String> = std::iter::once("data unsafe.Pointer".to_string())
			.chain(params.iter().map(|(n, ty)| format!("{n} {}", self.c_go(ty))))
			.collect();
		let ret = match ret {
			Ty::Void => String::new(),
			ret => format!(" {}", self.c_go(ret)),
		};
		let _ = write!(
			self.exports,
			"//export {name}\nfunc {name}({}){ret} {{\n{body}}}\n\n",
			go_params.join(", ")
		);
	}

	/// The trampoline C calls for a closure of type `ty`, which Rust lends for a call or
	/// keeps: it lends each object it takes by reference as its type, ended once it returns,
	/// and hands Rust what the closure returns, writing a `Result` through its outs.
	fn trampoline(&mut self, ty: &Type, closure: &Closure) -> String {
		let go = self.go(ty);
		// Keyed by the Rust closure, since Go spells a borrowed and a copied object alike.
		if let Some(name) = self.closures.get(closure) {
			return name.clone();
		}
		let name = format!(
			"{}Go_{}_closure{}",
			self.abi.prefix,
			self.set.name(self.pkg),
			self.closures.len()
		);
		self.closures.insert(closure.clone(), name.clone());
		let lent = &closure.params;
		let ps: Vec<String> = (0..lent.len()).map(|k| format!("p{k}")).collect();
		let mut body = format!("\tf_ := lent_(data).({go})\n");
		let mut args = Vec::new();
		for (k, (ty, p)) in lent.iter().zip(&ps).enumerate() {
			match ty {
				Type::Ref(_, object) if matches!(**object, Type::Object(_)) => {
					let Type::Object(i) = **object else { unreachable!() };
					self.convert(object);
					let l = format!("l{k}_");
					let _ = writeln!(body, "\t{l} := lend_{}({p})", self.abi.object(i));
					let _ = writeln!(body, "\tdefer {l}.Handle_.End()");
					args.push(l);
				}
				ty => args.push(self.lift_lent(ty, p)),
			}
		}
		let call = format!("f_({})", args.join(", "));
		let mut params: Vec<(String, Ty)> = lent
			.iter()
			.zip(&ps)
			.map(|(ty, p)| (p.clone(), self.abi.ty(ty)))
			.collect();
		let ret_ty = match &closure.err {
			None => {
				match &closure.ok {
					Type::Unit => {
						let _ = writeln!(body, "\t{call}");
					}
					ok => {
						let _ = writeln!(body, "\treturn {}", self.returned(ok, &call));
					}
				}
				self.abi.ty(&closure.ok)
			}
			Some(err) => {
				let ok = match &closure.ok {
					Type::Unit => {
						let _ = writeln!(body, "\terr_ := {call}");
						None
					}
					ok => {
						let _ = writeln!(body, "\tr_, err_ := {call}");
						Some(ok)
					}
				};
				let _ = writeln!(
					body,
					"\tif err_ != nil {{\n\t\t*e_ = {}\n\t\treturn false\n\t}}",
					match err {
						// The error's message, which is not UTF-8 only where the closure made it
						// so, aborting, as Rust has no caller to return that to.
						Type::String => "cBufCopy(err_.Error())".to_string(),
						err => self.returned(err, "err_.Error()"),
					}
				);
				if let Some(ok) = ok {
					let _ = writeln!(body, "\t*o_ = {}", self.returned(ok, "r_"));
					params.push(("o_".to_string(), Ty::Out(Box::new(self.abi.ty(ok)))));
				}
				let _ = writeln!(body, "\treturn true");
				params.push(("e_".to_string(), Ty::Out(Box::new(self.abi.ty(err)))));
				Ty::Bool
			}
		};
		self.export(&name, &params, &ret_ty, &body);
		name
	}

	/// The C value Rust takes from the Go value `e` of type `ty` a closure returned, which
	/// Rust then owns: a string's copy, and a value as it lowers.
	fn returned(&mut self, ty: &Type, e: &str) -> String {
		match ty {
			Type::String => format!("cBufCopy({e}.String())"),
			Type::Record(_) | Type::Option(_) => self.lower(ty, e),
			ty => self.lower_scalar(ty, e),
		}
	}

	/// The Go statement closing each handle the value `e` of type `ty` holds, once a call
	/// moved their values out.
	fn close(&self, ty: &Type, e: &str, depth: usize) -> String {
		match ty {
			Type::Option(inner) => match inner.base() {
				Type::Object(_) => format!("if {e} != nil {{ {e}.Handle_.Moved() }}"),
				Type::Option(item) => {
					let v = format!("v{depth}_");
					format!(
						"if {e} != nil {{ if {v}, ok := {e}.Get(); ok {{ {} }} }}",
						self.close(item, &v, depth + 1)
					)
				}
				_ => {
					let v = format!("v{depth}_");
					format!("if {e} != nil {{ {v} := *{e}; {} }}", self.close(inner, &v, depth + 1))
				}
			},
			Type::Box(inner) => self.close(inner, e, depth),
			Type::Result(ok, err) => {
				let v = format!("v{depth}_");
				let side = |held: &Type, get: &str| match self.abi.moves(held) {
					true => format!(
						"if {v}, ok := {e}.{get}(); ok {{ {} }}",
						self.close(held, &v, depth + 1)
					),
					false => String::new(),
				};
				let sides = [side(ok, "Value"), side(err, "Err")];
				let sides: Vec<String> = sides.into_iter().filter(|side| !side.is_empty()).collect();
				sides.join("; ")
			}
			Type::Tuple(elements) if elements.len() == 1 => self.close(&elements[0], e, depth),
			Type::Tuple(elements) => {
				let closes: Vec<String> = (elements.iter().enumerate())
					.filter(|(_, ty)| self.abi.moves(ty))
					.map(|(k, ty)| self.close(ty, &format!("{e}.V{k}"), depth))
					.collect();
				closes.join("; ")
			}
			Type::List(_, inner) => {
				let v = format!("v{depth}_");
				// A native map's keys hold no handle, and its range gives its values.
				let inner = match native(ty) {
					Some((_, Some(value))) => value,
					_ => inner,
				};
				format!("for _, {v} := range {e} {{ {} }}", self.close(inner, &v, depth + 1))
			}
			_ => format!("{e}.Handle_.Moved()"),
		}
	}

	/// `function`'s Go form: a method of `owner` (whose IR type is `owner_ty`) if it has one
	/// and a receiver, or else a function of the package.
	fn function(&mut self, function: &Function, owner: Option<&Ty>, owner_ty: Option<&Type>) -> Method {
		let abi = self.abi;
		let export = abi.export(function, owner).on_home();
		let c_name = export.call.name.clone();
		let owner_c = match owner {
			Some(Ty::Struct(n) | Ty::Enum(n) | Ty::Handle { name: n, .. }) => Some(n.clone()),
			_ => None,
		};
		let own = match &owner_c {
			Some(o) => export.named.strip_prefix(o.as_str()).and_then(|r| r.strip_prefix('_')),
			None => None,
		};
		let receiver = function.receiver.filter(|_| owner.is_some());
		let type_name = owner_ty.map(|ty| self.named(ty).1);
		let member = match (own, receiver, &type_name) {
			(Some(own), Some(_), _) => pascal(own),
			(Some("new"), None, Some(t)) => format!("New{t}"),
			(Some(own), None, Some(t)) => match function.access {
				Access::Const => format!("{t}{}", own.to_uppercase()),
				_ => format!("{t}{}", pascal(own)),
			},
			_ => {
				let rest = rest(&abi.prefix, &export.named, &function.shown, &function.home);
				match function.access {
					Access::Const => rest.to_uppercase(),
					_ => pascal(rest),
				}
			}
		};
		// A positional field's accessor, `0Get`, is `V0Get`, as its field is `V0`.
		let member = match member.starts_with(|c: char| c.is_ascii_digit()) {
			true => format!("V{member}"),
			false => member,
		};
		let classes = self.classes.get(self.pkg);
		let member = match (receiver.is_some(), member.as_str()) {
			// What every object or value of the type already has.
			(true, "Close" | "Error") => format!("{member}_"),
			// A type's name, which Go's case cannot keep apart from a function's as C's does:
			// one that returns that type makes it, as `new` does, and any other is escaped.
			(false, name) if classes.is_some_and(|classes| classes.contains(name)) => {
				let made = match &function.ok {
					Type::Option(inner) => &**inner,
					ok => ok,
				};
				let made = match made {
					Type::Record(_) | Type::Enum(_) | Type::Object(_) => Some(self.named(made)),
					_ => None,
				};
				match made {
					Some((krate, made)) if krate == self.pkg && made == name => format!("New{member}"),
					_ => format!("{member}_"),
				}
			}
			_ => member,
		};

		rust2_c::keys::function(&mut self.locked, function, &member);
		// Its Go name, which a failed check's error names the call by.
		let host = match (receiver, &type_name) {
			(Some(_), Some(t)) => format!("{t}.{member}"),
			_ => member.clone(),
		};
		let held = export.call.status().is_some() && abi::holds(function);
		if held {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}
		let host_of = type_name.as_ref().filter(|_| receiver.is_some()).map(|t| Host {
			ty: t.clone(),
			member: member.clone(),
			held: held.then(|| export.held.clone()),
		});

		// A future whose output a type parameter leaves free takes a Go function of any
		// result: one type parameter for every input whose output the call returns, and one
		// of its own for each other, whose output Rust drops. A method takes `any`, since Go
		// gives a method no type parameters.
		let mut dropped = Vec::new();
		self.payload = "any".to_string();
		let generics = match receiver {
			Some(_) => String::new(),
			None => {
				let fresh = |names: &BTreeMap<String, String>, base: String| {
					let mut name = base;
					while names.contains_key(&name) {
						name.push('_');
					}
					name
				};
				let returned = (function.params.iter()).any(|p| p.ty == Type::PayloadFuture(true));
				let others = (function.params.iter())
					.filter(|p| p.ty == Type::PayloadFuture(false))
					.count();
				for k in 0..others {
					let base = match others {
						1 => "U".to_string(),
						_ => format!("U{k}"),
					};
					dropped.push(fresh(&self.names, base));
				}
				let mut generics: Vec<String> = Vec::new();
				if returned {
					self.payload = fresh(&self.names, "T".to_string());
					generics.push(self.payload.clone());
				}
				generics.extend(dropped.iter().cloned());
				match generics.is_empty() {
					true => String::new(),
					false => format!("[{} any]", generics.join(", ")),
				}
			}
		};
		let mut dropped = dropped.into_iter();

		// A tuple of one returned whole is its element, written through its one out pointer.
		// Only a tuple returned whole is written element by element.
		let oks: Vec<Type> = match &function.ok {
			Type::Unit => Vec::new(),
			Type::Tuple(elements) => elements.iter().map(strip_nested_refs).collect(),
			ok => vec![strip_nested_refs(ok)],
		};
		let err = function.err.as_ref().map(strip_nested_refs);
		let mut results: Vec<String> = oks.iter().map(|ty| self.go(ty)).collect();
		// A call that takes an object, as its receiver or held in any value it takes,
		// returns an error once that object is closed, as one taking text or a char does
		// once Rust's type does not hold it.
		let status = export.call.status().is_some();
		let everywhere = abi.api.everywhere(function.on);
		let closable = receiver.is_some() && owner_ty.is_some_and(|ty| self.fails(ty))
			|| function.params.iter().any(|p| self.fails(&p.ty))
			|| status
			|| !everywhere;
		if function.err.is_some() || function.future || closable {
			results.push("error".to_string());
		}
		// What a call returns before it is made: each result's zero, then the error.
		let mut zeros: Vec<String> = oks.iter().map(|ty| self.zero(ty)).collect();
		zeros.push(String::new());
		let fail = |error: &str| {
			let mut values = zeros.clone();
			*values.last_mut().expect("the error") = error.to_string();
			format!("return {}", values.join(", "))
		};

		let mut prelude: Vec<String> = Vec::new();
		// A nil input future, which panics before the call holds, lowers, or gives anything, as a
		// nil trait object does: run, its panic would be a payload Rust may drop unread.
		let mut nils: Vec<String> = Vec::new();
		// What closes each handle a call moved the value out of, once it passed its checks.
		let mut moves: Vec<String> = Vec::new();
		let mut checked = false;
		let mut arena = false;
		let mut args: Vec<String> = Vec::new();
		let mut c_params = export.call.params.iter();
		let mut go_receiver = None;
		if let Some(receiver) = receiver {
			let (_, c) = c_params.next().expect("a method has its receiver");
			let ty = owner_ty.expect("a method has its type").clone();
			let go = self.go(&ty);
			// A value's `&mut self` is a pointer receiver, which Rust writes back through.
			let pointer = matches!(c, Ty::InOut(_));
			go_receiver = Some(match pointer {
				true => format!("self *{go}"),
				false => format!("self {go}"),
			});
			match c {
				Ty::Handle { name, .. } => {
					let slot = self.qualify(Packages::RT, "Slot_");
					prelude.push(hold(&slot, "self", "h_", "s_", &fail("self.Handle_.Closed()")));
					args.push(format!("(*C.{name})(h_)"));
					let copy = matches!(ty, Type::Object(i) if abi.api.objects[i].copy);
					if receiver == Receiver::Owned && !copy {
						moves.push("self.Handle_.Moved()".to_string());
					}
				}
				_ => {
					let c = match abi.ty(&ty) {
						Ty::Struct(c) | Ty::Enum(c) => c,
						other => unreachable!("a value is a struct or enum, not {other:?}"),
					};
					self.convert(&ty);
					arena |= self.arena(&ty);
					let a = match self.arena(&ty) {
						true => "a_, ",
						false => "",
					};
					let deref = match pointer {
						true => "*",
						false => "",
					};
					prelude.push(format!("c_self_ := lower_{c}({a}{deref}self)"));
					args.push("c_self_".to_string());
					checked |= self.fails(&ty);
				}
			}
		}
		// Past the receiver, which Rust only reads, Rust takes each buffer passed by value.
		let take_at = prelude.len();
		// Whether an argument is a parameter's own buffer, and the arguments converted from
		// Go values, which may panic, such as on a nil enum.
		let mut bufs = false;
		let mut lowered = Vec::new();
		// The callbacks, which give Rust a handle only the call releases.
		let mut callbacks = Vec::new();
		let mut params = Vec::new();
		if function.future {
			params.push(("ctx".to_string(), "context.Context".to_string()));
		}
		let names = self.locals(&function.params);
		for (k, (param, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c) = c_params.next().expect("each parameter has its C one");
			if let Type::Closure(closure) = &param.ty {
				c_params.next().expect("a closure has its data");
				if closure.kept {
					c_params.next().expect("a kept closure has its free");
				}
			}
			let name = name.clone();
			// A value passed for `&mut`: the call reads it and writes back what it left.
			if param.ty.written() {
				let inner = param.ty.base();
				params.push((name.clone(), format!("*{}", self.go(inner))));
				arena |= self.arena(inner);
				checked |= self.fails(inner);
				lowered.push(args.len());
				args.push(self.lower(inner, &format!("(*{name})")));
				continue;
			}
			let go = match (&param.ty, generics.is_empty()) {
				(Type::PayloadFuture(false), false) => {
					format!(
						"func(context.Context) {}",
						dropped.next().expect("a type parameter per input")
					)
				}
				(ty, _) => self.go_arg(ty),
			};
			params.push((name.clone(), go));
			if abi.moves(&param.ty) {
				moves.push(self.close(&param.ty, &name, 0));
			}
			match (&param.ty, c) {
				(Type::Closure(closure), _) => {
					let trampoline = self.trampoline(&param.ty, closure);
					args.push(format!("(*[0]byte)(C.{trampoline})"));
					match closure.kept {
						// Kept until Rust drops it, which releases its handle.
						true => {
							args.push(format!("give_({name})"));
							args.push("goRelease".to_string());
						}
						false => {
							let k_ = format!("k{k}_");
							prelude.push(format!("{k_} := cgo.NewHandle({name})\ndefer {k_}.Delete()"));
							args.push(format!("unsafe.Pointer(&{k_})"));
						}
					}
				}
				// Lent for the call through a handle the call deletes once it returns.
				(_, Ty::ForeignReader) => {
					let k_ = format!("k{k}_");
					let reader = self.qualify(Packages::RT, "Reader_");
					prelude.push(format!("{k_} := cgo.NewHandle({reader}({name}))\ndefer {k_}.Delete()"));
					args.push(format!("reader_(&{k_})"));
				}
				(ty @ Type::Callback(i, _), _) => {
					self.convert(ty);
					callbacks.push(args.len());
					args.push(format!("lower_{}({name})", abi.callback(*i)))
				}
				(Type::Waker, _) => args.push(format!("waker_({name})")),
				// Its body runs under the caller's context, when the call takes one.
				(Type::Future, _) => {
					let ctx = match function.future {
						true => "ctx",
						false => "context.Background()",
					};
					args.push(format!("future_({ctx}, {name})"))
				}
				// Its result sets the slot of the poll that finds it ready.
				(Type::ValueFuture(output), Ty::ValueFuture(c_future)) => {
					nils.push(format!("if {name} == nil {{\n\tpanic(\"a nil future\")\n}}"));
					let ctx = match function.future {
						true => "ctx",
						false => "context.Background()",
					};
					args.push(self.value_future(output, c_future, &name, ctx));
				}
				// Its result, or the panic that took its place, is the payload.
				(Type::PayloadFuture(_), _) => {
					nils.push(format!("if {name} == nil {{\n\tpanic(\"a nil future\")\n}}"));
					let ctx = match function.future {
						true => "ctx",
						false => "context.Background()",
					};
					args.push(format!("payloadFuture_({ctx}, {name})"))
				}
				(ty, Ty::Buf) => {
					// Paths are checked before the call.
					let check = match ty.buffer() {
						Some(Type::PathBuf) => Some("checkPath_"),
						Some(Type::Option(inner)) if *inner == Type::PathBuf => Some("checkPathOption_"),
						_ => None,
					};
					if let Some(check) = check {
						prelude.push(format!(
							"if err_ := {check}({name}); err_ != nil {{\n\t{}\n}}",
							fail("err_")
						));
					}
					let call = match ty.buffer() {
						Some(Type::String) => format!("bufStr_({name})"),
						Some(Type::PathBuf) => format!("bufString_({name})"),
						Some(Type::Bytes) => format!("bufTake_({name})"),
						Some(Type::Option(inner)) => match *inner {
							Type::Bytes => format!("bufTakeOption_({name})"),
							Type::String => format!("bufStrOption_({name})"),
							_ => format!("bufStringOption_({name})"),
						},
						other => unreachable!("a buffer holds {other:?}"),
					};
					bufs = true;
					args.push(call);
				}
				(ty, Ty::Handle { name: c, .. }) => {
					let h = format!("h{k}_");
					let failed = fail(&format!("{name}.Handle_.Closed()"));
					match ty.base() {
						Type::Option(_) => {
							let slot = self.qualify(Packages::RT, "Slot_");
							let held = hold(&slot, &name, &h, "s_", &failed).replacen(":=", "=", 1);
							let held = held.replace('\n', "\n\t");
							prelude.push(format!(
								"var {h} unsafe.Pointer\nif {name} != nil {{\n\tvar s_ {slot}\n\t{held}\n}}"
							));
						}
						_ => {
							let slot = self.qualify(Packages::RT, "Slot_");
							prelude.push(hold(&slot, &name, &h, &format!("{h}s"), &failed));
						}
					}
					args.push(format!("(*C.{c})({h})"));
				}
				(ty, _) if self.holds(ty) => {
					// Lowered before the call, which a closed object it holds fails.
					arena = true;
					let local = format!("c{k}_");
					prelude.push(format!("{local} := {}", self.lower(ty, &name)));
					args.push(local);
					checked = true;
				}
				(ty, _) => {
					arena |= self.arena(ty);
					checked |= self.fails(ty);
					lowered.push(args.len());
					args.push(self.lower(ty, &name));
				}
			}
		}
		let outs: Vec<(String, Ty)> = c_params.filter(|(_, ty)| !abi::is_status(ty)).cloned().collect();
		// A failed check writes its status, whose error the call returns; once it passed,
		// each handle the call moved out of closes.
		let status_error = match status {
			true => format!(
				"{}(int32(c_status_), C.GoString(c_ret_.holder), \"{host}\")",
				self.qualify(Packages::RT, "Status_")
			),
			false => String::new(),
		};
		let moved = moves.join("\n");
		let failed = status.then(|| {
			let failed = format!("if c_status_ != 0 {{\n\t{}\n}}", fail(&status_error));
			match moved.is_empty() {
				true => failed,
				false => format!("{failed}\n{moved}"),
			}
		});
		assert!(status || moves.is_empty(), "{c_name} moves a value Rust checks");
		let mut body = nils;
		if arena {
			body.push("a_ := &arena_{}\ndefer a_.finish()".to_string());
			prelude.insert(take_at, "a_.take = true".to_string());
		}
		body.extend(prelude);
		// Converted first, as a conversion may panic or fail the call: then the arena frees
		// Rust's buffers it lowered, and no parameter's own buffer is shared yet.
		if arena || bufs {
			for &i in &lowered {
				body.push(format!("l{i}_ := {}", args[i]));
				args[i] = format!("l{i}_");
			}
		}
		if checked {
			body.push(format!("if a_.err != nil {{\n\t{}\n}}", fail("a_.err")));
		}
		// Given once no check can fail the call, which then releases them, but before the
		// arena hands Rust its buffers, as a nil one panics.
		if arena || bufs {
			for &i in &callbacks {
				body.push(format!("l{i}_ := {}", args[i]));
				args[i] = format!("l{i}_");
			}
		}
		// Nothing from here fails before the call, which Rust's buffers given it go to.
		if arena {
			body.push("a_.made = true".to_string());
		}

		if let Some(abi::Future {
			handle,
			start,
			poll,
			free,
		}) = &export.future
		{
			let mut decls = Vec::new();
			for (k, ty) in oks.iter().enumerate() {
				let go = self.go(ty);
				decls.push(format!("var r{k}_ {go}"));
			}
			body.extend(decls);
			let zeros: String = (0..oks.len()).map(|k| format!("r{k}_, ")).collect();
			let mut ready: Vec<String> = Vec::new();
			for (k, ty) in oks.iter().enumerate() {
				let out = out_name(&function.ok, k);
				ready.push(format!("r{k}_ = {}", self.lift(ty, &out)));
			}
			ready.push("return true, nil".to_string());
			let mut cases = vec![format!("case C.STD_POLL_READY:\n\t{}", ready.join("\n\t"))];
			if let Some(err) = &err {
				let lifted = self.lift_err(err, "c_err_");
				cases.push(format!("case C.STD_POLL_ERROR:\n\treturn true, {lifted}"));
			}
			let cases = cases.join("\n");
			// Lifts what a call or a poll wrote, once either reports the future finished.
			let (call, value) = self.call_sig(poll, &["f_".to_string(), "w_".to_string()]);
			let mut rest = format!("switch {value} {{\n{cases}\n}}\nreturn false, nil");
			// A future that is not `Send` lives on a home, which polls it, so its check fails
			// only for one a callback made elsewhere.
			if poll.status().is_some() {
				let error = format!(
					"{}(int32(c_status_), C.GoString(c_ret_.holder), \"{host}\")",
					self.qualify(Packages::RT, "Status_"),
				);
				rest = format!("if c_status_ != 0 {{\n\treturn true, {error}\n}}\n{rest}");
			}
			let polled = indent(&then(&call, &rest));
			if function.eager {
				// An eager call runs Rust, and any callback it makes, before its future
				// exists, and a callback may cancel the context: so it is made, then the
				// context checked, then polled, never started.
				let (call, value) = self.call_sig(&export.call, &args);
				body.push(then(&call, &format!("f_ := {value}")));
				body.extend(failed.clone());
				body.push(format!("defer C.{}(f_)", free.name));
				body.push(format!(
					"if err_ := ctx.Err(); err_ != nil {{\n\treturn {zeros}err_\n}}"
				));
				body.push(format!("poll_ := func(w_ cWaker) (bool, error) {{\n{polled}\n}}"));
				body.push("done_, err_ := poll_(cWaker{})\nif !done_ {\n\terr_ = await_(ctx, poll_)\n}".to_string());
			} else {
				// A context done already takes nothing, even what is ready: the future is made
				// and dropped unpolled, as Rust drops one it never awaits. Making an `async fn`'s
				// future runs nothing, so the check needs no repeat after it.
				// What it moved out of closes once its checks passed, as the future owns it.
				let (call, value) = self.call_sig(&export.call, &args);
				let free_made = format!("C.{}({value})", free.name);
				let made = match status {
					true if moved.is_empty() => format!("{call}\nif c_status_ == 0 {{\n\t{free_made}\n}}"),
					true => {
						let moved = moved.replace('\n', "\n\t");
						format!("{call}\nif c_status_ == 0 {{\n\t{free_made}\n\t{moved}\n}}")
					}
					false => then(&call, &free_made),
				};
				body.push(format!(
					"if err_ := ctx.Err(); err_ != nil {{\n{}\n\treturn {zeros}err_\n}}",
					indent(&made)
				));
				// The shim returns each out, the future's handle, and the status.
				let (call, value) = self.call_sig(start, &args);
				let mut inner = Vec::new();
				match status {
					true => {
						inner.push(format!(
							"{call}\nstarted_ := {value}\nif c_status_ != 0 {{\n\treturn true, {status_error}\n}}"
						));
						if !moved.is_empty() {
							inner.push(moved.clone());
						}
						inner.push(format!("switch started_ {{\n{cases}\n}}\nreturn false, nil"));
					}
					false => inner.push(format!("{call}\nswitch {value} {{\n{cases}\n}}\nreturn false, nil")),
				}
				body.push(format!("var f_ *C.{handle}"));
				body.push(format!(
					"done_, err_ := func() (bool, error) {{\n{}\n}}()",
					indent(&inner.join("\n"))
				));
				body.push(format!(
					"if !done_ {{\n\tdefer C.{}(f_)\n\terr_ = await_(ctx, func(w_ cWaker) (bool, error) {{\n{}\n\t}})\n}}",
					free.name,
					indent(&polled)
				));
			}
			let mut returns: Vec<String> = (0..oks.len()).map(|k| format!("r{k}_")).collect();
			returns.push("err_".to_string());
			body.push(format!("return {}", returns.join(", ")));
		} else {
			// A shim's call is made here, and binds each out; a plain call is the value.
			let (made, mut call) = self.call_sig(&export.call, &args);
			if !made.is_empty() {
				body.push(made);
			}
			// Made first, so a failed check returns before any result is read.
			let made = failed.map(|failed| {
				let made = match (&err, &export.call.ret) {
					(Some(_), _) => {
						body.push(format!("ok_ := {call}"));
						"ok_".to_string()
					}
					(None, Ty::Void) => String::new(),
					// Lifted from the out the result names, as a value written beside one is.
					(None, _) => {
						body.push(format!("c_out_ := {call}"));
						String::new()
					}
				};
				body.push(failed);
				made
			});
			// Each value passed for `&mut` takes what Rust wrote back, on every path, as does a
			// value's own `&mut self`, which Rust wrote back in place.
			let mut writes: Vec<String> = match export.call.params.first() {
				Some((_, Ty::InOut(_))) => {
					let ty = owner_ty.expect("a method has its type");
					vec![format!("*self = {}", self.lift(ty, "c_self_"))]
				}
				_ => Vec::new(),
			};
			writes.extend(
				(function.params.iter().zip(&names))
					.filter(|(param, _)| param.ty.written())
					.map(|(param, name)| {
						let out = Abi::written(function, &abi::escape(&param.name));
						format!("*{name} = {}", self.lift(param.ty.base(), &format!("c_{out}_")))
					}),
			);
			if let Some(made) = made {
				body.extend(writes);
				call = made;
			} else if !writes.is_empty() {
				let made = match &err {
					Some(_) => {
						body.push(format!("ok_ := {call}"));
						"ok_".to_string()
					}
					// A value C returns, beside what Rust wrote back, is the out the result
					// lifts from.
					None if !matches!(export.call.ret, Ty::Void) => {
						body.push(format!("c_out_ := {call}"));
						String::new()
					}
					None => {
						if !call.is_empty() {
							body.push(call);
						}
						String::new()
					}
				};
				body.extend(writes);
				call = made;
			}
			match (&err, oks.is_empty()) {
				(None, false) if call.is_empty() => {
					let mut values: Vec<String> = (oks.iter().enumerate())
						.map(|(k, ty)| {
							let out = out_name(&function.ok, k);
							self.lift(ty, &out)
						})
						.collect();
					if closable {
						values.push("nil".to_string());
					}
					body.push(format!("return {}", values.join(", ")));
				}
				(Some(err), _) => {
					let mut values: Vec<String> = Vec::new();
					for (k, ty) in oks.iter().enumerate() {
						let out = out_name(&function.ok, k);
						values.push(self.lift(ty, &out));
					}
					values.push("nil".to_string());
					body.push(format!("if {call} {{\n\treturn {}\n}}", values.join(", ")));
					let mut zeros: Vec<String> = oks.iter().map(|ty| self.zero(ty)).collect();
					zeros.push(self.lift_err(err, "c_err_"));
					body.push(format!("return {}", zeros.join(", ")));
				}
				(None, true) => {
					if !call.is_empty() {
						body.push(call);
					}
					if closable {
						body.push("return nil".to_string());
					}
				}
				(None, false) if !outs.is_empty() => {
					if !call.is_empty() {
						body.push(call);
					}
					let mut values: Vec<String> = (oks.iter().enumerate())
						.map(|(k, ty)| {
							let out = out_name(&function.ok, k);
							self.lift(ty, &out)
						})
						.collect();
					if closable {
						values.push("nil".to_string());
					}
					body.push(format!("return {}", values.join(", ")));
				}
				(None, false) => {
					let value = self.lift(&oks[0], &call);
					match closable {
						true => body.push(format!("return {value}, nil")),
						false => body.push(format!("return {value}")),
					}
				}
			}
		}

		let mut text = doc::sections(&function.docs).body;
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Closure(closure) = &param.ty {
				text.push_str(&match closure.kept {
					true => format!("\n\nRust keeps {name} until it drops it, calling it from any thread."),
					false => format!("\n\nRust calls {name} only during the call, from any goroutine's thread."),
				});
				if closure.err.is_some() {
					text.push_str(&format!("\nAn error {name} returns crosses as its message."));
				}
				if (closure.params.iter())
					.any(|p| matches!(p, Type::Ref(_, object) if matches!(**object, Type::Object(_))))
				{
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of {name}: keep none past it."
					));
				}
			}
		}
		for (param, name) in function.params.iter().zip(&names) {
			if matches!(&param.ty, Type::Ref(_, reader) if **reader == Type::Reader) {
				text.push_str(&format!(
					"\n\nRust reads and seeks {name} only during the call, from any thread, one call at a time:\na read returning bytes and an error returns the error on the next read, and its\nerrors cross as their messages."
				));
			}
		}
		if function.future {
			text.push_str(
				"\n\nIt blocks until Rust's future is ready, or ctx is done: then it cancels the future in\nRust, losing nothing, and returns ctx's error.",
			);
		}
		if !everywhere {
			let supported = self.qualify(Packages::RT, "Supported_");
			let error = format!("{supported}({}, \"{c_name}\")", function.on.0 & abi.api.all().0);
			body.insert(0, format!("if err_ := {error}; err_ != nil {{\n\t{}\n}}", fail("err_")));
		}
		let text = self.function_docs(function, text);
		Method {
			key: Some(rust2_c::keys::function_key(function)),
			docs: deprecation(&text, function.deprecated.as_deref()),
			receiver: go_receiver,
			name: member,
			generics,
			params,
			results,
			body: body.join("\n"),
			host: host_of,
		}
	}

	/// `text`, a function's docs without its sections, then its `# Errors`, naming its
	/// error's type, and its `# Panics` as when it aborts.
	fn function_docs(&mut self, function: &Function, text: String) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		if let Some(errors) = &sections.errors {
			let what = match &function.err {
				Some(err) => format!("Its error type is {}.\n\n", self.error_link(err)),
				None => String::new(),
			};
			let _ = write!(text, "\n\n# Errors\n\n{what}{errors}");
		}
		if let Some(panics) = &sections.panics {
			let _ = write!(text, "\n\n# Aborts\n\n{panics}");
		}
		text.trim().to_string()
	}

	/// A doc link to the Go type of an error of type `err`.
	fn error_link(&self, err: &Type) -> String {
		let api = self.abi.api;
		let (krate, name) = match err.base() {
			Type::Record(i) => (&api.records[*i].home.krate, &self.type_names[&self.abi.record(*i)]),
			Type::Enum(i) => (&api.enums[*i].home.krate, &self.type_names[&self.abi.enumeration(*i)]),
			Type::Object(i) => (&api.objects[*i].home.krate, &self.type_names[&self.abi.object(*i)]),
			Type::Unit => return format!("[{}.ErrUnit]", self.set.name(Packages::STD)),
			_ => {
				let key = error_key(self.abi, err);
				let (name, (home, _)) = (self.thrown.iter())
					.find(|(_, (_, thrown))| error_key(self.abi, thrown) == key)
					.expect("each error is thrown");
				(home, name)
			}
		};
		format!("[{}]", in_package(self.set, self.pkg, krate, name))
	}

	/// The C future `c_future` of the Go function `e` of `output`, run under `ctx` by
	/// `SlotPollable_`, whose ready poll sets its result through the setter Rust exports, as a
	/// call passes a parameter taken by value: for a `Result`, an error that unwraps to the
	/// `Result`'s sets that. Any other error, a closed object, or a value Rust's type does not
	/// hold panics, as nothing awaits the poll to return it to.
	fn value_future(&mut self, output: &FutureOutput, c_future: &str, e: &str, ctx: &str) -> String {
		let abi = self.abi;
		let ok = match output.ok {
			Type::Unit => "struct{}".to_string(),
			_ => self.go(&output.ok),
		};
		let run = match (&output.err, &output.ok) {
			(None, _) => format!("func(ctx context.Context) ({ok}, error) {{\n\treturn {e}(ctx), nil\n}}"),
			(Some(_), Type::Unit) => {
				format!("func(ctx context.Context) ({ok}, error) {{\n\treturn {ok}{{}}, {e}(ctx)\n}}")
			}
			(Some(_), _) => e.to_string(),
		};
		let set = self.setter(&abi.slot_set(output), &output.ok, "v_");
		let body = match (&output.err, abi.slot_fail(output)) {
			(Some(err), Some(fail)) => {
				let err_ty = self.go(err);
				let wrapped = match err.base() {
					Type::Record(_) | Type::Enum(_) | Type::Object(_) => None,
					_ => {
						let key = error_key(abi, err);
						let (name, (home, _)) = (self.thrown.iter())
							.find(|(_, (_, thrown))| error_key(abi, thrown) == key)
							.expect("each error is thrown");
						Some(self.qualify(home, name))
					}
				};
				let (target, value) = match &wrapped {
					Some(name) => (name.clone(), "e_.Value".to_string()),
					None => (err_ty.clone(), "e_".to_string()),
				};
				let failed = self.setter(&fail, err, &value);
				format!(
					"if err_ != nil {{\n\tvar e_ {target}\n\tif !errors.As(err_, &e_) {{\n\t\tpanic(\"{}: a future's error is no {}: \" + err_.Error())\n\t}}\n\t{}\n\treturn\n}}\n{set}",
					fail.name,
					target.replace('"', "\\\""),
					failed.replace('\n', "\n\t"),
				)
			}
			_ => set,
		};
		let rt = self.qualify(Packages::RT, "SlotPollable_");
		let unused = match output.ok {
			Type::Unit => "_",
			_ => "v_",
		};
		let err_param = match output.err {
			Some(_) => "err_",
			None => "_",
		};
		format!(
			"C.{c_future}{{poll: goPollSlot, free: goRelease, data: give_({rt}({ctx}, {run}, func(s_ unsafe.Pointer, {unused} {ok}, {err_param} error) {{\n\t{}\n}}))}}",
			body.replace('\n', "\n\t")
		)
	}

	/// The statements calling the setter `sig` with the slot `s_` and the Go value `e` of
	/// `ty`, lowered in an arena of its own, as a call passes a parameter taken by value.
	fn setter(&mut self, sig: &abi::Sig, ty: &Type, e: &str) -> String {
		let slot = match &sig.params[0].1 {
			Ty::Slot(slot) => slot.clone(),
			other => unreachable!("a setter takes its slot first, not {other:?}"),
		};
		let mut args = vec![format!("(*C.{slot})(s_)")];
		let mut lines = Vec::new();
		let mut after = String::new();
		if *ty != Type::Unit {
			lines.push("a_ := &arena_{}\ndefer a_.finish()\na_.take = true".to_string());
			lines.push(format!("l_ := {}", self.lower(ty, e)));
			lines.push("if a_.err != nil {\n\tpanic(a_.err)\n}\na_.made = true".to_string());
			args.push("l_".to_string());
			if self.abi.moves(ty) {
				after = self.close(ty, e, 0);
			}
		}
		// A failed check aborts, naming the setter.
		if sig.status().is_some() {
			args.push("nil".to_string());
		}
		lines.push(format!("C.{}({})", sig.name, args.join(", ")));
		if !after.is_empty() {
			lines.push(after);
		}
		lines.join("\n")
	}

	/// The Go error of the C error `e` of type `err`: itself if an exported type, which then
	/// implements `error`, or else in a struct of its own.
	fn lift_err(&mut self, err: &Type, e: &str) -> String {
		if *err == Type::Unit {
			return self.qualify(Packages::STD, "ErrUnit");
		}
		let lifted = self.lift(err, e);
		match err.base() {
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => lifted,
			_ => {
				let key = error_key(self.abi, err);
				let (name, (home, _)) = (self.thrown.iter())
					.find(|(_, (_, thrown))| error_key(self.abi, thrown) == key)
					.expect("each error is thrown");
				let name = self.qualify(home, name);
				format!("{name}{{Value: {lifted}}}")
			}
		}
	}
}

/// `name`, of `krate`'s package, as a doc link names it from `here`'s: by its import path
/// from another package's.
fn in_package(set: &Packages, here: &str, krate: &str, name: &str) -> String {
	match krate == here {
		true => name.to_string(),
		false => format!("{}.{name}", set.by_crate[krate].1),
	}
}

/// The Go doc link for `target`, from `here`'s package, if Go has it.
fn doc_link(
	abi: &Abi<'_>,
	set: &Packages,
	shared: &Shared,
	locked: &BTreeMap<String, String>,
	here: &str,
	target: doc::Target<'_>,
) -> Option<String> {
	let api = abi.api;
	let owner = |owner: doc::Owner| match owner {
		doc::Owner::Record(i) => (&api.records[i].home.krate, &shared.type_names[&abi.record(i)]),
		doc::Owner::Enum(i) => (&api.enums[i].home.krate, &shared.type_names[&abi.enumeration(i)]),
		doc::Owner::Object(i) => (&api.objects[i].home.krate, &shared.type_names[&abi.object(i)]),
		doc::Owner::Callback(i) => (&api.callbacks[i].home.krate, &shared.type_names[&abi.callback(i)]),
	};
	let (krate, name) = match target {
		doc::Target::Record(i) => owner(doc::Owner::Record(i)),
		doc::Target::Enum(i) => owner(doc::Owner::Enum(i)),
		doc::Target::Object(i) => owner(doc::Owner::Object(i)),
		doc::Target::Callback(i) => owner(doc::Owner::Callback(i)),
		doc::Target::Variant(i, v) => (
			&api.enums[i].home.krate,
			&shared.variants[&(abi.enumeration(i), api.enums[i].variants[v].name.clone())],
		),
		doc::Target::Field(i, n) => {
			let (krate, name) = owner(doc::Owner::Record(i));
			let record = &api.records[i];
			let key = format!(
				"{} / field {}",
				rust2_c::keys::type_key(&record.shown),
				record.fields[n].name
			);
			let field = locked.get(&key)?;
			return Some(format!("[{}.{field}]", in_package(set, here, krate, name)));
		}
		doc::Target::Constant(c) => (&c.home.krate, locked.get(&format!("const {}", c.path.join("::")))?),
		doc::Target::Function(of, f) => {
			let member = locked.get(&rust2_c::keys::function_key(f))?;
			// A method with a receiver in its type's package is the type's; any other is a
			// function of its own package, named for the type already.
			let (krate, name) = match of.map(owner) {
				Some((krate, name)) if f.receiver.is_some() && *krate == f.home.krate => {
					(krate, format!("{name}.{member}"))
				}
				_ => (&f.home.krate, member.clone()),
			};
			return Some(format!("[{}]", in_package(set, here, krate, &name)));
		}
	};
	Some(format!("[{}]", in_package(set, here, krate, name)))
}

/// The Go statements `first`, if any, then `rest`.
fn then(first: &str, rest: &str) -> String {
	match first.is_empty() {
		true => rest.to_string(),
		false => format!("{first}\n{rest}"),
	}
}

/// The C name of the out value holding the `k`th of what `declared` returns.
fn out_name(declared: &Type, k: usize) -> String {
	match declared {
		Type::Tuple(_) => format!("c_out{k}_"),
		_ => "c_out_".to_string(),
	}
}

/// The key, and a map's value or `None` for a set, of a hash map or set that crosses as Go's
/// own `map`: Go compares a `string` by its bytes, as Rust's `Eq` does a `String`.
fn native(ty: &Type) -> Option<(&Type, Option<&Type>)> {
	let Type::List(collection, inner) = ty else {
		return None;
	};
	abi::native_key(collection, inner, true)?;
	match (collection, &**inner) {
		(Collection::HashMap, Type::Tuple(pair)) => Some((&pair[0], Some(&pair[1]))),
		(_, key) => Some((key, None)),
	}
}

/// A list's kind, as its Go helpers and error struct tell it apart: an array of its count, a
/// native map or set, or any other.
#[derive(Clone, Copy, PartialEq)]
enum Listed {
	Array(usize),
	Map,
	Set,
	List,
}

/// Each list in `ty`, in order, as [`Listed`] tells them apart.
fn listed(ty: &Type) -> Vec<Listed> {
	fn walk(ty: &Type, out: &mut Vec<Listed>) {
		match ty {
			Type::List(collection, inner) => {
				out.push(match (native(ty), collection) {
					(Some((_, Some(_))), _) => Listed::Map,
					(Some((_, None)), _) => Listed::Set,
					(None, Collection::Array(n)) => Listed::Array(*n),
					(None, _) => Listed::List,
				});
				walk(inner, out);
			}
			Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => walk(inner, out),
			Type::Result(ok, err) => {
				walk(ok, out);
				walk(err, out);
			}
			Type::Tuple(elements) => elements.iter().for_each(|e| walk(e, out)),
			_ => {}
		}
	}
	let mut out = Vec::new();
	walk(ty, &mut out);
	out
}

/// What keeps apart the Go helpers of types whose C names are alike: each list in `ty`, in
/// order, as `a<N>` for an array of `N`, `m` or `s` for a native map or set, and `l` for any
/// other, or nothing where every list is another, so most helpers keep their C names.
fn shape(ty: &Type) -> String {
	let listed = listed(ty);
	if listed.iter().all(|l| *l == Listed::List) {
		return String::new();
	}
	let mut out = "_".to_string();
	for l in listed {
		let _ = match l {
			Listed::Array(n) => write!(out, "a{n}"),
			Listed::Map => write!(out, "m"),
			Listed::Set => write!(out, "s"),
			Listed::List => write!(out, "l"),
		};
	}
	out
}

/// The key of the Go struct of an error of `ty` that is no exported type: its C key, then,
/// where a native map or set is in it, each list in it, so one of a native map is apart from
/// one of a list of pairs. An array returns as any other list.
fn error_key(abi: &Abi<'_>, ty: &Type) -> String {
	let mut key = abi.key(ty);
	let listed = listed(ty);
	if listed.iter().any(|l| matches!(l, Listed::Map | Listed::Set)) {
		for l in listed {
			key.push_str(match l {
				Listed::Map => "_map",
				Listed::Set => "_set",
				Listed::Array(_) | Listed::List => "_vec",
			});
		}
	}
	key
}

/// Whether a list of `elem` crosses as one block, whose Go type is laid out as its C type.
fn block(elem: &Type) -> bool {
	Type::List(Collection::Vec, Box::new(elem.clone())).block().is_some()
}

/// `e` as a method's receiver: a dereference parenthesized, which the selector would bind first.
fn receiver(e: &str) -> String {
	match e.starts_with('*') {
		true => format!("({e})"),
		false => e.to_string(),
	}
}

/// The Go type of an integer.
fn go_int(int: Int) -> &'static str {
	match int {
		Int::U8 => "uint8",
		Int::U16 => "uint16",
		Int::U32 => "uint32",
		Int::U64 => "uint64",
		Int::Usize => "uint",
		Int::I8 => "int8",
		Int::I16 => "int16",
		Int::I32 => "int32",
		Int::I64 => "int64",
		Int::Isize => "int",
	}
}

/// Whether go vet's `stdmethods` reports a method `name` of the Go types `params` and
/// `results`: one named as a standard interface's but of another signature, as its
/// `canonicalMethods` lists them. `Is`, `As`, and `Unwrap` are checked only on an `error`.
fn vetted(name: &str, params: &[&str], results: &[&str], error: bool) -> bool {
	// Each method's parameters and results; a `=` type must match for vet to check the rest.
	let (want, got): (&[&str], &[&str]) = match name {
		"As" if error => (&["any"], &["bool"]),
		"Is" if error => (&["error"], &["bool"]),
		"Unwrap" if error => {
			return !(params.is_empty() && matches!(results, ["error"] | ["[]error"]));
		}
		"Format" => (&["=fmt.State", "rune"], &[]),
		"GobDecode" => (&["[]byte"], &["error"]),
		"GobEncode" => (&[], &["[]byte", "error"]),
		"MarshalJSON" => (&[], &["[]byte", "error"]),
		"MarshalXML" => (&["*xml.Encoder", "xml.StartElement"], &["error"]),
		"ReadByte" => (&[], &["byte", "error"]),
		"ReadFrom" => (&["=io.Reader"], &["int64", "error"]),
		"ReadRune" => (&[], &["rune", "int", "error"]),
		"Scan" => (&["=fmt.ScanState", "rune"], &["error"]),
		"Seek" => (&["=int64", "int"], &["int64", "error"]),
		"UnmarshalJSON" => (&["[]byte"], &["error"]),
		"UnmarshalXML" => (&["*xml.Decoder", "xml.StartElement"], &["error"]),
		"UnreadByte" | "UnreadRune" => (&[], &["error"]),
		"WriteByte" => (&["byte"], &["error"]),
		"WriteTo" if params.len() <= 1 => (&["=io.Writer"], &["int64", "error"]),
		_ => return false,
	};
	let alike = |want: &[&str], have: &[&str], exact: bool| {
		(want.iter().enumerate())
			.filter(|(_, w)| !exact || w.starts_with('='))
			.all(|(k, w)| have.get(k).is_some_and(|h| *h == w.trim_start_matches('=')))
			&& (exact || have.len() <= want.len())
	};
	alike(want, params, true)
		&& alike(got, results, true)
		&& !(alike(want, params, false) && alike(got, results, false))
}

/// The Go names of `fields`, one scope's, each [`field_name`], kept apart from each other and
/// from `taken` as [`abi::named`] keeps them.
fn field_names(fields: &[crate::ir::Field], taken: &BTreeSet<String>) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = rust.iter().map(|name| field_name(name)).collect();
	abi::named(
		&rust,
		spelled,
		|rust, name| abi::snake(name) == rust,
		|_, name| taken.contains(name),
		abi::underscored,
	)
}

/// A field's Go name, in Pascal case: a positional one's is `V0`, `V1`, ...
fn field_name(name: &str) -> String {
	match name.starts_with(|c: char| c.is_ascii_digit()) {
		true => format!("V{name}"),
		false => pascal(name),
	}
}

/// A parameter's Go name: in camel case, with `_` appended if Go reads it as a keyword or
/// it would hide a predeclared name or a package the call uses.
fn local(name: &str) -> String {
	const RESERVED: &[&str] = &[
		"break",
		"case",
		"chan",
		"const",
		"continue",
		"default",
		"defer",
		"else",
		"fallthrough",
		"for",
		"func",
		"go",
		"goto",
		"if",
		"import",
		"interface",
		"map",
		"package",
		"range",
		"return",
		"select",
		"struct",
		"switch",
		"type",
		"var",
		"any",
		"append",
		"bool",
		"byte",
		"cap",
		"clear",
		"close",
		"complex",
		"copy",
		"delete",
		"error",
		"false",
		"float32",
		"float64",
		"imag",
		"int",
		"int8",
		"int16",
		"int32",
		"int64",
		"iota",
		"len",
		"make",
		"max",
		"min",
		"new",
		"nil",
		"panic",
		"print",
		"println",
		"real",
		"recover",
		"rune",
		"string",
		"true",
		"uint",
		"uint8",
		"uint16",
		"uint32",
		"uint64",
		"uintptr",
		"context",
		"errors",
		"io",
		"iter",
		"ctx",
		"cgo",
		"math",
		"net",
		"netip",
		"runtime",
		"strconv",
		"sync",
		"atomic",
		"big",
		"time",
		"unsafe",
		"self",
		"other",
	];
	let pascal = pascal(name);
	let mut chars = pascal.chars();
	let camel: String = match chars.next() {
		Some(first) => first.to_lowercase().chain(chars).collect(),
		None => name.to_string(),
	};
	match RESERVED.contains(&camel.as_str()) {
		true => format!("{camel}_"),
		false => camel,
	}
}

/// Go's keywords.
const KEYWORDS: &[&str] = &[
	"break",
	"case",
	"chan",
	"const",
	"continue",
	"default",
	"defer",
	"else",
	"fallthrough",
	"for",
	"func",
	"go",
	"goto",
	"if",
	"import",
	"interface",
	"map",
	"package",
	"range",
	"return",
	"select",
	"struct",
	"switch",
	"type",
	"var",
];

/// A C field as cgo names it: one Go reads as a keyword takes a leading `_`.
fn cgo_field(name: &str) -> String {
	match KEYWORDS.contains(&name) {
		true => format!("_{name}"),
		false => name.to_string(),
	}
}

/// `docs`, then a `Deprecated:` paragraph of `deprecated`'s note where it has one.
fn deprecation(docs: &str, deprecated: Option<&str>) -> String {
	match deprecated {
		Some("") => format!("{docs}\n\nDeprecated: Rust deprecates it."),
		Some(note) => format!("{docs}\n\nDeprecated: {note}"),
		None => docs.to_string(),
	}
}

/// Go doc comments holding `docs`, then a `Deprecated:` paragraph of `deprecated`'s note
/// where it has one, as Go's tools read it, each line indented by `indent`, or nothing for
/// none. A fenced block is indented instead, as Go's doc comments set code.
fn docs(docs: &str, deprecated: Option<&str>, indent: &str) -> String {
	let docs = deprecation(docs, deprecated);
	let mut fenced = false;
	let mut out = String::new();
	for line in docs.trim().lines() {
		if line.trim_start().starts_with("```") {
			fenced = !fenced;
			continue;
		}
		let _ = match (line.is_empty(), fenced) {
			(true, _) => writeln!(out, "{indent}//"),
			(false, true) => writeln!(out, "{indent}//\t{line}"),
			(false, false) => writeln!(out, "{indent}// {line}"),
		};
	}
	out
}

#[test]
fn package_names_are_locked() {
	let mut api = crate::ir::Api {
		records: vec![],
		enums: vec![],
		objects: vec![],
		callbacks: vec![],
		functions: vec![],
		constants: vec![],
		crates: vec!["lock_foobar".into()],
		targets: vec!["host".into()],
		links: Default::default(),
		profiles: Default::default(),
		reached: Vec::new(),
	};
	let base = api.clone();
	let old = generate(&Abi::new(&api, "lock"), "lock", 0, "lock").unwrap();
	assert_eq!(old.names["crate lock_foobar"], "foobar");
	api.crates.insert(0, "lock_foo_bar".into());
	let new = generate(&Abi::new(&api, "lock"), "lock", 0, "lock").unwrap();
	assert_eq!(new.names["crate lock_foobar"], "foobar_");
	assert!(new.files.iter().any(|(path, _)| path == "foobar_/foobar_.go"));
	let breaks = crate::lock::name_breaks(
		&BTreeMap::from([("Go".into(), old.names)]),
		&BTreeMap::from([("Go".into(), new.names)]),
		&base,
		&Abi::new(&api, "lock"),
	);
	assert_eq!(breaks.len(), 1);
	assert!(breaks[0].what.contains("its Go name `foobar` is now `foobar_`"));
	// A crate's package keeps the prefix where stripping it leaves no identifier, and one Go,
	// cgo, or the runtime takes gains a trailing `_`.
	let names = [
		("lock", "lock"),
		("lock_", "lock_"),
		("lock_2d", "lock2d"),
		("lock_rt", "rt_"),
		("lock_func", "func_"),
		("lock_main", "main_"),
	];
	api.crates = names.map(|(krate, _)| krate.into()).to_vec();
	let generated = generate(&Abi::new(&api, "lock"), "lock", 0, "lock").unwrap();
	for (krate, name) in names {
		assert_eq!(generated.names[&format!("crate {krate}")], name);
	}
}

/// A constant only some of the targets Go links have is in a file only those compile, and
/// one only a target Go links none of has is in none.
#[test]
fn gates_constants_by_build_constraint() {
	// An API serving each of these, as `(triple, pointer width, arch, os, env)`, as rust2-c's
	// gate tests build theirs.
	let mut api = crate::ir::Api::of(vec![]);
	api.targets.clear();
	for (triple, width, arch, os, env) in [
		("x86_64-unknown-linux-gnu", "64", "x86_64", "linux", "gnu"),
		("x86_64-linux-android", "64", "x86_64", "android", ""),
		("wasm32-wasip1", "32", "wasm32", "wasi", "p1"),
	] {
		api.targets.push(triple.to_string());
		let cfgs = [
			("TARGET_POINTER_WIDTH", width),
			("TARGET_ARCH", arch),
			("TARGET_OS", os),
			("TARGET_ENV", env),
			("TARGET_ABI", ""),
		];
		let profile = crate::ir::Profile {
			root: "debug".into(),
			dir: Some("debug".into()),
			opt_level: "0".into(),
			debug_assertions: true,
			panic: "unwind".into(),
			debug: true,
			cfgs: vec![cfgs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()],
			vars: Default::default(),
		};
		api.profiles.insert(triple.to_string(), profile);
	}
	api.crates = vec!["gated".into()];
	api.links = (api.targets.iter()).map(|t| (t.clone(), vec![])).collect();
	let constant = |name: &str, on: u64| crate::ir::Constant {
		path: vec!["gated".into(), name.into()],
		home: Home {
			krate: "gated".into(),
			outside: 1,
		},
		span: rust2_ir::SourceSpan::DUMMY,
		on: crate::ir::On(on),
		docs: String::new(),
		deprecated: None,
		value: Literal::Bool(true),
	};
	api.constants = vec![
		constant("BOTH", 0b011),
		constant("LINUX", 0b001),
		constant("ANDROID", 0b010),
		constant("ALSO_ANDROID", 0b110),
		constant("WASM", 0b100),
	];
	let output = generate(&Abi::new(&api, "gated"), "gated", 0, "gated").unwrap();
	let file = |path: &str| &output.files.iter().find(|(p, _)| p == path).expect(path).1;
	let main = file("gated/gated.go");
	assert!(
		main.contains("const BOTH bool = true") && !main.contains("const LINUX"),
		"{main}"
	);
	assert!(!main.contains("WASM"), "{main}");
	let linux = file("gated/ffi_gated0.go");
	assert!(
		linux.contains("//go:build (linux && !android)\n\npackage gated\n"),
		"{linux}"
	);
	assert!(
		linux.contains("const LINUX bool = true") && !linux.contains("ANDROID"),
		"{linux}"
	);
	let android = file("gated/ffi_gated1.go");
	assert!(android.contains("//go:build android\n"), "{android}");
	assert!(
		android.contains("const ANDROID bool = true") && android.contains("const ALSO_ANDROID bool = true"),
		"{android}"
	);
	assert!(!output.files.iter().any(|(p, _)| p == "gated/ffi_gated2.go"));
}

#[test]
fn links_each_target_go_builds_for() {
	let targets = [
		"aarch64-apple-darwin",
		"aarch64-apple-ios",
		"aarch64-linux-android",
		"wasm32-wasip1",
		"x86_64-linux-android",
		"x86_64-pc-windows-gnu",
		"x86_64-pc-windows-msvc",
	];
	let api = crate::ir::Api {
		records: vec![],
		enums: vec![],
		objects: vec![],
		callbacks: vec![],
		functions: vec![],
		constants: vec![],
		crates: vec!["lock".into()],
		targets: targets.map(String::from).to_vec(),
		reached: Vec::new(),
		links: (targets.iter())
			.filter(|t| **t != "wasm32-wasip1")
			.map(|t| (t.to_string(), vec![format!("-l{}", &t[..3])]))
			.chain([("x86_64-linux-android".to_string(), vec!["-ldl".into(), "-llog".into()])])
			.collect(),
		profiles: Default::default(),
	};
	let (lines, platform) = link(&Abi::new(&api, "lock")).unwrap();
	// iOS also satisfies `darwin`; MSVC's library is none Go links; wasm32 runs no cgo.
	// Android's ends with the glue's log, which rustc does not repeat.
	assert_eq!(
		lines,
		"#cgo darwin,!ios,arm64 LDFLAGS: ${SRCDIR}/liblock_darwin_arm64.a -laar\n\
		#cgo ios,arm64 LDFLAGS: ${SRCDIR}/liblock_ios_arm64.a -laar\n\
		#cgo android,amd64 LDFLAGS: ${SRCDIR}/liblock_android_amd64.a -ldl -llog\n\
		#cgo android,arm64 LDFLAGS: ${SRCDIR}/liblock_android_arm64.a -laar -llog\n\
		#cgo windows,amd64 LDFLAGS: ${SRCDIR}/liblock_windows_amd64.a -lx86\n"
	);
	assert!(
		platform.contains(
			"//go:build !(darwin && !ios && arm64 || ios && arm64 || android && amd64 || android && arm64 || windows && amd64)\n"
		),
		"{platform}"
	);
	let mut stale = api.clone();
	stale.links.clear();
	assert!(
		link(&Abi::new(&stale, "lock"))
			.unwrap_err()
			.contains("aarch64-apple-darwin")
	);
}

#[test]
fn vet_reads_standard_methods_as_its_check_does() {
	// untrusted's `Reader::read_byte`: Go's `byte` is spelled `uint8` here, which vet tells apart.
	assert!(vetted("ReadByte", &[], &["uint8", "error"], false));
	assert!(!vetted("ReadByte", &[], &["byte", "error"], false));
	assert!(!vetted("UnreadByte", &[], &["error"], false));
	// anyhow's `Error::is`, checked only on an `error`.
	assert!(vetted("Is", &[], &["bool", "error"], true));
	assert!(!vetted("Is", &[], &["bool", "error"], false));
	assert!(!vetted("Is", &["error"], &["bool"], true));
	assert!(vetted("Unwrap", &[], &["uint8"], true));
	assert!(!vetted("Unwrap", &[], &["[]error"], true));
	// A `=` type that differs leaves the rest unchecked.
	assert!(!vetted("Seek", &["uint64"], &[], false));
	assert!(vetted("Seek", &["int64"], &[], false));
	assert!(!vetted("Format", &[], &[], false));
	// `WriteTo` of more than one argument implements nothing.
	assert!(!vetted("WriteTo", &["uint8", "uint8"], &[], false));
	assert!(vetted("GobEncode", &["uint8"], &["[]byte", "error"], false));
	assert!(!vetted("Read", &[], &[], false));
}
