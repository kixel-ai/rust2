//! Swift over the C ABI: `swift/<prefix>.swift`, which imports the C header as the clang
//! module `swift/module.modulemap` declares, beside the atomics its runtime needs.
//!
//! Each name is its C name without the prefix, as Swift spells it: `moq_track_producer`
//! is `TrackProducer`, and its method `moq_track_producer_append_group` is
//! `TrackProducer.appendGroup`. A keyword is quoted in backticks, and a member named as one
//! Swift gives its type takes a trailing `_`. An object is a noncopyable struct owning its
//! handle, freed in `deinit`, so Swift's compiler checks each move and borrow Rust makes:
//! `self` is `consuming`, `&mut self` `mutating`, a parameter `consuming`, `borrowing`, or
//! `inout`, a tuple holding one its arity's generic struct, `Tuple2<…>`, and an array of
//! them swift-collections' `UniqueArray`. An object that is `Copy`, which only one C may change is, or thrown as an
//! error is a final class instead, since `Swift.Error` requires a copyable type, whose
//! handle a call holds at run time. A record is a struct, and any other `Copy` type with
//! private fields a struct over the bytes of its C struct, which only Rust makes or reads;
//! an enum a Swift enum, with its data as associated values; a trait a protocol; a closure a function type; a future
//! an `async` function; an error a thrown `Swift.Error`. The runtime they share,
//! [`runtime/rt.swift`](../runtime/rt.swift), holds the classes' handles, the arena a call
//! lowers nested values into, and the signal a future parks on. The types every export shares,
//! such as `Bytes` and `RustDuration`, are rust2-std's Swift package, `Rust2Std`, from
//! [`runtime/std.swift`](../runtime/std.swift), which the file imports and re-exports.
//!
//! Bytes are the runtime's `Bytes`: those Rust returned lend its buffer, and pass back to
//! Rust as a second owner of it, so neither way copies them. Swift's own bytes and text
//! pass as views of Swift's memory at a call's top level, which Rust copies once where it
//! keeps them; nested in another value, they are copied once into a buffer Rust takes. A
//! synchronous call can read a span in place. Checked borrows use `Ref` and `RefMut`
//! over `std_ref`. Borrow protocols let an owned object and its loans share one signature.

mod refs;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

use rust2_c::abi::{self, Abi, Ty, pascal};
use rust2_c::doc;
use rust2_c::header::{camel, indent, strip_nested_refs};
use rust2_ir::ir::{
	self, Access, Closure, Collection, Family, Function, FutureOutput, Int, Literal, Mutability, On, Order, Param,
	Receiver, Type,
};

/// The Swift runtime source included in each export.
pub const RUNTIME: &str = include_str!("../runtime/rt.swift");

/// Where a function's body names it before its Swift name is final.
const HOST: &str = "\u{1}host\u{1}";

/// `std.h`'s clang module, `CRust2Std`, which rust2-std's Swift imports, written beside it.
pub const STD_MODULEMAP: &str = include_str!("../runtime/module.modulemap");

/// What the generator writes: the Swift file, the clang module map it imports the C
/// header through, and the header of atomics that module adds.
pub struct Output {
	/// Public names by API lock key.
	pub names: BTreeMap<String, String>,
	/// The Swift module source.
	pub swift: String,
	/// The Clang module importing the C header.
	pub modulemap: String,
	/// The C header of atomics the runtime uses.
	pub atomics: String,
}

/// The name of the clang module of the C header: `api` is `ApiFFI`.
fn module(prefix: &str) -> String {
	format!("{}FFI", pascal(prefix))
}

/// The Swift for `abi`, whose header's contract is `contract`, or the names two items
/// claim alike.
pub fn generate(abi: &Abi<'_>, packages: &str, contract: u64) -> Result<Output, String> {
	// Only actual borrow protocols displace Rust types. Resolving one collision
	// can rename an object and thus its protocols, which are always longer.
	let mut protocols = BTreeSet::new();
	let classes = loop {
		let classes = abi.classes(
			|_| (String::new(), 0),
			|name| TAKEN.contains(&name) || abi::is_tuple_name(name) || protocols.contains(name),
		);
		let next = (0..abi.api.objects.len())
			.filter(|&i| abi.refable(i))
			.flat_map(|i| {
				let name = unquote(&classes[&abi.object(i)]);
				[format!("{name}Ref"), format!("{name}RefMut")]
			})
			.collect();
		if protocols == next {
			break classes;
		}
		protocols = next;
	};
	let mut g = Gen {
		locked: BTreeMap::new(),
		abi,
		classes,
		types: String::new(),
		top: String::new(),
		natives: String::new(),
		names: BTreeMap::new(),
		errors: Vec::new(),
		thrown: BTreeMap::new(),
		conforms: BTreeSet::new(),
		unsent_errors: BTreeSet::new(),
		structs: structs(abi),
		fresh: 0,
		on: On::ALL,
		docc: HashMap::new(),
		holders: BTreeMap::new(),
		payload: String::new(),
		fixed: BTreeMap::new(),
	};
	for name in g.classes.values().chain(&protocols) {
		g.names.insert(name.clone(), "a type".to_string());
	}
	g.locked = rust2_c::keys::types(abi, &g.classes);
	g.write();
	if abi.api.payloads() {
		g.natives.push_str(&PAYLOADS.replace("{p}", &abi.prefix));
	}
	if !g.errors.is_empty() {
		return Err(g.errors.join("\n"));
	}
	let cases: String = (g.holders.iter())
		.map(|(c, holder)| format!("\t\tcase \"{c}\": return \"{holder}\"\n"))
		.collect();
	let _ = write!(
		g.natives,
		"\t/// What holds the borrow a failed check met, by the C function `<prefix>_status_holder`\n\t/// names: the call Swift made, or for a call Swift names no other way, its C name.\n\tstatic func holder(_ c: Swift.String) -> Swift.String {{\n\t\tswitch c {{\n{cases}\t\tdefault: return c\n\t\t}}\n\t}}\n"
	);

	// Each link once every name is final; DocC's show only the symbol's own name.
	let render = |link: &doc::Link<'_>| match link.text {
		Some(_) => None,
		None => g.link(link.target),
	};
	let (types, top) = (doc::links(&g.types, abi, render), doc::links(&g.top, abi, render));
	(g.types, g.top) = (types, top);
	let p = &abi.prefix;
	let upper = p.to_uppercase();
	let module = module(p);
	let std_abi = rust2_c::glue::STD_ABI;
	let mut swift = format!(
		"// Generated by rust2-ffi: Swift over the C ABI of the pub API of {packages}. Do not edit.\n\n\
		import BasicContainers\n#if canImport(FoundationEssentials)\nimport FoundationEssentials\n#else\nimport Foundation\n#endif\nimport {module}\n@_exported import Rust2Std\n\n"
	);
	let _ = write!(
		swift,
		"/// The runtime, and its names for the export's C types and functions.\nenum Native {{\n\
		\tstatic let file = \"{p}.swift\"\n\n\
		\ttypealias Buf = std_buf\n\
		\ttypealias CWaker = std_waker\n\
		\ttypealias CForeignFuture = std_foreign_future\n\
		\ttypealias CForeignReader = std_foreign_reader\n\
		\ttypealias CU128 = std_u128\n\
		\ttypealias CDuration = std_duration\n\
		\ttypealias CIpv4Addr = std_ipv4_addr\n\
		\ttypealias CIpv6Addr = std_ipv6_addr\n\
		\ttypealias CIpAddr = std_ip_addr\n\
		\ttypealias CSocketAddrV4 = std_socket_addr_v4\n\
		\ttypealias CSocketAddrV6 = std_socket_addr_v6\n\
		\ttypealias CSocketAddr = std_socket_addr\n\n\
		\tstatic func contract() -> Swift.Bool {{\n\t\tlet expected: Swift.UInt64 = 0x{contract:016x}\n\t\tlet built = {p}_contract()\n\t\treturn (built == expected || ~built == expected) && {upper}_CONTRACT == expected\n\t}}\n\n\
		\tstatic func stdAbi() -> Swift.Bool {{\n\t\t{p}_std_abi() == {std_abi} && {upper}_STD_ABI == {std_abi}\n\t}}\n\n\
		\t/// The index of the library's target among those this file serves.\n\
		\tstatic let target = Swift.UInt64({p}_target())\n\n\
		\t/// Throws unless the library's target is among those of `on`, as the item `what` is.\n\
		\tstatic func on(_ on: Swift.UInt64, _ what: Swift.String) throws(CheckError) {{\n\t\tif (on >> target) & 1 == 0 {{\n\t\t\tthrow CheckError(function: what, message: \"it is not on this library's target\")\n\t\t}}\n\t}}\n\n\
		\t/// Traps unless the library's target is among those of `on`, where nothing can throw.\n\
		\tstatic func onOrTrap(_ on: Swift.UInt64, _ what: Swift.String) {{\n\t\tif (on >> target) & 1 == 0 {{\n\t\t\tfatalError(\"\\(what): it is not on this library's target\")\n\t\t}}\n\t}}\n\n\
		\t/// Throws what `status`, written by a call of `what`, says it failed, if anything.\n\
		\t@inline(__always)\n\tstatic func status(_ status: Swift.Int32, _ what: Swift.StaticString) throws(CheckError) {{\n\t\tif status != 0 {{\n\t\t\tthrow failure(status, what)\n\t\t}}\n\t}}\n\n\
		\t// An async body throws through these: LLVM crashes splitting one that boxes a typed\n\
		\t// error itself (`ffi/tests/swift_async_crash.swift`).\n\n\
		\t/// As `on`, in an async function.\n\
		\tstatic func onAsync(_ on: Swift.UInt64, _ what: Swift.String) throws {{\n\t\tif (on >> target) & 1 == 0 {{\n\t\t\tthrow CheckError(function: what, message: \"it is not on this library's target\")\n\t\t}}\n\t}}\n\n\
		\t/// As `status`, in an async function.\n\
		\t@inline(__always)\n\tstatic func statusAsync(_ status: Swift.Int32, _ what: Swift.StaticString) throws {{\n\t\tif status != 0 {{\n\t\t\tthrow failure(status, what)\n\t\t}}\n\t}}\n\n\
		\t/// The error `status` says a call of `what` failed with: out of line, so each call that\n\
		\t/// checks one stays small enough for its caller to inline.\n\
		\t@inline(never)\n\tstatic func failure(_ status: Swift.Int32, _ what: Swift.StaticString) -> CheckError {{\n\t\tvar message = Swift.String(cString: {p}_status_message(status))\n\t\tif let holder = {p}_status_holder() {{\n\t\t\tmessage += \" by \" + Native.holder(Swift.String(cString: holder))\n\t\t}}\n\t\treturn CheckError(function: \"\\(what)\", message: message)\n\t}}\n\n\
		\tstatic func free(_ buf: Buf) {{\n\t\t{p}_buf_free(buf)\n\t}}\n\n\
		\t/// A buffer Rust owns, holding a copy of what `view` lends.\n\
		\tstatic func copy(_ view: Buf) -> Buf {{\n\t\t{p}_buf_copy(view)\n\t}}\n\n\
		\tstatic func load(_ state: UnsafeMutablePointer<Swift.Int>) -> Swift.Int {{\n\t\t{p}_atomic_load(state)\n\t}}\n\n\
		\tstatic func store(_ state: UnsafeMutablePointer<Swift.Int>, _ value: Swift.Int) {{\n\t\t{p}_atomic_store(state, value)\n\t}}\n\n\
		\tstatic func add(_ state: UnsafeMutablePointer<Swift.Int>, _ value: Swift.Int) -> Swift.Int {{\n\t\t{p}_atomic_add(state, value)\n\t}}\n\n\
		\tstatic func exchange(_ state: UnsafeMutablePointer<Swift.Int>, _ value: Swift.Int) -> Swift.Int {{\n\t\t{p}_atomic_exchange(state, value)\n\t}}\n\n\
		\t/// Set `state` to `new` if it is `old`, returning what it was.\n\
		\tstatic func swap(_ state: UnsafeMutablePointer<Swift.Int>, _ old: Swift.Int, _ new: Swift.Int) -> Swift.Int {{\n\t\t{p}_atomic_cas(state, old, new)\n\t}}\n\n\
		\t/// `load`, `store`, and `swap`, sequentially consistent: a store and a later load of\n\
		\t/// another word on two threads each meet the other's.\n\
		\tstatic func loadSC(_ state: UnsafeMutablePointer<Swift.Int>) -> Swift.Int {{\n\t\t{p}_atomic_load_sc(state)\n\t}}\n\n\
		\tstatic func storeSC(_ state: UnsafeMutablePointer<Swift.Int>, _ value: Swift.Int) {{\n\t\t{p}_atomic_store_sc(state, value)\n\t}}\n\n\
		\tstatic func swapSC(_ state: UnsafeMutablePointer<Swift.Int>, _ old: Swift.Int, _ new: Swift.Int) -> Swift.Int {{\n\t\t{p}_atomic_cas_sc(state, old, new)\n\t}}\n}}\n\n"
	);
	swift.push_str(RUNTIME);
	swift.push('\n');
	swift.push_str(&g.types);
	swift.push_str(&g.top);
	if !g.natives.is_empty() {
		let _ = write!(swift, "extension Native {{\n{}}}\n", g.natives);
	}
	while swift.ends_with("\n\n") {
		swift.pop();
	}
	let swift = inlinable(&swift);
	let modulemap = format!(
		"// Generated by rust2-ffi: the C ABI of {packages} as a clang module, which {p}.swift imports. Do not edit.\n\n\
		module {module} {{\n\theader \"../include/{p}.h\"\n\theader \"{p}_atomics.h\"\n\texport *\n}}\n"
	);
	let atomics = format!(
		"/* Generated by rust2-ffi: the atomics {p}.swift's runtime uses, which Swift's standard\n * library lacks before macOS 15 and iOS 18. Do not edit. */\n\n\
		#ifndef {upper}_ATOMICS_H\n#define {upper}_ATOMICS_H\n\n#include <stdint.h>\n\n\
		static inline _Bool {p}_bytes_equal(const void *a, const void *b, uintptr_t n) {{\n\treturn __builtin_memcmp(a, b, n) == 0;\n}}\n\n\
		static inline intptr_t {p}_atomic_load(const intptr_t *p) {{\n\treturn __atomic_load_n(p, __ATOMIC_ACQUIRE);\n}}\n\n\
		static inline void {p}_atomic_store(intptr_t *p, intptr_t v) {{\n\t__atomic_store_n(p, v, __ATOMIC_RELEASE);\n}}\n\n\
		static inline intptr_t {p}_atomic_add(intptr_t *p, intptr_t v) {{\n\treturn __atomic_add_fetch(p, v, __ATOMIC_ACQ_REL);\n}}\n\n\
		static inline intptr_t {p}_atomic_exchange(intptr_t *p, intptr_t v) {{\n\treturn __atomic_exchange_n(p, v, __ATOMIC_ACQ_REL);\n}}\n\n\
		static inline intptr_t {p}_atomic_cas(intptr_t *p, intptr_t old, intptr_t new_) {{\n\t__atomic_compare_exchange_n(p, &old, new_, 0, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);\n\treturn old;\n}}\n\n\
		static inline intptr_t {p}_atomic_load_sc(const intptr_t *p) {{\n\treturn __atomic_load_n(p, __ATOMIC_SEQ_CST);\n}}\n\n\
		static inline void {p}_atomic_store_sc(intptr_t *p, intptr_t v) {{\n\t__atomic_store_n(p, v, __ATOMIC_SEQ_CST);\n}}\n\n\
		static inline intptr_t {p}_atomic_cas_sc(intptr_t *p, intptr_t old, intptr_t new_) {{\n\t__atomic_compare_exchange_n(p, &old, new_, 0, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST);\n\treturn old;\n}}\n\n\
		#endif\n"
	);
	Ok(Output {
		names: g.locked,
		swift: swift + "\n",
		modulemap,
		atomics,
	})
}

/// `Native`'s payloads, `{p}` its prefix, for an export with a function generic over its
/// input future's output: a Swift future's value, or what it threw, boxed as the payload
/// Rust holds and may hand back, under a tag of this module's own.
const PAYLOADS: &str = r#"	typealias CPayload = {p}_payload
	typealias CPayloadFuture = {p}_payload_future

	/// What tells a payload this module made from any other's before its data is read: an
	/// address only it holds.
	nonisolated(unsafe) static let payloadTag = UnsafeRawPointer(UnsafeMutableRawPointer.allocate(byteCount: 1, alignment: 1))

	/// What a payload's data holds: a Swift future's outcome, of any output.
	class Kept: @unchecked Sendable {
		@usableFromInline init() {}
	}

	/// A Swift future's value, or what it threw: written by its task before the future reads
	/// as done, and read once Rust hands its payload back.
	final class KeptOf<T>: Kept, @unchecked Sendable {
		var outcome: Swift.Result<T, any Swift.Error>?

		@usableFromInline override init() {}
	}

	/// `body` as the future of a payload Rust polls, run as `future` runs it: once it returns
	/// or throws, its poll writes the payload holding that, which Rust releases, from any
	/// thread, unless it hands it back.
	static func payloadFuture<T: Sendable>(_ body: @escaping @Sendable () async throws -> T) -> CPayloadFuture {
		let kept = KeptOf<T>()
		let pollable = Pollable {
			do {
				kept.outcome = .success(try await body())
			} catch {
				kept.outcome = .failure(error)
			}
		}
		return CPayloadFuture(
			poll: { data, waker, out in
				let (pollable, kept) = Native.Box<(Native.Pollable, Native.Kept)>.unbox(data)
				guard pollable.poll(waker) else { return false }
				out!.pointee = CPayload(
					data: Unmanaged.passRetained(kept).toOpaque(),
					free: { data in Unmanaged<Native.Kept>.fromOpaque(data!).release() },
					tag: Native.payloadTag)
				return true
			},
			free: { data in
				Native.Box<(Native.Pollable, Native.Kept)>.unbox(data).0.cancel()
				Native.Box<(Native.Pollable, Native.Kept)>.release(data)
			},
			data: Box.give((pollable, kept as Kept)))
	}

	/// The value of the payload `raw` Rust handed back, which this module made of a future of
	/// `T`, or what that future threw, thrown again. Any other payload traps before its data
	/// is read.
	static func payload<T>(_ raw: CPayload) throws -> T {
		guard raw.tag == payloadTag, let data = raw.data else {
			fatalError("\(file): a payload Rust handed back is not one Swift made")
		}
		let kept = Unmanaged<Kept>.fromOpaque(data).takeRetainedValue()
		guard let outcome = (kept as? KeptOf<T>)?.outcome else {
			fatalError("\(file): a payload Rust handed back is not of its input's type")
		}
		return try outcome.get()
	}

"#;

/// The standard library's names the runtime and the generated code use unqualified, which
/// an exported type or function would shadow, and `Swift`, which qualifies the rest. A
/// stream's class declares or infers `Element`, `Failure`, and `AsyncIterator`, which would
/// shadow an export of that name inside it. The
/// runtime's own are the C ABI's: `Native`, `Bytes`, and each address type are claimed as
/// `<prefix>_native`, `<prefix>_bytes`, `<prefix>_socket_addr`, and so on.
const TAKEN: &[&str] = &[
	"Array",
	"AsyncIterator",
	"Bool",
	"Bytes",
	"StaticStr",
	"StaticBytes",
	"CancellationError",
	"CallError",
	"CheckError",
	"Comparable",
	"CustomDebugStringConvertible",
	"CustomStringConvertible",
	"Data",
	"Element",
	"Equatable",
	"Failure",
	"Hashable",
	"I128",
	"Int",
	"Int64",
	"IpAddr",
	"Ipv4Addr",
	"Ipv6Addr",
	"Never",
	"NonZero",
	"OpaquePointer",
	"Option",
	"Optional",
	"PathBuf",
	"RandomAccessCollection",
	"Ref",
	"RefMut",
	"BorrowError",
	"RustSliceU8",
	"RustStr",
	"RustDuration",
	"RustResult",
	"Sendable",
	"SeekOrigin",
	"SeekableReader",
	"SocketAddr",
	"SocketAddrV4",
	"SocketAddrV6",
	"StaticString",
	"Swift",
	"Task",
	"U128",
	"UInt",
	"UInt16",
	"UInt32",
	"UInt64",
	"UInt8",
	"UTF8",
	"Unicode",
	"Unmanaged",
	"UnsafeBufferPointer",
	"UnsafeContinuation",
	"UnsafeMutableBufferPointer",
	"UnsafeMutablePointer",
	"UnsafeMutableRawPointer",
	"UnsafePointer",
	"UnsafeRawBufferPointer",
	"UnsafeRawPointer",
	"UniqueArray",
	"UnitError",
	"Void",
	"_BufOwner",
	"fatalError",
	"withTaskCancellationHandler",
	"withUnsafeBytes",
	"withUnsafeContinuation",
	"withUnsafeMutableBytes",
	"withUnsafeMutablePointer",
	"withoutActuallyEscaping",
];

/// One parameter, as the call passes it: the closure it runs inside, holding what it
/// passes until it returns, the C arguments, and what closes once the call returns.
#[derive(Default)]
struct Arg {
	open: Option<(String, String)>,
	exprs: Vec<String>,
	after: Vec<String>,
	/// Whether an expression gives Rust a retained box, which only the call takes.
	gives: bool,
	/// Whether its lowering, its one expression, throws.
	throws: bool,
	/// Whether it opens a buffer Rust takes, a second owner of Rust's own, which only the
	/// call frees: so it opens inside every open that throws.
	takes: bool,
}

struct Gen<'a> {
	locked: BTreeMap<String, String>,
	/// Each function's name as DocC links it, by its [`rust2_c::keys::function_key`].
	docc: HashMap<String, String>,
	abi: &'a Abi<'a>,
	/// Each exported type's name, by its C name.
	classes: HashMap<String, String>,
	/// The types, then the top-level functions and constants, then `Native`'s additions.
	types: String,
	top: String,
	natives: String,
	/// Each top-level Swift name, with what claimed it.
	names: BTreeMap<String, String>,
	errors: Vec<String>,
	/// The struct each error type that is no exported type throws as, by name.
	thrown: BTreeMap<String, Type>,
	/// The exported types thrown as errors, which conform to `Swift.Error`.
	conforms: BTreeSet<String>,
	/// Those of them that are not `Sendable`, which `Swift.Error` requires: each conforms
	/// unchecked, as its run-time checks keep it on its thread.
	unsent_errors: BTreeSet<String>,
	/// The objects that are noncopyable structs: each but those `Copy` or thrown.
	structs: BTreeSet<usize>,
	fresh: usize,
	/// The targets of the item being written, whose calls check theirs.
	on: On,
	/// What holds a borrow each function's call takes past it, as an error names it, by
	/// the function's C name, which `<prefix>_status_holder` gives.
	holders: BTreeMap<String, String>,
	/// The type parameter of the function being written that its input futures' outputs
	/// share, which [`Type::Payload`] names.
	payload: String,
	/// The name of each `[T; N]` struct, by `N` and whether Swift cannot copy `T`.
	fixed: BTreeMap<(usize, bool), String>,
}

impl<'a> Gen<'a> {
	/// The statement that throws, if the body around it can, or else traps, unless the
	/// library's target is among those of `on`, as the item `what` is, then `then`; or `then`
	/// alone if it is on every target.
	fn on(&self, on: On, what: &str, then: &str, throws: bool) -> String {
		let api = self.abi.api;
		let check = match throws {
			true => "try Native.on",
			false => "Native.onOrTrap",
		};
		match api.on_all_static_targets(on) {
			true => then.to_string(),
			false => format!("{check}({}, \"{what}\"){then}", on.0 & api.all().0),
		}
	}

	fn fresh(&mut self, base: &str) -> String {
		self.fresh += 1;
		format!("{base}{}_", self.fresh)
	}

	/// A C name without the prefix.
	fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// The Swift name of the C type `c`.
	fn class(&self, c: &str) -> String {
		kw(&self.classes.get(c).cloned().unwrap_or_else(|| pascal(self.bare(c))))
	}

	/// The top-level Swift name `what` takes with `labels`: `name`, with a trailing `_`
	/// until neither the runtime nor an earlier item takes its [`full`] name.
	fn claim(&mut self, name: &str, labels: &[String], what: String) -> String {
		let mut name = name.to_string();
		while TAKEN.contains(&unquote(&name).as_str())
			|| abi::is_tuple_name(&unquote(&name))
			|| self.names.contains_key(&full(false, &name, labels.iter().cloned()))
		{
			name = format!("{}_", unquote(&name));
		}
		self.names.insert(full(false, &name, labels.iter().cloned()), what);
		name
	}

	/// Asserts that no two members of the type `rust` share a full Swift name, as [`full`]
	/// spells it and [`abi::assert_apart`] checks.
	fn distinct(&self, rust: &str, members: &[String]) {
		abi::assert_apart(rust, "Swift", members, |a, b| a == b);
	}

	/// Whether Swift's value of `ty` is noncopyable: it holds an object's struct.
	fn unique(&self, ty: &Type) -> bool {
		unique(&self.structs, ty)
	}

	/// Whether `ty` is a `HashMap` or `HashSet` Swift holds as its own `Dictionary` or
	/// `Set`: keyed by a `bool`, an integer, or a `char`, which Swift compares as Rust's `Eq`
	/// does, and of values Swift copies, as a `Dictionary`'s must be. Any other stays a list,
	/// as one keyed by a `String` does, which Swift compares by canonical equivalence, so a
	/// `Dictionary` would merge `"\u{e9}"` and `"e\u{301}"`, which Rust keeps apart.
	fn native(&self, ty: &Type) -> bool {
		matches!(ty, Type::List(c, inner) if abi::native_key(c, inner, false).is_some() && !self.unique(inner))
	}

	/// The element of the span Swift borrows a shared slice of bytes or of a block's numbers
	/// as, in place, which the compiler keeps from escaping the call.
	fn spanned(&self, ty: &Type) -> Option<String> {
		match ty {
			Type::Ref(Mutability::Not, inner) => match &**inner {
				Type::Slice => Some("Swift.UInt8".to_string()),
				list @ Type::List(Collection::Slice, elem) if list.block().is_some() => Some(self.sw(elem)),
				_ => None,
			},
			_ => None,
		}
	}

	/// The Swift type of a parameter of type `ty`, which Rust takes or lends: a slice it
	/// borrows is a span, and any other type as [`Self::sw`] has it.
	fn param(&self, ty: &Type) -> String {
		match (ty, self.spanned(unoption(ty))) {
			(Type::Option(_), Some(elem)) => format!("Swift.Span<{elem}>?"),
			(_, Some(elem)) => format!("Swift.Span<{elem}>"),
			(_, None) => self.sw(ty),
		}
	}

	/// The ownership a parameter of type `ty` declares, which Swift requires of a
	/// noncopyable one: `&T` borrows it, `&mut T` is `inout`, and a value moves in.
	fn ownership(&self, ty: &Type) -> &'static str {
		match ty {
			_ if !self.unique(ty) => "",
			// An `Arc` is lent: Rust shares the value, or spends an owned handle's into one.
			Type::Ref(Mutability::Not, _) | Type::Arc(_) => "borrowing ",
			Type::Ref(Mutability::Mut, _) => "inout ",
			Type::Option(inner) if matches!(**inner, Type::Ref(Mutability::Mut, _)) => "inout ",
			_ => "consuming ",
		}
	}

	/// The Swift value of the `n`th element of the tuple `e` of `elements`: a struct's
	/// field `_n` if it is noncopyable, else the tuple's element.
	fn element(&self, elements: &[Type], e: &str, n: usize) -> String {
		match elements.iter().any(|e| self.unique(e)) {
			true => format!("{e}._{n}"),
			false => format!("{e}.{n}"),
		}
	}

	/// Whether passing `ty` moves the value of a class's handle out, so the call closes it:
	/// by value, boxed, or in an `Option`, a list, or a tuple, unless `Copy`, and never
	/// through a reference. A struct needs no close: Swift's compiler ends it.
	fn moved(&self, ty: &Type) -> bool {
		match ty {
			Type::Object(i) => !self.abi.api.objects[*i].copy && !self.structs.contains(i),
			Type::Option(inner) | Type::Box(inner) | Type::List(_, inner) => self.moved(inner),
			Type::Result(ok, err) => self.moved(ok) || self.moved(err),
			Type::Tuple(elements) => elements.iter().any(|ty| self.moved(ty)),
			_ => false,
		}
	}

	/// The Swift type of `ty` inside an `Option`: as [`Self::sw`] has it, but an `Option`
	/// there, at every level, is the runtime's `Option<T>`, since a Swift optional of an
	/// optional flattens. Only the outermost is a Swift optional.
	fn nested(&self, ty: &Type) -> String {
		match ty.base() {
			Type::Option(inner) => format!("Option<{}>", self.nested(inner)),
			_ => self.sw(ty),
		}
	}

	/// The Swift type of `ty`, as a value, a parameter, or a result.
	fn sw(&self, ty: &Type) -> String {
		let abi = self.abi;
		match ty {
			Type::I128 => "I128".to_string(),
			Type::NonZeroU128 => "NonZero<U128>".to_string(),
			Type::NonZeroI128 => "NonZero<I128>".to_string(),
			Type::Result(ok, err) => format!("RustResult<{}, {}>", self.sw(ok), self.sw(err)),
			// What it throws is the `Result`'s error alone, which Rust reads.
			Type::ValueFuture(output) => {
				let throws = match &output.err {
					Some(err) => format!(" throws({})", self.thrown_type(err)),
					None => String::new(),
				};
				format!("@Sendable () async{throws} -> {}", self.sw(&output.ok))
			}
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => Abi::array_class(*n),
			Type::Unit => "Void".to_string(),
			// What the function's input futures produce, its type parameter.
			Type::Payload => self.payload.clone(),
			Type::Bool => "Swift.Bool".to_string(),
			Type::Int(int) => sw_int(*int).to_string(),
			Type::NonZero(int) => format!("NonZero<{}>", sw_int(*int)),
			Type::F32 => "Swift.Float".to_string(),
			Type::F64 => "Swift.Double".to_string(),
			Type::Char => "Swift.Unicode.Scalar".to_string(),
			Type::Str | Type::String => "Swift.String".to_string(),
			Type::Path | Type::PathBuf => "PathBuf".to_string(),
			Type::Slice | Type::Vec | Type::Bytes => "Bytes".to_string(),
			Type::U128 => "U128".to_string(),
			Type::Duration => "RustDuration".to_string(),
			Type::SocketAddr(Family::Any) => "SocketAddr".to_string(),
			Type::SocketAddr(Family::V4) => "SocketAddrV4".to_string(),
			Type::SocketAddr(Family::V6) => "SocketAddrV6".to_string(),
			Type::IpAddr(Family::Any) => "IpAddr".to_string(),
			Type::IpAddr(Family::V4) => "Ipv4Addr".to_string(),
			Type::IpAddr(Family::V6) => "Ipv6Addr".to_string(),
			Type::List(Collection::Array(n), inner) => {
				format!("{}<{}>", self.fixed[&(*n, self.unique(inner))], self.sw(inner))
			}
			Type::List(Collection::HashMap, pair) if self.native(ty) => match &**pair {
				Type::Tuple(pair) => format!("[{}: {}]", self.sw(&pair[0]), self.sw(&pair[1])),
				other => unreachable!("a map of {other:?}"),
			},
			Type::List(_, key) if self.native(ty) => format!("Swift.Set<{}>", self.sw(key)),
			Type::List(_, inner) if self.unique(inner) => format!("UniqueArray<{}>", self.sw(inner)),
			Type::List(_, inner) => format!("[{}]", self.sw(inner)),
			Type::Waker => "@Sendable () -> Void".to_string(),
			Type::Reader => "some SeekableReader".to_string(),
			Type::Future => "@Sendable () async -> Void".to_string(),
			// A future whose output, or what it threw, Rust holds and may hand back, so it
			// crosses tasks.
			Type::PayloadFuture(true) => format!("@Sendable () async throws -> {}", self.payload),
			Type::PayloadFuture(false) => "@Sendable () async throws -> any Sendable".to_string(),
			Type::Option(inner) => format!("{}?", self.nested(inner)),
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.sw(inner),
			Type::Record(i) => self.class(&abi.record(*i)),
			Type::Enum(i) => self.class(&abi.enumeration(*i)),
			Type::Object(i) => self.class(&abi.object(*i)),
			Type::Callback(i, _) => format!("any {}", self.class(&abi.callback(*i))),
			Type::Closure(closure_) => {
				let (params, ret) = (&closure_.params, &closure_.ok);
				let params: Vec<String> = (params.iter())
					.map(|p| format!("{}{}", self.ownership(p), self.param(p)))
					.collect();
				let throws = match closure_.err {
					Some(_) => " throws",
					None => "",
				};
				format!("@Sendable ({}){throws} -> {}", params.join(", "), self.sw(ret))
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => self.class(&abi.range(ty)),
			Type::Tuple(elements) => match &elements[..] {
				// Swift has no tuple of one: it is its element, which loses nothing.
				[element] => self.sw(element),
				elements if self.unique(ty) => {
					let types: Vec<String> = elements.iter().map(|e| self.sw(e)).collect();
					format!("Tuple{}<{}>", elements.len(), types.join(", "))
				}
				elements => {
					let elements: Vec<String> = elements.iter().map(|e| self.sw(e)).collect();
					format!("({})", elements.join(", "))
				}
			},
		}
	}

	/// The Swift spelling of a C type, for a local the call writes.
	fn c_sw(&self, ty: &Ty) -> String {
		match ty {
			Ty::Bool => "Swift.Bool".to_string(),
			Ty::Int(int) => c_int(*int).to_string(),
			Ty::F32 => "Swift.Float".to_string(),
			Ty::F64 => "Swift.Double".to_string(),
			Ty::Char => "Swift.UInt32".to_string(),
			Ty::StaticStr => abi::std_c("static_str"),
			Ty::StaticBytes => abi::std_c("static_bytes"),
			Ty::Buf => abi::std_c("buf"),
			Ty::U128 => abi::std_c("u128"),
			Ty::Duration => abi::std_c("duration"),
			Ty::SocketAddr(family) => abi::std_c(abi::addr(true, *family)),
			Ty::IpAddr(family) => abi::std_c(abi::addr(false, *family)),
			Ty::Struct(n) | Ty::Enum(n) | Ty::Ref(n) => n.clone(),
			Ty::StrRef => "std_str_ref".into(),
			Ty::BytesRef => "std_bytes_ref".into(),
			Ty::Handle { .. } | Ty::Future(_) => "OpaquePointer?".to_string(),
			Ty::Waker => abi::std_c("waker"),
			Ty::Payload => self.abi.rt("payload"),
			other => unreachable!("no local is {other:?}"),
		}
	}

	/// The zero a local of C type `ty` starts as.
	fn zero(&self, ty: &Ty) -> String {
		match ty {
			Ty::Bool => "false".to_string(),
			Ty::Int(_) | Ty::F32 | Ty::F64 | Ty::Char => "0".to_string(),
			Ty::Handle { .. } | Ty::Future(_) => "nil".to_string(),
			Ty::Enum(n) => format!("{n}(rawValue: 0)"),
			other => format!("{}()", self.c_sw(other)),
		}
	}

	/// Whether lowering a `ty` nested in another value needs the call's arena: to copy
	/// bytes, build an array, or hold a handle.
	fn arena(&self, ty: &Type) -> bool {
		self.abi.lowers_in_arena(ty)
	}

	/// Whether lowering a `ty` nested in another value can throw: it holds a class whose
	/// value a move takes, closing its handle.
	fn throwing(&self, ty: &Type) -> bool {
		let mut handles = Vec::new();
		self.abi.api.handles(ty, &mut handles, &mut Vec::new());
		handles.into_iter().any(|i| self.held(i))
	}

	/// Whether object `i` is a class a move may close, whose hold for a call can fail.
	fn held(&self, i: usize) -> bool {
		self.abi.checked[i] && !self.unique(&Type::Object(i))
	}

	/// `lowered`, a lowering in a function that cannot throw, trapping instead.
	fn trapping(lowered: String) -> String {
		match lowered.contains("try ") {
			true => format!("try! {lowered}"),
			false => lowered,
		}
	}

	/// The arena argument a value's `_lower` takes, if it needs one.
	fn arena_arg(&self, ty: &Type) -> &'static str {
		match self.arena(ty) {
			true => "a_",
			false => "",
		}
	}

	/// The C value of the Swift value `e` of type `ty`, nested in a value the call passes:
	/// bytes copied into the arena `a_`, and a class's handle held by it. A struct's handle
	/// needs no hold, since the call borrows or consumes the struct until it returns.
	fn lower(&mut self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		if Abi::is_buf(ty) {
			return format!("a_.buf({e})");
		}
		match ty {
			Type::Unit | Type::Payload => unreachable!("no value is unit"),
			Type::Bool | Type::F32 | Type::F64 => e.to_string(),
			Type::Int(int) => lower_int(*int, e),
			Type::NonZero(int) => lower_int(*int, &format!("{e}.value")),
			Type::Char => format!("{e}.value"),
			Type::U128 => format!("Native.u128({e})"),
			Type::I128 => format!("Native.i128({e})"),
			Type::NonZeroU128 => format!("Native.u128({e}.value)"),
			Type::NonZeroI128 => format!("Native.i128({e}.value)"),
			Type::Array(_) => format!("{e}._c"),
			Type::Duration => format!("Native.duration({e})"),
			Type::SocketAddr(_) | Type::IpAddr(_) => format!("Native.addr({e})"),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => format!("{e}._lower()"),
			Type::Waker => format!("Native.waker({e})"),
			Type::Future => format!("Native.future({e})"),
			Type::PayloadFuture(_) => format!("Native.payloadFuture({e})"),
			Type::ValueFuture(_) => unreachable!("a future of a value lowers as an argument"),
			// A block is copied whole into the arena.
			Type::List(_, inner) if ty.block().is_some() => {
				let e = items(ty, e);
				format!("Native.vec(a_.block({e}), {}.init(ptr:len:owner:))", abi.list(inner))
			}
			Type::List(_, inner) => {
				let e = items(ty, e);
				let x = self.fresh("x");
				let item = self.lower(inner, &x);
				let list = match self.unique(inner) {
					true => "unique",
					false => "list",
				};
				// A hold that throws makes the list's lowering throw.
				let t = match item.contains("try ") {
					true => "try ",
					false => "",
				};
				format!(
					"Native.vec({t}a_.{list}({e}) {{ {x} in {item} }}, {}.init(ptr:len:owner:))",
					abi.list(inner)
				)
			}
			// An `Option` inside is the runtime's, borrowed, as is a noncopyable value.
			Type::Option(inner) if matches!(inner.base(), Type::Option(_)) => {
				let (c, v) = (abi.option(inner), self.fresh("v"));
				let some = self.lower_option(inner, &v);
				let t = match some.contains("try ") {
					true => "try ",
					false => "",
				};
				format!("{t}Native.option({e}, {{ {v} in {c}(some: true, value: {some}) }}, {c}())")
			}
			// `Optional.map` takes only a copyable value: `Native.option` borrows it.
			Type::Option(inner) if self.unique(inner) => {
				let v = self.fresh("v");
				let (some, none) = match inner.base() {
					Type::Object(_) => (format!("{v}.handle"), "nil".to_string()),
					Type::List(_, elem) => (self.lower(inner, &v), format!("{}()", abi.list(elem))),
					_ => {
						let c = abi.option(inner);
						(
							format!("{c}(some: true, value: {})", self.lower(inner, &v)),
							format!("{c}()"),
						)
					}
				};
				let t = match some.contains("try ") {
					true => "try ",
					false => "",
				};
				format!("{t}Native.option({e}, {{ {v} in {some} }}, {none})")
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(i) if self.held(*i) => format!("try a_.held({e}?.handle)"),
				Type::Object(_) => format!("a_.hold({e}?.handle)"),
				_ if Abi::is_buf(inner) => format!("a_.buf({e})"),
				Type::List(_, elem) => {
					let v = self.fresh("v");
					let some = self.lower(inner, &v);
					let t = if some.contains("try ") { "try " } else { "" };
					format!("({t}{e}.map {{ {v} in {some} }} ?? {}())", abi.list(elem))
				}
				_ => {
					let c = abi.option(inner);
					let v = self.fresh("v");
					let some = self.lower(inner, &v);
					let t = if some.contains("try ") { "try " } else { "" };
					format!("({t}{e}.map {{ {v} in {c}(some: true, value: {some}) }} ?? {c}())")
				}
			},
			// `ok` or `err` of the value it holds, borrowed, the other side's field zeroed.
			Type::Result(ok, err) => {
				let c = abi.result(ok, err);
				let fields = |this: &mut Self, side: &Type, v: &str| match side {
					Type::Unit => None,
					side => Some(this.lower(side, v)),
				};
				let zero = |this: &Self, side: &Type| match side {
					Type::Unit => None,
					side => Some(this.zero(&this.abi.ty(side))),
				};
				let (v, x) = (self.fresh("v"), self.fresh("x"));
				let (ok_value, err_zero) = (fields(self, ok, &v), zero(self, err));
				let (err_value, ok_zero) = (fields(self, err, &x), zero(self, ok));
				let make = |is_ok: bool, value: &Option<String>, error: &Option<String>| {
					let mut args = vec![format!("ok: {is_ok}")];
					args.extend(value.iter().map(|v| format!("value: {v}")));
					args.extend(error.iter().map(|e| format!("error: {e}")));
					format!("{c}({})", args.join(", "))
				};
				let some = make(true, &ok_value, &err_zero);
				let none = make(false, &ok_zero, &err_value);
				let bind = |value: &Option<String>, v: &str| match value {
					Some(_) => v.to_string(),
					None => "_".to_string(),
				};
				let (v, x) = (bind(&ok_value, &v), bind(&err_value, &x));
				let t = match some.contains("try ") || none.contains("try ") {
					true => "try ",
					false => "",
				};
				format!("{t}Native.result({e}, {{ {v} in {some} }}, {{ {x} in {none} }})")
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lower(inner, e),
			Type::Record(_) | Type::Enum(_) => {
				let t = match self.throwing(ty) {
					true => "try ",
					false => "",
				};
				format!("{t}{e}._lower({})", self.arena_arg(ty))
			}
			Type::Object(_) if self.unique(ty) => format!("{e}.handle"),
			Type::Object(i) if self.held(*i) => format!("try a_.held({e}.handle)"),
			Type::Object(_) => format!("a_.hold({e}.handle)"),
			Type::Callback(i, _) => format!("Native.lower_{}({e})", abi.callback(*i)),
			Type::Tuple(elements) => {
				let c = abi.tuple(elements);
				let fields: Vec<String> = match &elements[..] {
					[element] => vec![format!("_0: {}", self.lower(element, e))],
					elements => (elements.iter().enumerate())
						.map(|(n, ty)| format!("_{n}: {}", self.lower(ty, &self.element(elements, e, n))))
						.collect(),
				};
				format!("{c}({})", fields.join(", "))
			}
			Type::Closure(..) => unreachable!("a closure lowers to its trampoline"),
			_ => unreachable!("a buffer is above"),
		}
	}

	/// The C value of `v`, the runtime's `Option` of an `Option` `ty`'s value, borrowed, as
	/// [`Self::lower`] lowers a Swift optional.
	fn lower_option(&mut self, ty: &Type, v: &str) -> String {
		let Type::Option(inner) = ty.base() else {
			unreachable!("{ty:?} is no Option")
		};
		let x = self.fresh("x");
		// An `Option` inside is the runtime's too.
		let lowered = match inner.base() {
			Type::Option(_) => self.lower_option(inner, &x),
			_ => self.lower(inner, &x),
		};
		let (some, none) = match inner.base() {
			Type::Object(_) => (lowered, "nil".to_string()),
			_ if Abi::is_buf(inner) => (lowered, "Native.none".to_string()),
			Type::List(_, elem) => (lowered, format!("{}()", self.abi.list(elem))),
			_ => {
				let c = self.abi.option(inner);
				(format!("{c}(some: true, value: {lowered})"), format!("{c}()"))
			}
		};
		let t = match some.contains("try ") {
			true => "try ",
			false => "",
		};
		format!("{t}Native.option({v}, {{ {x} in {some} }}, {none})")
	}

	/// The runtime's `Option` of the C value `e` of the `Option` `ty`, as [`Self::lift`]
	/// lifts a Swift optional, or, where `lent`, as [`Self::lift_lent`] does.
	fn lift_option(&mut self, ty: &Type, e: &str, lent: bool) -> String {
		let Type::Option(inner) = ty.base() else {
			unreachable!("{ty:?} is no Option")
		};
		let option = self.nested(ty);
		let lift = |this: &mut Self, ty: &Type, e: &str| match lent {
			true => this.lift_lent(ty, e),
			false => this.lift(ty, e),
		};
		match Abi::nullable(inner) {
			// Lifted as the Swift optional it is, which holds no `Option`.
			true => format!("{option}({})", lift(self, ty, e)),
			false => {
				let value = format!("{e}.value");
				// An `Option` inside is the runtime's too.
				let lifted = match inner.base() {
					Type::Option(_) => self.lift_option(inner, &value, lent),
					_ => lift(self, inner, &value),
				};
				format!("({e}.some ? {option}.some({lifted}) : {option}.none)")
			}
		}
	}

	/// The Swift value of the C value `e` of type `ty`, which it takes ownership of. `e`
	/// is named, so it may be read more than once.
	fn lift(&mut self, ty: &Type, e: &str) -> String {
		let abi = self.abi;
		match ty {
			// What an input future produced, which Rust handed back: its value, or its error
			// thrown again.
			Type::Payload => format!("try Native.payload({e})"),
			Type::Str | Type::String => format!("Native.string({e})"),
			Type::Path | Type::PathBuf => format!("Native.path({e})"),
			Type::Slice | Type::Vec | Type::Bytes => format!("Native.bytes({e})"),
			Type::Bool | Type::F32 | Type::F64 => e.to_string(),
			Type::Int(int) => lift_int(*int, e),
			Type::NonZero(int) => format!("NonZero(unsafeUnchecked: {})", lift_int(*int, e)),
			Type::Char => format!("Native.scalar({e})"),
			Type::U128 => format!("Native.u128({e})"),
			Type::I128 => format!("Native.i128({e})"),
			Type::NonZeroU128 => format!("NonZero(unsafeUnchecked: Native.u128({e}))"),
			Type::NonZeroI128 => format!("NonZero(unsafeUnchecked: Native.i128({e}))"),
			Type::Array(n) => format!("{}(_c: {e})", Abi::array_class(*n)),
			Type::Duration => format!("Native.duration({e})"),
			Type::SocketAddr(_) | Type::IpAddr(_) => format!("Native.addr({e})"),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => format!("{}._lift({e})", self.sw(ty)),
			// Rust's `N` items, lifted as a `Vec`'s, so unchecked.
			Type::List(Collection::Array(_), inner) => {
				let items = self.lift(&Type::List(Collection::Vec, inner.clone()), e);
				format!("{}(unchecked: {items})", self.sw(ty))
			}
			// A block is copied out whole, then freed.
			Type::List(_, inner) if ty.block().is_some() => {
				let v = self.fresh("v");
				format!(
					"{{ () -> {} in let {v} = {e}; defer {{ {}({v}) }}; return Native.block({v}.ptr, {v}.len) }}()",
					self.sw(ty),
					abi::join(&abi.list(inner), "free")
				)
			}
			Type::List(_, inner) => {
				let (v, c) = (self.fresh("v"), self.fresh("c"));
				let item = self.lift(inner, &c);
				let list = match ty {
					Type::List(Collection::HashMap, _) if self.native(ty) => "map",
					_ if self.native(ty) => "set",
					_ if self.unique(inner) => "unique",
					_ => "list",
				};
				format!(
					"{{ () -> {} in var {v} = {e}; defer {{ {v}.len = 0; {}({v}) }}; return Native.{list}({v}.ptr, {v}.len) {{ {c} in {item} }} }}()",
					self.sw(ty),
					abi::join(&abi.list(inner), "free")
				)
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(_) => format!("{e}.map {{ {}(raw: $0) }}", self.sw(inner)),
				Type::Str | Type::String => format!("Native.string(option: {e})"),
				Type::Path | Type::PathBuf => format!("Native.path(option: {e})"),
				Type::Slice | Type::Vec | Type::Bytes => format!("Native.bytes(option: {e})"),
				Type::List(..) => format!(
					"({e}.ptr == nil ? nil : {} as {}?)",
					self.lift(inner, e),
					self.sw(inner)
				),
				// An `Option` inside is the runtime's.
				Type::Option(_) => format!(
					"({e}.some ? {} as {}? : nil)",
					self.lift_option(inner, &format!("{e}.value"), false),
					self.nested(inner)
				),
				_ => format!(
					"({e}.some ? {} as {}? : nil)",
					self.lift(inner, &format!("{e}.value")),
					self.sw(inner)
				),
			},
			Type::Result(ok, err) => {
				let side = |this: &mut Self, ty: &Type, field: &str| match ty {
					Type::Unit => "()".to_string(),
					ty => this.lift(ty, &format!("{e}.{field}")),
				};
				let (lifted_ok, lifted_err) = (side(self, ok, "value"), side(self, err, "error"));
				let sw = self.sw(ty);
				format!("({e}.ok ? {sw}.ok({lifted_ok}) : {sw}.err({lifted_err}))")
			}
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.lift(inner, e),
			Type::Record(_) | Type::Enum(_) => format!("{}._lift({e})", self.sw(ty)),
			Type::Object(_) => format!("{}(raw: {e})", self.sw(ty)),
			Type::Waker => format!("Native.returned({e})"),
			Type::Tuple(elements) => match &elements[..] {
				[element] => self.lift(element, &format!("{e}._0")),
				elements => {
					let lifted: Vec<String> = (elements.iter().enumerate())
						.map(|(n, ty)| self.lift(ty, &format!("{e}._{n}")))
						.collect();
					match self.unique(ty) {
						true => format!("{}({})", self.sw(ty), lifted.join(", ")),
						false => format!("({})", lifted.join(", ")),
					}
				}
			},
			other => unreachable!("{other:?} is never returned"),
		}
	}

	/// The Swift value of the C value `e` of type `ty`, which C lends a callback or closure
	/// for its call: a slice as a span of it in place, other bytes and text copied, and a
	/// scalar as it is.
	fn lift_lent(&mut self, ty: &Type, e: &str) -> String {
		let span =
			|e: &str| format!("Swift.Span(_unsafeElements: Swift.UnsafeBufferPointer(start: {e}.ptr, count: {e}.len))");
		match ty {
			_ if self.spanned(ty).is_some() => span(e),
			Type::Option(inner) if self.spanned(inner).is_some() => format!("({e}.ptr == nil ? nil : {})", span(e)),
			Type::Str | Type::String => format!("Native.string(lent: {e})"),
			Type::Path | Type::PathBuf => format!("Native.path(lent: {e})"),
			Type::Slice | Type::Vec | Type::Bytes => format!("Native.bytes(lent: {e})"),
			Type::Option(inner) => match inner.base() {
				Type::Str | Type::String => format!("Native.string(lentOption: {e})"),
				Type::Path | Type::PathBuf => format!("Native.path(lentOption: {e})"),
				Type::Slice | Type::Vec | Type::Bytes => format!("Native.bytes(lentOption: {e})"),
				// The glue lends an inner option's buffer as it lends the outer's: owned by
				// Rust, which frees it after the call, so it is copied, never shared.
				Type::Option(_) => format!(
					"({e}.some ? {} as {}? : nil)",
					self.lift_option(inner, &format!("{e}.value"), true),
					self.nested(inner)
				),
				_ => self.lift(ty, e),
			},
			Type::Ref(_, inner) => self.lift_lent(inner, e),
			ty => self.lift(ty, e),
		}
	}

	fn write(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		for (c, ty) in &abi.ranges.clone() {
			self.range(c, ty);
		}
		let (fixed, arities) = self.generics();
		for (n, unique) in fixed {
			self.fixed_array(n, unique);
		}
		for n in arities {
			self.tuple(n);
		}
		for (c, n) in &abi.arrays {
			// Its bytes inline, in C's struct, as `InlineArray` would hold them from macOS 26.
			let name = Abi::array_class(*n);
			let p = &abi.prefix;
			let _ = write!(
				self.types,
				"/// A Rust `[u8; {n}]`: exactly {n} bytes, held inline.\npublic struct {name}: Swift.Hashable, Swift.Sendable, Swift.MutableCollection, Swift.RandomAccessCollection {{\n\tvar _c: {c}\n\n\tinit(_c: {c}) {{\n\t\tself._c = _c\n\t}}\n\n\t/// The bytes of `bytes`, or nil unless it holds exactly {n}.\n\tpublic init?(_ bytes: some Swift.Collection<Swift.UInt8>) {{\n\t\tguard bytes.count == {n} else {{\n\t\t\treturn nil\n\t\t}}\n\t\t_c = {c}()\n\t\tSwift.withUnsafeMutableBytes(of: &_c.items) {{ $0.copyBytes(from: bytes) }}\n\t}}\n\n\tpublic var startIndex: Swift.Int {{ 0 }}\n\tpublic var endIndex: Swift.Int {{ {n} }}\n\n\tpublic subscript(i: Swift.Int) -> Swift.UInt8 {{\n\t\tget {{\n\t\t\tSwift.precondition(indices.contains(i), \"index out of range\")\n\t\t\treturn Swift.withUnsafeBytes(of: _c.items) {{ $0[i] }}\n\t\t}}\n\t\tset {{\n\t\t\tSwift.precondition(indices.contains(i), \"index out of range\")\n\t\t\tSwift.withUnsafeMutableBytes(of: &_c.items) {{ $0[i] = newValue }}\n\t\t}}\n\t}}\n\n\tpublic static func == (a: {name}, b: {name}) -> Swift.Bool {{\n\t\tSwift.withUnsafeBytes(of: a._c.items) {{ a in\n\t\t\tSwift.withUnsafeBytes(of: b._c.items) {{ b in {p}_bytes_equal(a.baseAddress!, b.baseAddress!, {n}) }}\n\t\t}}\n\t}}\n\n\tpublic func hash(into hasher: inout Swift.Hasher) {{\n\t\tSwift.withUnsafeBytes(of: _c.items) {{ hasher.combine(bytes: $0) }}\n\t}}\n}}\n\n"
			);
		}
		self.references();
		for constant in &api.constants {
			let name = self.bare(&abi.name(&constant.path)).to_uppercase();
			let name = self.claim(&name, &[], format!("const `{}`", constant.path.join("::")));
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			let (ty, value) = match constant.value {
				Literal::Bool(b) => ("Swift.Bool".to_string(), b.to_string()),
				Literal::Int(int, v) => (sw_int(int).to_string(), v.to_string()),
			};
			let declared = format!(
				"{}public let {name}: {ty} = {value}\n",
				docs(&constant.docs, constant.deprecated.as_deref(), "")
			);
			// Only where it compiles for a target that has it: elsewhere its value may be
			// past its type's, as a 64-bit `usize`'s is past a 32-bit `UInt`'s.
			let gate = rust2_c::gate::gate(api, rust2_c::gate::Lang::Swift, constant.on);
			match gate.expect("the export refuses a constant Swift cannot gate") {
				rust2_c::gate::Gate::If(condition) => {
					let _ = write!(self.top, "#if {condition}\n{declared}#endif\n\n");
				}
				rust2_c::gate::Gate::Everywhere => {
					let _ = writeln!(self.top, "{declared}");
				}
				rust2_c::gate::Gate::Nowhere => unreachable!("Swift serves every target"),
			}
		}
		for i in 0..api.records.len() {
			self.record(i);
		}
		for i in 0..api.enums.len() {
			self.enumeration(i);
		}
		for i in 0..api.objects.len() {
			self.object(i);
		}
		for i in 0..api.callbacks.len() {
			self.callback(i);
		}
		let functions: Vec<&Function> = api.functions.iter().collect();
		let named = self.names(&functions, None, None, |full| {
			let name = full.split('(').next().unwrap_or(full);
			TAKEN.contains(&name) || self.names.contains_key(full)
		});
		for (function, name) in api.functions.iter().zip(&named) {
			for (code, _) in self.function(function, (None, None), name, &[]) {
				self.top.push_str(&code);
				self.top.push('\n');
			}
		}
		// `Swift.Error` is `Sendable`, so an error holding a value Swift keeps on one thread
		// is so unchecked: its value's run-time checks still keep it there.
		for (name, ty) in &self.thrown.clone() {
			let sw = self.sw(ty);
			let unchecked = match self.sendable(ty).is_empty() {
				true => ", @unchecked Sendable",
				false => "",
			};
			let _ = write!(
				self.types,
				"/// A `{}` Rust returned as an error, or a closure throws for Rust to return.\npublic struct {name}: Swift.Error{unchecked}, CustomStringConvertible {{\n\tpublic let error: {sw}\n\n\tpublic init(error: {sw}) {{\n\t\tself.error = error\n\t}}\n\n\tpublic var description: Swift.String {{\n\t\tSwift.String(describing: error)\n\t}}\n}}\n\n",
				sw.trim_start_matches("Swift.")
			);
		}
		for name in &self.conforms.clone() {
			let unchecked = match self.unsent_errors.contains(name) {
				true => ", @unchecked Sendable",
				false => "",
			};
			let _ = write!(self.types, "extension {name}: Swift.Error{unchecked} {{}}\n\n");
		}
	}

	/// Each `[T; N]` the export passes or returns, by `N` and whether Swift cannot copy `T`,
	/// and the arity of each tuple holding a value Swift cannot copy, a whole return's
	/// included, which C returns through an out pointer per element rather than a struct.
	fn generics(&self) -> (BTreeSet<(usize, bool)>, BTreeSet<usize>) {
		let api = self.abi.api;
		let methods = (api.records.iter().flat_map(|r| &r.methods))
			.chain(api.enums.iter().flat_map(|e| &e.methods))
			.chain(api.objects.iter().flat_map(|o| &o.methods))
			.chain(api.callbacks.iter().flat_map(|c| &c.methods));
		let mut types: Vec<&Type> = Vec::new();
		for function in api.functions.iter().chain(methods) {
			types.extend(function.params.iter().map(|p| &p.ty));
			types.push(&function.ok);
			types.extend(&function.err);
		}
		types.extend(api.records.iter().flat_map(|r| r.fields.iter().map(|f| &f.ty)));
		types.extend((api.enums.iter().flat_map(|e| &e.variants)).flat_map(|v| v.fields.iter().map(|f| &f.ty)));
		let (mut fixed, mut arities) = (BTreeSet::new(), BTreeSet::new());
		for ty in types {
			crate::ir::each(&strip_nested_refs(ty), &mut |ty| match ty {
				Type::List(Collection::Array(n), inner) => {
					fixed.insert((*n, self.unique(inner)));
				}
				Type::Tuple(elements) if elements.len() > 1 && self.unique(ty) => {
					arities.insert(elements.len());
				}
				_ => {}
			});
		}
		(fixed, arities)
	}

	/// The generic struct of a `[T; n]`, of items Swift copies unless `unique`: a list of
	/// exactly `n`, which its initializer checks once, so a call passing one checks nothing.
	/// One type per `n`, since a value generic needs the deployment target to allow
	/// `InlineArray`.
	fn fixed_array(&mut self, n: usize, unique: bool) {
		let base = match unique {
			true => format!("UniqueFixedArray{n}"),
			false => format!("FixedArray{n}"),
		};
		let name = self.claim(&base, &[], format!("the array `[T; {n}]`"));
		self.fixed.insert((n, unique), name.clone());
		let check = format!(
			"\t\tguard items.count == {n} else {{\n\t\t\tthrow CheckError(function: \"{name}(_:)\", message: \"\\(items.count) items, not {n}\")\n\t\t}}\n"
		);
		let code = match unique {
			true => format!(
				"/// A Rust `[T; {n}]` of items Swift cannot copy: exactly {n}.\npublic struct {name}<Element: ~Copyable>: ~Copyable {{\n\tpublic let items: UniqueArray<Element>\n\n\t/// The {n} items Rust returned.\n\tinit(unchecked items: consuming UniqueArray<Element>) {{\n\t\tself.items = items\n\t}}\n\n\t/// `items`, throwing a `CheckError` unless it holds exactly {n}.\n\tpublic init(_ items: consuming UniqueArray<Element>) throws(CheckError) {{\n{check}\t\tself.items = items\n\t}}\n}}\n\nextension {name}: Swift.Sendable where Element: Swift.Sendable & ~Copyable {{}}\n\n"
			),
			false => format!(
				"/// A Rust `[T; {n}]`: exactly {n} items.\npublic struct {name}<Element>: Swift.RandomAccessCollection, Swift.MutableCollection {{\n\tvar _items: [Element]\n\n\t/// The {n} items Rust returned.\n\tinit(unchecked items: [Element]) {{\n\t\t_items = items\n\t}}\n\n\t/// `items`, throwing a `CheckError` unless it holds exactly {n}.\n\tpublic init(_ items: [Element]) throws(CheckError) {{\n{check}\t\t_items = items\n\t}}\n\n\t/// Its {n} items.\n\tpublic var items: [Element] {{ _items }}\n\n\tpublic var startIndex: Swift.Int {{ 0 }}\n\tpublic var endIndex: Swift.Int {{ {n} }}\n\n\tpublic subscript(i: Swift.Int) -> Element {{\n\t\tget {{ _items[i] }}\n\t\tset {{ _items[i] = newValue }}\n\t}}\n}}\n\nextension {name}: Swift.Equatable where Element: Swift.Equatable {{}}\n\nextension {name}: Swift.Hashable where Element: Swift.Hashable {{}}\n\nextension {name}: Swift.Sendable where Element: Swift.Sendable {{}}\n\n"
			),
		};
		self.types.push_str(&code);
	}

	/// The generic struct of a tuple of `n` elements holding a value Swift cannot copy, which
	/// a Swift tuple cannot hold: its fields `_0`, `_1`, ... are the tuple's elements. One per
	/// arity, as the runtime's `Option` is one for every element, so no two tuples' structs
	/// can clash.
	fn tuple(&mut self, n: usize) {
		let name = format!("Tuple{n}");
		self.names.insert(name.clone(), format!("the tuple of {n}"));
		let generics: Vec<String> = (0..n).map(|i| format!("T{i}: ~Copyable")).collect();
		let fields: String = (0..n).map(|i| format!("\tpublic var _{i}: T{i}\n")).collect();
		let params: Vec<String> = (0..n).map(|i| format!("_ _{i}: consuming T{i}")).collect();
		let assigns: String = (0..n).map(|i| format!("\t\tself._{i} = _{i}\n")).collect();
		let sendable: Vec<String> = (0..n).map(|i| format!("T{i}: Swift.Sendable & ~Copyable")).collect();
		let _ = write!(
			self.types,
			"/// A Rust tuple of {n} elements, as a struct, since one holds a value Swift cannot copy.\n/// Frozen, so another module may move each element out.\n@frozen public struct {name}<{}>: ~Copyable {{\n{fields}\n\tpublic init({}) {{\n{assigns}\t}}\n}}\n\nextension {name}: Swift.Sendable where {} {{}}\n\n",
			generics.join(", "),
			params.join(", "),
			sendable.join(", ")
		);
	}

	/// A struct for a range or pair of bounds, or an enum for a bound, and its conversions.
	fn range(&mut self, c: &str, ty: &Type) {
		let name = self.class(c);
		let upper = "STD_BOUND";
		let code = match ty {
			Type::Range(int) => {
				let sw = sw_int(*int);
				let lower = |e: &str| lower_int(*int, e);
				let lift = |e: &str| lift_int(*int, e);
				format!(
					"/// Rust's `Range`: from `start`, up to but not including `end`.\npublic struct {name}: Hashable, Sendable {{\n\tpublic var start: {sw}\n\tpublic var end: {sw}\n\n\tpublic init(start: {sw}, end: {sw}) {{\n\t\tself.start = start\n\t\tself.end = end\n\t}}\n\n\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\t{name}(start: {}, end: {})\n\t}}\n\n\tfunc _lower() -> {c} {{\n\t\t{c}(start: {}, end: {})\n\t}}\n}}\n\n",
					lift("c.start"),
					lift("c.end"),
					lower("start"),
					lower("end"),
				)
			}
			Type::Bound(int) => {
				let sw = sw_int(*int);
				format!(
					"/// Rust's `Bound`: what a range's start or end bound does.\npublic enum {name}: Hashable, Sendable {{\n\tcase unbounded\n\tcase included({sw})\n\tcase excluded({sw})\n\n\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\tswitch c.kind {{\n\t\tcase {upper}_UNBOUNDED: return .unbounded\n\t\tcase {upper}_INCLUDED: return .included({})\n\t\tcase {upper}_EXCLUDED: return .excluded({})\n\t\tdefault: fatalError(\"{c}: a bound's kind is invalid\")\n\t\t}}\n\t}}\n\n\tfunc _lower() -> {c} {{\n\t\tswitch self {{\n\t\tcase .unbounded: return {c}(kind: {upper}_UNBOUNDED, value: 0)\n\t\tcase .included(let value): return {c}(kind: {upper}_INCLUDED, value: {})\n\t\tcase .excluded(let value): return {c}(kind: {upper}_EXCLUDED, value: {})\n\t\t}}\n\t}}\n}}\n\n",
					lift_int(*int, "c.value"),
					lift_int(*int, "c.value"),
					lower_int(*int, "value"),
					lower_int(*int, "value"),
				)
			}
			Type::Bounds(int) => {
				let bound = self.class(&self.abi.range(&Type::Bound(*int)));
				format!(
					"/// A range's start and end bounds, as Rust's `RangeBounds` gives them.\npublic struct {name}: Hashable, Sendable {{\n\tpublic var start: {bound}\n\tpublic var end: {bound}\n\n\tpublic init(start: {bound}, end: {bound}) {{\n\t\tself.start = start\n\t\tself.end = end\n\t}}\n\n\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\t{name}(start: {bound}._lift(c.start), end: {bound}._lift(c.end))\n\t}}\n\n\tfunc _lower() -> {c} {{\n\t\t{c}(start: start._lower(), end: end._lower())\n\t}}\n}}\n\n"
				)
			}
			other => unreachable!("{other:?} is no range"),
		};
		self.types.push_str(&code);
	}

	/// The members a type's std traits export, with the protocols they conform it to:
	/// `Display` is `description`, `Debug` `debugDescription`, `PartialEq` `==`, `Hash`
	/// `hash(into:)`, `Default` a static `default()`, and `Clone` an object's `clone()`.
	fn traits(
		&mut self,
		ty: &Type,
		c: &str,
		t: crate::ir::Traits,
		body: &mut Vec<String>,
		members: &mut Vec<String>,
		protocols: &mut Vec<&'static str>,
	) {
		let c_ = rust2_c::abi::stem(c);
		let name = self.sw(ty);
		let object = matches!(ty, Type::Object(_));
		let unique = self.unique(ty);
		// One holding a handle checks it, which may fail: its members throw, but those a
		// protocol requires, which cannot, trap.
		let status = self.abi.value_status(ty);
		// The statements lowering a value receiver for the function `what`, which on a target
		// the type is not on throws where it can.
		let value = |what: &str| {
			let arena = match self.arena(ty) {
				true => format!("let a_ = Native.Arena(\"{what}\")\n\t\tdefer {{ a_.finish() }}\n\t\t"),
				false => String::new(),
			};
			format!(
				"{}Native.check()\n\t\t{arena}",
				self.on(self.on, what, "\n\t\t", status)
			)
		};
		let lower = match self.throwing(ty) {
			true => format!("try self._lower({})", self.arena_arg(ty)),
			false => format!("self._lower({})", self.arena_arg(ty)),
		};
		// The statements calling `call`, the C call with its arguments, unclosed, of the
		// function `what`, returning `lift` of its result.
		let call = |call: &str, what: &str, lift: &dyn Fn(&str) -> String| match status {
			true => format!(
				"var s_: Swift.Int32 = 0\n\t\tlet r_ = {call}, &s_)\n\t\ttry Native.status(s_, \"{what}\")\n\t\treturn {}",
				lift("r_")
			),
			false => format!("return {}", lift(&format!("{call})"))),
		};
		// The body calling `{c}_<suffix>` of the receiver, returning `lift` of its result.
		let unary = |suffix: &str, member: &str, lift: &dyn Fn(&str) -> String| {
			let c_fn = format!("{c_}_{suffix}");
			let what = format!("{name}.{member}");
			match (object, unique) {
				(true, true) => call(&format!("{c_fn}(self.handle"), &what, lift),
				(true, false) => {
					let with = match status {
						true => format!("try self.handle.with(\"{what}\")"),
						false => "self.handle.with".to_string(),
					};
					format!(
						"return {with} {{ h_ in\n\t\t\t{}\n\t\t}}",
						call(&format!("{c_fn}(h_"), &what, lift).replace("\n\t\t", "\n\t\t\t")
					)
				}
				(false, _) => format!(
					"{}var c_ = {lower}\n\t\t{}",
					value(&what),
					call(&format!("{c_fn}(&c_"), &what, lift)
				),
			}
		};
		// The body calling `{c}_<suffix>` of `a` and `b`, returning `lift` of its result.
		let binary = |suffix: &str, member: &str, lift: &dyn Fn(&str) -> String| {
			let c_fn = format!("{c_}_{suffix}");
			let what = format!("{name}.{member}");
			match (object, unique) {
				(true, true) => call(&format!("{c_fn}(a.handle, b.handle"), &what, lift),
				(true, false) => {
					let with = |h: &str| match status {
						true => format!("try {h}.handle.with(\"{what}\")"),
						false => format!("{h}.handle.with"),
					};
					format!(
						"return {} {{ a_ in {} {{ b_ in\n\t\t\t{}\n\t\t}} }}",
						with("a"),
						with("b"),
						call(&format!("{c_fn}(a_, b_"), &what, lift).replace("\n\t\t", "\n\t\t\t")
					)
				}
				(false, _) => format!(
					"{}var ca_ = {}\n\t\tvar cb_ = {}\n\t\t{}",
					value(&what),
					lower.replacen("self.", "a.", 1),
					lower.replacen("self.", "b.", 1),
					call(&format!("{c_fn}(&ca_, &cb_"), &what, lift)
				),
			}
		};
		let erased = status && ((object && !unique) || self.throwing(ty));
		let checked = |body: String| {
			if erased {
				checked_body(&body.replace("\n\t\t", "\n")).replace('\n', "\n\t\t")
			} else {
				body
			}
		};
		let throws = match status {
			true => " throws(CheckError)",
			false => "",
		};
		let borrowing = match unique {
			true => "borrowing ",
			false => "",
		};
		// A protocol requirement's body, which cannot throw, so a failed check traps, as
		// C++'s aborts.
		let trap = |body: String| match status {
			true => format!(
				"do {{\n\t\t\t{}\n\t\t}} catch {{\n\t\t\tSwift.fatalError(\"\\(error)\")\n\t\t}}",
				body.replace("\n\t\t", "\n\t\t\t")
			),
			false => body,
		};
		// A text property's body: a witness of a copyable type, else, as Swift conforms no
		// noncopyable type to `CustomStringConvertible` yet, a getter that throws if it can.
		let getter = |body: String| match (status, unique) {
			(true, true) => format!(
				"get throws(CheckError) {{\n\t\t\t{}\n\t\t}}",
				checked(body).replace("\n\t\t", "\n\t\t\t")
			),
			_ => trap(body),
		};
		let text = |r: &str| format!("Native.string({r})");
		// The members named here, by trait, which the lock records.
		let mut named = Vec::new();
		if t.display {
			named.push(("Display", "description"));
			protocols.push("CustomStringConvertible");
			members.push("description".to_string());
			body.push(format!(
				"\tpublic var description: Swift.String {{\n\t\t{}\n\t}}\n",
				getter(unary("to_string", "description", &text))
			));
		}
		if t.debug {
			named.push(("Debug", "debugDescription"));
			protocols.push("CustomDebugStringConvertible");
			members.push("debugDescription".to_string());
			body.push(format!(
				"\t/// Rust's `Debug` form.\n\tpublic var debugDescription: Swift.String {{\n\t\t{}\n\t}}\n",
				getter(unary("debug", "debugDescription", &text))
			));
		}
		if object && t.clone {
			named.push(("Clone", "clone"));
			members.push("clone".to_string());
			let lift = |r: &str| format!("{name}(raw: {r})");
			body.push(format!(
				"\t/// A new handle to a clone.\n\tpublic func clone(){throws} -> {name} {{\n\t\t{}\n\t}}\n",
				checked(unary("clone", "clone", &lift))
			));
		}
		if t.eq {
			// `Hash` agrees with `PartialEq`, so a type with both hashes as Rust does.
			protocols.push(match t.hash {
				true => "Hashable",
				false => "Equatable",
			});
			let same = |r: &str| r.to_string();
			let compare = trap(binary("eq", "==", &same));
			body.push(format!(
				"\tpublic static func == (a: {borrowing}{name}, b: {borrowing}{name}) -> Swift.Bool {{\n\t\t{compare}\n\t}}\n"
			));
		}
		// `<` and its kin through Rust's `partial_cmp`, as Rust's are: -1, 0, 1, or 2 when
		// unordered, which none of them is. A total order is `Comparable`, whose other
		// operators these replace, and which trap; a partial order's, or a noncopyable type's,
		// which Swift conforms to no `Comparable` yet, throw.
		if t.ord != Order::None {
			let witness = t.ord == Order::Total && !unique;
			if witness {
				protocols.push("Comparable");
			}
			let ordering = |r: &str| r.to_string();
			body.push(format!(
				"\t/// Rust's `partial_cmp`: -1, 0, 1, or 2 when unordered.\n\tstatic func _partialCmp(_ a: {borrowing}{name}, _ b: {borrowing}{name}){throws} -> Swift.Int8 {{\n\t\t{}\n\t}}\n",
				checked(binary("partial_cmp", "<", &ordering))
			));
			let (try_, throws) = match (status, witness) {
				(false, _) => ("", ""),
				(true, true) => ("try! ", ""),
				(true, false) => ("try ", " throws(CheckError)"),
			};
			for (op, test) in [
				("<", "c_ == -1"),
				("<=", "c_ == -1 || c_ == 0"),
				(">", "c_ == 1"),
				(">=", "c_ == 0 || c_ == 1"),
			] {
				body.push(format!(
					"\tpublic static func {op} (a: {borrowing}{name}, b: {borrowing}{name}){throws} -> Swift.Bool {{\n\t\tlet c_ = {try_}_partialCmp(a, b)\n\t\treturn {test}\n\t}}\n"
				));
			}
		}
		if t.hash {
			named.push(("Hash", "hash(into:)"));
			members.push("hash(into:)".to_string());
			let combine = |r: &str| format!("hasher.combine({r})");
			body.push(format!(
				"\t/// Rust's `Hash`, agreeing with `==`.\n\tpublic func hash(into hasher: inout Swift.Hasher) {{\n\t\t{}\n\t}}\n",
				trap(unary("hash", "hash(into:)", &combine))
			));
		}
		if t.default {
			named.push(("Default", "default"));
			members.push("static default".to_string());
			let lift = match ty {
				Type::Object(_) => format!("{name}(raw: {c_}_default())"),
				_ => format!("{name}._lift({c_}_default())"),
			};
			// A constructor the target lacks throws, as a function's call does.
			let limited = !self.abi.api.on_all_static_targets(self.on);
			let throws = match limited {
				true => " throws(CheckError)",
				false => "",
			};
			body.push(format!(
				"\t/// Rust's `Default`.\n\tpublic static func `default`(){throws} -> {name} {{\n\t\t{}Native.check()\n\t\treturn {lift}\n\t}}\n",
				self.on(self.on, &format!("{name}.default"), "\n\t\t", limited)
			));
		}
		for (t, member) in named {
			rust2_c::keys::trait_member(&mut self.locked, self.abi.api.shown(ty), t, member);
		}
	}

	/// Each method of a type, as members of its Swift type.
	fn methods(
		&mut self,
		methods: &[Function],
		owner: &Ty,
		ty: &Type,
		body: &mut Vec<String>,
		members: &mut Vec<String>,
	) {
		let methods_: Vec<&Function> = methods.iter().collect();
		let named = self.names(&methods_, Some(owner), Some(ty), |full| {
			members.iter().any(|m| m == full)
		});
		for (method, name) in methods.iter().zip(&named) {
			for (code, member) in self.function(method, (Some(owner), Some(ty)), name, members) {
				members.push(member);
				body.push(indent(&code));
			}
		}
	}

	fn record(&mut self, i: usize) {
		let abi = self.abi;
		let record = &abi.api.records[i];
		self.on = record.on;
		let c = abi.record(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&record.path, &record.args);
		let ty = Type::Record(i);
		if record.opaque.is_some() {
			return self.opaque(i);
		}
		let fields: Vec<(String, String)> = (record.fields.iter().zip(field_names(&record.fields, RECORD)))
			.map(|(f, name)| (name, self.sw(&f.ty)))
			.collect();
		for (f, (name, _)) in record.fields.iter().zip(&fields) {
			rust2_c::keys::field(&mut self.locked, &record.shown, &f.name, &unquote(name));
		}
		let mut members: Vec<String> = fields.iter().map(|(f, _)| unquote(f)).collect();
		// A deprecated field is stored apart, under `_` and its name, so its own code's uses
		// do not warn as a caller's do: Swift has no way to silence one.
		// Apart from the fields and the record's own `_lift` and `_lower` too.
		let mut stored: Vec<String> = Vec::new();
		for (f, (name, _)) in record.fields.iter().zip(&fields) {
			let mut name = match f.deprecated {
				Some(_) => format!("_{}", unquote(name)),
				None => name.clone(),
			};
			while f.deprecated.is_some()
				&& (["_lift", "_lower"].contains(&name.as_str()) || members.contains(&name) || stored.contains(&name))
			{
				name.push('_');
			}
			stored.push(name);
		}
		members.extend(stored.iter().filter(|s| !fields.iter().any(|(f, _)| f == *s)).cloned());
		let mut body: Vec<String> = (record.fields.iter().zip(&fields).zip(&stored))
			.map(|((f, (name, sw)), stored)| {
				let docs = docs(&f.docs, f.deprecated.as_deref(), "\t");
				match f.deprecated {
					Some(_) => format!(
						"\tvar {stored}: {sw}\n\n{docs}\tpublic var {name}: {sw} {{\n\t\tget {{ {stored} }}\n\t\tset {{ {stored} = newValue }}\n\t}}\n"
					),
					None => format!("{docs}\tpublic var {name}: {sw}\n"),
				}
			})
			.collect();
		let params: Vec<String> = fields
			.iter()
			.map(|(f, sw)| match record.tuple {
				true => format!("_ {f}: {sw}"),
				false => format!("{f}: {sw}"),
			})
			.collect();
		let assigns: String = (fields.iter().zip(&stored))
			.map(|((f, _), stored)| format!("\t\tself.{stored} = {f}\n"))
			.collect();
		body.push(format!("\tpublic init({}) {{\n{assigns}\t}}\n", params.join(", ")));
		let mut protocols = self.sendable(&ty);
		self.traits(&ty, &c, record.traits, &mut body, &mut members, &mut protocols);
		self.methods(&record.methods, &Ty::Struct(c.clone()), &ty, &mut body, &mut members);
		self.distinct(&rust, &members);
		// Its conversions.
		let lifted: Vec<String> = (record.fields.iter().zip(&fields))
			.map(|(f, (name, _))| {
				let e = format!("c.{}", kw(&abi::escape(&f.name)));
				let value = self.lift(&f.ty, &e);
				match record.tuple {
					true => value,
					false => format!("{}: {value}", unquote(name)),
				}
			})
			.collect();
		let lowered: Vec<String> = (record.fields.iter().zip(&stored))
			.map(|(f, stored)| {
				let value = self.lower(&f.ty, &format!("self.{stored}"));
				format!("{}: {value}", abi::escape(&f.name))
			})
			.collect();
		let arena = match self.arena(&ty) {
			true => "_ a_: Native.Arena",
			false => "",
		};
		body.push(format!(
			"\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\t{name}({})\n\t}}\n",
			lifted.join(", ")
		));
		let throws = match self.throwing(&ty) {
			true => " throws",
			false => "",
		};
		body.push(format!(
			"\tfunc _lower({arena}){throws} -> {c} {{\n\t\t{c}({})\n\t}}\n",
			lowered.join(", ")
		));
		let text = format!("{rust}\n\n{}", record.docs);
		let _ = write!(
			self.types,
			"{}public struct {name}{} {{\n{}}}\n\n",
			docs(text.trim(), record.deprecated.as_deref(), ""),
			conform(&protocols),
			body.join("\n")
		);
	}

	/// A `Copy` type with private fields: a struct over the bytes of its C struct, which
	/// only Rust makes or reads. Swift copies it as it copies the bytes.
	fn opaque(&mut self, i: usize) {
		let abi = self.abi;
		let record = &abi.api.records[i];
		let c = abi.record(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&record.path, &record.args);
		let ty = Type::Record(i);
		let mut members = Vec::new();
		let mut body = vec![format!(
			"\t/// Its bytes, which only Rust reads.\n\tlet c_: {c}\n\n\tprivate init(c_: {c}) {{\n\t\tself.c_ = c_\n\t}}\n"
		)];
		let mut protocols = self.sendable(&ty);
		self.traits(&ty, &c, record.traits, &mut body, &mut members, &mut protocols);
		self.methods(&record.methods, &Ty::Struct(c.clone()), &ty, &mut body, &mut members);
		self.distinct(&rust, &members);
		body.push(format!(
			"\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\t{name}(c_: c)\n\t}}\n"
		));
		body.push(format!("\tfunc _lower() -> {c} {{\n\t\tc_\n\t}}\n"));
		let text = format!("{rust}\n\n{}", record.docs);
		let _ = write!(
			self.types,
			"{}public struct {name}{} {{\n{}}}\n\n",
			docs(text.trim(), record.deprecated.as_deref(), ""),
			conform(&protocols),
			body.join("\n")
		);
	}

	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		self.on = e.on;
		let c = abi.enumeration(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&e.path, &e.args);
		let ty = Type::Enum(i);
		let upper = c.to_uppercase();
		let mut members = Vec::new();
		let mut cases = Vec::new();
		let mut lifts = Vec::new();
		let mut lowers = Vec::new();
		for (variant, case) in e.variants.iter().zip(case_names(e)) {
			let snake = abi::snake(&variant.name);
			let names = field_names(&variant.fields, &["init"]);
			rust2_c::keys::variant(&mut self.locked, &e.shown, &variant.name, &unquote(&case));
			if !variant.tuple {
				for (f, name) in variant.fields.iter().zip(&names) {
					let label = unquote(name);
					rust2_c::keys::variant_field(&mut self.locked, &e.shown, &variant.name, &f.name, &label);
				}
			}
			let labels = names.iter().map(|name| match variant.tuple {
				true => "_".to_string(),
				false => unquote(name),
			});
			members.push(full(true, &case, labels));
			let tag = abi::join(&upper, &snake.to_uppercase());
			let member = kw(&abi::variant_member(&variant.name));
			let fields: Vec<String> = (variant.fields.iter().zip(&names))
				.map(|(f, name)| match variant.tuple {
					true => self.sw(&f.ty),
					false => format!("{name}: {}", self.sw(&f.ty)),
				})
				.collect();
			match fields.is_empty() {
				true => cases.push(format!("\tcase {case}\n")),
				false => cases.push(format!("\tcase {case}({})\n", fields.join(", "))),
			}
			// A value of a variant the library's target lacks is refused as it crosses.
			let refused = self.on(variant.on, &format!("{c}.{}", variant.name), "\n\t\t\t", false);
			if e.plain() {
				lifts.push(format!("\t\tcase {tag}: return .{case}"));
				lowers.push(format!("\t\tcase .{case}:\n\t\t\t{refused}return {tag}"));
				continue;
			}
			let lifted: Vec<String> = (variant.fields.iter().zip(&names))
				.map(|(f, name)| {
					let value = self.lift(&f.ty, &format!("c.{member}.{}", kw(&abi::escape(&f.name))));
					match variant.tuple {
						true => value,
						false => format!("{}: {value}", unquote(name)),
					}
				})
				.collect();
			let binds: Vec<String> = (0..variant.fields.len()).map(|k| format!("let p{k}_")).collect();
			let payload = abi::payload(&c, &variant.name);
			let lowered: Vec<String> = (variant.fields.iter().enumerate())
				.map(|(k, f)| format!("{}: {}", abi::escape(&f.name), self.lower(&f.ty, &format!("p{k}_"))))
				.collect();
			match variant.fields.is_empty() {
				true => {
					lifts.push(format!("\t\tcase {tag}: return .{case}"));
					lowers.push(format!("\t\tcase .{case}:\n\t\t\t{refused}c.tag = {tag}"));
				}
				false => {
					lifts.push(format!("\t\tcase {tag}: return .{case}({})", lifted.join(", ")));
					lowers.push(format!(
						"\t\tcase .{case}({}):\n\t\t\t{refused}c.tag = {tag}\n\t\t\tc.{member} = {payload}({})",
						binds.join(", "),
						lowered.join(", ")
					));
				}
			}
		}
		let mut body = cases;
		let mut protocols = self.sendable(&ty);
		self.traits(&ty, &c, e.traits, &mut body, &mut members, &mut protocols);
		let owner = abi.ty(&ty);
		self.methods(&e.methods, &owner, &ty, &mut body, &mut members);
		self.distinct(&rust, &members);
		let (matched, invalid) = match e.plain() {
			true => ("c", "an invalid value"),
			false => ("c.tag", "an invalid tag"),
		};
		body.push(format!(
			"\tstatic func _lift(_ c: {c}) -> {name} {{\n\t\tswitch {matched} {{\n{}\n\t\tdefault: fatalError(\"{c}: {invalid}\")\n\t\t}}\n\t}}\n",
			lifts.join("\n")
		));
		let arena = match self.arena(&ty) {
			true => "_ a_: Native.Arena",
			false => "",
		};
		body.push(match e.plain() {
			true => format!(
				"\tfunc _lower() -> {c} {{\n\t\tswitch self {{\n{}\n\t\t}}\n\t}}\n",
				lowers.join("\n")
			),
			false => format!(
				"\tfunc _lower({arena}){} -> {c} {{\n\t\tvar c = {c}()\n\t\tswitch self {{\n{}\n\t\t}}\n\t\treturn c\n\t}}\n",
				match self.throwing(&ty) {
					true => " throws",
					false => "",
				},
				lowers.join("\n")
			),
		});
		let text = format!("{rust}\n\n{}", e.docs);
		let _ = write!(
			self.types,
			"{}public enum {name}{} {{\n{}}}\n\n",
			docs(text.trim(), e.deprecated.as_deref(), ""),
			conform(&protocols),
			body.join("\n")
		);
	}

	/// `Sendable`, for a value whose every handle Rust lets cross threads: see
	/// [`Self::sends`].
	fn sendable(&self, ty: &Type) -> Vec<&'static str> {
		let mut handles = Vec::new();
		self.abi.api.handles(ty, &mut handles, &mut Vec::new());
		match handles.iter().all(|&i| self.sends(i)) {
			true => vec!["Sendable"],
			false => Vec::new(),
		}
	}

	/// Whether object `i` is `Sendable`: a class shares its value between the threads that
	/// hold it, so only one Rust shares, `Send` and `Sync`; a noncopyable struct only moves
	/// to another, so one that is `Send`. Swift's compiler then keeps any other on one
	/// thread at a time, as its run-time checks do.
	fn sends(&self, i: usize) -> bool {
		let object = &self.abi.api.objects[i];
		object.send && (object.sync || self.unique(&Type::Object(i)))
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		self.on = object.on;
		let c = abi.object(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.class(&c);
		let rust = abi.api.rust(&object.path, &object.args);
		let ty = Type::Object(i);
		let unique = self.unique(&ty);
		if abi.refable(i) {
			self.object_refs(i, &name, c_, unique);
		}
		let mut members = vec!["handle".to_string()];
		let mut body = vec![match unique {
			// A lend ends with `_end`, which leaves Rust the handle it lent to free.
			true => format!(
				"\tlet handle: OpaquePointer?\n\n\tinit(raw: OpaquePointer?) {{\n\t\thandle = raw\n\t}}\n\n\tdeinit {{\n\t\t{c_}_free(handle)\n\t}}\n\n\t@usableFromInline consuming func _end() {{\n\t\tdiscard self\n\t}}\n"
			),
			false => format!(
				"\tlet handle: Native.Handle\n\n\tinit(raw: OpaquePointer?) {{\n\t\thandle = Native.Handle(raw, {c_}_free, \"{name}\")\n\t}}\n\n\tinit(lent raw: OpaquePointer?) {{\n\t\thandle = Native.Handle(raw, nil, \"{name}\")\n\t}}\n\n\tdeinit {{\n\t\thandle.drop()\n\t}}\n"
			),
		}];
		// Rust checks each borrow at run time, so it is `Sendable` unless its value stays on
		// one thread, or is shared on one at a time, which Swift's compiler then enforces.
		let mut protocols = match self.sends(i) {
			true => vec!["@unchecked Sendable"],
			false => Vec::new(),
		};
		self.traits(&ty, &c, object.traits, &mut body, &mut members, &mut protocols);
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		let mut streams = Vec::new();
		let methods: Vec<&Function> = object.methods.iter().collect();
		let named = self.names(&methods, Some(&owner), Some(&ty), |full| {
			members.iter().any(|m| m == full)
		});
		for (method, method_name) in object.methods.iter().zip(&named) {
			for (code, member) in self.function(method, (Some(&owner), Some(&ty)), method_name, &members) {
				if method.stream().is_some() {
					streams.push((method, member.clone()));
				}
				members.push(member);
				if abi
					.twin(method, Some(&owner))
					.is_some_and(|t| matches!(t.receiver, Some(abi::Lent::Object(_))))
				{
					let suffix = if method.receiver == Some(Receiver::Mut) {
						"Mut"
					} else {
						""
					};
					let name = unquote(&name);
					let _ = writeln!(
						self.types,
						"extension {name}Ref{suffix} where Self: ~Copyable {{\n{}}}\n",
						indent(&code)
					);
				} else {
					body.push(indent(&code));
				}
			}
		}
		for (method, next) in streams {
			self.stream(method, &name, &next, unique, &mut body, &mut members);
		}
		self.distinct(&rust, &members);
		let text = format!("{rust}\n\n{}", object.docs);
		let docs = docs(text.trim(), object.deprecated.as_deref(), "");
		let body = body.join("\n");
		if !unique {
			let _ = write!(
				self.types,
				"{docs}public final class {name}{} {{\n{body}}}\n\n",
				conform(&protocols)
			);
			return;
		}
		let sendable = match self.sends(i) {
			true => ", @unchecked Sendable",
			false => "",
		};
		let _ = write!(
			self.types,
			"{docs}public struct {name}: ~Copyable{sendable} {{\n{body}}}\n\n"
		);
		// Swift 6.4 takes a noncopyable type's `Equatable` and `Hashable`, but not yet its
		// `CustomStringConvertible` or `CustomDebugStringConvertible`, whose members it keeps.
		if let Some(equal) = protocols.iter().find(|p| ["Equatable", "Hashable"].contains(p)) {
			let _ = write!(
				self.types,
				"#if compiler(>=6.4)\nextension {name}: {equal} {{}}\n#endif\n\n"
			);
		}
	}

	/// The `AsyncSequence` of the stream `method` of the object `name`, whose Swift member
	/// is `next`: a method `stream()`, a member of the object's `body`, making a class that
	/// owns the object, and each loop's iterator, written after it. `AsyncSequence` requires a copyable element, so a
	/// stream of a noncopyable struct keeps `next` alone.
	fn stream(
		&mut self,
		method: &Function,
		name: &str,
		next: &str,
		unique: bool,
		body: &mut Vec<String>,
		members: &mut Vec<String>,
	) {
		let item = method.stream().expect("a stream yields its item");
		if self.unique(item) {
			return;
		}
		let element = self.sw(&strip_nested_refs(item));
		let rust = method.path.join("::");
		let mut member = "stream".to_string();
		while members.contains(&member) {
			member.push('_');
		}
		let key = rust2_c::keys::function_key(method);
		self.locked.insert(format!("{key} / stream"), member.clone());
		// A keyword's quoting would split the name it starts.
		let class = self.claim(
			&format!("{}Stream", name.trim_matches('`')),
			&[],
			format!("the stream of `{rust}`"),
		);
		self.locked.insert(format!("{key} / stream type"), class.clone());
		let consuming = match unique {
			true => "consuming ",
			false => "",
		};
		// Deprecated as `next` is, so its own use of `next` warns of nothing.
		let deprecated = method.deprecated.as_deref();
		let doc = format!("This value as an `AsyncSequence` of what `{next}()` yields, which owns it.");
		body.push(format!(
			"{}\t@inlinable public {consuming}func {member}() -> {class} {{\n\t\t{class}(self)\n\t}}\n",
			docs(&doc, deprecated, "\t")
		));
		members.push(member);
		let text = format!(
			"`{rust}` as an `AsyncSequence`, owning the value: each item is a call of `{next}()`,\n\
			and none is read ahead, so a loop left early leaves the next item to the next loop or\n\
			call of `next()`. Each loop's iterator ends for good once `{next}()` returns nil or throws,\n\
			as `AsyncIteratorProtocol` requires, while the next loop, or `next()`, calls it again,\n\
			as Rust may. Cancelling the task while `next()` waits drops its Rust future, which loses\n\
			an item only where that future does when dropped."
		);
		let _ = write!(
			self.types,
			"{}public final class {class}: Swift.AsyncSequence {{\n\
			\tpublic typealias Element = {element}\n\
			\tpublic typealias Failure = any Swift.Error\n\n\
			\t@usableFromInline var value: {name}\n\n\
			\t@usableFromInline init(_ value: {consuming}{name}) {{\n\t\tself.value = value\n\t}}\n\n\
			\tpublic func makeAsyncIterator() -> AsyncIterator {{\n\t\tAsyncIterator(self)\n\t}}\n\n\
			\t/// The next item, as `{next}()` returns it, even past the end or an error.\n\
			\t@inlinable nonisolated(nonsending) public func next() async throws -> {element}? {{\n\t\ttry await value.{next}()\n\t}}\n\n\
			\t/// One loop over the stream, which ends for good at nil or an error.\n\
			\tpublic struct AsyncIterator: Swift.AsyncIteratorProtocol {{\n\
			\t\t@usableFromInline let stream: {class}\n\
			\t\t@usableFromInline var done = false\n\n\
			\t\t@usableFromInline init(_ stream: {class}) {{\n\t\t\tself.stream = stream\n\t\t}}\n\n\
			\t\t/// The next item, or nil once the stream ended or threw.\n\
			\t\t@inlinable nonisolated(nonsending) public mutating func next() async throws -> {element}? {{\n\
			\t\t\tif done {{ return nil }}\n\
			\t\t\tdo {{\n\t\t\t\tguard let item = try await stream.value.{next}() else {{\n\t\t\t\t\tdone = true\n\t\t\t\t\treturn nil\n\t\t\t\t}}\n\t\t\t\treturn item\n\
			\t\t\t}} catch {{\n\t\t\t\tdone = true\n\t\t\t\tthrow error\n\t\t\t}}\n\
			\t\t}}\n\n\
			\t\t@inlinable public mutating func next(isolation actor: isolated (any Swift.Actor)?) async throws -> {element}? {{\n\
			\t\t\ttry await next()\n\
			\t\t}}\n\
			\t}}\n\
			}}\n\n",
			docs(&text, deprecated, "")
		);
	}

	fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		self.on = callback.on;
		let c = abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.class(&c);
		let rust = callback.path.join("::");
		let mut body = Vec::new();
		let mut members = Vec::new();
		let mut table = vec![format!("free: {{ data in Box<any {name}>.release(data) }}")];
		let methods: Vec<&str> = callback.methods.iter().map(|method| method.name()).collect();
		let spelled = (callback.methods.iter())
			.map(|method| {
				let member = member(&abi::snake(method.name()), &[]);
				full(false, &member, method.params.iter().map(|_| "_".to_string()))
			})
			.collect();
		let named = abi::named(&methods, spelled, own, |_, _| false, abi::underscored);
		for (method, full_name) in callback.methods.iter().zip(&named) {
			let member = kw(&unfull(full_name));
			rust2_c::keys::function(&mut self.locked, method, &member);
			self.docc.insert(
				rust2_c::keys::function_key(method),
				docc_call(&member, method.params.iter().map(|_| "_")),
			);
			members.push(full(false, &member, method.params.iter().map(|_| "_".to_string())));
			let params: Vec<String> = (method.params.iter().zip(locals(&method.params)))
				.map(|(p, name)| format!("_ {name}: {}", self.param(&p.ty)))
				.collect();
			let ret = match method.ok {
				Type::Unit => String::new(),
				_ => format!(" -> {}", self.sw(&method.ok)),
			};
			// The trampoline calls the requirement, which an `@available` deprecation would warn
			// of, and Swift has no way to silence one: its docs say it instead, to the
			// implementation Rust calls.
			let error = method.err.as_ref().map(|err| {
				self.thrown(err);
				self.thrown_type(err)
			});
			let mut text = Self::function_docs(method, doc::sections(&method.docs).body, error, false);
			match method.deprecated.as_deref() {
				Some("") => text.push_str("\n\nDeprecated."),
				Some(note) => text.push_str(&format!("\n\nDeprecated: {note}")),
				None => {}
			}
			body.push(format!(
				"{}\tfunc {member}({}){ret}",
				docs(text.trim(), None, "\t"),
				params.join(", ")
			));
			let ps: Vec<String> = (0..method.params.len()).map(|k| format!("p{k}_")).collect();
			let args: Vec<String> = (method.params.iter().zip(&ps))
				.map(|(p, e)| self.lift_lent(&p.ty, e))
				.collect();
			let call = format!("Box<any {name}>.unbox(data).{member}({})", args.join(", "));
			let call = match method.ok {
				Type::Unit => call,
				_ => Self::trapping(self.lower(&method.ok, &call)),
			};
			let mut closure_params = vec!["data".to_string()];
			closure_params.extend(ps);
			table.push(format!(
				"{}: {{ {} in {call} }}",
				abi::member(method),
				closure_params.join(", ")
			));
		}
		self.distinct(&rust, &members);
		let text = format!(
			"{rust}: implemented in Swift. Rust calls its methods from any thread, and releases\nthe implementation once it drops it.\n\n{}",
			callback.docs
		);
		let _ = write!(
			self.types,
			"{}public protocol {name}: Sendable {{\n{}\n}}\n\n",
			docs(text.trim(), callback.deprecated.as_deref(), ""),
			body.join("\n\n")
		);
		let _ = write!(
			self.natives,
			"\tnonisolated(unsafe) static let vtable_{c}: UnsafeMutablePointer<{c_}_vtable> = {{\n\t\tlet vtable = UnsafeMutablePointer<{c_}_vtable>.allocate(capacity: 1)\n\t\tvtable.initialize(to: {c_}_vtable(\n\t\t\t{}))\n\t\treturn vtable\n\t}}()\n\n\tstatic func lower_{c}(_ implementation: any {name}) -> {c} {{\n\t\t{c}(vtable: vtable_{c}, data: Box.give(implementation))\n\t}}\n\n",
			table.join(",\n\t\t\t")
		);
	}

	/// As [`Self::close`], of `v`, the runtime's `Option` of an `Option` `ty`'s value.
	fn close_option(&mut self, ty: &Type, v: &str) -> String {
		let Type::Option(inner) = ty.base() else {
			unreachable!("{ty:?} is no Option")
		};
		let x = self.fresh("x");
		let close = match inner.base() {
			Type::Option(_) => self.close_option(inner, &x),
			_ => self.close(inner, &x),
		};
		format!("Native.option({v}, {{ {x} in {close} }}, ())")
	}

	/// The Swift statement closing each object the value `e` of type `ty` holds, once a
	/// call moved them out.
	fn close(&mut self, ty: &Type, e: &str) -> String {
		match ty {
			// An `Option` inside is the runtime's, borrowed.
			Type::Option(inner) if matches!(inner.base(), Type::Option(_)) => {
				let v = self.fresh("v");
				let close = self.close_option(inner, &v);
				format!("Native.option({e}, {{ {v} in {close} }}, ())")
			}
			// A struct's container is borrowed, since `if let` and `for in` would consume it.
			Type::Option(inner) if self.unique(inner) => {
				let v = self.fresh("v");
				let close = self.close(inner, &v);
				format!("Native.option({e}, {{ {v} in {close} }}, ())")
			}
			Type::List(_, inner) if self.unique(inner) => {
				let (i, e) = (self.fresh("i"), items(ty, e));
				let close = self.close(inner, &format!("{e}[{i}]"));
				format!("for {i} in {e}.indices {{ {close} }}")
			}
			Type::Result(ok, err) => {
				let (v, x) = (self.fresh("v"), self.fresh("x"));
				let mut side = |ty: &Type, v: &str| match self.moved(ty) {
					true => format!("{{ {v} in {} }}", self.close(ty, v)),
					false => "{ _ in }".to_string(),
				};
				let (ok, err) = (side(ok, &v), side(err, &x));
				format!("Native.result({e}, {ok}, {err})")
			}
			Type::Option(inner) => {
				let v = self.fresh("v");
				let close = self.close(inner, &v);
				format!("if let {v} = {e} {{ {close} }}")
			}
			Type::Box(inner) => self.close(inner, e),
			Type::Tuple(elements) if elements.len() == 1 => self.close(&elements[0], e),
			Type::Tuple(elements) => {
				let mut closes = Vec::new();
				for (k, ty) in elements.iter().enumerate() {
					if self.moved(ty) {
						let element = self.element(elements, e, k);
						closes.push(self.close(ty, &element));
					}
				}
				closes.join("; ")
			}
			Type::List(_, inner) => {
				let v = self.fresh("v");
				let close = self.close(inner, &v);
				format!("for {v} in {e} {{ {close} }}")
			}
			_ => format!("{e}.handle.close()"),
		}
	}

	/// How the call passes `param`, the C parameter `c`, whose Swift value is `e`, the
	/// `k`th, which `function` takes.
	fn arg(&mut self, ty: &Type, c: &Ty, e: &str, k: usize, tr: &str, what: &str) -> (Arg, bool) {
		let abi = self.abi;
		let mut arg = Arg::default();
		let mut arena = false;
		if self.moved(ty) {
			arg.after.push(self.close(ty, e));
		}
		match (ty, c) {
			// Rust keeps the closure, boxed, until it calls `free`.
			(Type::Closure(closure_), Ty::Fn(..)) if closure_.kept => {
				let sw = self.sw(ty);
				arg.exprs.push(self.trampoline(ty, closure_));
				arg.exprs.push(format!("Native.Box<{sw}>.give({e})"));
				arg.gives = true;
				arg.exprs
					.push(format!("{{ data_ in Native.Box<{sw}>.release(data_) }}"));
			}
			(Type::Closure(closure_), Ty::Fn(..)) => {
				let (f, g, d) = (format!("f{k}_"), format!("g{k}_"), format!("d{k}_"));
				arg.open = Some((
					format!(
						"{tr}withoutActuallyEscaping({e}) {{ {f} in\n\tvar {g} = {f}\n\treturn {tr}withUnsafeMutablePointer(to: &{g}) {{ {d} in"
					),
					"}\n}".to_string(),
				));
				arg.exprs.push(self.trampoline(ty, closure_));
				arg.exprs.push(d);
			}
			(Type::Ref(_, inner), Ty::ForeignReader) if **inner == Type::Reader => {
				let r = format!("r{k}_");
				arg.open = Some((format!("{tr}Native.reader(&{e}) {{ {r} in"), "}".to_string()));
				arg.exprs.push(r);
			}
			(Type::Callback(i, _), _) => {
				arg.exprs.push(format!("Native.lower_{}({e})", abi.callback(*i)));
				arg.gives = true;
			}
			(Type::Waker, _) => {
				arg.exprs.push(format!("Native.waker({e})"));
				arg.gives = true;
			}
			(Type::Future, _) => {
				arg.exprs.push(format!("Native.future({e})"));
				arg.gives = true;
			}
			(Type::PayloadFuture(_), _) => {
				arg.exprs.push(format!("Native.payloadFuture({e})"));
				arg.gives = true;
			}
			(Type::ValueFuture(output), Ty::ValueFuture(c_future)) => {
				arg.exprs.push(self.value_future(output, c_future, e));
				arg.gives = true;
			}
			(_, Ty::StaticStr | Ty::StaticBytes) => {
				let b = format!("b{k}_");
				arg.open = Some((format!("{tr}Native.view({e}.value) {{ {b} in"), "}".to_string()));
				arg.exprs
					.push(format!(".init(ptr: {b}.ptr, len: {b}.len, reserved: nil)"));
			}
			// A span is a view of Swift's memory, which Rust borrows in place.
			(ty, _) if self.spanned(unoption(ty)).is_some() => {
				let b = format!("b{k}_");
				let make = match unoption(ty) {
					Type::Ref(_, list) if let Type::List(_, elem) = &**list => {
						format!(", {}.init(ptr:len:owner:)", abi.list(elem))
					}
					_ => String::new(),
				};
				arg.open = Some((format!("{tr}Native.view({e}{make}) {{ {b} in"), "}".to_string()));
				arg.exprs.push(b);
			}
			// Numbers cross as Swift holds them, which Rust copies.
			(Type::List(_, inner), _) if ty.block().is_some() => {
				let e = items(ty, e);
				let b = format!("b{k}_");
				let make = format!("{}.init(ptr:len:owner:)", abi.list(inner));
				arg.open = Some((format!("{tr}Native.view({e}, {make}) {{ {b} in"), "}".to_string()));
				arg.exprs.push(b);
			}
			(ty, Ty::Buf) if Abi::is_buf(ty) || matches!(ty.base(), Type::Option(inner) if Abi::is_buf(inner)) => {
				let b = format!("b{k}_");
				arg.open = Some((format!("{tr}Native.take({e}) {{ {b} in"), "}".to_string()));
				arg.exprs.push(b);
				arg.takes = true;
			}
			// A struct the call borrows or consumes, so it lives until the call returns.
			(ty, Ty::Handle { .. }) if self.unique(ty) => arg.exprs.push(match ty.base() {
				Type::Option(_) => format!("Native.option({e}, {{ $0.handle }}, nil)"),
				_ => format!("{e}.handle"),
			}),
			(ty, Ty::Handle { .. }) => {
				let h = format!("h{k}_");
				let open = match ty.base() {
					Type::Option(_) => format!("{tr}Native.with({what}{e}?.handle, {{ {h} in"),
					_ => format!("{tr}{e}.handle.with({what}{{ {h} in"),
				};
				arg.open = Some((open, "})".to_string()));
				arg.exprs.push(h);
			}
			(ty, _) => {
				arena = self.arena(ty);
				let lowered = self.lower(ty, e);
				arg.throws = lowered.contains("try ");
				arg.exprs.push(lowered);
			}
		}
		(arg, arena)
	}

	/// The C function C calls for `closure`, of type `ty`, lent for a call or kept boxed:
	/// it lends each object as its type, ended once it returns, and copies one taken by
	/// value. A struct lent `&mut` is `inout`, which Swift may assign another value; Rust's
	/// stays its own, so that traps. What it returns or throws is Rust's to own.
	fn trampoline(&mut self, ty: &Type, closure: &Closure) -> String {
		let (lent, ret) = (&closure.params, &closure.ok);
		let ps: Vec<String> = (0..lent.len()).map(|k| format!("p{k}_")).collect();
		let mut body = vec![match closure.kept {
			true => format!("let f_ = Native.Box<{}>.unbox(data_)", self.sw(ty)),
			false => format!(
				"let f_ = data_!.assumingMemoryBound(to: ({}).self).pointee",
				self.sw(ty)
			),
		}];
		let mut args = Vec::new();
		let mut ends = Vec::new();
		for (k, (ty, p)) in lent.iter().zip(&ps).enumerate() {
			match ty {
				Type::Ref(m, object) if self.unique(object) => {
					let l = format!("l{k}_");
					let name = self.sw(object);
					match m {
						Mutability::Not => {
							body.push(format!("let {l} = {name}(raw: {p})"));
							args.push(l.clone());
						}
						Mutability::Mut => {
							body.push(format!("var {l} = {name}(raw: {p})"));
							args.push(format!("&{l}"));
							ends.push(format!(
								"if {l}.handle != {p} {{ fatalError(\"{name}: a lent handle was replaced\") }}"
							));
						}
					}
					ends.push(format!("{l}._end()"));
				}
				Type::Ref(_, object) if matches!(**object, Type::Object(_)) => {
					let l = format!("l{k}_");
					body.push(format!("let {l} = {}(lent: {p})", self.sw(object)));
					body.push(format!("defer {{ {l}.handle.end() }}"));
					args.push(l);
				}
				ty => args.push(self.lift_lent(ty, p)),
			}
		}
		let mut params = vec!["data_".to_string()];
		params.extend(ps);
		let call = format!("f_({})", args.join(", "));
		match (&closure.err, ret, ends.is_empty()) {
			_ if let Some(output) = self.abi.closure_output(closure) => {
				params.push("s_".to_string());
				let set = self.setter(&self.abi.slot_set(&output), ret, "r_");
				let set = if self.throwing(ret) {
					format!("try! {{\n{}\n}}()", indent(&set))
				} else {
					set
				};
				if let Some(fail) = self.abi.slot_fail(&output) {
					body.push(format!("let r_: {}", self.sw(ret)));
					body.push(format!(
						"do {{ r_ = try {call} }} catch {{\n\t{}\n\t{}(s_, Native.owned(\"\\(error)\"))\n\treturn\n}}",
						ends.join("\n\t"),
						fail.name
					));
				} else {
					body.push(format!("let r_ = {call}"));
				}
				body.extend(ends);
				body.push(set);
			}
			(Some(_), ret, _) => {
				// A `Void` binding is a warning, which the build makes an error.
				let mut done = vec![if *ret == Type::Unit {
					format!("try {call}")
				} else {
					format!("let r_ = try {call}")
				}];
				done.extend(ends.iter().cloned());
				if *ret != Type::Unit {
					done.push(format!("ok_!.pointee = {}", self.returned(ret, "r_")));
					params.push("ok_".to_string());
				}
				done.push("return true".to_string());
				let mut failed = ends;
				// A `StringError`'s description is its string, so Rust's error returns as it was.
				failed.push("err_!.pointee = Native.owned(\"\\(error)\")".to_string());
				failed.push("return false".to_string());
				params.push("err_".to_string());
				body.push(format!(
					"do {{\n\t\t{}\n\t}} catch {{\n\t\t{}\n\t}}",
					done.join("\n\t\t"),
					failed.join("\n\t\t")
				));
			}
			(None, Type::Unit, _) => {
				body.push(call);
				body.extend(ends);
			}
			(None, ret, true) => body.push(format!("return {}", self.returned(ret, &call))),
			(None, ret, false) => {
				body.push(format!("let r_ = {call}"));
				body.extend(ends);
				body.push(format!("return {}", self.returned(ret, "r_")));
			}
		}
		format!("{{ {} in\n\t{}\n}}", params.join(", "), body.join("\n\t"))
	}

	/// The C value of `e`, of type `ty`, which a closure returns for Rust to own: a value
	/// as it lowers, and text in a buffer `buf_copy` made.
	fn returned(&mut self, ty: &Type, e: &str) -> String {
		match ty {
			Type::Str | Type::String | Type::PathBuf => format!("Native.owned({e})"),
			Type::Option(inner) if matches!(**inner, Type::Str | Type::String | Type::PathBuf) => {
				format!("({e}.map {{ Native.owned($0) }} ?? Native.none)")
			}
			ty => Self::trapping(self.lower(ty, e)),
		}
	}

	/// The name each of `functions` takes as a member of `owner` (whose IR type is
	/// `owner_ty`) if it has one, or at the top level, apart from each other and from what
	/// `taken` holds of a member's full name, as [`abi::named`] keeps a scope's. Each is
	/// apart in every overload [`Gen::function`] gives it, each of its own labels, so Rust's
	/// `foo()` keeps `foo()` beside a `foo_(value: Option<&T>)` whose overload without
	/// `value` would be `foo()` too.
	fn names(
		&self,
		functions: &[&Function],
		owner: Option<&Ty>,
		owner_ty: Option<&Type>,
		taken: impl Fn(&str) -> bool,
	) -> Vec<String> {
		let (mut rust, mut spelled, mut forms) = (Vec::new(), Vec::new(), Vec::new());
		for function in functions {
			let export = self.abi.export(function, owner);
			let (name, member, is_static, var) = self.declared(function, owner, owner_ty, &export);
			let labels: Vec<(String, bool)> = match var {
				true => Vec::new(),
				false => (function.params.iter().zip(locals(&function.params)))
					.map(|(p, name)| match self.lent_option(&p.ty) {
						true => (unquote(&name), true),
						false => ("_".to_string(), false),
					})
					.collect(),
			};
			let optional = labels.iter().filter(|(_, optional)| *optional).count();
			// Each overload's labels, leaving out the optional ones its mask clears.
			let overloads: Vec<Vec<String>> = (0..1usize << optional)
				.map(|mask| {
					let mut bit = 0;
					(labels.iter())
						.filter(|(_, optional)| {
							bit += usize::from(*optional);
							!*optional || mask & (1 << (bit - 1)) != 0
						})
						.map(|(label, _)| label.clone())
						.collect()
				})
				.collect();
			rust.push(name);
			spelled.push(full(is_static, &member, labels.into_iter().map(|(label, _)| label)));
			forms.push((is_static, overloads));
		}
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let fulls = |k: usize, name: &str| -> Vec<String> {
			let (is_static, overloads) = &forms[k];
			let name = unfull(name);
			(overloads.iter())
				.map(|labels| full(*is_static, &name, labels.iter().cloned()))
				.collect()
		};
		let clash = |k: usize, a: &str, j: usize, b: &str| {
			let theirs = fulls(j, b);
			fulls(k, a).iter().any(|full| theirs.contains(full))
		};
		let taken = |k: usize, name: &str| fulls(k, name).iter().any(|full| taken(full));
		(abi::named_apart(&rust, spelled, own, taken, abi::underscored, clash).iter())
			.map(|full| kw(&unfull(full)))
			.collect()
	}

	/// The declaration `function` makes as a member of `owner` (whose IR type is `owner_ty`)
	/// if it has one, exported as `export`, before it keeps apart from another: the Rust name
	/// it spells, its Swift name, whether it is static, and whether it is a property, whose
	/// name is a constant's in upper case.
	fn declared(
		&self,
		function: &Function,
		owner: Option<&Ty>,
		owner_ty: Option<&Type>,
		export: &abi::Export,
	) -> (String, String, bool, bool) {
		let abi = self.abi;
		let own = abi::owner_method_name(owner, &export.named);
		let reserved: &[&str] = match owner_ty {
			Some(Type::Object(_)) => &["handle", "init", "deinit"],
			Some(_) => &["init"],
			None => &[],
		};
		// Named as Rust's path is, whatever C's clashes rename.
		let rust = own.unwrap_or_else(|| self.bare(&export.named)).to_string();
		let member = member(&rust, reserved);
		let receiver = function.receiver.filter(|_| owner.is_some());
		// A struct's method that consumes or writes back its value is `consuming` or `mutating`.
		let unique = owner_ty.is_some_and(|ty| self.unique(ty));
		let value = matches!(export.call.params.first(), Some((_, Ty::InOut(_))));
		let mutates = match receiver {
			Some(Receiver::Owned) => unique,
			Some(Receiver::Mut) => unique || value,
			_ => false,
		};
		let everywhere = abi.api.on_all_static_targets(function.on);
		let throws = function.future || function.err.is_some() || export.call.status().is_some() || !everywhere;
		// A field read stays a property though a check of its handle may fail, which throws
		// from its getter, unless Swift cannot copy its value, whose getter cannot throw.
		let getter = throws && !function.future && function.err.is_none() && everywhere && !self.unique(&function.ok);
		let var = match (function.access, receiver) {
			(Access::Field { set: false, .. }, Some(_)) => {
				function.params.is_empty() && (!throws || getter) && !mutates
			}
			(Access::Const, None) => function.params.is_empty() && !throws,
			_ => false,
		};
		let member = match (var, function.access) {
			(true, Access::Const) => member.trim_matches('`').to_uppercase(),
			_ => member,
		};
		(rust, member, receiver.is_none() && owner.is_some(), var)
	}

	/// `function`'s Swift forms and their member names, members of `owner` (whose IR type
	/// is `owner_ty`) if it has one, named `name` apart from the members `taken` names: an
	/// overload for each choice of passing or leaving out each `Option<&T>` of a struct, since
	/// an optional holds a struct only by consuming it.
	fn function(
		&mut self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		name: &str,
		taken: &[String],
	) -> Vec<(String, String)> {
		let optional: Vec<usize> = (function.params.iter().enumerate())
			.filter(|(_, p)| self.lent_option(&p.ty))
			.map(|(k, _)| k)
			.collect();
		assert!(
			optional.len() <= MAX_OPTIONAL,
			"the driver refuses past the bound first"
		);
		(0..1usize << optional.len())
			.map(|mask| {
				let left: BTreeSet<usize> = (optional.iter().enumerate())
					.filter(|(bit, _)| mask & (1 << bit) == 0)
					.map(|(_, k)| *k)
					.collect();
				self.overload(function, (owner, owner_ty), (name, taken), &left)
			})
			.collect()
	}

	/// Whether `ty` is an `Option<&T>` of a struct.
	fn lent_option(&self, ty: &Type) -> bool {
		lent_option(&self.structs, ty)
	}

	/// One of `function`'s Swift forms, named `member` apart from the members `taken` names,
	/// leaving out the optional borrowed parameters in `left`, which pass `None`.
	fn overload(
		&mut self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		(member, taken): (&str, &[String]),
		left: &BTreeSet<usize>,
	) -> (String, String) {
		let abi = self.abi;
		let twin = abi.twin(function, owner);
		let original;
		let export = match &twin {
			Some(t) => &t.export,
			None => {
				original = abi.export(function, owner);
				&original
			}
		};
		let checked = |n: usize| twin.as_ref().and_then(|t| t.params[n].as_ref());
		let c_name = export.call.name.clone();
		// The member's Swift name, which errors name the call by, is final only once its
		// parameters' labels are: a placeholder until then.
		let host = HOST;
		let (_, _, is_static, var) = self.declared(function, owner, owner_ty, export);
		let mut member = member.to_string();
		// The type parameter the outputs of its input futures share, named apart from every
		// exported type, which it would shadow.
		self.payload = "T".to_string();
		while self.classes.values().any(|c| *c == self.payload) {
			self.payload.push('_');
		}
		let generics = match function.params.iter().any(|p| p.ty == Type::PayloadFuture(true)) {
			true => format!("<{}: Sendable>", self.payload),
			false => String::new(),
		};

		let receiver = function.receiver.filter(|_| owner.is_some());
		let object = matches!(owner, Some(Ty::Handle { .. })) && receiver.is_some();
		let backs: Vec<_> = function
			.slots()
			.zip(twin.iter().flat_map(|t| &t.returns))
			.map(|((_, lenders, _), back)| {
				back.as_ref().map(|back| refs::Returned {
					back,
					owns_receiver: !object && lenders.contains(&ir::Arg::Receiver),
				})
			})
			.collect();
		let backs = backs.as_slice();
		// A struct's method takes `self` as Rust does: by value, it consumes it, and Swift
		// then frees the handle Rust moved the value out of.
		let unique = owner_ty.is_some_and(|ty| self.unique(ty));
		// A value's `&mut self` is too, as Rust writes back the value it changed.
		let value = matches!(export.call.params.first(), Some((_, Ty::InOut(_))));
		let mutation = match receiver {
			Some(Receiver::Owned) if unique => "consuming ",
			Some(Receiver::Mut) if unique || value || twin.as_ref().is_some_and(|t| t.receiver.is_some()) => {
				"mutating "
			}
			_ => "",
		};
		// A call taking a handle throws, as a check of it may fail, as do a future and a `Result`.
		let status = export.call.status().is_some();
		let everywhere = abi.api.on_all_static_targets(function.on);
		let throws = function.future || function.err.is_some() || status || !everywhere;
		let (check_on, check_status) = match function.future {
			true => ("Native.onAsync", "Native.statusAsync"),
			false => ("Native.on", "Native.status"),
		};
		// A future's error throws from the call that starts it, as from its polls.
		// So does a payload handed back, which may rethrow what its input threw.
		let tr = match function.err.is_some() || status || function.ok == Type::Payload {
			true => "try ",
			false => "",
		};
		// A class's handle closed throws where the call can.
		let what = match status {
			true => format!("\"{host}\", "),
			false => String::new(),
		};
		let mut prelude = Vec::new();
		if !object {
			prelude.push("Native.check()".to_string());
		}
		if !everywhere {
			prelude.push(format!(
				"try {check_on}({}, \"{host}\")",
				function.on.0 & abi.api.all().0
			));
		}
		let mut arena = false;
		let mut args: Vec<Arg> = Vec::new();
		// What a value's `&mut self` takes back from what Rust wrote.
		let mut writes_self = None;
		let mut take_self = None;
		let mut c_params = export.call.params.iter();
		if let Some(receiver) = receiver {
			let (_, c) = c_params.next().expect("a method has its receiver");
			let ty = owner_ty.expect("a method has its type").clone();
			let mut arg = Arg::default();
			match c {
				Ty::Ref(_) if !object => {
					let stem = abi.value_stem(&ty);
					let mutable = receiver == Receiver::Mut;
					let suffix = if mutable { "mut" } else { "ref" };
					let shared = if mutable { ".shared" } else { "" };
					if self.arena(&ty) {
						arena = true;
						prelude.push("a_.mode = .element".into());
					}
					let lowered = self.lower(&ty, "self");
					if abi.copy_handles(&ty) {
						prelude.push("var c_copy_: Swift.Int32 = 0".into());
						prelude.push(format!("let c_self_ = {stem}_copy_{suffix}({lowered}, &c_copy_)"));
						prelude.push(format!("try {check_status}(c_copy_, \"{host}\")"));
					} else {
						prelude.push(format!("let c_self_ = {stem}_as_{suffix}({lowered})"));
					}
					// A returned borrow needs the converted value even after Swift drops self.
					let free = format!("{stem}_ref_free(c_self_{shared})");
					if backs.iter().flatten().any(|slot| slot.owns_receiver) {
						assert!(!mutable);
						prelude.push(format!("let c_owner_ = Native.Loan {{ {free} }}"));
					} else {
						prelude.push(format!("defer {{ {free} }}"));
					}
					arg.exprs.push("c_self_".into());
					if mutable {
						let lifted = self.lift(&ty, "c_changed_");
						take_self = Some(format!(
							"let c_changed_ = {stem}_ref_take(c_self_, &c_status_)\ntry Native.status(c_status_, \"{host}\")\nself = {lifted}"
						));
					}
				}
				Ty::Ref(_) => {
					let tag = self.sw(&ty);
					let suffix = if receiver == Receiver::Mut { "Mut" } else { "" };
					arg.open = Some((
						format!("try self.checked{tag}{suffix}(\"{host}\") {{ h_ in"),
						"}".into(),
					));
					arg.exprs.push("h_".into());
				}
				Ty::Handle { .. } if unique => arg.exprs.push("self.handle".to_string()),
				Ty::Handle { .. } => {
					arg.open = Some((format!("{tr}self.handle.with({what}{{ h_ in"), "})".to_string()));
					arg.exprs.push("h_".to_string());
					let copy = matches!(ty, Type::Object(i) if abi.api.objects[i].copy);
					if receiver == Receiver::Owned && !copy {
						arg.after.push("self.handle.close()".to_string());
					}
				}
				_ => {
					arena |= self.arena(&ty);
					let t = match self.throwing(&ty) {
						true => "try ",
						false => "",
					};
					prelude.push(format!("var c_self_ = {t}self._lower({})", self.arena_arg(&ty)));
					if value {
						writes_self = Some(self.lift(&ty, "c_self_"));
					}
					arg.exprs.push("&c_self_".to_string());
				}
			}
			args.push(arg);
		}
		let mut params = Vec::new();
		let names = locals(&function.params);
		for (k, (param, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c) = c_params.next().expect("each parameter has its C one");
			if let Type::Closure(closure_) = &param.ty {
				c_params.next().expect("a closure has its data");
				if closure_.kept {
					c_params.next().expect("a kept closure has its free");
				}
			}
			if left.contains(&k) {
				args.push(Arg {
					exprs: vec!["nil".to_string()],
					..Arg::default()
				});
				continue;
			}
			if let Type::Option(lent) = &param.ty
				&& self.lent_option(&param.ty)
			{
				// Labelled, as a defaulted argument is, so that overloads leaving out
				// different ones differ in name.
				let key = format!("{} / label {}", rust2_c::keys::function_key(function), param.name);
				self.locked.insert(key, unquote(name));
				params.push(format!("{name}: borrowing {}", self.sw(lent)));
				args.push(Arg {
					exprs: vec![format!("{name}.handle")],
					..Arg::default()
				});
				continue;
			}
			if let Some(lent) = checked(k) {
				let Type::Ref(m, _) = &param.ty else { unreachable!() };
				let (decl, arg) = self.checked_arg(lent, c, name, k, *m);
				params.push(format!("_ {name}: {decl}"));
				args.push(arg);
				continue;
			}
			// A value Rust writes back is `inout`, as is an object it borrows mutably.
			let ownership = match (param.ty.written(), &param.ty) {
				(true, _) => "inout ",
				// Rust keeps the waker past the call.
				(false, Type::Waker | Type::Future | Type::PayloadFuture(_) | Type::ValueFuture(_)) => "@escaping ",
				(false, Type::Closure(closure_)) if closure_.kept => "@escaping ",
				// Rust reads and seeks the reader in place.
				(false, Type::Ref(_, inner)) if **inner == Type::Reader => "inout ",
				(false, ty) if self.spanned(unoption(ty)).is_some() => "borrowing ",
				(false, _) => self.ownership(&param.ty),
			};
			if let Type::ValueFuture(output) = &param.ty
				&& let Some(err) = &output.err
			{
				self.thrown(err);
			}
			let ty = match c {
				Ty::StaticStr => "StaticStr".to_string(),
				Ty::StaticBytes => "StaticBytes".to_string(),
				_ => self.param(&param.ty),
			};
			params.push(format!("_ {name}: {ownership}{ty}"));
			let (arg, needs) = self.arg(&param.ty, c, name, k, tr, &what);
			arena |= needs;
			args.push(arg);
		}
		let outs: Vec<(String, Ty)> = c_params.filter(|(_, ty)| !abi::is_status(ty)).cloned().collect();
		// What runs once the call returns, gated on its checks passing when it can fail one:
		// a failed check, or an argument whose lowering throws, leaves every argument as it
		// was, as Rust ran nothing.
		let ran = status
			&& (writes_self.is_some()
				|| function
					.params
					.iter()
					.enumerate()
					.any(|(k, p)| checked(k).is_none() && p.ty.written())
				|| args.iter().any(|a| !a.after.is_empty()));
		if ran {
			prelude.push("var c_ran_ = false".to_string());
		}
		let gate = |stmts: &str| match ran {
			true => format!("defer {{ if c_ran_ {{ {stmts} }} }}"),
			false => format!("defer {{ {stmts} }}"),
		};
		if let Some(lifted) = &writes_self {
			prelude.push(gate(&format!("self = {lifted}")));
		}
		// Each value passed for `&mut` takes what Rust wrote back, once the call's own
		// access to it ends, on every path the call ran, a throw included.
		let mut written = Vec::new();
		for (k, (param, name)) in function.params.iter().zip(&names).enumerate() {
			if !param.ty.written() || checked(k).is_some() {
				continue;
			}
			let out = Abi::written(function, &abi::escape(&param.name));
			let (_, ty) = outs
				.iter()
				.find(|(n, _)| *n == out)
				.expect("a written parameter has its out");
			prelude.push(self.out_decl(&out, ty));
			let lifted = self.lift(param.ty.base(), &format!("c_{out}_"));
			prelude.push(gate(&format!("{name} = {lifted}")));
			written.push(out);
		}
		if arena {
			prelude.insert(
				1.min(prelude.len()),
				format!("let a_ = Native.Arena(\"{host}\")\ndefer {{ a_.finish() }}"),
			);
			// Past the receiver, which Rust only reads, Rust takes each value passed.
			prelude.push("a_.mode = .argument".to_string());
		}
		let after: Vec<String> = args.iter().flat_map(|a| a.after.clone()).collect();
		if !after.is_empty() {
			prelude.push(gate(&after.join("; ")));
		}
		// A lowering that throws runs before any box or buffer is given, which the call
		// alone would take: a throw between them would leak it.
		if args.iter().any(|a| a.gives || a.takes) {
			for (k, arg) in args.iter_mut().enumerate().filter(|(_, a)| a.throws) {
				prelude.push(format!("let c_arg{k}_ = {}", arg.exprs[0]));
				arg.exprs[0] = format!("c_arg{k}_");
			}
		}
		let exprs: Vec<String> = args.iter().flat_map(|a| a.exprs.clone()).collect();

		// A tuple of one returned whole is its element, written through its one out pointer.
		let ok = match &function.ok {
			Type::Tuple(elements) if elements.len() == 1 => strip_nested_refs(&elements[0]),
			ok => strip_nested_refs(ok),
		};
		let err = function.err.as_ref().map(strip_nested_refs);
		let err_back = err.as_ref().and_then(|_| backs.last()).and_then(Option::as_ref);
		let thrown = err.as_ref().filter(|_| err_back.is_none()).map(|e| self.thrown(e));

		let mut inner = Vec::new();
		// A failed check writes its status, which throws once the call returns.
		let (status_arg, check) = match status {
			true => {
				inner.push("var c_status_: Swift.Int32 = 0".to_string());
				let mut check = format!("try {check_status}(c_status_, \"{host}\")");
				if ran {
					check.push_str("\nc_ran_ = true");
				}
				if let Some(take) = take_self {
					assert!(!function.future, "a future cannot write back before it completes");
					let _ = write!(check, "\n{take}");
				}
				(vec!["&c_status_".to_string()], Some(check))
			}
			false => (Vec::new(), None),
		};
		let tail;
		// The call that makes the future unpolled, as `f_`, its status checked: what an eager
		// call starts with, and, freed, what a cancelled task runs instead of the start, as
		// Rust drops a future it never awaits.
		// The arena frees what it gave Rust unless the call reached C, which then owns it.
		let reached = |call: String| match arena {
			true => format!("a_.ran({call})"),
			false => call,
		};
		// A future that is not `Send` made from none is made on a home, where it stays, so
		// a poll from any thread of the task's executor runs there.
		let make = export.homed_call().map_or_else(|| c_name.clone(), |homed| homed.name);
		let call = reached(format!(
			"{make}({})",
			exprs.iter().chain(&status_arg).cloned().collect::<Vec<_>>().join(", ")
		));
		let made = check
			.as_ref()
			.map(|check| format!("var c_status_: Swift.Int32 = 0\nlet f_ = {call}\n{check}"));
		let mut cancelled = None;
		if let Some(abi::Future { start, poll, free, .. }) = &export.future {
			cancelled = Some(match &made {
				Some(made) => format!("{made}\n{}(f_)", free.name),
				None => format!("{}({call})", free.name),
			});
			// A poll that can fail, of a future that is not `Send`, throws.
			let poll_status = poll.status().is_some();
			let poll_outs: Vec<(String, Ty)> = poll.params[2..poll.params.len() - usize::from(poll_status)].to_vec();
			let decls: Vec<String> = poll_outs.iter().map(|(n, ty)| self.out_decl(n, ty)).collect();
			let ptrs: Vec<String> = poll_outs.iter().map(|(n, _)| format!("&c_{n}_")).collect();
			let ready = match ok {
				Type::Unit => "()".to_string(),
				_ => self.lift_outs(&function.ok, &ok),
			};
			// `.some` explicitly, since a `nil` output would read as the poll's pending.
			let mut cases = vec![format!("case STD_POLL_READY: return .some({ready})")];
			if let (Some(err), Some(thrown)) = (&err, &thrown) {
				let thrown = self.throw_err(err, thrown);
				cases.push(format!("case STD_POLL_ERROR: throw {thrown}"));
			}
			cases.push("default: return nil".to_string());
			let cases = cases.join("\n");
			inner.extend(decls.iter().cloned());
			let start_args: Vec<String> = (exprs.iter().cloned())
				.chain(ptrs.iter().cloned())
				.chain(["&f_".to_string()])
				.chain(status_arg.iter().cloned())
				.collect();
			let start = export
				.homed_start()
				.map_or_else(|| start.name.clone(), |homed| homed.name);
			let started = reached(format!("{start}({})", start_args.join(", ")));
			match &check {
				Some(check) => {
					inner.push(format!("let c_poll_ = {started}"));
					inner.push(check.clone());
					inner.push(format!("switch c_poll_ {{\n{cases}\n}}"));
				}
				None => inner.push(format!("switch {started} {{\n{cases}\n}}")),
			}
			let mut body = decls;
			let mut call_args: Vec<String> = ["f_".to_string(), "w_".to_string()].into_iter().chain(ptrs).collect();
			match poll_status {
				true => {
					body.push("var c_ps_: Swift.Int32 = 0".to_string());
					call_args.push("&c_ps_".to_string());
					body.push(format!("let c_poll_ = {}({})", poll.name, call_args.join(", ")));
					body.push(format!("try {check_status}(c_ps_, \"{host}\")"));
					body.push(format!("switch c_poll_ {{\n{cases}\n}}"));
				}
				false => body.push(format!(
					"switch {}({}) {{\n{cases}\n}}",
					poll.name,
					call_args.join(", ")
				)),
			}
			tail = Some(format!(
				"return try await Native.run(f_, {}) {{ f_, w_ in\n{}\n}}",
				free.name,
				indent(&body.join("\n"))
			));
		} else {
			tail = None;
			for (n, ty) in outs.iter().filter(|(n, _)| !written.contains(n)) {
				inner.push(self.out_decl(n, ty));
			}
			let mut call_args = exprs.clone();
			call_args.extend(outs.iter().map(|(n, _)| format!("&c_{n}_")));
			call_args.extend(status_arg);
			let call = reached(format!("{c_name}({})", call_args.join(", ")));
			match (&err, &ok) {
				(Some(err), ok) => {
					let ready = match ok {
						Type::Unit => "return".to_string(),
						_ => format!("return {}", self.checked_output(&function.ok, ok, backs, true)),
					};
					match &check {
						Some(check) => {
							inner.push(format!("let c_ok_ = {call}"));
							inner.push(check.clone());
							inner.push(format!("if c_ok_ {{\n\t{ready}\n}}"));
						}
						None => inner.push(format!("if {call} {{\n\t{ready}\n}}")),
					}
					let thrown = if let Some(back) = err_back {
						format!("BorrowError(value: {})", self.back(back, Some("c_err_")))
					} else {
						self.throw_err(err, thrown.as_ref().expect("an error throws"))
					};
					inner.push(format!("throw {thrown}"));
				}
				(None, Type::Unit) => {
					inner.push(call);
					inner.extend(check);
				}
				// A value C returns beside what Rust wrote back is its return, as with none.
				(None, ok) if outs.iter().any(|(n, _)| !written.contains(n)) => {
					inner.push(call);
					inner.extend(check);
					inner.push(format!("return {}", self.checked_output(&function.ok, ok, backs, true)));
				}
				(None, ok) => {
					inner.push(format!("let c_ret_ = {call}"));
					inner.extend(check);
					let lifted = match backs.first().and_then(Option::as_ref) {
						Some(back) => self.back(back, Some("c_ret_")),
						None => self.lift(ok, "c_ret_"),
					};
					inner.push(format!("return {lifted}"));
				}
			}
		}
		// Wrap the call in each argument's closure, innermost last, each opened with `try`
		// only where the call throws. A buffer Rust takes opens innermost, so nothing throws
		// between its take and the call.
		let wrap = |inner: String, throws: bool| {
			let mut code = inner;
			let (takes, rest): (Vec<&Arg>, Vec<&Arg>) = args.iter().partition(|a| a.takes);
			for arg in takes.into_iter().rev().chain(rest.into_iter().rev()) {
				if let Some((open, close)) = &arg.open {
					// An opener may hold several `try`s, as a lent closure's two do.
					let open = match throws {
						true => open.clone(),
						false => open.replace("try ", ""),
					};
					let lines = code.lines().count();
					// A closure of one line returns its value; of more, its own `return` does.
					let body = match lines > 1 || code.starts_with("return ") || code.starts_with("throw ") {
						true => code.clone(),
						false => format!("return {code}"),
					};
					code = format!("return {open}\n{}\n{close}", indent(&body));
				}
			}
			code
		};
		let code = wrap(inner.join("\n"), true);
		let mut body = prelude;
		match tail {
			// An eager call runs Rust, and any callback it makes, before its future exists,
			// and a callback may cancel the task: so it is made, then `Native.made` checks the
			// task before its first poll, never started.
			Some(tail) if function.eager => {
				match &made {
					// Made by a call of several lines, which binds `f_` itself unwrapped.
					Some(made) => {
						let wrapped = wrap(format!("{made}\nreturn f_"), true);
						match wrapped.strip_prefix("return ") {
							Some(wrapped) => body.push(format!("let f_ = {wrapped}")),
							None => body.push(made.clone()),
						}
					}
					None => {
						let made = wrap(call.clone(), false);
						body.push(format!("let f_ = {}", made.strip_prefix("return ").unwrap_or(&made)));
					}
				}
				body.push(tail.replacen("Native.run(", "Native.made(", 1));
			}
			Some(tail) => {
				let made = wrap(cancelled.expect("a future has its cancel"), status);
				let made = made.strip_prefix("return ").unwrap_or(&made);
				body.push(format!(
					"// A task cancelled already takes nothing, even what is ready.\nif Task.isCancelled {{\n{}\n\tthrow CancellationError()\n}}",
					indent(made)
				));
				// The call and its first poll in one: the output if ready, else the future.
				let output = match ok {
					Type::Unit => "Void".to_string(),
					_ => self.sw(&ok),
				};
				// A payload handed back may rethrow what its input threw.
				let tr = match err.is_some() || status || ok == Type::Payload {
					true => "try ",
					false => "",
				};
				let code = match code.lines().count() > 1 || code.starts_with("return ") {
					true => code,
					false => format!("return {code}"),
				};
				body.push("var f_: OpaquePointer? = nil".to_string());
				body.push(format!(
					"if let r_ = {tr}Native.start(({output}).self, {{\n{}\n}}) {{\n\treturn r_\n}}",
					indent(&code)
				));
				body.push(tail);
			}
			None => body.push(code),
		}

		let mut text = doc::sections(&function.docs).body;
		for k in left {
			text.push_str(&format!("\n\nWithout `{}`, as Rust's `None`.", unquote(&names[*k])));
		}
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Closure(closure_) = &param.ty {
				let lent = &closure_.params;
				text.push_str(&match closure_.kept {
					true => format!(
						"\n\nRust keeps `{}` past the call, calls it from any thread, one call at a time, and releases it once it drops it.",
						unquote(name)
					),
					false => format!(
						"\n\nRust calls `{}` only during the call, from any thread.",
						unquote(name)
					),
				});
				if lent.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{}`: keep none past it.",
						unquote(name)
					));
				}
			}
			if param.ty == Type::PayloadFuture(true) {
				text.push_str(&format!(
					"\n\nWhere Rust hands back what `{}` produced, the call returns its value, or throws what it threw.",
					unquote(name)
				));
			}
			if let Type::ValueFuture(output) = &param.ty {
				let what = match output.err {
					Some(_) => "its value, or the error it threw,",
					None => "its value",
				};
				text.push_str(&format!(
					"\n\nRust runs `{}` in a task of its own once it first polls it, and cancels that task if it drops it first; {what} crosses as a parameter taken by value does.",
					unquote(name)
				));
			}
		}
		if function.future {
			text.push_str("\n\nA cancelled task cancels it in Rust, losing nothing, and throws `CancellationError`.");
		}
		let mut body = body.join("\n");
		let error = err.as_ref().map(|err| match err_back {
			Some(back) => format!("BorrowError<{}>", self.back(back, None)),
			None => self.thrown_type(err),
		});
		let effects = if function.future {
			" async throws".to_string()
		} else if let Some(error) = &error {
			if status || !everywhere {
				body = format!(
					"do {{\n{}\n}} catch let check as CheckError {{\n\tthrow .check(check)\n}} catch {{\n\tthrow .err(error as! {error})\n}}",
					indent(&body)
				);
				format!(" throws(CallError<{error}>)")
			} else {
				if args.iter().any(|a| a.open.is_some()) {
					body = narrow_body(&body, error);
				}
				format!(" throws({error})")
			}
		} else if throws {
			if args.iter().any(|a| a.open.is_some() || a.throws)
				|| (receiver.is_some() && owner_ty.is_some_and(|ty| self.throwing(ty)))
			{
				body = checked_body(&body);
			}
			" throws(CheckError)".to_string()
		} else {
			String::new()
		};
		let ret = match ok {
			Type::Unit => String::new(),
			_ => format!(" -> {}", self.checked_output(&function.ok, &ok, backs, false)),
		};
		let stat = match is_static {
			true => "static ",
			false => "",
		};
		let labels: Vec<String> = match var {
			true => Vec::new(),
			false => (params.iter())
				.map(|p| unquote(p.split([' ', ':']).next().expect("a parameter has its label")))
				.collect(),
		};
		// A member its type declares already, as a field of its name, takes a trailing `_`.
		match owner {
			None => member = self.claim(&member, &labels, format!("fn `{}`", function.path.join("::"))),
			Some(_) => {
				while taken.contains(&full(is_static, &member, labels.iter().cloned())) {
					member = format!("{}_", unquote(&member));
				}
			}
		}
		let host = match owner_ty {
			Some(ty) => format!("{}.{}", self.sw(ty), unquote(&member)),
			None => unquote(&member),
		};
		let body = body.replace(HOST, &host);
		if status && abi::holds(function) {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}
		let omitted = left.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
		self.locked.insert(
			format!("{} / omitted {omitted}", rust2_c::keys::function_key(function)),
			member.clone(),
		);

		// A future runs on its caller's executor, as Swift 6.2's `nonisolated(nonsending)`
		// says, so a call ready at its first poll never hops off an actor and back.
		let isolation = match function.future {
			true => "nonisolated(nonsending) ",
			false => "",
		};
		let head = match var {
			true => format!("public {stat}var {member}{}", ret.replacen(" -> ", ": ", 1)),
			false => format!(
				"{isolation}public {stat}{mutation}func {member}{generics}({}){effects}{ret}",
				params.join(", ")
			),
		};
		let body = match var && throws {
			true => format!("get throws(CheckError) {{\n{}\n}}", indent(&body)),
			false => body,
		};
		self.docc.insert(
			rust2_c::keys::function_key(function),
			match var {
				true => unquote(&member),
				false => docc_call(&member, labels.iter().map(String::as_str)),
			},
		);
		let text = Self::function_docs(function, text, error, !function.future && (status || !everywhere));
		let code = format!(
			"{}{head} {{\n{}\n}}\n",
			docs(&text, function.deprecated.as_deref(), ""),
			indent(&body)
		);
		(code, full(is_static, &member, labels))
	}

	/// The declaration of the local the call writes the out value `name` of C type `ty` to.
	fn out_decl(&self, name: &str, ty: &Ty) -> String {
		let Ty::Out(inner) = ty else {
			unreachable!("an out parameter is a pointer")
		};
		format!("var c_{name}_: {} = {}", self.c_sw(inner), self.zero(inner))
	}

	/// The Swift value of a call's outs, which return `ok`, or each element of a tuple.
	fn lift_outs(&mut self, declared: &Type, ok: &Type) -> String {
		match declared {
			Type::Tuple(elements) if elements.len() == 1 => self.lift(ok, "c_out0_"),
			Type::Tuple(elements) => {
				let lifted: Vec<String> = (elements.iter().enumerate())
					.map(|(n, e)| self.lift(&strip_nested_refs(e), &format!("c_out{n}_")))
					.collect();
				match self.unique(ok) {
					true => format!("{}({})", self.sw(ok), lifted.join(", ")),
					false => format!("({})", lifted.join(", ")),
				}
			}
			_ => self.lift(ok, "c_out_"),
		}
	}

	/// `text`, a function's docs without its sections, then its `# Errors` as what it throws,
	/// and its `# Panics` as when it aborts.
	fn function_docs(function: &Function, text: String, thrown: Option<String>, checked: bool) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		if let Some(panics) = &sections.panics {
			let _ = write!(text, "\n\n# Aborts\n\n{panics}");
		}
		match (&sections.errors, thrown) {
			(Some(errors), Some(thrown)) => {
				let error = if checked {
					format!("`CallError<{thrown}>.err`")
				} else {
					format!("``{thrown}``")
				};
				let _ = write!(text, "\n\n- Throws: {error}: {errors}");
			}
			(Some(errors), None) => {
				let _ = write!(text, "\n\n# Errors\n\n{errors}");
			}
			(None, _) => {}
		}
		text.trim().to_string()
	}

	/// The DocC symbol link for `target`, if Swift has it.
	fn link(&self, target: doc::Target<'_>) -> Option<String> {
		let abi = self.abi;
		let owner = |owner: doc::Owner| self.class(&abi.owner_c_name(owner));
		let path = match target {
			doc::Target::Record(i) => owner(doc::Owner::Record(i)),
			doc::Target::Enum(i) => owner(doc::Owner::Enum(i)),
			doc::Target::Object(i) => owner(doc::Owner::Object(i)),
			doc::Target::Callback(i) => owner(doc::Owner::Callback(i)),
			doc::Target::Variant(i, v) => format!(
				"{}/{}",
				owner(doc::Owner::Enum(i)),
				unquote(&case_names(&abi.api.enums[i]).swap_remove(v))
			),
			doc::Target::Field(i, n) => format!(
				"{}/{}",
				owner(doc::Owner::Record(i)),
				unquote(&field_names(&abi.api.records[i].fields, RECORD).swap_remove(n))
			),
			doc::Target::Constant(c) => self.locked.get(&format!("const {}", c.path.join("::")))?.clone(),
			doc::Target::Function(of, f) => {
				let member = self.docc.get(&rust2_c::keys::function_key(f))?;
				match of {
					Some(of) => format!("{}/{member}", owner(of)),
					None => member.clone(),
				}
			}
		};
		Some(format!("``{path}``"))
	}

	/// The Swift type a function throws for the error `err`, which [`Self::thrown`] named.
	fn thrown_type(&self, err: &Type) -> String {
		match err.base() {
			Type::Unit => "UnitError".to_string(),
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => self.sw(err),
			_ => {
				let (key, sw) = (self.abi.key(err), self.sw(err));
				let named = (self.thrown.iter()).find(|(_, seen)| self.abi.key(seen) == key && self.sw(seen) == sw);
				named.expect("a thrown error is named before its type").0.clone()
			}
		}
	}

	/// The C future `c_future` of the Swift async function `e` of `output`: run by
	/// `Native.slotted`, whose ready poll sets the value it returned, or the error it threw,
	/// through the setter Rust exports, as a call passes a parameter taken by value. A check
	/// that fails there aborts, as nothing awaits the poll to throw to.
	fn value_future(&mut self, output: &FutureOutput, c_future: &str, e: &str) -> String {
		let abi = self.abi;
		let set = abi.slot_set(output);
		let mut cases = Vec::new();
		let (body, value) = match (&output.err, abi.slot_fail(output)) {
			(Some(err), Some(fail)) => {
				let thrown = self.thrown(err);
				let thrown_ty = self.thrown_type(err);
				let error = match thrown {
					// The setter of `()` reads no value.
					Thrown::Itself | Thrown::Unit => "e_".to_string(),
					Thrown::Wrapped(_) => "e_.error".to_string(),
				};
				cases.push(("o_", self.setter(&set, &output.ok, "o_")));
				cases.push(("e_", self.setter(&fail, err, &error)));
				let ok = self.sw(&output.ok);
				(
					format!(
						"{{ () async -> Swift.Result<{ok}, {thrown_ty}> in\n\tdo throws({thrown_ty}) {{ return .success(try await {e}()) }} catch {{ return .failure(error) }}\n}}"
					),
					format!(
						"switch consume v_ {{\ncase .success{}:\n{}\ncase .failure(let e_):\n{}\n}}",
						match output.ok {
							Type::Unit => "",
							_ => "(let o_)",
						},
						indent(&cases[0].1),
						indent(&cases[1].1)
					),
				)
			}
			_ => (e.to_string(), self.setter(&set, &output.ok, "v_")),
		};
		format!(
			"{c_future}(poll: {{ Native.pollSlot($0, $1, $2) }}, free: {{ Native.freeSlot($0) }}, data: Native.slotted({body}) {{ s_, v_ in\n{}\n}})",
			indent(&value)
		)
	}

	/// The statements of a setter's closure, which calls `sig` with the slot `s_` and the
	/// value `e` of `ty`, lowered as a call passes a parameter taken by value.
	fn setter(&mut self, sig: &abi::Sig, ty: &Type, e: &str) -> String {
		let c_name = &sig.name;
		let mut lines = Vec::new();
		let mut exprs = vec!["s_".to_string()];
		let mut call_close = String::new();
		let mut arena = false;
		if let Some((_, c)) = sig.params.get(1).filter(|_| *ty != Type::Unit) {
			// A closed handle traps, as does a lowering that throws, through `slotted`.
			let (arg, needs) = self.arg(ty, c, e, 0, "", "");
			arena = needs;
			if !arg.after.is_empty() {
				lines.push(format!("defer {{ {} }}", arg.after.join("; ")));
			}
			if let Some((open, close)) = arg.open {
				// An open rethrows what its body throws.
				match arg.exprs.iter().any(|e| e.contains("try ")) {
					true => lines.push(format!("try {open}")),
					false => lines.push(open),
				}
				call_close = close;
			}
			exprs.extend(arg.exprs);
		}
		// A failed check aborts, naming the setter.
		if sig.status().is_some() {
			exprs.push("nil".to_string());
		}
		let call = format!("{c_name}({})", exprs.join(", "));
		let call = match arena {
			true => format!("a_.ran({call})"),
			false => call,
		};
		lines.push(call);
		if !call_close.is_empty() {
			lines.push(call_close);
		}
		if arena {
			lines.insert(
				0,
				format!("let a_ = Native.Arena(\"{c_name}\")\ndefer {{ a_.finish() }}\na_.mode = .argument"),
			);
		}
		lines.join("\n")
	}

	/// The error a call throws for its error `err`, which C wrote to `c_err_` unless `()`.
	fn throw_err(&mut self, err: &Type, thrown: &Thrown) -> String {
		match thrown {
			Thrown::Unit => "UnitError()".to_string(),
			thrown => thrown_value(thrown, &self.lift(err, "c_err_")),
		}
	}

	/// How an error of type `err` is thrown: as itself if an exported type, which then
	/// conforms to `Swift.Error`, the runtime's `UnitError` for `()`, or else in a struct of
	/// its own.
	fn thrown(&mut self, err: &Type) -> Thrown {
		match err.base() {
			Type::Unit => Thrown::Unit,
			Type::Record(_) | Type::Enum(_) | Type::Object(_) => {
				self.conforms.insert(self.sw(err));
				if self.sendable(err.base()).is_empty() {
					self.unsent_errors.insert(self.sw(err));
				}
				Thrown::Itself
			}
			_ => {
				// Named by its key, as its C structs are, so two types never share one, but for an
				// array's, which a `Vec`'s key names too.
				let (key, sw) = (self.abi.key(err), self.sw(err));
				let seen = (self.thrown.iter()).find(|(_, seen)| self.abi.key(seen) == key && self.sw(seen) == sw);
				let key = match strip_nested_refs(err) {
					Type::List(Collection::Array(n), inner) => format!("array{n}_{}", self.abi.key(&inner)),
					_ => key,
				};
				let name = match seen {
					Some((name, _)) => name.clone(),
					None => {
						let name = format!("{}Error", pascal(&key));
						let name = self.claim(&name, &[], format!("the error type `{}`", self.sw(err)));
						self.thrown.insert(name.clone(), err.clone());
						name
					}
				};
				self.locked
					.insert(rust2_c::keys::error_key(self.abi, err), name.clone());
				Thrown::Wrapped(name)
			}
		}
	}
}

/// The runtime's buffer and handle closures erase the thrown type. Only the generated
/// body can throw through them, and Rust callbacks return their failures through C.
fn narrow_body(body: &str, error: &str) -> String {
	format!(
		"do throws(any Swift.Error) {{\n{}\n}} catch {{\n\tthrow error as! {error}\n}}",
		indent(body)
	)
}

fn checked_body(body: &str) -> String {
	narrow_body(body, "CheckError")
}

/// How a function throws its error.
enum Thrown {
	Itself,
	Wrapped(String),
	/// The runtime's `UnitError`, for `()`.
	Unit,
}

/// The error value thrown for the lifted error `lifted`.
fn thrown_value(thrown: &Thrown, lifted: &str) -> String {
	match thrown {
		Thrown::Itself => lifted.to_string(),
		Thrown::Wrapped(name) => format!("{name}(error: {lifted})"),
		Thrown::Unit => "UnitError()".to_string(),
	}
}

/// The most `Option<&T>` parameters of a struct a function takes, each doubling its
/// overloads.
const MAX_OPTIONAL: usize = 2;

/// A function or method Swift cannot export.
pub struct Refusal<'a> {
	/// The function or method at its original source span.
	pub function: &'a Function,
	/// `fn` or `method`.
	pub kind: &'static str,
	/// What it uses that Swift cannot export, as the census ranks it.
	pub construct: &'static str,
	/// Why, in full.
	pub why: String,
}

/// Each function or method Swift cannot export, which the driver refuses before any
/// language is generated: one taking more optional borrowed structs than [`MAX_OPTIONAL`],
/// or returning an error that holds one, which `Swift.Error` requires be copyable.
pub fn refusals<'a>(abi: &Abi<'a>) -> Vec<Refusal<'a>> {
	let structs = structs(abi);
	let api = abi.api;
	let methods = (api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods));
	let mut refusals = Vec::new();
	for (kind, function) in (api.functions.iter().map(|f| ("fn", f))).chain(methods.map(|f| ("method", f))) {
		let optional = (function.params.iter())
			.filter(|p| lent_option(&structs, &p.ty))
			.count();
		if optional > MAX_OPTIONAL {
			refusals.push(Refusal {
				function,
				kind,
				construct: "optional borrowed objects past what Swift overloads",
				why: format!(
					"{optional} optional borrowed objects, past the {MAX_OPTIONAL} Swift takes, which overloads each with and without it since its optional holds an object only by consuming it"
				),
			});
		}
		if function.errors().any(|err| unique(&structs, err)) {
			refusals.push(Refusal {
				function,
				kind,
				construct: "error holding an object Swift cannot copy",
				why: "error holding an object Swift cannot copy, as `Swift.Error` requires".into(),
			});
		}
	}
	refusals
}

/// Whether Swift's value of `ty` is noncopyable: it holds one of `structs`.
fn unique(structs: &BTreeSet<usize>, ty: &Type) -> bool {
	match ty {
		Type::Object(i) => structs.contains(i),
		Type::Option(inner) | Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) | Type::List(_, inner) => {
			unique(structs, inner)
		}
		Type::Result(ok, err) => unique(structs, ok) || unique(structs, err),
		Type::Tuple(elements) => elements.iter().any(|e| unique(structs, e)),
		_ => false,
	}
}

/// The Swift list of the value `e` of the list type `ty`: an array's `items`, or `e` itself.
fn items(ty: &Type, e: &str) -> String {
	match ty {
		Type::List(Collection::Array(_), _) => format!("{e}.items"),
		_ => e.to_string(),
	}
}

/// `ty`, or what it holds if an `Option`.
fn unoption(ty: &Type) -> &Type {
	match ty {
		Type::Option(inner) => inner,
		ty => ty,
	}
}

/// Whether `ty` is an `Option<&T>` of one of `structs`.
fn lent_option(structs: &BTreeSet<usize>, ty: &Type) -> bool {
	matches!(ty, Type::Option(inner) if matches!(&**inner, Type::Ref(Mutability::Not, object) if unique(structs, object)))
}

/// The objects Swift holds as noncopyable structs: each but those `Copy`, and those thrown
/// as errors, a call's or a future's it takes, which `Swift.Error` requires be copyable.
pub fn structs(abi: &Abi<'_>) -> BTreeSet<usize> {
	let api = abi.api;
	let methods = (api.records.iter().flat_map(|r| &r.methods))
		.chain(api.enums.iter().flat_map(|e| &e.methods))
		.chain(api.objects.iter().flat_map(|o| &o.methods));
	let thrown: BTreeSet<usize> = (api.functions.iter().chain(methods))
		.flat_map(|f| f.errors())
		.filter_map(|err| match err.base() {
			Type::Object(i) => Some(*i),
			_ => None,
		})
		.collect();
	(0..api.objects.len())
		.filter(|i| !api.objects[*i].copy && !thrown.contains(i))
		.collect()
}

/// The Swift type of an integer.
fn sw_int(int: Int) -> &'static str {
	match int {
		Int::U8 => "Swift.UInt8",
		Int::U16 => "Swift.UInt16",
		Int::U32 => "Swift.UInt32",
		Int::U64 => "Swift.UInt64",
		Int::Usize => "Swift.UInt",
		Int::I8 => "Swift.Int8",
		Int::I16 => "Swift.Int16",
		Int::I32 => "Swift.Int32",
		Int::I64 => "Swift.Int64",
		Int::Isize => "Swift.Int",
	}
}

/// The Swift type Swift imports a C integer as: `size_t` is `Int`.
fn c_int(int: Int) -> &'static str {
	match int {
		Int::Usize => "Swift.Int",
		int => sw_int(int),
	}
}

/// The C integer of the Swift integer `e`.
fn lower_int(int: Int, e: &str) -> String {
	match int {
		Int::Usize => format!("Swift.Int(bitPattern: {e})"),
		_ => e.to_string(),
	}
}

/// The Swift integer of the C integer `e`.
fn lift_int(int: Int, e: &str) -> String {
	match int {
		Int::Usize => format!("Swift.UInt(bitPattern: {e})"),
		_ => e.to_string(),
	}
}

/// The Swift names of parameters, in camel case, kept apart as [`abi::distinct`] keeps
/// them, and quoted if a keyword.
fn locals(params: &[Param]) -> Vec<String> {
	(abi::distinct(params, camel, |_| false).iter())
		.map(|name| kw(name))
		.collect()
}

/// The cases of the enum `e`, one scope's, in camel case as [`abi::named`] keeps them apart,
/// and quoted where a keyword: `init` would name the initializer, and `default`, where `e`
/// has `Default`, its static `default()`.
fn case_names(e: &crate::ir::Enum) -> Vec<String> {
	let rust: Vec<&str> = e.variants.iter().map(|v| v.name.as_str()).collect();
	let spelled = rust.iter().map(|name| camel(&abi::snake(name))).collect();
	let taken = |name: &str| name == "init" || (e.traits.default && name == "default");
	let names = abi::named(
		&rust,
		spelled,
		|rust, name| pascal(name) == rust,
		|_, name| taken(name),
		abi::underscored,
	);
	names.iter().map(|name| kw(name)).collect()
}

/// A record's members its fields keep apart from: the initializer, and the properties
/// `Display` and `Debug` give it, so a record that gains either renames no field.
const RECORD: &[&str] = &["init", "description", "debugDescription"];

/// The Swift names of `fields`, one scope's, in camel case as [`abi::named`] keeps them
/// apart from each other and from `taken`, and quoted where a keyword.
fn field_names(fields: &[crate::ir::Field], taken: &[&str]) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = rust.iter().map(|name| camel(name)).collect();
	let names = abi::named(
		&rust,
		spelled,
		|rust, name| abi::snake(name) == rust,
		|_, name| taken.contains(&name),
		abi::underscored,
	);
	names.iter().map(|name| kw(name)).collect()
}

/// A member's Swift name: in camel case, quoted if a keyword, or with `_` appended if
/// Swift gives every such type a member of that name.
fn member(snake: &str, reserved: &[&str]) -> String {
	let name = camel(snake);
	match reserved.contains(&name.as_str()) {
		true => format!("{name}_"),
		false => kw(&name),
	}
}

/// A member's full Swift name, which two members of a type may share only if one is static
/// and the other not: its name, then its argument labels, so a property and a method of no
/// arguments are alike.
fn full(is_static: bool, name: &str, labels: impl IntoIterator<Item = String>) -> String {
	let labels: String = labels.into_iter().map(|l| l + ":").collect();
	let stat = match is_static {
		true => "static ",
		false => "",
	};
	match labels.is_empty() {
		true => format!("{stat}{}", unquote(name)),
		false => format!("{stat}{}({labels})", unquote(name)),
	}
}

/// The name of a member's [`full`] name.
fn unfull(full: &str) -> String {
	let full = full.strip_prefix("static ").unwrap_or(full);
	full.split('(').next().unwrap_or(full).to_string()
}

/// Whether the member's [`full`] name `full` reads back as the Rust name `rust`, as it
/// spells it or in camel case, for [`abi::named`].
fn own(rust: &str, full: &str) -> bool {
	let name = unfull(full);
	name == rust || abi::snake(&name) == rust
}

/// A function's name as DocC links it: with its argument labels.
fn docc_call<'l>(name: &str, labels: impl IntoIterator<Item = &'l str>) -> String {
	let labels: String = labels.into_iter().map(|l| format!("{l}:")).collect();
	format!("{}({labels})", unquote(name))
}

/// A name without the backticks quoting a keyword.
fn unquote(name: &str) -> String {
	name.trim_matches('`').to_string()
}

/// A name Swift reads as a keyword, in backticks.
fn kw(name: &str) -> String {
	const KEYWORDS: &[&str] = &[
		"Any",
		"Protocol",
		"Self",
		"Type",
		"as",
		"associatedtype",
		"await",
		"break",
		"case",
		"catch",
		"class",
		"continue",
		"default",
		"defer",
		"deinit",
		"do",
		"else",
		"enum",
		"extension",
		"fallthrough",
		"false",
		"fileprivate",
		"for",
		"func",
		"guard",
		"if",
		"import",
		"in",
		"init",
		"inout",
		"internal",
		"is",
		"let",
		"nil",
		"open",
		"operator",
		"precedencegroup",
		"private",
		"protocol",
		"public",
		"repeat",
		"rethrows",
		"return",
		"self",
		"static",
		"struct",
		"subscript",
		"super",
		"switch",
		"throw",
		"throws",
		"true",
		"try",
		"typealias",
		"var",
		"where",
		"while",
	];
	match KEYWORDS.contains(&name) {
		true => format!("`{name}`"),
		false => name.to_string(),
	}
}

/// `swift` with the bodies another module gains by inlining: each function, initializer,
/// subscript, and computed property of a type or the file `@inlinable`, unless [`outlined`],
/// and each other declaration they could name `@usableFromInline` unless public, `private`
/// ones made internal. So a consumer's call of a wrapper compiles to a direct call of its C
/// function, not a call into this module, whose cost would follow where the linker places
/// its code.
///
/// It reads the generated file a line at a time, as the generator writes it: one
/// declaration a line, each brace that opens a body ending its line.
fn inlinable(swift: &str) -> String {
	/// What a brace opened: a type's members, or code.
	#[derive(PartialEq)]
	enum Scope {
		Members,
		Protocol,
		Code,
	}
	const ACCESS: &[&str] = &["public ", "private ", "fileprivate "];
	const MODIFIERS: &[&str] = &[
		"static ",
		"mutating ",
		"consuming ",
		"final ",
		"nonisolated ",
		"nonisolated(unsafe) ",
		"nonisolated(nonsending) ",
	];
	let mut scopes: Vec<Scope> = Vec::new();
	let mut out = String::with_capacity(swift.len() * 11 / 10);
	let lines: Vec<&str> = swift.lines().collect();
	for (at, &line) in lines.iter().enumerate() {
		let code = line.trim_start_matches('\t');
		let tabs = &line[..line.len() - code.len()];
		let mut opened = Scope::Code;
		let mut written = None;
		if !code.starts_with("//") && scopes.iter().all(|s| *s == Scope::Members) {
			// Attributes on the line, then its access and modifiers, then its keyword.
			let mut rest = code;
			let mut attributes = String::new();
			while rest.starts_with('@') {
				let end = rest.find(' ').unwrap_or(rest.len());
				attributes.push_str(&rest[..end]);
				attributes.push(' ');
				rest = rest[end..].trim_start();
			}
			// Access and modifiers come in either order, as `nonisolated(nonsending) public`,
			// and keep it, but for a `private` or `fileprivate`, which an inlined body could
			// not name.
			let mut public = false;
			let mut modifiers = String::new();
			loop {
				if let Some(a) = ACCESS.iter().find(|a| rest.starts_with(**a)) {
					if *a == "public " {
						public = true;
						modifiers.push_str(a);
					}
					rest = &rest[a.len()..];
				} else if let Some(m) = MODIFIERS.iter().find(|m| rest.starts_with(**m)) {
					modifiers.push_str(m);
					rest = &rest[m.len()..];
				} else {
					break;
				}
			}
			let keyword = rest.split([' ', '(', '<', '?']).next().unwrap_or("");
			// A property is computed when its line opens a body before any `=`.
			let computed = match (rest.find('{'), rest.find('=')) {
				(Some(brace), Some(assign)) => brace < assign,
				(brace, _) => brace.is_some(),
			};
			let inlines = || !outlined(&attributes, rest, tabs, &lines[at + 1..]);
			let attribute = match keyword {
				"func" | "init" | "subscript" if inlines() => Some("@inlinable "),
				"var" | "let" if computed && inlines() => Some("@inlinable "),
				"func" | "init" | "subscript" if !public => Some("@usableFromInline "),
				"var" | "let" | "struct" | "class" | "enum" | "typealias" if !public => Some("@usableFromInline "),
				_ => None,
			};
			opened = match keyword {
				"struct" | "class" | "enum" | "extension" => Scope::Members,
				"protocol" => Scope::Protocol,
				_ => Scope::Code,
			};
			// A declaration the generator marks itself keeps its mark.
			let marked = attributes.contains("@inlinable") || attributes.contains("@usableFromInline");
			if let Some(attribute) = attribute.filter(|_| !marked) {
				written = Some(format!("{tabs}{attributes}{attribute}{modifiers}{rest}"));
			}
		}
		let (opens, closes) = braces(line);
		if !code.starts_with("//") {
			match opens.cmp(&closes) {
				std::cmp::Ordering::Greater => {
					scopes.push(opened);
					scopes.extend((1..opens - closes).map(|_| Scope::Code));
				}
				std::cmp::Ordering::Less => {
					for _ in 0..closes - opens {
						scopes.pop().expect("the generated Swift's braces balance");
					}
				}
				std::cmp::Ordering::Equal => {}
			}
		}
		out.push_str(written.as_deref().unwrap_or(line));
		out.push('\n');
	}
	assert!(scopes.is_empty(), "the generated Swift's braces balance");
	out
}

/// Whether the body `rest` declares, whose lines `after` starts with, stays a call into its
/// module: its cost is past what a direct call saves, and its serialized copy would only
/// slow every consumer's build. That is an `async` body, whose frame the call allocates
/// anyway, one marked never to inline, one lowering into an arena, which it allocates, and
/// any past 12 lines, which holds every getter and call of a C function. A generic body
/// always inlines, since only its consumer can specialize it.
fn outlined(attributes: &str, rest: &str, tabs: &str, after: &[&str]) -> bool {
	const LINES: usize = 12;
	if attributes.contains("@inline(__always)") {
		return false;
	}
	if rest.contains(" async ") || attributes.contains("@inline(never)") {
		return true;
	}
	let name = rest.split('(').next().unwrap_or(rest);
	let generic = !rest.starts_with("var ") && !rest.starts_with("let ") && name.contains('<');
	if generic || rest.contains(" where ") || rest.contains("some ") || !rest.ends_with('{') {
		return false;
	}
	let close = format!("{tabs}}}");
	let body = after.iter().take_while(|line| !line.starts_with(&close));
	body.clone().count() > LINES || body.clone().any(|line| line.contains("Arena("))
}

/// The braces `line` opens and closes outside its string literals, such as a deprecation's
/// message, whose escapes, `\u{301}` among them, stay inside the literal.
fn braces(line: &str) -> (usize, usize) {
	let (mut opens, mut closes) = (0, 0);
	let mut chars = line.chars();
	let mut quoted = false;
	while let Some(c) = chars.next() {
		match (quoted, c) {
			(true, '\\') => {
				chars.next();
			}
			(_, '"') => quoted = !quoted,
			(false, '{') => opens += 1,
			(false, '}') => closes += 1,
			_ => {}
		}
	}
	(opens, closes)
}

/// Swift doc comments holding `docs`, each line indented by `indent`, or nothing for none,
/// and `@available(*, deprecated)` with its note where `deprecated` has one.
fn docs(docs: &str, deprecated: Option<&str>, indent: &str) -> String {
	let mut out: String = docs
		.lines()
		.map(|line| match line.is_empty() {
			true => format!("{indent}///\n"),
			false => format!("{indent}/// {line}\n"),
		})
		.collect();
	match deprecated {
		Some("") => out.push_str(&format!("{indent}@available(*, deprecated)\n")),
		Some(note) => out.push_str(&format!("{indent}@available(*, deprecated, message: {note:?})\n")),
		None => {}
	}
	out
}

/// The conformances a type declares, as `: A, B`, or nothing for none.
fn conform(protocols: &[&str]) -> String {
	match protocols.is_empty() {
		true => String::new(),
		false => format!(": {}", protocols.join(", ")),
	}
}

#[cfg(test)]
mod test;
