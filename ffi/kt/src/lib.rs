//! Kotlin over the C ABI, through JNI: `kotlin/<prefix>.kt`, with `<prefix>_2.kt` and on
//! holding the top-level declarations past what one file's class holds, and the JNI
//! functions it calls, which the crate builds with its `kotlin` feature.
//!
//! Each name is its C name without the prefix, in a package of the prefix, as Kotlin
//! spells it: `moq_track_producer` is `moq.TrackProducer`, and its method
//! `moq_track_producer_append_group` is `TrackProducer.appendGroup`. A keyword is quoted
//! in backticks, and a member named as one Kotlin gives every class takes a trailing `_`.
//! An object is a class owning its handle, closed by `close`; a record a data class; an
//! enum an enum class, or for one with data a sealed class of a class per variant; a trait
//! an interface; a closure a function type; a reader a `SeekableByteChannel`; a future a
//! `suspend fun`; an error an exception. What every export shares, `Bytes`, `Waker`,
//! `Mut`, and the std values of [`runtime/types.kt`](../runtime/types.kt), is the
//! `rust2.std` package's, [`runtime/std.kt`](../runtime/std.kt), which the file imports.
//! The runtime it writes inside its `_Native`, [`runtime/rt.kt`](../runtime/rt.kt), holds
//! the codec, the handles, the loader, and the waker a future parks on; the glue's,
//! [`runtime/jni.rs`](../runtime/jni.rs), the same on the Rust side.
//!
//! A value crosses JNI as a scalar, a handle as a `long`, bytes passed in as a `byte[]`,
//! bytes returned as their owner, which a `Bytes` reads through a call each, or encoded
//! into native scratch memory consumed synchronously by a kept Kotlin factory. Composite
//! results cross JNI as their constructed Kotlin value, without a transport `byte[]`.
//! A record passed or returned directly crosses as its scalars instead, and an opaque
//! value as its words, parameters in and a thread's `long[]` slots out, with only a
//! record's other fields encoded; an opaque value of one word returns as that `long`.
//! An object never closed, and Rust's bytes, are freed once the GC collects them.

mod hash;
#[path = "../../hash_keys.rs"]
mod keys;
const KOTLIN: bool = true;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;
use std::hash::Hasher;

use rust2_c::abi::{self, Abi, Lent, Ty, pascal};
use rust2_c::doc;
use rust2_c::glue::rust_c;
use rust2_c::header::{camel, indent, indent_by, strip_refs};
use rust2_ir::StableHasher;
use rust2_ir::ir::{
	self, Access, Api, Collection, Family, Field, Function, FutureOutput, Int, Jni, Literal, Mutability, On, Opaque,
	Order, Param, Receiver, Type,
};

/// The type parameter of a function generic over its input future's output. Every type the
/// binding names is qualified, so it shadows none.
const OUTPUT: &str = "T";

/// The conversions of text and bytes into borrows, each made by the export's own library.
const LEND: &str = include_str!("../runtime/lend.kt");
const RUNTIME: &str = include_str!("../runtime/rt.kt");
/// The Rust runtime the generated JNI module imports.
pub const GLUE_RUNTIME: &str = concat!(
	include_str!("../runtime/jni.rs"),
	include_str!("../../path_components.rs")
);
/// The `rust2.std` package's files, by their path below the export's `kotlin/`, which it
/// writes for rust2's tests and a build from source, as its Maven package requires the
/// published one: `Bytes`, `Waker`, and `Mut`; the borrows; the handles they and the
/// exports' objects own; the std values; and the annotation a fast native method takes, for a
/// build without it.
pub const STD: [(&str, &str); 5] = [
	("rust2/std/std.kt", include_str!("../runtime/std.kt")),
	("rust2/std/refs.kt", include_str!("../runtime/refs.kt")),
	("rust2/std/handle.kt", include_str!("../runtime/handle.kt")),
	("rust2/std/types.kt", include_str!("../runtime/types.kt")),
	("rust2/std/FastNative.kt", include_str!("../runtime/FastNative.kt")),
];
/// The `rust2.std` package's names the generated file imports, each of which [`taken`]
/// keeps an export from declaring.
const STD_NAMES: &[&str] = &[
	"StaticStr",
	"StaticBytes",
	"Arg",
	"BorrowedBytes",
	"BorrowedBytesMut",
	"BorrowedStr",
	"BorrowedStrMut",
	"Bytes",
	"Duration",
	"I128",
	"ISize",
	"IpAddr",
	"Ipv4Addr",
	"Ipv6Addr",
	"Mut",
	"NonZeroI128",
	"NonZeroI16",
	"NonZeroI32",
	"NonZeroI64",
	"NonZeroI8",
	"NonZeroISize",
	"NonZeroU128",
	"NonZeroU16",
	"NonZeroU32",
	"NonZeroU64",
	"NonZeroU8",
	"NonZeroUSize",
	"Option",
	"PathBuf",
	"Ref",
	"RefMut",
	"Result",
	"Scalar",
	"SocketAddr",
	"SocketAddrV4",
	"SocketAddrV6",
	"Str",
	"U128",
	"USize",
	"UnitException",
	"Unsigned",
	"Waker",
];

/// The runtime's checked wrappers, which free functions name by their `_` alias, so every
/// file imports them so.
const WRAPPERS: &[&str] = &[
	"I128",
	"ISize",
	"NonZeroI128",
	"NonZeroI16",
	"NonZeroI32",
	"NonZeroI64",
	"NonZeroI8",
	"NonZeroISize",
	"NonZeroU128",
	"NonZeroU16",
	"NonZeroU32",
	"NonZeroU64",
	"NonZeroU8",
	"NonZeroUSize",
	"Scalar",
	"Str",
	"U128",
	"USize",
];

/// What the generator writes: the Kotlin files, by name, the Rust module of JNI functions,
/// and the R8 and ProGuard rules an app that shrinks them needs.
pub struct Output {
	/// Each item's Kotlin name for the export's API lock.
	pub names: BTreeMap<String, String>,
	/// `<prefix>.kt`, then `<prefix>_2.kt` and on, each holding the top-level declarations
	/// past what one file's class holds.
	pub kotlin: Vec<(String, String)>,
	/// The Rust source of the JNI module.
	pub glue: String,
	/// R8 and ProGuard rules preserving names JNI looks up and classes R8 must not merge.
	pub rules: String,
}

/// The Kotlin for `abi`, whose header's contract is `contract`, or the names two items
/// claim alike. The Kotlin's own contract hashes the header's with everything it and its
/// glue add, as JNI's signatures and encodings change with no C declaration changing.
pub fn generate(abi: &Abi<'_>, packages: &str, contract: u64) -> Result<Output, String> {
	let mut g = Gen {
		locked: BTreeMap::new(),
		capabilities: HashMap::new(),
		key_arrays: HashMap::new(),
		key_kinds: Default::default(),
		path_keys: false,
		abi,
		classes: abi.classes(|_| (String::new(), 0), taken),
		types: String::new(),
		top: Vec::new(),
		by_crate: BTreeMap::new(),
		natives: String::new(),
		glue: String::new(),
		exceptions: BTreeMap::new(),
		thrown: HashMap::new(),
		names: BTreeMap::new(),
		errors: Vec::new(),
		fresh: 0,
		params: Vec::new(),
		tuples: BTreeSet::new(),
		aliases: std::cell::RefCell::new(WRAPPERS.iter().map(|name| name.to_string()).collect()),
		dispatchers: Vec::new(),
		suspends: false,
		reads: false,
		fails: false,
		on: On::ALL,
		slots: 0,
		room: 0,
		unwind: abi.space("unwind"),
		fast: String::new(),
		holders: BTreeMap::new(),
		borrowed: HashSet::new(),
		unwritten: Vec::new(),
		converted: HashSet::new(),
		shared: HashSet::new(),
		value_methods: HashMap::new(),
		lending: false,
	};
	for name in g.classes.values() {
		g.names.insert(name.clone(), "a type".to_string());
	}
	for i in 0..abi.api.objects.len() {
		if abi.refable(i) {
			let name = g.class(&abi.object(i));
			let names = [
				format!("{name}Ref"),
				format!("{name}RefMut"),
				format!("Borrowed{name}"),
				format!("Borrowed{name}Mut"),
			]
			.map(|n| g.claim(&n, format!("borrow of {name}")));
			g.capabilities.insert(i, names);
		}
	}
	g.locked = rust2_c::keys::types(abi, &g.classes);
	g.prepare_keys()?;
	g.write();
	if g.path_keys {
		// Initializing a collection can run hashCode before any export call.
		// Give each package its own loader and let user declarations claim names first.
		let key = "path key loader".to_string();
		let name = g.claim(&format!("load{}PathKeys", pascal(&abi.prefix)), key.clone());
		g.top.push(format!("/** Load the native path comparison before building a collection that hashes paths. */\nfun {name}() = _Native.ensureLoaded()\n\n"));
		g.locked.insert(key, name);
	}
	if !g.errors.is_empty() {
		return Err(g.errors.join("\n"));
	}
	g.glue.push_str(&rust2_c::abi::holder_fn(&g.holders));
	// Each link once every name is final.
	let render = |link: &doc::Link<'_>| {
		let target = g.link(link.target)?;
		Some(match link.text {
			Some(text) => format!("[{text}][{target}]"),
			None => format!("[{target}]"),
		})
	};
	let types = doc::links(&g.types, abi, render);
	let top: Vec<String> = g.top.iter().map(|code| doc::links(code, abi, render)).collect();
	g.types = types;
	let parts = parts(&top);
	let p = &abi.prefix;
	let mut hasher = StableHasher::new();
	hasher.write_u64(contract);
	for part in [
		&g.types,
		&top.concat(),
		&g.natives,
		&g.glue,
		LEND,
		RUNTIME,
		GLUE_RUNTIME,
	]
	.into_iter()
	.chain(STD.iter().map(|(_, source)| *source))
	{
		hasher.write(part.as_bytes());
	}
	let contract = Hasher::finish(&hasher);
	// Split, each file is a part of one multifile class, named as `<prefix>.kt`'s own class
	// is, so Java calls every top-level function on that class, whichever part declares it.
	let multifile = match parts.len() {
		1 => String::new(),
		_ => format!(
			"@file:kotlin.jvm.JvmMultifileClass\n@file:kotlin.jvm.JvmName(\"{}\")\n",
			facade(p)
		),
	};
	let mut head = format!(
		"{HEAD}{packages}. Do not edit.\n\n\
		@file:kotlin.Suppress(\"ktlint\", \"NAME_SHADOWING\", \"RedundantVisibilityModifier\", \"unused\", \"UNUSED_VARIABLE\", \"UNCHECKED_CAST\", \"DEPRECATION\")\n\
		@file:kotlin.OptIn(kotlin.ExperimentalUnsignedTypes::class, rust2.std.RuntimeApi::class)\n\
		{multifile}\n\
		package {p}\n\n"
	);
	for import in IMPORTS {
		let _ = writeln!(head, "import {import}");
	}
	for name in STD_NAMES {
		let _ = writeln!(head, "import rust2.std.{name}");
	}
	for name in g.aliases.borrow().iter() {
		// An alias hides the name it renames from the file, so the name is imported too.
		let _ = match STD_NAMES.contains(&name.as_str()) {
			true => writeln!(head, "import rust2.std.{name} as _{name}"),
			false => writeln!(head, "import {p}.{name}\nimport {p}.{name} as _{name}"),
		};
	}
	head.push('\n');
	let mut kotlin = head.clone();
	kotlin.push_str(BUILTINS);
	kotlin.push_str(LEND);
	kotlin.push_str(&g.types);
	kotlin.push_str(&parts[0].concat());
	if g.reads {
		kotlin.push_str(START_SEEKABLE);
	}
	// What the glue calls to read a reader, and to take the error a closure or reader threw.
	let mut helpers = String::new();
	let mut looked = vec!["__wake", "__free", "__poll", "__failed", "__refused", "__unwound"];
	if g.reads {
		helpers.push_str(READS);
		looked.extend(["__read", "__seek", "__io_error"]);
	}
	// How a future of a value Kotlin implemented sets what it ended with in Rust's slot.
	if !abi.futures.is_empty() {
		helpers.push_str("\t@kotlin.jvm.JvmStatic private fun __set(pollable: Any, slot: Long) = ((pollable as __Pollable).outcome().get() as __Setter).set(slot)\n\n");
		looked.push("__set");
	}
	// What a future Kotlin implemented ended with, which the glue keeps as its payload, and
	// takes back once Rust hands that back.
	if abi.api.payloads() {
		helpers.push_str("\t@kotlin.jvm.JvmStatic external fun __payload(raw: Long): Any\n\n\t@kotlin.jvm.JvmStatic private fun __outcome(pollable: Any): Any = (pollable as __Pollable).outcome()\n\n");
		looked.push("__outcome");
		let _ = write!(
			g.glue,
			"#[unsafe(no_mangle)]\npub unsafe extern \"system\" fn Java_{}__1Native__1_1payload(env: *mut JNIEnv, _: jclass, raw: jlong) -> jobject {{\n\tunsafe {{ rt::payload_take(env, raw) }}\n}}\n\n",
			mangle(p)
		);
	}
	if g.slots > 0 {
		let _ = write!(
			helpers,
			"\t/** This thread's slots a returned record's scalars cross in, read before its next call. */\n\t// A field, not a function, so no exported function's name can clash with it.\n\t@kotlin.jvm.JvmField val __slots = object : java.lang.ThreadLocal<kotlin.LongArray>() {{\n\t\t// Not `withInitial`, which Android lacks before API 26.\n\t\toverride fun initialValue() = kotlin.LongArray({n})\n\t}}\n\n",
			n = g.slots
		);
	}
	if !g.fast.is_empty() {
		helpers.push_str("\t/** Whether the library runs the bodies checked for blocking, which a `@FastNative` call needs: else each is made as any other. */\n\tprivate val proven = __proven()\n\n\t@kotlin.jvm.JvmStatic external fun __proven(): Boolean\n\n");
		let _ = write!(
			g.glue,
			"#[unsafe(no_mangle)]\npub extern \"system\" fn Java_{}__1Native__1_1proven(_: *mut JNIEnv, _: jclass) -> jboolean {{\n\tcrate::PROVEN as jboolean\n}}\n\n",
			mangle(p)
		);
	}
	if g.fails {
		let thrown = g.thrown.get("_Str").expect("a closure's error is a String");
		let _ = write!(
			helpers,
			"\t@kotlin.jvm.JvmStatic private fun __error(thrown: Throwable): ByteArray? = (thrown as? {thrown})?.error?.bytes\n\n"
		);
		looked.push("__error");
	}
	let _ = write!(
		kotlin,
		"internal object _Native : __Library {{\n\tinit {{\n\t\t__load(\"{p}\")\n\t\t// Checked before any other call, which it readies the library for: a Kotlin file\n\t\t// and a library from different builds must not mix.\n\t\tkotlin.check(__contract().toULong() == 0x{contract:016x}uL) {{ \"{p}.kt and the library are from different builds\" }}\n\t\tkotlin.check(__std_abi() == {std_abi}) {{ \"{p}.kt and the library use different std ABIs\" }}\n\t\tkotlin.check(rust2.std.ABI == {std_abi}) {{ \"{p}.kt needs rust2-std of std ABI {std_abi}, not ${{rust2.std.ABI}}\" }}\n\t\t// A `usize` checks its width as it is made, against the process's pointers, which the\n\t\t// library's must match.\n\t\tkotlin.check(__usize_max().toULong() == rust2.std.USize.MAX.value) {{ \"{p}'s library and the process differ in pointer width\" }}\n\t\t// Only once every check passes, so a library of another std ABI never takes over the\n\t\t// natives other exports' `Bytes` read through.\n\t\t__std(Bytes.natives())\n\t\tBytes.registered()\n\t}}\n\n\tfun ensureLoaded() = kotlin.Unit\n\n\t@kotlin.jvm.JvmStatic external fun __contract(): Long\n\n\t@kotlin.jvm.JvmStatic external fun __std(std: java.lang.Class<*>)\n\n\t@kotlin.jvm.JvmStatic external fun __std_abi(): Int\n\n\t@kotlin.jvm.JvmStatic external fun __target(): Int\n\n\t@kotlin.jvm.JvmStatic external fun __usize_max(): Long\n\n\t/** The index of the library's target among those this file serves. */\n\tprivate val target = __target()\n\n\t/** Throws unless the library's target is among those of [on], as the item [what] is. */\n\tfun check(on: ULong, what: String) {{\n\t\tif ((on shr target) and 1uL == 0uL) throw kotlin.UnsupportedOperationException(\"$what: it is not on this library's target\")\n\t}}\n\n\t@kotlin.jvm.JvmStatic external fun __waker_new(waker: Waker): Long\n\n\t@kotlin.jvm.JvmStatic external fun __waker_free(node: Long)\n\n\t@kotlin.jvm.JvmStatic external fun __waker_wake(raw: Long)\n\n\t@kotlin.jvm.JvmStatic external fun __waker_drop(raw: Long)\n\n\t@kotlin.jvm.JvmStatic external fun __lender(): Long\n\n\t/** What frees the bytes the library lends, which each `Bytes` it lends holds, so any library frees them through it. */\n\tprivate val lender = __lender()\n\n\t@kotlin.jvm.JvmStatic external fun __close_drain(raw: Long): Boolean\n\n\t@kotlin.jvm.JvmStatic private fun __wake(waker: Any) = (waker as Waker).wake()\n\n\t@kotlin.jvm.JvmStatic private fun __poll(pollable: Any, waker: Long): Boolean = (pollable as __Pollable).poll(waker)\n\n\t@kotlin.jvm.JvmStatic private fun __free(implementation: Any) {{\n\t\tval closed = if (implementation is __Wraps) implementation.__wrapped else implementation\n\t\tif (closed is AutoCloseable) closed.close()\n\t}}\n\n\t/** The encoded error a native call raised, which its function throws as its exception. No stack trace: it is caught at once. */\n\tclass __Failed(@kotlin.jvm.JvmField val error: ByteArray) : kotlin.RuntimeException(null, null, false, false)\n\n\t@kotlin.jvm.JvmStatic private fun __failed(error: ByteArray): Throwable = __Failed(error)\n\n\t/** A call a failed run-time check refused, before it moved or changed anything. */\n\tclass __Refused(message: String) : kotlin.IllegalStateException(message)\n\n\t@kotlin.jvm.JvmStatic private fun __refused(message: String): Throwable = __Refused(message)\n\n\t/** A call a closure it reached refused, by making a value its Rust type cannot hold, as [rust2.std.InvalidValueException] refuses one: the call ran, so what it moved is gone. */\n\tclass __Unwound(cause: Throwable) : kotlin.IllegalArgumentException(cause.message, cause)\n\n\t/** What a closure's [thrown] unwinds Rust with, to the native method below: none, which aborts, unless the binding refused a value. */\n\t@kotlin.jvm.JvmStatic private fun __unwound(thrown: Throwable): Throwable? = when (thrown) {{\n\t\tis __Unwound -> thrown\n\t\tis rust2.std.InvalidValueException -> __Unwound(thrown)\n\t\telse -> null\n\t}}\n\n{helpers}{}{}}}\n",
		g.natives,
		indent_by(RUNTIME, 1),
		std_abi = rust2_c::glue::STD_ABI,
	);
	let glue = format!(
		"//! Generated by rust2-ffi: the JNI functions `kotlin/{p}.kt` calls, over the C ABI of {packages}.\n\n\
		#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_unsafe, unused_variables, clippy::all)]\n\n\
		mod rt;\n\n\
		#[allow(unused_imports, reason = \"a future's or closure's glue names it\")]\n\
		use std::ffi::c_void;\n\
		use rt::*;\n\n\
		// No `JNI_OnLoad`, which the library may define for itself: _Native's first call notes\n\
		// the JVM and the class, and registers the leaves' native methods.\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"system\" fn Java_{pkg}__1Native__1_1contract(env: *mut JNIEnv, class: jclass) -> jlong {{\n\
		\tif !unsafe {{ rt::load(env, class, &[\n{fast}\t]) }} {{\n\
		\t\t// The pending exception throws in place of the contract, which Kotlin never reads.\n\
		\t\treturn 0;\n\
		\t}}\n\
		\t0x{contract:016x}u64 as jlong\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"system\" fn Java_{pkg}__1Native__1_1std(env: *mut JNIEnv, _: jclass, std: jclass) {{\n\
		\tunsafe {{ rt::register_std(env, std) }}\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1std_1abi(_: *mut JNIEnv, _: jclass) -> jint {{\n\
		\tcrate::{p}_std_abi() as jint\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1target(_: *mut JNIEnv, _: jclass) -> jint {{\n\
		\tcrate::{p}_target() as jint\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1usize_1max(_: *mut JNIEnv, _: jclass) -> jlong {{\n\
		\tusize::MAX as u64 as jlong\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1waker_1new(env: *mut JNIEnv, _: jclass, waker: jobject) -> jlong {{\n\
		\trt::node(env, waker) as usize as jlong\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"system\" fn Java_{pkg}__1Native__1_1waker_1free(_: *mut JNIEnv, _: jclass, node: jlong) {{\n\
		\tunsafe {{ rt::unref(node as usize as _) }}\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"system\" fn Java_{pkg}__1Native__1_1waker_1wake(_: *mut JNIEnv, _: jclass, raw: jlong) {{\n\
		\tunsafe {{ rt::wake_returned(raw) }}\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"system\" fn Java_{pkg}__1Native__1_1waker_1drop(_: *mut JNIEnv, _: jclass, raw: jlong) {{\n\
		\tunsafe {{ rt::drop_returned(raw) }}\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1lender(_: *mut JNIEnv, _: jclass) -> jlong {{\n\
		\trt::lender()\n\
		}}\n\n\
		#[unsafe(no_mangle)]\n\
		pub extern \"system\" fn Java_{pkg}__1Native__1_1close_1drain(env: *mut JNIEnv, _: jclass, raw: jlong) -> jboolean {{\n\
		\trt::close_drain(env, raw)\n\
		}}\n\n\
		{}",
		g.glue,
		pkg = mangle(p),
		fast = g.fast,
	);
	// The VM binds _Native's native methods by its name and theirs, and the glue looks up
	// each Kotlin function it calls by its own, which nothing in Kotlin calls.
	// A shrinker still strips _Native and its native methods where nothing reaches them.
	let mut rules = format!(
		"# Generated by rust2-ffi: the R8 and ProGuard rules the Kotlin of {packages} needs, mostly keeping what its JNI glue looks up by name. Do not edit.\n\n\
		-keepnames class {p}._Native\n\n\
		-keepclassmembernames class {p}._Native {{\n\tnative <methods>;\n}}\n\n\
		-keepclassmembers class {p}._Native {{\n"
	);
	for name in looked.into_iter().chain(g.dispatchers.iter().map(String::as_str)) {
		let _ = writeln!(rules, "\tstatic *** {name}(...);");
	}
	rules.push_str("}\n");
	// The std package's natives, which `__std` registers on the class it passes, by
	// their names and signatures, which name `Lent`.
	let _ = write!(
		rules,
		"\n-keepnames class rust2.std.Lent\n\n-keepclassmembers class rust2.std.Natives {{\n\tnative <methods>;\n}}\n"
	);
	// A checked close's drop sets its handle's state by name.
	if abi.checked.contains(&true) {
		let _ = write!(
			rules,
			"\n-keepclassmembernames class rust2.std.__Handle {{\n\tlong state;\n}}\n"
		);
	}
	// ART reads `@FastNative` off the dex, and `__contract` registers each method it marks,
	// so a shrinker keeps them, even those nothing calls.
	if !g.fast.is_empty() {
		let _ = write!(
			rules,
			"\n-keep @interface dalvik.annotation.optimization.FastNative\n\n-keepclassmembers class {p}._Native {{\n\t@dalvik.annotation.optimization.FastNative native <methods>;\n}}\n"
		);
	}
	// R8 merges unrelated classes of one shape, and R8 9 merges two whose interfaces each
	// default a method of one signature, which a call of either then throws on. A keep that
	// does not allow optimization is what stops it merging a class, and still lets it strip
	// and rename the class. Every borrow interface has one, not only those sharing a
	// signature here, as an app's other bindings may share it too.
	let mut borrows: Vec<&str> = g.capabilities.values().map(|[r, ..]| r.as_str()).collect();
	borrows.sort_unstable();
	if !borrows.is_empty() {
		rules.push_str(
			"\n# R8 9 merges these classes otherwise, and a call of a method two of them share then throws.\n",
		);
	}
	for r in borrows {
		let _ = writeln!(
			rules,
			"-keep,allowshrinking,allowobfuscation class * implements {p}.{r}"
		);
	}
	let mut kotlin = vec![(format!("{p}.kt"), kotlin)];
	for (n, part) in parts.into_iter().enumerate().skip(1) {
		kotlin.push((format!("{p}_{}.kt", n + 1), head.clone() + &part.concat()));
	}
	if abi.api.crates.len() > 1 {
		let api = abi.api;
		for (owner, stem) in abi.packages(&["rt", "std"]) {
			let mut source = head
				.replace(
					&format!("package {p}\n"),
					&format!("package {p}.{stem}\n\nimport {p}.*\n"),
				)
				.replace(&multifile, "");
			for (home, path) in api
				.records
				.iter()
				.map(|r| (&r.home, &r.shown))
				.chain(api.enums.iter().map(|e| (&e.home, &e.shown)))
				.chain(api.objects.iter().map(|o| (&o.home, &o.shown)))
				.chain(api.callbacks.iter().map(|c| (&c.home, &c.path)))
			{
				if home.krate == owner {
					let name = &g.locked[&rust2_c::keys::type_key(path)];
					let _ = writeln!(source, "typealias {name} = {p}.{name}");
				}
			}
			if let Some(indices) = g.by_crate.get(&owner) {
				for &i in indices {
					source.push_str(&top[i]);
				}
			}
			kotlin.push((format!("packages/{stem}.kt"), source));
		}
	}
	Ok(Output {
		names: g.locked,
		kotlin,
		glue,
		rules,
	})
}

/// How each file of a Kotlin binding begins, which pruning reads to tell its parts.
pub const HEAD: &str = "// Generated by rust2-ffi: Kotlin over the C ABI of the pub API of ";

/// The most bytes of top-level declarations one file holds. Each file compiles its top-level
/// declarations into a class of its own, whose constant pool holds at most 65535 entries: the
/// shapes nightly's take one per 27 to 30 bytes, its one-line functions forwarding to a native
/// method alike, so a part of this many takes about 20000, under a third of them.
const PART: usize = 512 * 1024;

/// The top-level declarations `top` split into runs of whole declarations, in order, each of
/// at most [`PART`] bytes or a single declaration: one run unless they are past it.
fn parts(top: &[String]) -> Vec<&[String]> {
	let mut parts = Vec::new();
	let (mut start, mut bytes) = (0, 0);
	for (i, code) in top.iter().enumerate() {
		if bytes + code.len() > PART && i > start {
			parts.push(&top[start..i]);
			(start, bytes) = (i, 0);
		}
		bytes += code.len();
	}
	parts.push(&top[start..]);
	parts
}

/// The JVM class of the file `<prefix>.kt`'s top-level declarations, as Kotlin names it, which
/// every part of a split binding names as their multifile class.
fn facade(prefix: &str) -> String {
	let mut chars = prefix.chars();
	let first = chars.next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
	format!("{first}{}Kt", chars.as_str())
}

/// What the glue calls on a `SeekableByteChannel` a function reads: at most `len` bytes,
/// none at its end, and where a seek from the start, the position, or the end lands, which
/// fails as an `IOException` before the start or past `Long.MAX_VALUE`, as Rust's own
/// readers do, but for a seek from the start a [`START_SEEKABLE`] channel takes; and the
/// message of an `IOException` either throws, which Rust returns. A position crosses as a
/// `Long`'s bits, unsigned.
/// What a `SeekableByteChannel` Rust reads may also implement, to seek from its start past
/// `Long.MAX_VALUE`.
const START_SEEKABLE: &str = "/**
 * A channel Rust reads that also seeks to any offset from its start, as Rust's `SeekFrom::Start`
 * takes a `u64`, past the `Long` [java.nio.channels.SeekableByteChannel.position] takes. Rust
 * calls [seekStart] only for an offset past `Long.MAX_VALUE`; a channel without it fails that
 * seek.
 */
interface StartSeekable {
	/** Move to [offset] from the start, returning the position. */
	fun seekStart(offset: ULong): ULong

	/**
	 * [StartSeekable] as a Java channel implements it, which Kotlin's mangled method name keeps
	 * from implementing it: each offset as a `Long`'s bits, unsigned.
	 */
	interface Java {
		/** Move to [offset] from the start, returning the position, or fail with an `IOException`. */
		@kotlin.jvm.Throws(java.io.IOException::class)
		fun seekStart(offset: Long): Long
	}
}

";

const READS: &str = "\t@kotlin.jvm.JvmStatic private fun __read(channel: Any, len: Int): ByteArray {
\t\tval buffer = java.nio.ByteBuffer.allocate(len)
\t\t// Only -1 is the end: Rust's Read would take a read of no bytes for it.
\t\tvar read = 0
\t\twhile (read == 0 && len > 0) read = (channel as java.nio.channels.SeekableByteChannel).read(buffer)
\t\treturn if (read == len) buffer.array() else buffer.array().copyOf(maxOf(read, 0))
\t}

\t@kotlin.jvm.JvmStatic private fun __seek(channel: Any, whence: Int, offset: Long): Long {
\t\tval channel = channel as java.nio.channels.SeekableByteChannel
\t\tval base = when (whence) {
\t\t\t0 -> 0L
\t\t\t1 -> channel.position()
\t\t\telse -> channel.size()
\t\t}
\t\tval at = base + offset
\t\t// From the start, a negative offset's bits are unsigned, past what a Long holds.
\t\tif (whence == 0 && offset < 0) {
\t\t\treturn when (channel) {
\t\t\t\tis StartSeekable -> channel.seekStart(offset.toULong()).toLong()
\t\t\t\tis StartSeekable.Java -> channel.seekStart(offset)
\t\t\t\telse -> throw java.io.IOException(\"a seek past Long.MAX_VALUE of a channel that is no StartSeekable\")
\t\t\t}
\t\t}
\t\tif (at < 0 || (offset > 0 && at < base)) throw java.io.IOException(\"invalid seek to a negative or overflowing position\")
\t\tchannel.position(at)
\t\treturn at
\t}

\t@kotlin.jvm.JvmStatic private fun __io_error(thrown: Throwable): ByteArray? =
\t\t(thrown as? java.io.IOException)?.let { (it.message ?: it.toString()).encodeToByteArray() }

";

/// The builtins a method body calls whose names an export may take, so neither a parameter
/// named `kotlin` nor an imported export shadows them. `_` then a lower-case letter is no
/// export's, local's, or field's name.
const BUILTINS: &str = "/** [kotlin.collections.List] of [n] items, each [item] of its index. */
internal inline fun <T> _list(n: kotlin.Int, item: (kotlin.Int) -> T): kotlin.collections.List<T> = kotlin.collections.List(n, item)

/** [kotlin.collections.Map] of [n] entries, each [key] then its [value], whose keys Rust's map holds distinct. */
internal inline fun <K, V> _map(n: kotlin.Int, key: () -> K, value: () -> V): kotlin.collections.Map<K, V> =
	kotlin.collections.buildMap(n) { kotlin.repeat(n) { val k = key(); put(k, value()) } }

/** [kotlin.collections.Set] of [n] items, each [item], which Rust's set holds distinct. */
internal inline fun <T> _set(n: kotlin.Int, item: () -> T): kotlin.collections.Set<T> =
	kotlin.collections.buildSet(n) { kotlin.repeat(n) { add(item()) } }

/** An array of [values], for a call's written-back arguments. */
@kotlin.Suppress(\"UNCHECKED_CAST\") internal fun _arrayOf(vararg values: kotlin.Any): kotlin.Array<kotlin.Any> = values as kotlin.Array<kotlin.Any>

/** The caller's context, which a foreign future runs in when its call suspends. */
internal suspend inline fun _context(): kotlin.coroutines.CoroutineContext = kotlin.coroutines.coroutineContext

/** No context, which a foreign future runs in when its call does not suspend. */
internal val _noContext: kotlin.coroutines.CoroutineContext get() = kotlin.coroutines.EmptyCoroutineContext

";

/// Each builtin a method body names as `_<name>`, since a parameter named `kotlin` shadows a
/// `kotlin.` qualifier. An alias hides the name it renames, so each is imported plainly too,
/// which only names [`TAKEN`] keep from clashing with an export's import.
const IMPORTS: &[&str] = &[
	"kotlin.collections.listOf as _listOf",
	"rust2.std.viewed as _viewed",
	"rust2.std.Key as _StdKey",
	"rust2.std.PathKey as _StdPathKey",
	"rust2.std.BTreeSetKey as _StdBTreeSetKey",
	"rust2.std.BTreeMapKey as _StdBTreeMapKey",
	"rust2.std.Eq as _eq",
	"rust2.std.Keyable as _Keyable",
	"rust2.std.KeySnapshot as _KeySnapshot",
	"rust2.std.HandleBearing as _HandleBearing",
	"rust2.std.__Checked",
	"rust2.std.__Drop",
	"rust2.std.__Handle",
	"rust2.std.__Keep",
	"rust2.std.__Library",
	"kotlin.Double",
	"kotlin.Double as _Double",
	"kotlin.Float",
	"kotlin.Float as _Float",
	"kotlin.also",
	"kotlin.also as _also",
	"kotlin.coroutines.resume",
	"kotlin.time.toDuration",
	"kotlinx.coroutines.ensureActive as _ensureActive",
	"kotlinx.coroutines.launch",
];

/// The names the generated code uses unqualified, which no exported type or function may
/// take, besides [`STD_NAMES`]. The runtime's helper classes, which `_Native` nests, take a
/// leading `__`, which neither an exported type's name nor its `_<Name>` import alias in the
/// glue has, so they need no place here. The runtime's own top-level classes do, as one in
/// the package an export of the same name would redeclare, such as `Bound`.
const TAKEN: &[&str] = &[
	"Any",
	"AutoCloseable",
	"Boolean",
	"Bound",
	"Byte",
	"ByteArray",
	"Double",
	"DoubleArray",
	"Exception",
	"Float",
	"FloatArray",
	"Int",
	"IntArray",
	"Long",
	"LongArray",
	"Short",
	"ShortArray",
	"StartSeekable",
	"String",
	"UByte",
	"UByteArray",
	"UInt",
	"UIntArray",
	"ULong",
	"ULongArray",
	"UShort",
	"UShortArray",
	"Unit",
	"also",
	"check",
	"error",
];

/// Whether the runtime takes the top-level Kotlin name `name`: one of [`TAKEN`] or
/// [`STD_NAMES`], or a tuple's class, `Tuple<N>`.
fn taken(name: &str) -> bool {
	abi::is_tuple_name(name) || TAKEN.contains(&name) || STD_NAMES.contains(&name)
}

/// How a function returns a record directly: in an `Option` or not, the slots `a` its
/// scalars cross in and what the glue sets each to, the reader `r` of its other fields and
/// the glue's writes of them, and the Kotlin value made of both.
struct Flat {
	option: bool,
	a: String,
	r: String,
	slots: Vec<String>,
	puts: Vec<String>,
	make: String,
}

/// How a function's Kotlin form is held.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
	/// A member of a class, whose receiver is `this`.
	Member,
	/// In a companion object, or at the top level.
	Static,
	/// An extension of a borrow of the value, whose receiver is `this`.
	Loan,
}

/// Whether a borrow of a value has a method of it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OnLoan {
	/// It takes no borrow of the value a checked one carries.
	Never,
	/// As the value itself does.
	Both,
	/// The borrow alone, which what it returns may borrow from.
	Only,
}

/// One C parameter as Kotlin passes it and the glue takes it.
#[derive(Default)]
struct Arg {
	/// The Kotlin native method's parameter types.
	native: Vec<String>,
	/// The glue's JNI parameter types.
	jni: Vec<&'static str>,
	/// The Kotlin expressions passed.
	exprs: Vec<String>,
	/// The lambdas the call runs in, outermost first, holding what it passes until it
	/// returns, and the statements at the innermost one's start.
	open: Vec<String>,
	inside: Vec<String>,
	/// Kotlin statements once the call returns.
	after: Vec<String>,
	/// The glue's statements before the call, and the C arguments it passes.
	rust_pre: Vec<String>,
	rust_args: Vec<String>,
}

impl Arg {
	/// The call `code` in the lambdas it runs in.
	fn wrap(&self, code: String) -> String {
		let code: Vec<&str> = (self.inside.iter().map(String::as_str))
			.chain([code.as_str()])
			.collect();
		(self.open.iter().rev()).fold(code.join("\n"), |code, open| {
			format!("{open}\n{}\n}}", indent_by(&code, 1))
		})
	}
}

struct Gen<'a> {
	capabilities: HashMap<usize, [String; 4]>,
	locked: BTreeMap<String, String>,
	key_arrays: HashMap<(Type, usize), String>,
	key_kinds: std::cell::RefCell<keys::Cache>,
	path_keys: bool,
	abi: &'a Abi<'a>,
	/// Each exported type's name, by its C name.
	classes: HashMap<String, String>,
	/// Types, then each top-level declaration (a function, codec, or constant), then the
	/// native methods.
	types: String,
	top: Vec<String>,
	/// Top-level functions and constants, by their owning crate.
	by_crate: BTreeMap<String, Vec<usize>>,
	natives: String,
	glue: String,
	/// What holds a borrow each function's call takes past it, as an error names it, by
	/// the function's C name, which `<prefix>_status_holder` gives.
	holders: BTreeMap<String, String>,
	/// Each value type a function borrows, with those whose copies, conversions, and methods
	/// are still to write, once nothing else is being written.
	borrowed: HashSet<Type>,
	unwritten: Vec<Type>,
	/// Each borrow a function takes of a value, which a value converts to.
	converted: HashSet<(Type, Mutability)>,
	/// The native methods written that more than one function calls, by name.
	shared: HashSet<String>,
	/// The Kotlin and JVM names of each record's and enum's methods, which its borrows share.
	value_methods: HashMap<Type, (Vec<String>, Vec<String>)>,
	/// Whether an argument is only copied into the storage a borrow lends from.
	lending: bool,
	/// The exception class of each error type, by name.
	exceptions: BTreeMap<String, Type>,
	/// Each exception class's name, by the Kotlin type it throws.
	thrown: HashMap<String, String>,
	/// Each top-level Kotlin name, with what claimed it.
	names: BTreeMap<String, String>,
	errors: Vec<String>,
	/// A counter for fresh Kotlin names.
	fresh: usize,
	/// The Kotlin parameters of the function being written, which a fresh name never takes.
	params: Vec<String>,
	/// The arities a tuple class is written for: one, and past `Triple`.
	tuples: BTreeSet<usize>,
	/// The binding's own top-level names the code reaches through [`Gen::own`]'s `_` alias.
	aliases: std::cell::RefCell<BTreeSet<String>>,
	/// The Kotlin functions the glue calls, which the rules keep.
	dispatchers: Vec<String>,
	/// Whether the function being written suspends, so a future it takes runs in its
	/// caller's context.
	suspends: bool,
	/// Whether a function takes a reader, which the glue reads through `_Native`.
	reads: bool,
	/// Whether a closure fails by throwing, which the glue catches through `_Native`.
	fails: bool,
	/// The targets of the item being written, whose native methods check theirs.
	on: On,
	/// The most scalars a returned record crosses in, which each thread's slots hold.
	slots: usize,
	/// The JVM parameter slots the function being written may still spend on a record's
	/// scalars.
	room: usize,
	/// Where the glue names each C function's `C-unwind` body, which the native methods
	/// call, so a closure's failed check unwinds to them.
	unwind: String,
	/// The leaves' native methods, as the `JNINativeMethod`s `__contract` registers.
	fast: String,
}

impl<'a> Gen<'a> {
	/// The Kotlin call `call` makes of the native arguments `args`, then `after`, which closes
	/// what it moved out, however it ended unless a failed check refused it, which moved
	/// nothing. Each argument is evaluated before, so one that throws, as an enum's variant
	/// not on the library's target does, closes nothing either. It binds no name a parameter
	/// `after` closes may take: each is fresh, and its result is `_`.
	fn moving(&mut self, args: &[String], call: impl FnOnce(&str) -> String, after: &[String]) -> String {
		let after = after.join("; ");
		let mut vals = String::new();
		let names: Vec<String> = args
			.iter()
			.map(|arg| match arg.chars().all(|c| c.is_alphanumeric() || c == '_') {
				true => arg.clone(),
				false => {
					let x = self.fresh("x");
					let _ = writeln!(vals, "\tval {x} = {arg}");
					x
				}
			})
			.collect();
		let thrown = self.fresh("e");
		let moving = format!(
			"try {{\n{}\n}} catch ({thrown}: Throwable) {{\n\tif ({thrown} !is _Native.__Refused) {{ {after} }}\n\tthrow {thrown}\n}}.also {{ _ -> {after} }}",
			indent_by(&call(&names.join(", ")), 1)
		);
		match vals.is_empty() {
			true => moving,
			false => format!("run {{\n{vals}{}\n}}", indent_by(&moving, 1)),
		}
	}

	fn fresh(&mut self, base: &str) -> String {
		loop {
			self.fresh += 1;
			let name = format!("{base}{}", self.fresh);
			if !self.params.contains(&name) {
				return name;
			}
		}
	}

	/// A C name without the prefix.
	fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// The Kotlin name of the C type `c`.
	fn class(&self, c: &str) -> String {
		self.classes.get(c).cloned().unwrap_or_else(|| pascal(self.bare(c)))
	}

	/// [`Gen::class`] through its `_` alias, as every type and constructor the generated
	/// code names is: a variant class nested in a sealed class shadows a bare name inside
	/// its body, and a field or parameter named as the package would shadow a qualifier.
	fn qualified(&self, c: &str) -> String {
		self.own(&self.class(c))
	}

	/// The Kotlin type `kt` without the qualifiers [`Gen::kt`] adds to builtins and the
	/// binding's own types, as it read before it qualified them.
	fn unqualified(&self, kt: &str) -> String {
		let mut out = String::new();
		let mut rest = kt;
		while !rest.is_empty() {
			let at_word = out
				.chars()
				.next_back()
				.is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != '.');
			if at_word
				&& let Some(after) = rest.strip_prefix('_')
				&& let ident = &after[..after
					.find(|c: char| !c.is_alphanumeric() && c != '_')
					.unwrap_or(after.len())]
				&& self.aliases.borrow().contains(ident)
			{
				rest = after;
			} else if at_word
				&& let Some(after) = rest.strip_prefix("kotlin.")
				&& after.starts_with(|c: char| c.is_ascii_uppercase())
				&& !after.starts_with("Pair")
				&& !after.starts_with("Triple")
			{
				rest = after;
			} else {
				let c = rest.chars().next().unwrap();
				out.push(c);
				rest = &rest[c.len_utf8()..];
			}
		}
		out
	}

	/// The top-level `name` of the binding's own, by its alias `_<name>`, which the file
	/// imports: no exported name, in Pascal or camel case, starts with `_` and a letter.
	fn own(&self, name: &str) -> String {
		self.aliases.borrow_mut().insert(name.to_string());
		format!("_{name}")
	}

	/// The top-level Kotlin name `what` takes, `name` unless that is taken.
	fn claim(&mut self, name: &str, what: String) -> String {
		abi::claim(&mut self.names, taken, name, what)
	}

	/// Whether a value of `ty` must compare through [`Gen::contents`] to match Rust's `==`: it holds
	/// a primitive array, which a data class compares by identity, or a float, which it
	/// compares by `Double.equals` after `===`, so NaN equals itself and -0.0 differs from 0.0.
	fn by_contents(&self, ty: &Type) -> bool {
		ty.holds_block() || self.abi.api.holds_float(ty)
	}

	/// Compare and hash every field, including maps and sets, by its contents.
	fn contents(name: &str, fields: &[String]) -> String {
		let this: Vec<_> = fields.iter().map(|f| format!("this.{f}")).collect();
		let equal: Vec<_> = fields
			.iter()
			.map(|f| format!("_eq.same(this.{f}, other.{f})"))
			.collect();
		format!(
			"\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {name} && {}\n\n\toverride fun hashCode(): kotlin.Int = _eq.hashOf({})\n",
			equal.join(" && "),
			this.join(", ")
		)
	}

	/// The class of a tuple of `n`: of one, of two or three that must compare by
	/// [`Gen::by_contents`], or past `Triple`. It is written once, its fields named as `Triple`'s.
	fn tuple(&mut self, n: usize) -> String {
		let name = format!("Tuple{n}");
		if self.tuples.insert(n) {
			let params: Vec<String> = (1..=n).map(|k| format!("T{k}")).collect();
			let fields: Vec<String> = (0..n).map(|k| format!("\tval {}: T{},\n", ordinal(k), k + 1)).collect();
			let contents = Self::contents(
				&format!("{name}<{}>", vec!["*"; n].join(", ")),
				&(0..n).map(ordinal).collect::<Vec<_>>(),
			);
			let clones = (0..n)
				.map(|i| format!("_eq.keyClone(this.{})", ordinal(i)))
				.collect::<Vec<_>>()
				.join(", ");
			let values = (0..n)
				.map(|i| format!("this.{}", ordinal(i)))
				.collect::<Vec<_>>()
				.join(", ");
			let args = (0..n).map(|i| format!("parts[{i}]")).collect::<Vec<_>>().join(", ");
			let _ = write!(
				self.types,
				"/** A tuple of {n}, as `Pair` and `Triple` are of two and three. */\ndata class {name}<{}>(\n{}) : _Keyable {{\n{contents}\n\t@rust2.std.RuntimeApi\n\toverride fun __keyClone(): kotlin.Any = {name}({clones})\n\t@rust2.std.RuntimeApi\n\toverride fun __keySnapshot(): _KeySnapshot = _eq.composite({name}::class.java, _listOf({values})) {{ parts -> {name}({args}) }}\n}}\n\n",
				params.join(", "),
				fields.concat(),
			);
		}
		name
	}

	/// The Kotlin class of a tuple of `elements`: `Pair` or `Triple`, unless an element
	/// must compare by [`Gen::by_contents`], which theirs cannot, else a `TupleN`.
	fn tuple_name(&self, elements: &[Type]) -> String {
		match elements.len() {
			2 | 3 if elements.iter().any(|e| self.by_contents(e)) => self.own(&format!("Tuple{}", elements.len())),
			2 => "kotlin.Pair".to_string(),
			3 => "kotlin.Triple".to_string(),
			n => self.own(&format!("Tuple{n}")),
		}
	}

	/// [`Gen::tuple_name`], declaring the `TupleN` it names.
	fn tuple_class(&mut self, elements: &[Type]) -> String {
		let name = self.tuple_name(elements);
		if !name.starts_with("kotlin.") {
			self.tuple(elements.len());
		}
		name
	}

	/// The Kotlin type of a tuple of `elements`, whose Kotlin types are `kts`.
	fn tuple_of(&mut self, elements: &[Type], kts: Vec<String>) -> String {
		format!("{}<{}>", self.tuple_class(elements), kts.join(", "))
	}

	/// The Kotlin type of `ty` as a value, owning what it holds.
	fn kt(&mut self, ty: &Type) -> String {
		let abi = self.abi;
		match &ty {
			// An `Arc` of an object is the object's handle.
			Type::Arc(inner) => self.kt(inner),
			Type::Result(ok, err) => format!("{}<{}, {}>", self.own("Result"), self.kt(ok), self.kt(err)),
			Type::ValueFuture(output) => format!("suspend () -> {}", self.kt(&output.ok)),
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Array(n) => Abi::array_class(*n),
			Type::Unit => "kotlin.Unit".to_string(),
			Type::Bool => "kotlin.Boolean".to_string(),
			Type::Int(int) => int_kt(*int),
			Type::NonZero(int) => format!("_{}", non_zero_class(*int)),
			Type::F32 => "kotlin.Float".to_string(),
			Type::F64 => "kotlin.Double".to_string(),
			Type::Char => "_Scalar".to_string(),
			Type::Str | Type::String => "_Str".to_string(),
			Type::Slice | Type::Vec | Type::Bytes => self.own("Bytes"),
			Type::Path | Type::PathBuf => self.own("PathBuf"),
			Type::U128 => "_U128".to_string(),
			Type::I128 => "_I128".to_string(),
			Type::NonZeroU128 => "_NonZeroU128".to_string(),
			Type::NonZeroI128 => "_NonZeroI128".to_string(),
			Type::Duration => self.own("Duration"),
			Type::SocketAddr(family) => self.own(&format!("SocketAddr{}", family_suffix(*family))),
			Type::IpAddr(family) => self.own(&format!("Ip{}Addr", family_suffix(*family).to_lowercase())),
			Type::List(..) if let Some(inner) = ty.block() => format!("kotlin.{}", block(inner).kt),
			Type::List(..) if let Some(native) = native(ty) => match native {
				Native::Map(key, value) => {
					format!("kotlin.collections.Map<{}, {}>", self.hash_key_ty(key), self.kt(value))
				}
				Native::Set(key) => format!("kotlin.collections.Set<{}>", self.hash_key_ty(key)),
			},
			Type::List(_, inner) => format!("kotlin.collections.List<{}>", self.kt(inner)),
			Type::Waker => self.own("Waker"),
			Type::Reader => "java.nio.channels.SeekableByteChannel".to_string(),
			Type::Future => "suspend () -> kotlin.Unit".to_string(),
			// A future whose output the call returns is of the function's own type parameter,
			// which Rust hands back as it got it; another's output Rust only drops.
			Type::PayloadFuture(true) => format!("suspend () -> {OUTPUT}"),
			Type::PayloadFuture(false) => "suspend () -> kotlin.Any?".to_string(),
			Type::Payload => OUTPUT.to_string(),
			Type::Jni(Jni::Object) => "kotlin.Any?".to_string(),
			Type::Jni(Jni::Env) => unreachable!("Kotlin passes no env of its own"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			// The `null` of an option of an option is its own `None`, so its inner one wraps.
			Type::Option(inner) if let Type::Option(value) = inner.base() => {
				format!("{}<{}>?", self.own("Option"), self.kt(value))
			}
			Type::Option(inner) => format!("{}?", self.kt(inner)),
			Type::Box(inner) | Type::Ref(_, inner) => self.kt(inner),
			Type::Record(i) => self.qualified(&abi.record(*i)),
			Type::Enum(i) => self.qualified(&abi.enumeration(*i)),
			Type::Object(i) => self.qualified(&abi.object(*i)),
			Type::Callback(i, _) => self.qualified(&abi.callback(*i)),
			Type::Closure(closure_) => {
				let (params, ret) = (&closure_.params, &closure_.ok);
				let params: Vec<String> = params.iter().map(|p| self.kt_param(p)).collect();
				format!("({}) -> {}", params.join(", "), self.kt(ret))
			}
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => self.qualified(&abi.range(ty)),
			Type::Tuple(elements) => {
				let kts: Vec<String> = elements.iter().map(|e| self.kt(e)).collect();
				self.tuple_of(elements, kts)
			}
		}
	}

	/// The public signature also distinguishes inputs the export interns.
	fn function_param(&mut self, p: &rust2_ir::ir::Param) -> String {
		match (p.interned, p.ty.base()) {
			(true, Type::Str) => self.own("StaticStr"),
			(true, Type::Slice) => self.own("StaticBytes"),
			_ => self.kt_param(&p.ty),
		}
	}

	/// The Kotlin type of a parameter of type `ty`, either way: one Rust writes back is a
	/// `Mut`.
	fn kt_param(&mut self, ty: &Type) -> String {
		match ty {
			Type::List(..) if let Some(inner) = ty.block() => format!("kotlin.{}", block(inner).kt),
			Type::List(..) if let Some(native) = native(ty) => match native {
				Native::Map(key, value) => {
					format!(
						"kotlin.collections.Map<{}, {}>",
						self.hash_key_ty(key),
						self.kt_param(value)
					)
				}
				Native::Set(key) => format!("kotlin.collections.Set<{}>", self.hash_key_ty(key)),
			},
			Type::List(_, inner) => format!("kotlin.collections.List<{}>", self.kt_param(inner)),
			Type::Option(inner) if let Type::Option(value) = inner.base() => {
				format!("{}<{}>?", self.own("Option"), self.kt_param(value))
			}
			Type::Option(inner) => format!("{}?", self.kt_param(inner)),
			Type::Ref(_, inner) if ty.written() => format!("{}<{}>", self.own("Mut"), self.kt_param(inner)),
			Type::Box(inner) | Type::Ref(_, inner) => self.kt_param(inner),
			Type::Tuple(elements) => {
				let kts: Vec<String> = elements.iter().map(|e| self.kt_param(e)).collect();
				self.tuple_of(elements, kts)
			}
			_ => self.kt(ty),
		}
	}

	/// Kotlin statements writing the Kotlin value `e` of type `ty` into the writer `w`.
	fn write_value(&mut self, ty: &Type, w: &str, e: &str) -> String {
		self.encode(ty, w, e, false)
	}

	/// [`Self::write_value`], marking in `w` each handle whose value the call takes if `moves`,
	/// for `{w}.abandon()` to close those once it returns, not whatever `e` holds by then.
	fn encode(&mut self, ty: &Type, w: &str, e: &str, moves: bool) -> String {
		let abi = self.abi;
		match ty {
			Type::Bool => format!("{w}.bool({e})"),
			Type::Int(int) => {
				let (method, _) = wire_int(*int);
				format!("{w}.{method}({})", to_signed(*int, e))
			}
			Type::NonZero(int) => {
				let (method, _) = wire_int(*int);
				format!("{w}.{method}({})", to_signed(*int, &format!("{e}.value")))
			}
			Type::F32 => format!("{w}.f32({e})"),
			Type::F64 => format!("{w}.f64({e})"),
			Type::Char => format!("{w}.i32({e}.value)"),
			Type::Str | Type::String => format!("{w}.str({e})"),
			Type::Path | Type::PathBuf => format!("{w}.path({e})"),
			Type::Slice | Type::Vec | Type::Bytes => format!("{w}.bytes({e})"),
			Type::U128 => format!("{w}.u128({e})"),
			Type::I128 => format!("{w}.i128({e})"),
			Type::NonZeroU128 => format!("{w}.u128({e}.value)"),
			Type::NonZeroI128 => format!("{w}.i128({e}.value)"),
			Type::Array(_) => format!("{w}.raw({e}.bytes)"),
			Type::Duration => format!("{w}.duration({e})"),
			Type::SocketAddr(family) => format!("{w}.socketAddr{}({e})", family_suffix(*family)),
			Type::IpAddr(family) => format!("{w}.ip{}Addr({e})", family_suffix(*family).to_lowercase()),
			// An array's length is checked where it converts, before the call.
			Type::List(c, _) if let Some(inner) = ty.block() => match c {
				Collection::Array(n) => {
					let l = self.fresh("l");
					format!(
						"{e}.let {{ {l} -> {}; {w}.block({}) }}",
						length(&format!("{l}.size"), *n),
						block(inner).signed(&l)
					)
				}
				_ => format!("{w}.block({})", block(inner).signed(e)),
			},
			// A map crosses as the list of its pairs, each key then its value.
			Type::List(..) if let Some(Native::Map(key, value)) = native(ty) => {
				let (l, v) = (self.fresh("l"), self.fresh("v"));
				let key = self.encode_key(key, w, &format!("{v}.key"), moves);
				let value = self.encode(value, w, &format!("{v}.value"), moves);
				format!("{e}.let {{ {l} -> {w}.i32({l}.size); for ({v} in {l}.entries) {{ {key}; {value} }} }}")
			}
			Type::List(c, inner) => {
				let (l, v) = (self.fresh("l"), self.fresh("v"));
				let item = if *c == Collection::HashSet {
					self.encode_key(inner, w, &v, moves)
				} else {
					self.encode(inner, w, &v, moves)
				};
				let checked = match c {
					Collection::Array(n) => format!("{}; ", length(&format!("{l}.size"), *n)),
					_ => String::new(),
				};
				format!("{e}.let {{ {l} -> {checked}{w}.i32({l}.size); for ({v} in {l}) {{ {item} }} }}")
			}
			Type::Option(inner) => match inner.base() {
				Type::Object(_) if moves && abi.moves(inner) => format!("{w}.moved({e}?.handle)"),
				Type::Object(_) => format!("{w}.handle({e}?.handle)"),
				base if Abi::is_buf(base) => self.encode(base, w, e, moves),
				// An option of an option is whether it is `Some`, then the inner one, which
				// Kotlin wraps.
				Type::Option(_) => {
					let v = self.fresh("v");
					let some = self.encode_wrapped(inner, w, &v, moves);
					format!("{e}.let {{ {v} -> if ({v} == null) {w}.bool(false) else {{ {w}.bool(true); {some} }} }}")
				}
				// None is a length of -1.
				Type::List(..) => {
					let v = self.fresh("v");
					let some = self.encode(inner, w, &v, moves);
					format!("{e}.let {{ {v} -> if ({v} == null) {w}.i32(-1) else {some} }}")
				}
				_ => {
					let v = self.fresh("v");
					let some = self.encode(inner, w, &v, moves);
					format!("{e}.let {{ {v} -> if ({v} == null) {w}.bool(false) else {{ {w}.bool(true); {some} }} }}")
				}
			},
			Type::Box(inner) => self.encode(inner, w, e, moves),
			// Borrowed, nothing in it moves.
			Type::Ref(_, inner) => self.write_value(inner, w, e),
			// Lent as a `&T` is: Rust moves an owned value into a new `Arc`, spending its handle.
			Type::Arc(inner) => self.write_value(inner, w, e),
			Type::Result(ok, err) => {
				let x = self.fresh("x");
				let mut side = |ty: &Type, field: &str| match ty {
					Type::Unit => String::new(),
					ty => format!("; {}", self.encode(ty, w, &format!("{x}.{field}"), moves)),
				};
				let (ok, err) = (side(ok, "value"), side(err, "error"));
				let class = self.own("Result");
				format!(
					"{e}.let {{ {x} -> when ({x}) {{ is {class}.Ok -> {{ {w}.bool(true){ok} }}; is {class}.Err -> {{ {w}.bool(false){err} }} }} }}"
				)
			}
			Type::Record(i) => format!("w_{}({w}, {e})", abi.record(*i)),
			Type::Enum(i) => match abi.api.enums[*i].plain() {
				true => format!("{w}.i32({e}.value)"),
				false => format!("w_{}({w}, {e})", abi.enumeration(*i)),
			},
			Type::Object(_) if moves && abi.moves(ty) => format!("{w}.moved({e}.handle)"),
			Type::Object(_) => format!("{w}.handle({e}.handle)"),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => format!("w_{}({w}, {e})", abi.range(ty)),
			Type::Tuple(elements) => {
				let t = self.fresh("t");
				let writes: Vec<String> = (elements.iter().enumerate())
					.map(|(k, ty)| self.encode(ty, w, &format!("{t}.{}", ordinal(k)), moves))
					.collect();
				format!("{e}.let {{ {t} -> {} }}", writes.join("; "))
			}
			other => unreachable!("{other:?} is never encoded"),
		}
	}

	/// [`Self::encode`] of `e`, the option `ty` inside another, which Kotlin holds as a
	/// `rust2.std.Option` rather than a nullable.
	fn encode_wrapped(&mut self, ty: &Type, w: &str, e: &str, moves: bool) -> String {
		let Type::Option(inner) = ty.base() else {
			unreachable!("{ty:?} is no option")
		};
		match inner.base() {
			// Its value is an option too, so `Some` holds a nullable or another wrapper.
			Type::Option(_) => {
				let some = self.encode(inner, w, &format!("{e}.value"), moves);
				format!(
					"if ({e} is {}.Some) {{ {w}.bool(true); {some} }} else {w}.bool(false)",
					self.own("Option")
				)
			}
			_ => self.encode(ty, w, &format!("{e}.getOrNull()"), moves),
		}
	}

	/// [`Self::read`] of the option `ty` inside another, as [`Self::encode_wrapped`] writes it.
	fn read_wrapped(&mut self, ty: &Type, r: &str, owned: bool) -> String {
		let Type::Option(inner) = ty.base() else {
			unreachable!("{ty:?} is no option")
		};
		let class = self.own("Option");
		match inner.base() {
			Type::Option(_) => format!(
				"(if ({r}.bool()) {class}.Some({}) else {class}.None)",
				self.read(inner, r, owned)
			),
			_ => format!("{class}.of({})", self.read(ty, r, owned)),
		}
	}

	/// A Kotlin expression reading a value of type `ty`, owned, from the reader `r`.
	fn read_value(&mut self, ty: &Type, r: &str) -> String {
		self.read(ty, r, true)
	}

	/// [`Self::read_value`], reading bytes as a `Bytes` Rust handed over if `owned`, or as
	/// a parameter's `ByteArray`, copied, if not.
	fn read(&mut self, ty: &Type, r: &str, owned: bool) -> String {
		let abi = self.abi;
		match ty {
			Type::Unit => "Unit".to_string(),
			// What its future returned, or what it threw, thrown again as the call's.
			Type::Payload => format!("(_Native.__payload({r}.i64()) as _Native.__Outcome).get()"),
			Type::Bool => format!("{r}.bool()"),
			Type::Int(int) => {
				let (method, _) = wire_int(*int);
				from_signed(*int, &format!("{r}.{method}()"))
			}
			Type::NonZero(int) => {
				let (method, _) = wire_int(*int);
				non_zero(*int, &from_signed(*int, &format!("{r}.{method}()")))
			}
			Type::F32 => format!("{r}.f32()"),
			Type::F64 => format!("{r}.f64()"),
			Type::Char => format!("_Scalar({r}.i32())"),
			Type::Str | Type::String => format!("{r}.str()!!"),
			Type::Path | Type::PathBuf => format!("{r}.path()!!"),
			Type::Slice | Type::Vec | Type::Bytes if owned => format!("{r}.owned()!!"),
			Type::Slice | Type::Vec | Type::Bytes => format!("{r}.lent()!!"),
			Type::U128 => format!("{r}.u128()"),
			Type::I128 => format!("{r}.i128()"),
			Type::NonZeroU128 => format!("_NonZeroU128({r}.u128())"),
			Type::NonZeroI128 => format!("_NonZeroI128({r}.i128())"),
			Type::Array(n) => format!("{}({r}.raw({n}))", Abi::array_class(*n)),
			Type::Duration => format!("{r}.duration()"),
			Type::SocketAddr(family) => format!("{r}.socketAddr{}()", family_suffix(*family)),
			Type::IpAddr(family) => format!("{r}.ip{}Addr()", family_suffix(*family).to_lowercase()),
			Type::List(..) if let Some(inner) = ty.block() => block(inner).read(r, &format!("{r}.i32()")),
			list @ Type::List(..) => self.read_list(list, r, &format!("{r}.i32()"), owned),
			Type::Option(inner) => match inner.base() {
				Type::Object(i) => {
					let class = self.qualified(&abi.object(*i));
					format!("{r}.i64().let {{ h -> if (h == 0L) null else {class}(h) }}")
				}
				Type::Str | Type::String => format!("{r}.str()"),
				Type::Path | Type::PathBuf => format!("{r}.path()"),
				list @ Type::List(..) if let Some(item) = list.block() => {
					let n = self.fresh("n");
					format!(
						"{r}.i32().let {{ {n} -> if ({n} < 0) null else {} }}",
						block(item).read(r, &n)
					)
				}
				list @ Type::List(..) => {
					let n = self.fresh("n");
					let list = self.read_list(list, r, &n, owned);
					format!("{r}.i32().let {{ {n} -> if ({n} < 0) null else {list} }}")
				}
				base if Abi::is_buf(base) && owned => format!("{r}.owned()"),
				base if Abi::is_buf(base) => format!("{r}.lent()"),
				Type::Option(_) => format!("(if ({r}.bool()) {} else null)", self.read_wrapped(inner, r, owned)),
				_ => format!("(if ({r}.bool()) {} else null)", self.read(inner, r, owned)),
			},
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.read(inner, r, owned),
			Type::Result(ok, err) => {
				let class = self.own("Result");
				format!(
					"(if ({r}.bool()) {class}.Ok({}) else {class}.Err({}))",
					self.read(ok, r, owned),
					self.read(err, r, owned)
				)
			}
			Type::Record(i) => format!("r_{}({r})", abi.record(*i)),
			Type::Enum(i) => match abi.api.enums[*i].plain() {
				true => format!("{}.of({r}.i32())", self.qualified(&abi.enumeration(*i))),
				false => format!("r_{}({r})", abi.enumeration(*i)),
			},
			Type::Object(i) => format!("{}({r}.i64())", self.qualified(&abi.object(*i))),
			Type::Waker => format!("_Native.__Returned({r}.i64())"),
			Type::Range(_) | Type::Bound(_) | Type::Bounds(_) => format!("r_{}({r})", abi.range(ty)),
			Type::Tuple(elements) => {
				let read: Vec<String> = elements.iter().map(|e| self.read(e, r, owned)).collect();
				format!("{}({})", self.tuple_class(elements), read.join(", "))
			}
			other => unreachable!("{other:?} is never decoded"),
		}
	}

	/// [`Self::read`] of the `n` items of `list`, no block: a `Map` or `Set` where [`native`]
	/// says, else a `List`.
	fn read_list(&mut self, list: &Type, r: &str, n: &str, owned: bool) -> String {
		match native(list) {
			Some(Native::Map(key, value)) => {
				let (key, value) = (self.read_key(key, r, owned), self.read(value, r, owned));
				format!("_map({n}, {{ {key} }}) {{ {value} }}")
			}
			Some(Native::Set(key)) => format!("_set({n}) {{ {} }}", self.read_key(key, r, owned)),
			None => {
				let Type::List(_, item) = list else {
					unreachable!("{list:?} is no list")
				};
				format!("_list({n}) {{ {} }}", self.read(item, r, owned))
			}
		}
	}

	/// The Kotlin value of the JNI scalar or `byte[]` `e`, of IR type `ty` and C type `c`,
	/// which Rust returned or lent. A lent object is wrapped as lent, and lent bytes are a
	/// parameter's, copied; returned bytes cross as their owner, unless text.
	fn lift(&mut self, ty: &Type, c: &Ty, e: &str, lent: bool) -> String {
		match c {
			Ty::Void => e.to_string(),
			Ty::Bool | Ty::F32 | Ty::F64 => e.to_string(),
			Ty::Char => format!("_Scalar({e})"),
			Ty::Int(int) => match ty.base() {
				Type::NonZero(_) => non_zero(*int, &from_signed(*int, e)),
				_ => from_signed(*int, e),
			},
			Ty::Enum(name) => format!("{}.of({e})", self.qualified(name)),
			Ty::Waker => format!("_Native.__Returned({e})"),
			Ty::Handle { name, .. } => {
				let class = self.qualified(name);
				let wrap = |h: &str| match lent {
					true => format!("{class}({h}, true)"),
					false => format!("{class}({h})"),
				};
				match ty.base() {
					Type::Option(_) => format!("{e}.let {{ h -> if (h == 0L) null else {} }}", wrap("h")),
					_ => wrap(e),
				}
			}
			Ty::Struct(name)
				if let Some(opaque) = opaque_of(self.abi, c)
					&& one_word(&opaque) =>
			{
				let class = self.qualified(name);
				self.made(&class, &opaque, &[e.to_string()])
			}
			Ty::Buf => match (copied(ty), matches!(ty.base(), Type::Option(_)), lent) {
				(Some(true), true, _) => format!("{e}?.let {{ _Str.of(it) }}"),
				(Some(true), false, _) => format!("_Str.of({e}!!)"),
				(Some(false), true, _) => format!("{e}?.let {{ {}.of(it) }}", self.own("PathBuf")),
				(Some(false), false, _) => format!("{}.of({e}!!)", self.own("PathBuf")),
				(None, true, true) => format!("{e}?.let {{ {}(it) }}", self.own("Bytes")),
				(None, false, true) => format!("{}({e}!!)", self.own("Bytes")),
				(None, true, false) => format!("_Native.owned({e})"),
				(None, false, false) => format!("_Native.owned({e})!!"),
			},
			_ => {
				let r = self.fresh("r");
				let read = self.read(&strip_refs(ty), &r, !lent);
				format!("_Native.__Reader({e}).let {{ {r} -> {read} }}")
			}
		}
	}

	/// The Kotlin expression passing `e` of type `ty` back to Rust as the C type `c`, as a
	/// callback or closure returns it: a scalar, a string's bytes, an opaque value's word
	/// or words, or any other value encoded.
	fn lower_ret(&mut self, c: &Ty, ty: &Type, e: &str) -> String {
		match c {
			Ty::Int(int) => match ty.base() {
				Type::NonZero(_) => to_signed(*int, &format!("{e}.value")),
				_ => to_signed(*int, e),
			},
			Ty::Char => format!("{e}.value"),
			Ty::Buf => format!("{e}.bytes"),
			Ty::Struct(_)
				if let Some(opaque) = opaque_of(self.abi, c)
					&& one_word(&opaque) =>
			{
				format!("{e}.{}", holders(&opaque)[0])
			}
			Ty::Struct(_) => {
				let w = self.fresh("w");
				let write = self.write_value(ty, &w, e);
				format!("_Native.__Writer().use {{ {w} -> {write}; {w}.finish() }}")
			}
			_ => e.to_string(),
		}
	}

	/// How the glue reads what Kotlin encoded for the C parameter `c`: Rust takes the buffers
	/// of one passed by value, unless it only copies them into a loan's storage.
	fn reading(&self, c: &Ty) -> &'static str {
		match self.lending || matches!(c, Ty::In(_)) {
			true => "new",
			false => "taking",
		}
	}

	/// How Kotlin passes the value `e` of IR type `ty` as the C parameter `c`, named
	/// `name` in C, and how the glue takes it. `callback` names the parameter's closure
	/// trampoline, if one.
	fn arg(&mut self, ty: &Type, c: &Ty, e: &str, n: &mut usize, trampoline: Option<&str>) -> Arg {
		let abi = self.abi;
		let mut arg = Arg::default();
		let p = format!("p{n}");
		*n += 1;
		// A block crosses JNI as the primitive array of its width, copied in one call.
		if let (Ty::Struct(_), Some(inner)) = (c, ty.base().block()) {
			let b = block(inner);
			arg.jni.push(b.jni);
			arg.native.push(b.signed.to_string());
			// An array's length is checked where it converts, before the call.
			arg.exprs.push(match ty.base() {
				Type::List(Collection::Array(n), _) => b.signed(&format!("{e}.also {{ {} }}", length("it.size", *n))),
				_ => b.signed(e),
			});
			arg.rust_pre
				.push(format!("let b{p} = rt::block::<{}>(env, {p});", b.rust));
			arg.rust_args.push(format!("rt::list(&b{p})"));
			return arg;
		}
		let (jni, native) = jni_type(self.abi, c, ty);
		arg.jni.push(jni);
		arg.native.push(native.to_string());
		match c {
			Ty::Slot(_) => unreachable!("a setter passes its slot itself"),
			Ty::View(_) | Ty::Ref(_) | Ty::BytesRef | Ty::StrRef => {
				unreachable!("only C's `_ref` twins take a `std_ref`")
			}
			Ty::Bool => {
				arg.exprs.push(e.to_string());
				arg.rust_args.push(p);
			}
			Ty::Int(int) => {
				arg.exprs.push(match ty.base() {
					Type::NonZero(_) => to_signed(*int, &format!("{e}.value")),
					_ => to_signed(*int, e),
				});
				arg.rust_args.push(from_jni(*int, &p));
			}
			Ty::F32 | Ty::F64 => {
				arg.exprs.push(e.to_string());
				arg.rust_args.push(p);
			}
			Ty::Char => {
				arg.exprs.push(format!("{e}.value"));
				arg.rust_args.push(format!("{p} as u32"));
			}
			Ty::Enum(_) => {
				arg.exprs.push(format!("{e}.value"));
				arg.rust_args.push(p);
			}
			// A local reference, which the native call lends.
			Ty::Jni(_) => {
				arg.exprs.push(e.to_string());
				arg.rust_args.push(format!("{p} as _"));
			}
			Ty::Handle { .. } => {
				let h = self.fresh("h");
				let option = matches!(ty.base(), Type::Option(_));
				arg.open.push(match option {
					true => format!("_Native.hold({e}?.handle) {{ {h} ->"),
					false => format!("{e}.handle.hold {{ {h} ->"),
				});
				// Taken by value, the value moves out, leaving the handle only to free.
				if abi.moves(ty) {
					arg.after.push(match option {
						true => format!("{e}?.handle?.abandon()"),
						false => format!("{e}.handle.abandon()"),
					});
				}
				arg.exprs.push(h);
				arg.rust_args.push(format!("{p} as usize as _"));
			}
			Ty::StaticStr | Ty::StaticBytes => {
				arg.exprs.push(format!("{e}.bytes"));
				arg.rust_pre.push(format!("let b{p} = rt::bytes(env, {p});"));
				arg.rust_args.push(match c {
					Ty::StaticStr => format!("rt::text(&b{p})"),
					_ => format!("crate::rt::Buf::view(b{p}.as_deref().unwrap_or_default())"),
				});
			}
			// Text crosses as a `Str`'s UTF-8, copied out of the JVM and read as text unchecked
			// (and copied again where Rust takes a `String`), and a path as its bytes, copied once
			// into a buffer Rust takes.
			Ty::Buf if let Some(text) = copied(ty) => {
				arg.exprs.push(match matches!(ty.base(), Type::Option(_)) {
					true => format!("{e}?.bytes"),
					false => format!("{e}.bytes"),
				});
				arg.rust_pre.push(format!("let b{p} = rt::bytes(env, {p});"));
				arg.rust_args.push(match text {
					true => format!("rt::text(&b{p})"),
					// What only reads it leaves it to free.
					false if self.lending => {
						arg.rust_pre.push(format!("let b{p} = rt::Held(rt::buf(b{p}));"));
						format!("b{p}.0")
					}
					false => format!("rt::buf(b{p})"),
				});
			}
			// Bytes cross as what holds them, Rust's owner or 0, where they start, and how
			// many, or -1 for none: Rust takes a copy of Kotlin's, or shares its own.
			Ty::Buf => {
				arg.jni
					.splice(arg.jni.len() - 1.., ["jobject", "jlong", "jint", "jint"]);
				arg.native.splice(
					arg.native.len() - 1..,
					["Any?", "Long", "Int", "Int"].map(str::to_string),
				);
				let (q, r, s) = (format!("p{n}"), format!("p{}", *n + 1), format!("p{}", *n + 2));
				*n += 3;
				arg.exprs.extend(match matches!(ty.base(), Type::Option(_)) {
					true => [
						format!("{e}?.held"),
						format!("{e}?.owner ?: 0L"),
						format!("{e}?.start ?: 0"),
						format!("{e}?.size ?: -1"),
					],
					false => [
						format!("{e}.held"),
						format!("{e}.owner"),
						format!("{e}.start"),
						format!("{e}.size"),
					],
				});
				let passed = format!("unsafe {{ rt::passed(env, {p}, {q}, {r}, {s}) }}");
				// What only reads them leaves them to free.
				let (passed, b) = match self.lending {
					true => (format!("rt::Held({passed})"), format!("b{p}.0")),
					false => (passed, format!("b{p}")),
				};
				arg.rust_pre.push(format!("let b{p} = {passed};"));
				arg.rust_args.push(b);
			}
			Ty::Struct(name) if matches!(ty.base(), Type::Callback(..)) => {
				arg.exprs.push(e.to_string());
				arg.rust_args.push(format!(
					"crate::{name} {{ vtable: &VTABLE_{name}, data: rt::global(env, {p}) }}"
				));
			}
			// A record crosses as its scalars, and its other fields encoded into one `byte[]`;
			// an opaque value as the words Kotlin holds it in; an `Option` of either as whether
			// it is `Some`, then the value's, zero for `None`. Only while the call's JVM
			// parameters stay within the 255 slots a method takes, which a word always does.
			Ty::Struct(_) | Ty::In(_)
				if let Some((i, option)) = direct_record(ty)
					&& let Some(left) = self
						.room
						.checked_sub((weight(abi, i) + usize::from(option)).saturating_sub(c_slots(c))) =>
			{
				self.room = left;
				arg.jni.clear();
				arg.native.clear();
				*n -= 1;
				let (w, r) = (self.fresh("w"), format!("r{p}"));
				// The encoded fields' writes can run Kotlin code, such as a custom `List`'s
				// iterator, before the scalars are read: a `Mut`'s value is read once, first.
				let raw = e;
				let held = rest(abi, i) && raw.contains('.');
				let snap = match held {
					true => self.fresh("v"),
					false => raw.to_string(),
				};
				let e = snap.as_str();
				let mut writes = Vec::new();
				let value = match option {
					false => self.flat_in(i, e, (&mut arg, n), (&w, &mut writes), &r),
					// Each of the value's scalars reads it through `o`, bound only when `Some`.
					true => {
						let some = format!("p{n}");
						*n += 1;
						arg.jni.push("jboolean");
						arg.native.push("Boolean".to_string());
						arg.exprs.push(format!("{e} != null"));
						let o = self.fresh("o");
						let start = arg.exprs.len();
						let value = self.flat_in(i, &o, (&mut arg, n), (&w, &mut writes), &r);
						for (expr, native) in arg.exprs[start..].iter_mut().zip(&arg.native[start..]) {
							*expr = format!("({e}?.let {{ {o} -> {expr} }} ?: {})", zero(native));
						}
						if !writes.is_empty() {
							writes = vec![format!("{e}?.let {{ {o} ->\n{}\n}}", writes.join("\n"))];
						}
						let option = match c {
							Ty::In(inner) => inner,
							c => c,
						};
						let Ty::Struct(option) = option else {
							unreachable!("an option crosses as its struct")
						};
						format!(
							"crate::{option} {{ some: {some}, value: if {some} {{ {value} }} else {{ unsafe {{ std::mem::zeroed() }} }} }}"
						)
					}
				};
				if rest(abi, i) {
					// Then the arrays and text the rest names, which Rust copies from once.
					let (b, q) = (format!("p{n}"), format!("p{}", *n + 1));
					*n += 2;
					arg.jni.extend(["jbyteArray", "jobjectArray"]);
					arg.native
						.extend(["ByteArray", "kotlin.Array<Any?>?"].map(str::to_string));
					arg.open.push(format!("_Native.__Writer().use {{ {w} ->"));
					if held {
						arg.inside.push(format!("val {e} = {raw}"));
					}
					arg.inside.extend(writes);
					arg.exprs.push(format!("{w}.finish()"));
					arg.exprs.push(format!("{w}.refs()"));
					arg.rust_pre.push(format!(
						"let b{p} = rt::bytes(env, {b}).unwrap_or_default();\n\t\tlet mut {r} = rt::Reader::{}(env, &b{p}, {q});",
						self.reading(c)
					));
				}
				arg.rust_pre.push(format!("let a{p} = {value};"));
				arg.rust_args.push(match c {
					Ty::In(_) => format!("&a{p}"),
					_ => format!("a{p}"),
				});
			}
			Ty::U128 | Ty::Duration | Ty::SocketAddr(_) | Ty::IpAddr(_) | Ty::Struct(_) | Ty::In(_) => {
				let w = self.fresh("w");
				// Taken by value, each object in a list moves out, as one passed alone does: the
				// writer closes those it encoded, as a callback may change the list meanwhile.
				let moves = abi.moves(ty);
				if moves {
					arg.after.push(format!("{w}.abandon()"));
				}
				arg.open.push(format!("_Native.__Writer().use {{ {w} ->"));
				let value = self.encode(ty, &w, e, moves);
				arg.inside.push(value);
				// Then the arrays and text it names, which Rust copies from once.
				arg.jni.push("jobjectArray");
				arg.native.push("kotlin.Array<Any?>?".to_string());
				let q = format!("p{n}");
				*n += 1;
				arg.exprs.push(format!("{w}.finish()"));
				arg.exprs.push(format!("{w}.refs()"));
				arg.rust_pre.push(format!(
					"let b{p} = rt::bytes(env, {p}).unwrap_or_default();\n\t\tlet mut r{p} = rt::Reader::{}(env, &b{p}, {q});",
					self.reading(c)
				));
				arg.rust_pre.push(format!("let a{p} = r{p}.get();"));
				arg.rust_args.push(match c {
					Ty::In(_) => format!("&a{p}"),
					_ => format!("a{p}"),
				});
			}
			Ty::Fn(..) => {
				let trampoline = trampoline.expect("a closure has its trampoline");
				arg.exprs.push(e.to_string());
				arg.rust_args.push(format!("Some({trampoline})"));
				match ty {
					// Rust keeps it past the call, until it frees it, from any thread.
					Type::Closure(closure) if closure.kept => {
						arg.rust_args.push(format!("rt::global(env, {p})"));
						arg.rust_args.push("Some(rt::free_global)".to_string());
					}
					_ => {
						arg.rust_pre.push(format!("let g{p} = rt::Global::new(env, {p});"));
						arg.rust_args.push(format!("g{p}.0"));
					}
				}
			}
			Ty::Waker => {
				arg.exprs.push(e.to_string());
				arg.rust_args.push(format!("rt::waker(env, {p})"));
			}
			// Lent for the call, so held no longer.
			Ty::ForeignReader => {
				self.reads = true;
				arg.exprs.push(e.to_string());
				arg.rust_pre.push(format!("let g{p} = rt::Global::new(env, {p});"));
				arg.rust_args.push(format!("rt::reader(g{p}.0)"));
			}
			// Run in the caller's context when it suspends, as Rust holds it no longer than the
			// call's future.
			Ty::ForeignFuture | Ty::PayloadFuture | Ty::ValueFuture(_) => {
				let context = match self.suspends {
					true => "_context()",
					false => "_noContext",
				};
				let output = match ty {
					Type::ValueFuture(output) => Some(abi.output(output)),
					_ => None,
				};
				arg.exprs.push(match (c, &output) {
					(Ty::ForeignFuture, _) => format!("_Native.__Pollable({e}, {context})"),
					// It ends with how Rust's ready poll sets what it ended with.
					(Ty::ValueFuture(_), Some(stem)) => {
						format!(
							"_Native.__Pollable(_Native.{}({e}), {context})",
							settable(self.bare(stem))
						)
					}
					// Whatever it ends with is its payload, a throw included.
					_ => format!("_Native.__Pollable({e}, {context}, true)"),
				});
				arg.rust_args.push(match (c, &output) {
					(Ty::ForeignFuture, _) => format!("rt::future(env, {p})"),
					(Ty::ValueFuture(future), Some(stem)) => format!(
						"{{ let f = rt::future(env, {p}); crate::{future} {{ poll: Some(rt::poll_value::<crate::{}>), free: f.free, data: f.data }} }}",
						Abi::output_slot(stem)
					),
					_ => format!("rt::payload_future(env, {p})"),
				});
			}
			// A value's `&mut self` is handed back, through `&self`.
			Ty::Void | Ty::Future(_) | Ty::Payload | Ty::Poll | Ty::Status | Ty::Out(_) | Ty::InOut(_) | Ty::Data => {
				unreachable!("{c:?} is no parameter Kotlin passes")
			}
		}
		arg
	}

	fn write(&mut self) {
		let prefix = &self.abi.prefix;
		let unwind = &self.unwind.clone();
		self.native("__copy_ref",&[("jlong","Long");4],("jbyteArray","ByteArray"),&format!("let mut status=0;\n\t\tlet raw=rt::loan(p0, p1, p2, p3);\n\t\tlet buf=crate::{unwind}_{prefix}_ref_bytes(crate::rt::BytesRef {{raw}}, &mut status);\n\t\tif status != 0 {{return rt::refuse(env,status,\"Ref.copy\");}}\n\t\trt::owned(env,buf)"));
		let abi = self.abi;
		let api = abi.api;
		let five = ("jlongArray", "kotlin.LongArray");
		self.native(
			"__str_as_ref",
			&[("jbyteArray", "ByteArray"), five],
			("()", "Unit"),
			&format!(
				"let buf = rt::buf(rt::bytes(env, p0));\n\t\trt::lent_buf(env, p1, crate::{unwind}_{prefix}_str_as_ref(buf).bytes, buf.owner);"
			),
		);
		self.native(
			"__buf_as_ref",
			&[("jobject", "Any?"), ("jlong", "Long"), ("jint", "Int"), ("jint", "Int"), five],
			("()", "Unit"),
			&format!(
				"let buf = rt::copied(env, p0, p1, p2, p3);\n\t\trt::lent_buf(env, p4, crate::{unwind}_{prefix}_buf_as_ref(buf), buf.owner);"
			),
		);
		self.native(
			"__buf_free",
			&[("jlong", "Long"); 3],
			("()", "Unit"),
			&format!(
				"crate::{unwind}_{prefix}_buf_free(crate::rt::Buf {{ ptr: p0 as usize as _, len: p1 as usize, owner: p2 as usize as _ }})"
			),
		);

		self.write_key_arrays();
		if abi.ranges.values().any(|ty| matches!(ty, Type::Bound(_))) {
			self.types.push_str(
				"/** What a range's start or end bound does: nothing, include its value, or exclude it. */\nenum class Bound {\n\tUNBOUNDED,\n\tINCLUDED,\n\tEXCLUDED,\n}\n\n",
			);
		}
		for (c, ty) in &abi.ranges.clone() {
			self.range(c, ty);
		}
		for c in abi.options.clone().keys() {
			self.glue_option(c);
		}
		for (c, elements) in &abi.tuples.clone() {
			self.glue_tuple(c, elements);
		}
		for (c, (ok, err)) in &abi.results.clone() {
			self.glue_result(c, ok, err);
		}
		for (c, n) in &abi.arrays {
			let class = Abi::array_class(*n);
			let _ = write!(
				self.types,
				"/** A Rust `[u8; {n}]`: exactly {n} bytes, copied in and out, so it never changes. */\nclass {class}(bytes: ByteArray) {{\n\tinternal val bytes: ByteArray = bytes.copyOf()\n\n\tinit {{\n\t\tkotlin.require(bytes.size == {n}) {{ \"${{bytes.size}} bytes, not {n}\" }}\n\t}}\n\n\toperator fun get(index: Int): Byte = bytes[index]\n\n\tfun toByteArray(): ByteArray = bytes.copyOf()\n\n\toverride fun equals(other: Any?): Boolean = other is {class} && bytes.contentEquals(other.bytes)\n\n\toverride fun hashCode(): Int = bytes.contentHashCode()\n\n\toverride fun toString(): String = bytes.joinToString(\"\") {{ \"%02x\".format(it) }}\n}}\n\n"
			);
			let _ = write!(
				self.glue,
				"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tSelf {{ items: r.get() }}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\tw.put(self.items);\n\t}}\n}}\n\n"
			);
		}
		// The JVM getter of each constant only some targets have, or of a `usize` or `isize`,
		// which is never `const`, which no top-level function's JVM name may take.
		let mut getters = Vec::new();
		for constant in &api.constants {
			let name = self.bare(&abi.name(&constant.path)).to_uppercase();
			let wrapped = matches!(constant.value, Literal::Int(Int::Usize | Int::Isize, _));
			if wrapped || !api.everywhere(constant.on) {
				getters.push(jvm_name(&format!("val {name}")));
			}
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			let (ty, value) = match constant.value {
				Literal::Bool(b) => ("Boolean".to_string(), b.to_string()),
				Literal::Int(int @ (Int::Usize | Int::Isize), v) => {
					(int_kt(int), format!("{}({})", int_kt(int), int_literal(int, v)))
				}
				Literal::Int(int, v) => (kt_int(int).to_string(), int_literal(int, v)),
			};
			// A `USize` or `ISize` is a value class, which is never `const`, whose getter Kotlin
			// mangles, so it is pinned beside Java's, which returns it as its class.
			let wrapped = matches!(constant.value, Literal::Int(Int::Usize | Int::Isize, _));
			let getter = jvm_name(&format!("val {name}"));
			let pinned = match wrapped {
				true => format!("\t@kotlin.jvm.JvmName(\"{getter}-kotlin\")\n"),
				false => String::new(),
			};
			// One only some targets have throws on any other, as a function would.
			let mut declared = match (api.everywhere(constant.on), wrapped) {
				(true, false) => format!("const val {name}: {ty} = {value}"),
				(true, true) => format!("val {name}: {ty}\n{pinned}\tget() = {value}"),
				(false, _) => format!(
					"val {name}: {ty}\n{pinned}\tget() {{\n\t\t_Native.check({}uL, \"{}\")\n\t\treturn {value}\n\t}}",
					constant.on.0 & api.all().0,
					abi.constant(&constant.path)
				),
			};
			if wrapped {
				let _ = write!(
					declared,
					"\n\n/** [{name}] as Java reads it, as its class. */\n@get:kotlin.jvm.JvmName(\"{getter}\")\ninternal val `{name}-java`: {ty}?\n\tget() = {name}"
				);
			}
			self.by_crate
				.entry(constant.home.krate.clone())
				.or_default()
				.push(self.top.len());
			self.top.push(format!(
				"{}{declared}\n\n",
				docs(&constant.docs, constant.deprecated.as_deref(), "")
			));
		}
		for (stem, output) in &abi.outputs {
			self.slot_output(stem, output);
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
		let named = self.names(&functions, (None, None), Place::Static, |declared| {
			let name = declared.split_once(' ').map_or(declared, |(_, name)| name);
			taken(name) || self.names.contains_key(name)
		});
		let jvm = self.jvm_named(&api.functions, (None, None), &named, &getters);
		for ((function, name), jvm) in api.functions.iter().zip(&named).zip(&jvm) {
			if let Some((code, bridge)) = self.function(function, (None, None), Place::Static, (name, jvm), &[]) {
				let start = self.top.len();
				self.top
					.extend([code].into_iter().chain(bridge).map(|code| code + "\n"));
				self.by_crate
					.entry(function.home.krate.clone())
					.or_default()
					.extend(start..self.top.len());
			}
		}
		// Writing one may borrow another.
		while let Some(ty) = self.unwritten.pop() {
			self.loan(&ty);
		}
		for (name, ty) in &self.exceptions.clone() {
			let kt = self.kt(ty);
			let message = "error.toString()";
			let (annotations, members, statics) = self.java_fields(name, &[("error", &kt, Some(ty))]);
			let mut body = vec![format!("\toverride val message: String\n\t\tget() = {message}\n")];
			body.extend(members.iter().map(|m| indent(m)));
			if !statics.is_empty() {
				let statics: Vec<String> = statics.iter().map(|s| indent_by(s, 2)).collect();
				body.push(format!("\tcompanion object {{\n{}\t}}\n", statics.join("\n")));
			}
			let _ = write!(
				self.types,
				"/** A `{kt}` Rust returned as an error. */\nclass {name}({}val error: {kt}) : Exception() {{\n{}}}\n\n",
				annotations[0],
				body.join("\n")
			);
		}
	}

	/// A Kotlin data class for a range, bound, or pair of bounds, and its codec.
	fn range(&mut self, c: &str, ty: &Type) {
		let name = self.class(c);
		let (fields, write, read): (Vec<(&str, String, Option<Type>)>, _, _) = match ty {
			Type::Range(int) => {
				let kt = int_kt(*int);
				let (m, _) = wire_int(*int);
				(
					vec![
						("start", kt.to_string(), Some(Type::Int(*int))),
						("end", kt.to_string(), Some(Type::Int(*int))),
					],
					format!(
						"w.{m}({}); w.{m}({})",
						to_signed(*int, "v.start"),
						to_signed(*int, "v.end")
					),
					format!(
						"{name}({}, {})",
						from_signed(*int, &format!("r.{m}()")),
						from_signed(*int, &format!("r.{m}()"))
					),
				)
			}
			Type::Bound(int) => {
				let kt = int_kt(*int);
				let (m, _) = wire_int(*int);
				(
					vec![
						("kind", "Bound".to_string(), None),
						("value", kt.to_string(), Some(Type::Int(*int))),
					],
					format!("w.i32(v.kind.ordinal); w.{m}({})", to_signed(*int, "v.value")),
					format!(
						"{name}(Bound.entries[r.i32()], {})",
						from_signed(*int, &format!("r.{m}()"))
					),
				)
			}
			Type::Bounds(int) => {
				let bound = self.abi.range(&Type::Bound(*int));
				let class = self.class(&bound);
				(
					vec![("start", class.clone(), None), ("end", class, None)],
					format!("w_{bound}(w, v.start); w_{bound}(w, v.end)"),
					format!("{name}(r_{bound}(r), r_{bound}(r))"),
				)
			}
			other => unreachable!("{other:?} is no range"),
		};
		let typed: Vec<(&str, &str, Option<&Type>)> = (fields.iter())
			.map(|(field, kt, ty)| (*field, kt.as_str(), ty.as_ref()))
			.collect();
		let (annotations, members, statics) = self.java_fields(&name, &typed);
		let params: Vec<String> = (fields.iter().zip(&annotations))
			.map(|((field, kt, _), annotation)| format!("{annotation}val {field}: {kt}"))
			.collect();
		// Java's getters for value-class fields, and its factory.
		let mut body: Vec<String> = members.iter().map(|m| indent(m)).collect();
		if matches!(ty, Type::Bound(_)) {
			body.push(format!("\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {name} && kind == other.kind && (kind == Bound.UNBOUNDED || value == other.value)\n\n\toverride fun hashCode(): kotlin.Int = 31 * kind.hashCode() + if (kind == Bound.UNBOUNDED) 0 else value.hashCode()\n"));
		}
		if !statics.is_empty() {
			let statics: Vec<String> = statics.iter().map(|s| indent_by(s, 2)).collect();
			body.push(format!("\tcompanion object {{\n{}\t}}\n", statics.join("\n")));
		}
		let body = match body.is_empty() {
			true => String::new(),
			false => format!(" {{\n{}}}", body.join("\n")),
		};
		let _ = write!(self.types, "data class {name}({}){body}\n\n", params.join(", "));
		self.top.push(format!(
			"internal fun w_{c}(w: _Native.__Writer, v: {name}) {{\n\t{write}\n}}\n\ninternal fun r_{c}(r: _Native.__Reader): {name} = {read}\n\n"
		));
	}

	/// The glue's codec for an option struct.
	fn glue_option(&mut self, c: &str) {
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tlet some: bool = r.get();\n\t\tSelf {{ some, value: if some {{ r.get() }} else {{ unsafe {{ std::mem::zeroed() }} }} }}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\tw.put(self.some);\n\t\tif self.some {{\n\t\t\tw.put(self.value);\n\t\t}}\n\t}}\n}}\n\n"
		);
	}

	/// The glue's codec for a `Result` struct: whether it is `Ok`, then its value or its
	/// error, of which a `()` is none.
	fn glue_result(&mut self, c: &str, ok: &Type, err: &Type) {
		let field = |ty: &Type, name: &str| (*ty != Type::Unit).then(|| name.to_string());
		let (value, error) = (field(ok, "value"), field(err, "error"));
		let read = |some: &Option<String>, other: &Option<String>| {
			let mut fields = vec!["ok".to_string()];
			fields.extend(some.iter().map(|f| format!("{f}: r.get()")));
			fields.extend(other.iter().map(|f| format!("{f}: unsafe {{ std::mem::zeroed() }}")));
			fields.join(", ")
		};
		let write = |ty: &Type, f: &Option<String>| match f {
			Some(f) => format!("{};", put(ty, &format!("self.{f}"))),
			None => String::new(),
		};
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tlet ok: bool = r.get();\n\t\tmatch ok {{\n\t\t\ttrue => Self {{ {} }},\n\t\t\tfalse => Self {{ {} }},\n\t\t}}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\tw.put(self.ok);\n\t\tmatch self.ok {{\n\t\t\ttrue => {{ {} }}\n\t\t\tfalse => {{ {} }}\n\t\t}}\n\t}}\n}}\n\n",
			read(&value, &error),
			read(&error, &value),
			write(ok, &value),
			write(err, &error),
		);
	}

	/// The glue's codec for a tuple struct, field by field.
	fn glue_tuple(&mut self, c: &str, elements: &[Type]) {
		let fields: Vec<String> = (0..elements.len()).map(|n| format!("_{n}: r.get()")).collect();
		let puts: String = (elements.iter().enumerate())
			.map(|(n, ty)| format!("\t\t{};\n", put(ty, &format!("self._{n}"))))
			.collect();
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tSelf {{ {} }}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n{puts}\t}}\n}}\n\n",
			fields.join(", ")
		);
	}

	/// The members a type's std traits export beyond Kotlin's own: `toString` from
	/// `Display`, `debug` from `Debug`, and a companion's `default` from `Default`, with
	/// `clone` and `equals` for an object. `this_c` is the C name, and `object` whether
	/// it holds a handle.
	fn traits(&mut self, ty: &Type, c: &str, t: crate::ir::Traits, body: &mut Vec<String>, statics: &mut Vec<String>) {
		let class = self.qualified(c);
		// Its name as a failed check's error says it.
		let shown_class = self.class(c);
		let bare = self.bare(c).to_string();
		let u = format!("{}_{c}", self.unwind);
		let u_ = rust2_c::abi::stem(&u);
		let object = matches!(ty, Type::Object(_));
		let opaque = match ty {
			Type::Record(i) => self.abi.api.records[*i].opaque,
			_ => None,
		};
		// Whether `n` opaque values cross as their words within the 255 JVM slots a method
		// takes, or else encoded.
		let fits = |n: u64| opaque.is_some_and(|o| 2 * n * o.words() <= 255);
		// The receiver as the glue takes it: a handle, held for the call, an opaque value's
		// words, or encoded, which the glue reads first.
		let mut pre = String::new();
		let (params, open, arg, rust_self): (Vec<(&str, &str)>, _, _, _) = match (object, opaque) {
			(true, _) => (
				vec![("jlong", "Long")],
				"handle.hold { h ->".to_string(),
				"h".to_string(),
				"p0 as usize as _".to_string(),
			),
			(false, Some(opaque)) if fits(1) => {
				let words: Vec<String> = (0..opaque.words()).map(|k| format!("p{k}")).collect();
				(
					vec![("jlong", "Long"); words.len()],
					"run {".to_string(),
					holders(&opaque).join(", "),
					format!("&{}", from_kotlin(&opaque, &words)),
				)
			}
			(false, _) => {
				let write = self.write_value(ty, "w", "this");
				pre = "let b = rt::bytes(env, p0).unwrap_or_default();\n\t\tlet mut r = rt::Reader::new(env, &b, p1);\n\t\t".to_string();
				(
					vec![("jbyteArray", "ByteArray"), ("jobjectArray", "kotlin.Array<Any?>?")],
					format!("_Native.__Writer().use {{ w ->\n\t\t{write}"),
					"w.finish(), w.refs()".to_string(),
					"&r.get()".to_string(),
				)
			}
		};
		// Each borrows its handles shared, throwing a failed check.
		let status = self.abi.value_status(ty);
		let checked = |call: &str, name: &str, then: &str| match status {
			true => format!(
				"{pre}let mut status = 0;\n\t\tlet ret = {}, &mut status);\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"{name}\");\n\t\t}}\n\t\t{then}",
				call.strip_suffix(')').expect("a call")
			),
			false => format!("{pre}let ret = {call};\n\t\t{then}"),
		};
		let unary = |g: &mut Self, suffix: &str, member: &str, sig: &str| {
			g.native(
				&format!("{bare}_{suffix}"),
				&params,
				("jbyteArray", "ByteArray?"),
				&checked(
					&format!("crate::{u_}_{suffix}({rust_self})"),
					&format!("{shown_class}.{member}"),
					"rt::owned(env, ret)",
				),
			);
			format!("\t{sig} = {open}\n\t\t_Native.{bare}_{suffix}({arg})!!.decodeToString()\n\t}}\n")
		};
		// The hash agreeing with an `equals` through Rust's `PartialEq`: Rust's own `Hash`,
		// folded as `Long.hashCode` folds it, or else one for every value.
		let hash_code = |g: &mut Self| {
			if !t.hash {
				return "\t/** One for every value: Rust's `PartialEq` comes with no `Hash`. */\n\toverride fun hashCode(): kotlin.Int = 0\n".to_string();
			}
			let call = format!("crate::{u_}_hash({rust_self})");
			let body = checked(&call, &format!("{shown_class}.hashCode"), "ret as jlong");
			g.native(&format!("{bare}_hash"), &params, ("jlong", "Long"), &body);
			format!(
				"\t/** Rust's `Hash`, as `Long.hashCode` folds it. */\n\toverride fun hashCode(): kotlin.Int = {open}\n\t\t_Native.{bare}_hash({arg}).hashCode()\n\t}}\n"
			)
		};
		let shown = self.abi.api.shown(ty);
		let members = [
			(t.display, "Display", "toString"),
			(t.debug, "Debug", "debug"),
			(object && t.clone, "Clone", "clone"),
			(t.eq, "PartialEq", "equals"),
			(t.eq && t.hash, "Hash", "hashCode"),
			(t.ord != Order::None, "PartialOrd", "partialCompareTo"),
			(t.ord == Order::Total, "Ord", "compareTo"),
			(t.default, "Default", "default"),
			(object, "Drop", "close"),
		];
		for (_, t, member) in members.into_iter().filter(|(has, ..)| *has) {
			rust2_c::keys::trait_member(&mut self.locked, shown, t, member);
		}
		if t.display {
			// Final, so a data class variant of a sealed class keeps it rather than making
			// its own.
			body.push(unary(
				self,
				"to_string",
				"toString",
				"final override fun toString(): kotlin.String",
			));
		}
		// A value class's member is Java's through a static of its companion taking the
		// value, as [`Gen::function`] bridges one.
		let value = opaque.is_some_and(|o| word(&o));
		let bridge = |member: &str, others: usize, ret: &str| {
			let typed: Vec<String> = (0..others).map(|k| format!(", _{k}: {class}?")).collect();
			let args: Vec<String> = (0..others).map(|k| format!("_{k}!!")).collect();
			format!(
				"\t\t/** [{member}] as Java calls it, passing each value class as its class. */\n\t\t@kotlin.jvm.JvmStatic\n\t\t@kotlin.jvm.JvmName(\"{member}\")\n\t\tinternal fun `{member}-java`(_v: {class}?{}): {ret} = _v!!.{member}({})\n",
				typed.concat(),
				args.join(", ")
			)
		};
		if t.debug {
			let modifier = matches!(ty, Type::Object(i) if self.abi.refable(*i))
				.then_some("override ")
				.unwrap_or("");
			body.push(unary(
				self,
				"debug",
				"debug",
				&format!("/** Rust's `Debug` form. */\n\t{modifier}fun debug(): kotlin.String"),
			));
			if value {
				statics.push(bridge("debug", 0, "kotlin.String"));
			}
		}
		if object && t.clone {
			self.native(
				&format!("{bare}_clone"),
				&[("jlong", "Long")],
				("jlong", "Long"),
				&checked(
					&format!("crate::{u_}_clone(p0 as usize as _)"),
					&format!("{shown_class}.clone"),
					"ret as usize as jlong",
				),
			);
			body.push(format!(
				"\t/** A new handle to a clone. */\n\tfun clone(): {class} = handle.hold {{ h -> {class}(_Native.{bare}_clone(h)) }}\n"
			));
		}
		// A custom key calls the Rust traits without overriding ordinary value equality.
		if !object && opaque.is_none() && self.key_kind(ty) == keys::Kind::Wrapped && !(t.derived_eq && t.derived_hash)
		{
			let rust = checked(
				&format!("crate::{u_}_eq(&r.get(), &r.get())"),
				&format!("{shown_class}.equals"),
				"ret",
			);
			self.native(&format!("{bare}_eq"), &params, ("jboolean", "Boolean"), &rust);
			let other = self.write_value(ty, "w", "other");
			body.push(format!(
				"\tinternal fun __keyEq(other: {class}): kotlin.Boolean = {open}\n\t\t{other}\n\t\t_Native.{bare}_eq({arg})\n\t}}\n"
			));
			body.push(hash_code(self).replace("override fun hashCode()", "internal fun __keyHash()"));
		}
		// An opaque value in one word compares by it. The rest compare through Rust.
		if let Some(opaque) = opaque.filter(|opaque| t.eq && !word(opaque)) {
			let holders = holders(&opaque);
			let (params, rust, kt) = match fits(2) {
				true => {
					let words: Vec<String> = (0..2 * holders.len()).map(|k| format!("p{k}")).collect();
					let (a, b) = words.split_at(holders.len());
					let others: Vec<String> = holders.iter().map(|h| format!("other.{h}")).collect();
					(
						vec![("jlong", "Long"); words.len()],
						format!(
							"crate::{u_}_eq(&{}, &{})",
							from_kotlin(&opaque, a),
							from_kotlin(&opaque, b)
						),
						format!("_Native.{bare}_eq({}, {})", holders.join(", "), others.join(", ")),
					)
				}
				false => {
					let (this, other) = (self.write_value(ty, "w", "this"), self.write_value(ty, "w", "other"));
					(
						vec![("jbyteArray", "ByteArray"), ("jobjectArray", "kotlin.Array<Any?>?")],
						"{ let b = rt::bytes(env, p0).unwrap_or_default(); let mut r = rt::Reader::new(env, &b, p1); crate::{u_}_eq(&r.get(), &r.get()) }".replace("{u_}", u_),
						format!("_Native.__Writer().use {{ w -> {this}; {other}; _Native.{bare}_eq(w.finish(), w.refs()) }}"),
					)
				}
			};
			self.native(&format!("{bare}_eq"), &params, ("jboolean", "Boolean"), &rust);
			let hash = hash_code(self);
			body.push(format!(
				"\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {class} && {kt}\n\n{hash}"
			));
		}
		if object && t.eq {
			let rust = checked(
				&format!("crate::{u_}_eq(p0 as usize as _, p1 as usize as _)"),
				&format!("{shown_class}.equals"),
				"ret",
			);
			let params = [("jlong", "Long"), ("jlong", "Long")];
			self.native(&format!("{bare}_eq"), &params, ("jboolean", "Boolean"), &rust);
			let hash = hash_code(self);
			let borrowed = if let Type::Object(i) = ty
				&& let Some([r, ..]) = self.capabilities.get(i)
			{
				format!("\n\t\tis {r} -> other.equals(this)")
			} else {
				String::new()
			};
			body.push(format!(
				"\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = when (other) {{\n\t\tis {class} -> handle.hold {{ a -> other.handle.hold {{ b -> _Native.{bare}_eq(a, b) }} }}{borrowed}\n\t\telse -> false\n\t}}\n\n{hash}"
			));
		}
		// Rust's `partial_cmp` as `partialCompareTo`, null when unordered, and with `Ord` its
		// `cmp` as `Comparable`'s `compareTo`, except an enum class's, which Kotlin makes
		// final by ordinal: of both handles, or of both values encoded.
		let plain = matches!(ty, Type::Enum(i) if self.abi.api.enums[*i].plain());
		for &(_, suffix) in rust2_c::header::comparisons(t.ord) {
			let member = suffix == "cmp";
			// An object with borrows compares through what each of them is too.
			if member && plain || matches!(ty, Type::Object(i) if self.capabilities.contains_key(i)) {
				continue;
			}
			let (params, call, kt): (Vec<(&str, &str)>, _, _) = match object {
				true => (
					vec![("jlong", "Long"); 2],
					(String::new(), format!("crate::{u_}_{suffix}(p0 as usize as _, p1 as usize as _)")),
					format!("handle.hold {{ a -> other.handle.hold {{ b -> _Native.{bare}_{suffix}(a, b) }} }}"),
				),
				false => (
					vec![("jbyteArray", "ByteArray"), ("jobjectArray", "kotlin.Array<Any?>?")],
					(
						"let b = rt::bytes(env, p0).unwrap_or_default();\n\t\tlet mut r = rt::Reader::new(env, &b, p1);\n\t\tlet (x, y) = (r.get(), r.get());\n\t\t".to_string(),
						format!("crate::{u_}_{suffix}(&x, &y)"),
					),
					format!(
						"_Native.__Writer().use {{ w -> {}; {}; _Native.{bare}_{suffix}(w.finish(), w.refs()) }}",
						self.write_value(ty, "w", "this"),
						self.write_value(ty, "w", "other")
					),
				),
			};
			let (pre, call) = call;
			let rust = match status {
				true => format!(
					"{pre}let mut status = 0;\n\t\tlet ret = {}, &mut status);\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"{shown_class}.{}\");\n\t\t}}\n\t\tret as jint",
					call.strip_suffix(')').expect("a call"),
					match member {
						true => "compareTo",
						false => "partialCompareTo",
					}
				),
				false => format!("{pre}let ret = {call};\n\t\tret as jint"),
			};
			self.native(&format!("{bare}_{suffix}"), &params, ("jint", "Int"), &rust);
			// The boxed class implements `Comparable` through a bridge javac does not resolve
			// `compareTo` to, so Java calls it as another member.
			if value {
				statics.push(match member {
					true => bridge("compareTo", 1, "kotlin.Int"),
					false => bridge("partialCompareTo", 1, "kotlin.Int?"),
				});
			}
			body.push(match member {
				true => format!(
					"\t/** Rust's `Ord`: -1, 0, or 1 as this is less than, equal to, or greater than `other`. */\n\toverride fun compareTo(other: {class}): kotlin.Int = {kt}\n"
				),
				false => format!(
					"\t/** Rust's `PartialOrd`: -1, 0, or 1 as this is less than, equal to, or greater than `other`, or null when the two are unordered. */\n\tfun partialCompareTo(other: {class}): kotlin.Int? = {kt}.takeIf {{ it != 2 }}\n"
				),
			});
		}
		if t.default {
			let (jni, native, rust, lift) = match ty {
				Type::Object(_) => (
					"jlong",
					"Long",
					format!("crate::{u_}_default() as usize as jlong"),
					format!("{class}(_Native.{bare}_default())"),
				),
				Type::Enum(i) if self.abi.api.enums[*i].plain() => (
					"jint",
					"Int",
					format!("crate::{u_}_default()"),
					format!("{class}.of(_Native.{bare}_default())"),
				),
				_ => (
					"jbyteArray",
					"ByteArray",
					format!("let mut w = rt::Writer::default();\n\t\tw.put(crate::{u_}_default());\n\t\tw.array(env)"),
					self.read_value(ty, &format!("_Native.__Reader(_Native.{bare}_default())")),
				),
			};
			self.native(&format!("{bare}_default"), &[], (jni, native), &rust);
			// Java reserves `default`, and passes a value class as its class.
			let jvm = match value {
				true => "default-kotlin",
				false => "default_",
			};
			statics.push(format!(
				"\t\t/** Rust's `Default`. */\n\t\t@kotlin.jvm.JvmStatic\n\t\t@kotlin.jvm.JvmName(\"{jvm}\")\n\t\tfun default(): {class} = {lift}\n"
			));
			if value {
				statics.push(format!(
					"\t\t/** [default] as Java calls it, returning the value as its class. */\n\t\t@kotlin.jvm.JvmStatic\n\t\t@kotlin.jvm.JvmName(\"default_\")\n\t\tinternal fun `default-java`(): {class}? = default()\n"
				));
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
		let named = field_names(&record.fields);
		let fields: Vec<(String, String)> = (record.fields.iter().zip(&named))
			.map(|(f, field)| {
				rust2_c::keys::field(&mut self.locked, &record.shown, &f.name, field);
				(field.clone(), self.kt(&f.ty))
			})
			.collect();
		let mut body = Vec::new();
		let mut statics = Vec::new();
		self.traits(&ty, &c, record.traits, &mut body, &mut statics);
		let mut members: Vec<String> = fields.iter().map(|(f, _)| format!("val {f}")).collect();
		if let Some(opaque) = record.opaque {
			members.extend(holders(&opaque).iter().map(|h| format!("val {h}")));
		}
		let owner = Ty::Struct(c.clone());
		let (own_members, own_statics) = (names(&body), names(&statics));
		let methods = self.methods_named(
			&record.methods,
			(Some(&owner), Some(&ty)),
			|place, declared| match place {
				Place::Member => members.iter().chain(&own_members).any(|m| m == declared),
				Place::Static => own_statics.iter().any(|m| m == declared),
				Place::Loan => unreachable!("a borrow's methods are named as its value's are"),
			},
		);
		let class = self.qualified(&c);
		let typed: Vec<(&str, &str, Option<&Type>)> = (fields.iter().zip(&record.fields))
			.map(|((field, kt), f)| (field.as_str(), kt.as_str(), Some(&f.ty)))
			.collect();
		let (annotations, java_members, java_statics) = match record.opaque {
			Some(_) => (vec![String::new(); fields.len()], Vec::new(), Vec::new()),
			None => self.java_fields(&class, &typed),
		};
		// A data class's `componentN`, which Kotlin declares for each field, and the factory
		// Java makes one by, which takes its name before any Rust function.
		let components = (1..=fields.len()).map(|n| format!("component{n}"));
		let jvm_taken: Vec<String> = (members.iter().map(|m| jvm_name(m)))
			.chain(components)
			.chain(jvm_names(&body))
			.chain(jvm_names(&statics))
			.chain(jvm_names(&java_statics))
			.collect();
		let jvm = self.jvm_named(&record.methods, (Some(&owner), Some(&ty)), &methods, &jvm_taken);
		self.lend_methods(&ty, &owner, &record.methods, (&methods, &jvm));
		for ((method, member), jvm) in record.methods.iter().zip(&methods).zip(&jvm) {
			if self.on_loan(method, &owner) == OnLoan::Only {
				continue;
			}
			let place = match method.receiver {
				Some(_) => Place::Member,
				None => Place::Static,
			};
			// What the type declares before it, which its name keeps apart from.
			let own = match method.receiver {
				Some(_) => (members.iter().cloned()).chain(names(&body)).collect(),
				None => names(&statics),
			};
			if let Some(code) = self.function(method, (Some(&owner), Some(&ty)), place, (member, jvm), &own) {
				put_function(
					code,
					place,
					record.opaque.is_some_and(|o| word(&o)),
					&mut body,
					&mut statics,
				);
			}
		}
		if self.key_kind(&ty) == keys::Kind::Wrapped {
			let class = self.qualified(&c);
			body.push(self.snapshot(&ty, &class, &record.fields, &named));
		}
		// A data class compares arrays by identity and floats by their bits, and Rust both by IEEE `==`.
		if record.fields.iter().any(|f| self.by_contents(&f.ty)) {
			let fields: Vec<_> = fields.iter().map(|(field, _)| field.clone()).collect();
			body.push(Self::contents(&name, &fields));
		}
		body.extend(java_members.iter().map(|m| indent(m)));
		statics.extend(java_statics.iter().map(|s| indent_by(s, 2)));
		members.extend(body.iter().filter_map(|b| member_name(b)));
		self.distinct(&rust, &members);
		self.distinct(&rust, &names(&statics));
		if !statics.is_empty() {
			body.push(format!("\tcompanion object {{\n{}\t}}\n", statics.join("\n")));
		}
		let comment = docs(&record.docs, record.deprecated.as_deref(), "");
		let body = match body.is_empty() {
			true => String::new(),
			false => format!(" {{\n{}}}", body.join("\n")),
		};
		let mut supers = comparable(record.traits.ord, &name, " : ");
		if let Some(opaque) = record.opaque {
			self.opaque(&c, &name, &opaque, &comment, &supers, &body);
			return;
		}
		self.key_interface(&ty, &mut supers);
		// A call reads one as it is.
		if abi.views.values().any(|(view, _)| *view == owner) {
			supers.push_str(if supers.is_empty() { " : " } else { ", " });
			let _ = write!(supers, "{}<{class}>", self.own("Arg"));
		}
		match fields.is_empty() {
			true => {
				let _ = write!(
					self.types,
					"{comment}class {name}{supers} {}\n\n",
					match body.is_empty() {
						true => format!(
							"{{\n\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {name}\n\n\toverride fun hashCode(): kotlin.Int = 0\n}}"
						),
						false => body.replacen(
							" {\n",
							&format!(
								" {{\n\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {name}\n\n\toverride fun hashCode(): kotlin.Int = 0\n\n"
							),
							1
						),
					}
				);
			}
			false => {
				let params: Vec<String> = (fields.iter().zip(&record.fields).zip(&annotations))
					.map(|(((f, kt), field), annotation)| {
						format!(
							"{}\t{annotation}val {f}: {kt},",
							docs(&field.docs, field.deprecated.as_deref(), "\t")
						)
					})
					.collect();
				let _ = write!(
					self.types,
					"{comment}data class {name}(\n{}\n){supers}{body}\n\n",
					params.join("\n")
				);
			}
		}
		// The codec.
		let writes: Vec<String> = (record.fields.iter().zip(&named))
			.map(|(f, field)| self.write_value(&f.ty, "w", &format!("v.{field}")))
			.collect();
		let reads: Vec<String> = record.fields.iter().map(|f| self.read_value(&f.ty, "r")).collect();
		self.top.push(format!(
			"internal fun w_{c}(w: _Native.__Writer, v: {name}) {{\n{}}}\n\ninternal fun r_{c}(r: _Native.__Reader): {name} = {name}({})\n\n",
			writes.iter().map(|w| format!("\t{w}\n")).collect::<String>(),
			reads.join(", ")
		));
		let fields: Vec<String> = (0..record.fields.len()).map(|n| format!("f{n}: r.get()")).collect();
		let puts: String = record
			.fields
			.iter()
			.enumerate()
			.map(|(n, f)| format!("\t\t{};\n", put(&f.ty, &format!("self.f{n}"))))
			.collect();
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tlet _ = &r;\n\t\tSelf {{ {} }}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\tlet _ = &w;\n{puts}\t}}\n}}\n\n",
			fields.join(", ")
		);
	}

	/// What plain Java needs of the data class `class`'s `fields`, each its Kotlin name, type,
	/// and IR type, where an inline class may hold it: the annotation each field's property
	/// takes, which pins the getter Kotlin would mangle for an unsigned one; the members its
	/// body gains, a getter of each value class's as its class; and the companion's statics, a
	/// factory `of` where Kotlin compiles its constructor to a synthetic one Java cannot call,
	/// as it does for one taking an inline class. Each is unindented.
	fn java_fields(
		&self,
		class: &str,
		fields: &[(&str, &str, Option<&Type>)],
	) -> (Vec<String>, Vec<String>, Vec<String>) {
		let api = self.abi.api;
		let (mut annotations, mut members) = (Vec::new(), Vec::new());
		let (mut params, mut args) = (Vec::new(), Vec::new());
		for (k, &(field, kt, ty)) in fields.iter().enumerate() {
			let getter = jvm_name(&format!("val {field}"));
			let field = field.trim_matches('`');
			let (inline, boxed) = ty.map_or((false, false), |ty| (inline(api, ty), boxed(api, ty)));
			// A value class's own getter returns its bits, so is pinned beside Java's.
			annotations.push(match (inline, boxed) {
				(_, true) => format!("@get:kotlin.jvm.JvmName(\"{getter}-kotlin\") "),
				(true, false) => format!("@get:kotlin.jvm.JvmName(\"{getter}\") "),
				(false, false) => String::new(),
			});
			if boxed {
				members.push(format!(
					"/** [{field}] as Java reads it, as its class. */\n@get:kotlin.jvm.JvmName(\"{getter}\")\ninternal val `{field}-java`: {kt}?\n\tget() = this.`{field}`\n"
				));
			}
			let (optional, unwrap) = match boxed {
				true => ("?", "!!"),
				false => ("", ""),
			};
			params.push(format!("_{k}: {kt}{optional}"));
			args.push(format!("_{k}{unwrap}"));
		}
		let factory = fields.iter().any(|(_, _, ty)| ty.is_some_and(|ty| inline(api, ty)));
		let statics = factory
			.then(|| {
				format!(
					"/** A [{class}] of each field, as Java makes one, passing each value class as its class. */\n@kotlin.jvm.JvmStatic\n@kotlin.jvm.JvmName(\"of\")\ninternal fun `of-java`({}): {class} = {class}({})\n",
					params.join(", "),
					args.join(", ")
				)
			})
			.into_iter()
			.collect();
		(annotations, members, statics)
	}

	/// An opaque value's class, `name` in Kotlin and `c` in C, and its codec: a value class
	/// over the `Long` it fits in with no padding, or else a class of a `Long` for each of
	/// its words, which compares through Rust's `PartialEq`, so one that does not escape
	/// allocates nothing. Only Rust makes one.
	fn opaque(&mut self, c: &str, name: &str, opaque: &Opaque, docs: &str, supers: &str, body: &str) {
		let words = opaque.words();
		let holders = holders(opaque);
		// Set after a constructor of none, as a constructor of a parameter each would pass
		// the 255 JVM slots a method takes past 127 words.
		let fields: String = holders
			.iter()
			.map(|h| format!("\t@kotlin.jvm.JvmField internal var {h}: Long = 0L\n"))
			.collect();
		let (head, body) = match word(opaque) {
			true => (
				format!("@kotlin.jvm.JvmInline\nvalue class {name} internal constructor(internal val bits: Long)"),
				body.to_string(),
			),
			false => (
				format!("class {name} internal constructor()"),
				match body.is_empty() {
					true => format!(" {{\n{fields}}}"),
					false => body.replacen(" {\n", &format!(" {{\n{fields}\n"), 1),
				},
			),
		};
		let write: String = holders.iter().map(|h| format!("\tw.i64(v.{h})\n")).collect();
		let read = self.made(name, opaque, &vec!["r.i64()".to_string(); holders.len()]);
		let _ = write!(self.types, "{docs}{head}{supers}{body}\n\n");
		self.top.push(format!(
			"internal fun w_{c}(w: _Native.__Writer, v: {name}) {{\n{write}}}\n\ninternal fun r_{c}(r: _Native.__Reader): {name} = {read}\n\n"
		));
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\trt::read_words::<_, {words}>(r)\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\trt::write_words::<_, {words}>(w, self);\n\t}}\n}}\n\n"
		);
	}

	/// The Kotlin expression making the opaque value of class `class` from the `Long`
	/// expressions `words`, evaluated in order.
	fn made(&mut self, class: &str, opaque: &Opaque, words: &[String]) -> String {
		if word(opaque) {
			return format!("{class}({})", words[0]);
		}
		let v = self.fresh("v");
		let sets: Vec<String> = holders(opaque)
			.iter()
			.zip(words)
			.map(|(h, w)| format!("{v}.{h} = {w}"))
			.collect();
		// Through the alias, which no exported member's name takes, as a member `also` would
		// win over the extension.
		format!("{class}()._also {{ {v} -> {} }}", sets.join("; "))
	}

	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		self.on = e.on;
		let c = abi.enumeration(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&e.path, &e.args);
		let ty = Type::Enum(i);
		let mut body = Vec::new();
		let mut statics = Vec::new();
		self.traits(&ty, &c, e.traits, &mut body, &mut statics);
		let owner = abi.ty(&ty);
		let (own_members, own_statics) = (names(&body), names(&statics));
		let methods = self.methods_named(&e.methods, (Some(&owner), Some(&ty)), |place, declared| match place {
			Place::Member => own_members.iter().any(|m| m == declared),
			Place::Static => own_statics.iter().any(|m| m == declared),
			Place::Loan => unreachable!("a borrow's methods are named as its value's are"),
		});
		// What a Kotlin enum declares on the JVM: its own statics, and `Enum`'s final methods.
		let synthesized = match e.plain() {
			true => &[
				"values",
				"valueOf",
				"getEntries",
				"name",
				"ordinal",
				"compareTo",
				"getDeclaringClass",
			][..],
			false => &[],
		};
		let jvm_taken: Vec<String> = (synthesized.iter().map(|s| s.to_string()))
			.chain(jvm_names(&body))
			.chain(jvm_names(&statics))
			.collect();
		let jvm = self.jvm_named(&e.methods, (Some(&owner), Some(&ty)), &methods, &jvm_taken);
		self.lend_methods(&ty, &owner, &e.methods, (&methods, &jvm));
		for ((method, member), jvm) in e.methods.iter().zip(&methods).zip(&jvm) {
			if self.on_loan(method, &owner) == OnLoan::Only {
				continue;
			}
			let place = match method.receiver {
				Some(_) => Place::Member,
				None => Place::Static,
			};
			// What the type declares before it, which its name keeps apart from.
			let own = match method.receiver {
				Some(_) => names(&body),
				None => names(&statics),
			};
			if let Some(code) = self.function(method, (Some(&owner), Some(&ty)), place, (member, jvm), &own) {
				put_function(code, place, false, &mut body, &mut statics);
			}
		}
		let mut members: Vec<String> = body.iter().filter_map(|b| member_name(b)).collect();
		let wrapped = self.key_kind(&ty) == keys::Kind::Wrapped;
		let mut supers = if e.plain() {
			String::new()
		} else {
			comparable(e.traits.ord, &name, " : ")
		};
		self.key_interface(&ty, &mut supers);
		if e.plain() {
			if wrapped {
				body.push(self.snapshot(&ty, &name, &[], &[]));
			}
			members.push("fun of".to_string());
			members.push("val value".to_string());
			self.distinct(&rust, &members);
			// An entry the library's target lacks is refused as it crosses, when its value is read.
			let names = variant_names(e);
			let entries: Vec<String> = (e.variants.iter().zip(&names))
				.map(|(v, entry)| {
					rust2_c::keys::variant(&mut self.locked, &e.shown, &v.name, &format!("{name}.{entry}"));
					match abi.api.everywhere(v.on) {
						true => format!("\t{entry}({}),", v.discriminant),
						false => format!(
							"\t{entry}({}) {{\n\t\toverride val value: Int\n\t\t\tget() = super.value.also {{ _Native.check({}uL, \"{c}.{}\") }}\n\t}},",
							v.discriminant,
							v.on.0 & abi.api.all().0,
							v.name
						),
					}
				})
				.collect();
			let open = match e.variants.iter().all(|v| abi.api.everywhere(v.on)) {
				true => "",
				false => "open ",
			};
			let cases: Vec<String> = (e.variants.iter().zip(&names))
				.map(|(v, entry)| format!("\t\t\t{} -> {entry}", v.discriminant))
				.collect();
			statics.push(format!(
				"\t\tinternal fun of(value: Int): {name} = when (value) {{\n{}\n\t\t\telse -> error(\"{c}: an invalid value\")\n\t\t}}\n",
				cases.join("\n")
			));
			let entries = entries.join("\n");
			let entries = entries.strip_suffix(',').unwrap_or(&entries);
			let _ = write!(
				self.types,
				"{}enum class {name}(internal {open}val value: Int){supers} {{\n{entries};\n\n{}\tcompanion object {{\n{}\t}}\n}}\n\n",
				docs(&e.docs, e.deprecated.as_deref(), ""),
				body.iter().map(|b| format!("{b}\n")).collect::<String>(),
				statics.join("\n")
			);
			return;
		}
		let mut variants = Vec::new();
		let mut writes = Vec::new();
		let mut reads = Vec::new();
		let mut glue_reads = Vec::new();
		let mut glue_writes = Vec::new();
		for (n, (variant, vname)) in e.variants.iter().zip(variant_names(e)).enumerate() {
			rust2_c::keys::variant(&mut self.locked, &e.shown, &variant.name, &format!("{name}.{vname}"));
			members.push(format!("class {vname}"));
			let names = field_names(&variant.fields);
			let kts: Vec<String> = (variant.fields.iter().zip(&names))
				.map(|(f, field)| {
					rust2_c::keys::variant_field(&mut self.locked, &e.shown, &variant.name, &f.name, field);
					self.kt(&f.ty)
				})
				.collect();
			let typed: Vec<(&str, &str, Option<&Type>)> = (names.iter().zip(&kts).zip(&variant.fields))
				.map(|((field, kt), f)| (field.as_str(), kt.as_str(), Some(&f.ty)))
				.collect();
			let (annotations, java_members, java_statics) = self.java_fields(&vname, &typed);
			let fields: Vec<String> = (names.iter().zip(&kts).zip(&annotations))
				.map(|((field, kt), annotation)| format!("{annotation}val {field}: {kt}"))
				.collect();
			let mut write = vec![format!("w.i32({n})")];
			// A value of a variant the library's target lacks is refused as it crosses.
			if !abi.api.everywhere(variant.on) {
				let on = variant.on.0 & abi.api.all().0;
				write.insert(0, format!("_Native.check({on}uL, \"{c}.{}\")", variant.name));
			}
			for (f, field) in variant.fields.iter().zip(&names) {
				write.push(self.write_value(&f.ty, "w", &format!("v.{field}")));
			}
			let pattern = if variant.fields.is_empty() { "" } else { "is " };
			let branch = match write.as_slice() {
				[one] => one.clone(),
				_ => format!("{{\n\t\t\t{}\n\t\t}}", write.join("\n\t\t\t")),
			};
			writes.push(format!("\t\t{pattern}{name}.{vname} -> {branch}"));
			let read: Vec<String> = variant.fields.iter().map(|f| self.read_value(&f.ty, "r")).collect();
			match variant.fields.is_empty() {
				true => {
					let body = if wrapped {
						format!(" {{\n{}\t}}", indent(&self.snapshot(&ty, &vname, &[], &[])))
					} else {
						String::new()
					};
					variants.push(format!("\tdata object {vname} : {name}(){body}\n"));
					reads.push(format!("\t\t{n} -> {name}.{vname}"));
					glue_reads.push(format!(
						"\t\t\t{n} => Self {{ tag, u: unsafe {{ std::mem::zeroed() }} }},"
					));
				}
				false => {
					let mut inner: Vec<String> = Vec::new();
					if wrapped {
						inner.push(indent(&self.snapshot(&ty, &vname, &variant.fields, &names)));
					}
					if variant.fields.iter().any(|f| self.by_contents(&f.ty)) {
						inner.push(indent(&Self::contents(&vname, &names)));
					}
					inner.extend(java_members.iter().map(|m| indent_by(m, 2)));
					if !java_statics.is_empty() {
						let statics: Vec<String> = java_statics.iter().map(|s| indent_by(s, 3)).collect();
						inner.push(format!("\t\tcompanion object {{\n{}\t\t}}\n", statics.join("\n")));
					}
					let body = match inner.is_empty() {
						true => String::new(),
						false => format!(" {{\n{}\t}}", inner.join("\n")),
					};
					variants.push(format!(
						"\tdata class {vname}({}) : {name}(){body}\n",
						fields.join(", ")
					));
					reads.push(format!("\t\t{n} -> {name}.{vname}({})", read.join(", ")));
					let payload = abi::payload(&c, &variant.name);
					let fields: Vec<String> = (0..variant.fields.len()).map(|k| format!("f{k}: r.get()")).collect();
					glue_reads.push(format!(
						"\t\t\t{n} => Self {{ tag, u: crate::{c}_union {{ v{n}: crate::{payload} {{ {} }} }} }},",
						fields.join(", ")
					));
					let puts: Vec<String> = variant
						.fields
						.iter()
						.enumerate()
						.map(|(k, f)| format!("{};", put(&f.ty, &format!("p.f{k}"))))
						.collect();
					glue_writes.push(format!(
						"\t\t\t{n} => {{\n\t\t\t\tlet p = unsafe {{ self.u.v{n} }};\n\t\t\t\t{}\n\t\t\t}}",
						puts.join("\n\t\t\t\t")
					));
				}
			}
		}
		self.distinct(&rust, &members);
		self.distinct(&rust, &names(&statics));
		if !statics.is_empty() {
			body.push(format!("\tcompanion object {{\n{}\t}}\n", statics.join("\n")));
		}
		let mut all = variants;
		all.extend(body);
		let _ = write!(
			self.types,
			"{}sealed class {name}{} {{\n{}}}\n\n",
			docs(&e.docs, e.deprecated.as_deref(), ""),
			supers,
			all.join("\n")
		);
		self.top.push(format!(
			"internal fun w_{c}(w: _Native.__Writer, v: {name}) {{\n\twhen (v) {{\n{}\n\t}}\n}}\n\ninternal fun r_{c}(r: _Native.__Reader): {name} = when (r.i32()) {{\n{}\n\telse -> error(\"{c}: an invalid tag\")\n}}\n\n",
			writes.join("\n"),
			reads.join("\n").replace("\t\t", "\t")
		));
		let _ = write!(
			self.glue,
			"impl Wire for crate::{c} {{\n\tfn read(r: &mut Reader<'_>) -> Self {{\n\t\tlet tag: i32 = r.get();\n\t\tmatch tag {{\n{}\n\t\t\t_ => crate::rt::fail(\"jni\", \"an enum's tag is invalid\"),\n\t\t}}\n\t}}\n\n\tfn write(self, w: &mut Writer) {{\n\t\tw.put(self.tag);\n\t\tmatch self.tag {{\n{}\n\t\t\t_ => {{}}\n\t\t}}\n\t}}\n}}\n\n",
			glue_reads.join("\n"),
			glue_writes.join("\n")
		);
	}

	/// The checked entry point Kotlin calls `f` by, if it takes or returns a borrow: with
	/// `loan`, on a borrow of its value, else on the value itself, which crosses as any other
	/// receiver does, unless what the call returns may borrow from it.
	fn twin(&self, f: &Function, owner: Option<&Ty>, loan: bool) -> Option<abi::Twin> {
		let twin = self.abi.twin(f, owner)?;
		match owner {
			Some(owner) if !loan && matches!(twin.receiver, Some(Lent::Value(_))) => {
				self.abi.native_receiver(f, owner, &twin)
			}
			_ => Some(twin),
		}
	}

	/// How a borrow of a value of `owner`, a record or enum, has `f`: not at all, beside the
	/// value itself, or, where what `f` returns may borrow from it, alone.
	fn on_loan(&self, f: &Function, owner: &Ty) -> OnLoan {
		match self.abi.twin(f, Some(owner)) {
			Some(twin) if matches!(twin.receiver, Some(Lent::Value(_))) => match twin.lends(f, ir::Arg::Receiver) {
				true => OnLoan::Only,
				false => OnLoan::Both,
			},
			_ => OnLoan::Never,
		}
	}

	/// Hold the borrow `e`, whose handle is `handle`, and pass it as the C parameter `c`.
	fn borrow_arg(&mut self, e: &str, handle: &str, c: &Ty, n: &mut usize) -> Arg {
		let ps: [String; 4] = std::array::from_fn(|_| {
			let p = format!("p{n}");
			*n += 1;
			p
		});
		let h = self.fresh("ptr");
		Arg {
			jni: vec!["jlong"; 4],
			native: vec!["Long".into(); 4],
			open: vec![format!("{handle}.hold {{ {h} ->")],
			exprs: vec![h, format!("{e}.__len"), format!("{e}.__node"), format!("{e}.__epoch")],
			rust_args: vec![carrier(c, &format!("rt::loan({})", ps.join(", ")))],
			..Arg::default()
		}
	}

	/// [`Gen::borrow_arg`] of an object `e`, itself or a borrow of it: one it owns has no node,
	/// and is lent exclusively where `mutable`.
	fn object_arg(&mut self, e: &str, mutable: bool, c: &Ty, n: &mut usize) -> Arg {
		let r = self.fresh("loan");
		let mut arg = self.borrow_arg(e, &format!("{e}.__handle"), c, n);
		let kind = if mutable { "1L" } else { "0L" };
		arg.inside = vec![format!("val {r} = {e} as? Ref<*>")];
		arg.exprs.truncate(1);
		arg.exprs.extend([
			format!("{r}?.__len ?: 0L"),
			format!("{r}?.__node ?: 0L"),
			format!("{r}?.__epoch ?: {kind}"),
		]);
		arg
	}

	/// The borrow `e` of `lent`, passed as the C parameter `c`.
	fn loan_arg(&mut self, lent: &Lent, mutable: bool, c: &Ty, e: &str, n: &mut usize) -> Arg {
		match lent {
			Lent::Object(_) => self.object_arg(e, mutable, c, n),
			_ => self.borrow_arg(e, &format!("{e}.__of(_Native, \"{}\")", self.kind(lent)), c, n),
		}
	}

	/// The [`Arg`] `e` a call only reads as `ty`: a value, copied or encoded for the call as an
	/// argument passed by value is, or a borrow of `lent`, by which the C parameter tagged
	/// `tag` tells the two apart.
	fn view_arg(&mut self, ty: &Type, lent: &Lent, tag: &str, e: &str, n: &mut usize) -> Arg {
		let c = &self.abi.views[tag].1;
		let (r, v, h) = (self.fresh("loan"), self.fresh("view"), self.fresh("ptr"));
		// A referent naming its Rust type is no type of the value the `Arg` holds.
		let viewed = match lent {
			Lent::Value(ty) if !self.exact(ty) => {
				format!("_viewed<kotlin.Any?>({e}) as {}", self.kt(ty))
			}
			_ => format!("_viewed({e})"),
		};
		let mut arg = Arg {
			open: vec![format!(
				"_Native.hold(({e} as? Ref<*>)?.__of(_Native, \"{}\")) {{ {h} ->",
				self.kind(lent)
			)],
			inside: vec![
				format!("val {r} = {e} as? Ref<*>"),
				format!("val {v} = if ({r} == null) {viewed} else null"),
			],
			..Arg::default()
		};
		let mut pass = |arg: &mut Arg, jni: &'static str, native: &str, expr: String| {
			let p = format!("p{n}");
			*n += 1;
			arg.jni.push(jni);
			arg.native.push(native.to_string());
			arg.exprs.push(expr);
			p
		};
		let words = [
			pass(&mut arg, "jlong", "Long", h),
			pass(&mut arg, "jlong", "Long", format!("{r}?.__len ?: 0L")),
			pass(&mut arg, "jlong", "Long", format!("{r}?.__node ?: 0L")),
			pass(&mut arg, "jlong", "Long", format!("{r}?.__epoch ?: 0L")),
		];
		let p = &words[0];
		// A value passes no borrow, whose pointer is never null.
		let is_view = format!("l{p}.ptr.is_null()");
		arg.rust_pre.push(format!("let l{p} = rt::loan({});", words.join(", ")));
		// What reads the view, and what it reads, which outlives the call.
		let (keep, read) = match ty {
			Type::Str => {
				let text = pass(&mut arg, "jbyteArray", "ByteArray?", format!("{v}?.bytes"));
				(
					format!("let b{p} = rt::bytes(env, {text});"),
					format!("rt::text(&b{p})"),
				)
			}
			Type::Slice => {
				let ps = [
					pass(&mut arg, "jobject", "Any?", format!("{v}?.held")),
					pass(&mut arg, "jlong", "Long", format!("{v}?.owner ?: 0L")),
					pass(&mut arg, "jint", "Int", format!("{v}?.start ?: 0")),
					pass(&mut arg, "jint", "Int", format!("{v}?.size ?: -1")),
				];
				(
					format!("let b{p} = rt::Held(unsafe {{ rt::passed(env, {}) }});", ps.join(", ")),
					format!("b{p}.0"),
				)
			}
			ty if let Some(inner) = ty.block() => {
				let b = block(inner);
				let signed = match b.kt == b.signed {
					true => v.clone(),
					false => format!("{v}?.as{}()", b.signed),
				};
				let items = pass(&mut arg, b.jni, &format!("{}?", b.signed), signed);
				(
					format!("let b{p} = {is_view}.then(|| rt::block::<{}>(env, {items}));", b.rust),
					format!("rt::list(b{p}.as_deref().unwrap_or_default())"),
				)
			}
			ty => {
				let w = self.fresh("w");
				let encoded = self.write_value(ty, &w, &v);
				arg.open.push(format!("_Native.__Writer().use {{ {w} ->"));
				arg.inside
					.push(format!("if ({v} != null) {{\n{}\n}}", indent_by(&encoded, 1)));
				let bytes = pass(&mut arg, "jbyteArray", "ByteArray", format!("{w}.finish()"));
				let refs = pass(&mut arg, "jobjectArray", "kotlin.Array<Any?>?", format!("{w}.refs()"));
				(
					format!(
						"let b{p} = rt::bytes(env, {bytes}).unwrap_or_default();\n\t\tlet mut r{p} = rt::Reader::new(env, &b{p}, {refs});"
					),
					format!("r{p}.get()"),
				)
			}
		};
		arg.rust_pre.push(keep);
		arg.rust_args.push(format!(
			"crate::{tag} {{ is_view: {is_view}, value: match {is_view} {{ true => crate::ViewValue {{ view: {read} }}, false => crate::ViewValue {{ loan: {} }} }} }}",
			carrier(c, &format!("l{p}"))
		));
		arg
	}

	/// What names the Rust type `lent` borrows, which a borrow keeps past the JVM's erasure.
	fn kind(&self, lent: &Lent) -> String {
		match lent {
			Lent::Object(i) => self.bare(&self.abi.object(*i)).to_string(),
			Lent::Str => "str".to_string(),
			// No C name, as `bytes` is of a `bytes::Bytes`.
			Lent::Bytes => "[u8]".to_string(),
			Lent::Value(ty) => self.bare(&self.abi.value_stem(ty)).to_string(),
		}
	}

	/// Whether the Kotlin type of a value of `ty` is of that Rust type alone, so that names a
	/// borrow of it.
	fn exact(&self, ty: &Type) -> bool {
		match ty {
			// Of the text and bytes a list holds, only a `String` is a `Str`.
			Type::List(Collection::Slice, item) => **item == Type::String || self.exact(item),
			Type::Bool
			| Type::Int(_)
			| Type::NonZero(_)
			| Type::F32
			| Type::F64
			| Type::Char
			| Type::U128
			| Type::I128
			| Type::NonZeroU128
			| Type::NonZeroI128
			| Type::Duration
			| Type::SocketAddr(_)
			| Type::IpAddr(_)
			| Type::Array(_)
			| Type::Range(_)
			| Type::Bound(_)
			| Type::Bounds(_)
			| Type::Record(_)
			| Type::Enum(_)
			| Type::Object(_) => true,
			_ => false,
		}
	}

	/// The `T` of a `Ref<T>` of `ty`: its Kotlin type where that is of no other Rust type, else
	/// a name of the Rust type alone, as Kotlin holds a `Vec`, a boxed slice, and a slice alike.
	fn referent(&mut self, ty: &Type) -> String {
		if self.exact(ty) {
			return self.kt(ty);
		}
		let stem = self.abi.value_stem(ty);
		let key = format!("the referent `{stem}`");
		if let Some((name, _)) = self.names.iter().find(|(_, what)| **what == key) {
			return self.own(name);
		}
		let name = self.claim(&format!("Rust{}", pascal(self.bare(&stem))), key);
		let kt = self.kt(ty);
		// A value a call only reads is an `Arg` of the same name as its borrow, so that a borrow
		// of another Rust type is neither.
		let loan = self.abi.ref_ty(Mutability::Not, &Lent::Value(ty.clone()));
		let of = match self.abi.views.values().any(|(_, of)| *of == loan) {
			false => String::new(),
			true => {
				let arg = self.own("Arg");
				format!(
					" {{\n\tcompanion object {{\n\t\t/** [value], for a call to read as Rust's `{}`. */\n\t\t@kotlin.jvm.JvmStatic\n\t\tfun of(value: {kt}): {arg}<{name}> = {arg}.of(value) as {arg}<{name}>\n\t}}\n}}",
					rust_name(self.abi, ty)
				)
			}
		};
		let _ = write!(
			self.types,
			"/** What a [Ref] of Rust's `{}` borrows, which `copy` makes a [{kt}] of. */\nsealed interface {name}{of}\n\n",
			rust_name(self.abi, ty),
		);
		self.own(&name)
	}

	/// The Kotlin type of a borrow of `lent`, whose functions are written once nothing else is.
	fn loan_ty(&mut self, lent: &Lent, m: Mutability) -> String {
		match lent {
			Lent::Object(i) => self.own(&self.capabilities[i][2 + usize::from(m == Mutability::Mut)]),
			Lent::Str if m == Mutability::Mut => "BorrowedStrMut".into(),
			Lent::Bytes if m == Mutability::Mut => "BorrowedBytesMut".into(),
			Lent::Str => "BorrowedStr".into(),
			Lent::Bytes => "BorrowedBytes".into(),
			Lent::Value(ty) => {
				if self.borrowed.insert(ty.clone()) {
					self.unwritten.push(ty.clone());
				}
				format!("{}<{}>", reference(m), self.referent(ty))
			}
		}
	}

	/// The Kotlin type of a parameter that takes a borrow of `lent`, whose conversion from a
	/// value is written too.
	fn loan_param(&mut self, lent: &Lent, m: Mutability) -> String {
		match lent {
			Lent::Object(i) => self.own(&self.capabilities[i][usize::from(m == Mutability::Mut)]),
			// An exclusive borrow, no `BorrowedStr`, lends a shared one too.
			Lent::Str => format!("{}<Str>", reference(m)),
			Lent::Bytes => format!("{}<Bytes>", reference(m)),
			Lent::Value(ty) => {
				self.converted.insert((ty.clone(), m));
				self.loan_ty(lent, m)
			}
		}
	}

	/// The Kotlin expression making the borrow `back` of the four `words` Rust returned, which
	/// keeps the array `lenders` reachable.
	fn made_loan(&mut self, back: &abi::Back, words: &[String; 4], lenders: &str) -> String {
		let class = self.loan_ty(&back.lent, back.m);
		let words = words.join(", ");
		match back.lent {
			Lent::Value(_) => format!("{class}(_Native, {words}, {lenders}, \"{}\")", self.kind(&back.lent)),
			Lent::Object(_) => format!("{class}({words}, {lenders})"),
			_ => format!("{class}(_Native, {words}, {lenders})"),
		}
	}

	/// [`Gen::made_loan`] of the words the reader `r` reads next, null for a `None`.
	fn read_loan(&mut self, back: &abi::Back, r: &str, lenders: &str) -> (String, String) {
		let class = self.loan_ty(&back.lent, back.m);
		let words = std::array::from_fn(|_| format!("{r}.i64()"));
		match back.optional {
			false => (class, self.made_loan(back, &words, lenders)),
			true => {
				let w = self.fresh("words");
				let made = self.made_loan(back, &std::array::from_fn(|k| format!("{w}[{k}]")), lenders);
				(
					format!("{class}?"),
					format!("{r}.i64s(4).let {{ {w} -> if ({w}[0] == 0L) null else {made} }}"),
				)
			}
		}
	}

	/// The Kotlin type of what `function` returns, borrows included, and the expression reading
	/// it from the reader `r`. Only the outer tuple is split into the C function's slots, each
	/// borrowing from its own of `lenders`.
	fn borrowed_return(
		&mut self,
		function: &Function,
		returns: &[Option<abi::Back>],
		lenders: &[String],
		r: &str,
	) -> (String, String) {
		let elements = match &function.ok {
			Type::Unit => return ("kotlin.Unit".to_string(), "kotlin.Unit".to_string()),
			Type::Tuple(elements) => elements.as_slice(),
			ok => std::slice::from_ref(ok),
		};
		let (types, values): (Vec<_>, Vec<_>) = elements
			.iter()
			.zip(returns.iter().zip(lenders))
			.map(|(ty, (back, lenders))| match back {
				Some(back) => self.read_loan(back, r, lenders),
				None => (self.kt(ty), self.read_value(ty, r)),
			})
			.unzip();
		match &function.ok {
			Type::Tuple(elements) => (
				self.tuple_of(elements, types),
				format!("{}({})", self.tuple_class(elements), values.join(", ")),
			),
			_ => (types.concat(), values.concat()),
		}
	}

	/// The exception a borrowed error throws, which holds the borrow, as an exception is no
	/// generic class.
	fn borrowed_exception(&mut self, back: &abi::Back, err: &Type) -> String {
		let kt = self.loan_ty(&back.lent, back.m);
		let mutable = if back.m == Mutability::Mut { "Mut" } else { "" };
		let base = match &back.lent {
			Lent::Value(ty) => format!("Borrowed{}{mutable}", pascal(self.bare(&self.abi.value_stem(ty)))),
			_ => self.unqualified(&kt),
		};
		let kt = if back.optional { format!("{kt}?") } else { kt };
		let key = format!("the exception of `{kt}`");
		let known = self.names.iter().find(|(_, what)| **what == key);
		let name = match known {
			Some((name, _)) => name.clone(),
			None => {
				let name = self.claim(&format!("{base}Exception"), key);
				let _ = write!(
					self.types,
					"/** A `{}` Rust returned as an error, whose [error] the lender still owns. */\nclass {name}(val error: {kt}) : Exception(\"a borrowed `{}`\")\n\n",
					rust_name(self.abi, err),
					rust_name(self.abi, err),
				);
				name
			}
		};
		rust2_c::keys::lent_exception(&mut self.locked, self.abi, err, &kt, &name);
		name
	}

	/// Note the `methods` a borrow of a value of `ty`, a record or enum of the C type `owner`,
	/// has by the Kotlin and JVM names the value does, and what the value converts to for them.
	fn lend_methods(&mut self, ty: &Type, owner: &Ty, methods: &[Function], (members, jvm): (&[String], &[String])) {
		for method in methods {
			if self.on_loan(method, owner) != OnLoan::Never {
				let m = match method.receiver {
					Some(Receiver::Mut) => Mutability::Mut,
					_ => Mutability::Not,
				};
				self.loan_param(&Lent::Value(ty.clone()), m);
			}
		}
		self.value_methods.insert(ty.clone(), (members.to_vec(), jvm.to_vec()));
	}

	/// Write what every borrow of a value of `ty` has: its copy, its conversions, and, for a
	/// record or enum, the methods Rust has on it.
	fn loan(&mut self, ty: &Type) {
		let abi = self.abi;
		self.on = abi.on(ty);
		let stem = abi.value_stem(ty);
		let bare = self.bare(&stem).to_string();
		let lent = Lent::Value(ty.clone());
		let of = format!("Ref<{}>", self.referent(ty));
		let handle = format!("this.__of(_Native, \"{}\")", self.kind(&lent));
		let u = format!("{}_{stem}", self.unwind);
		if abi.clone_value(ty) {
			let mut arg = self.borrow_arg("this", &handle, &Ty::Ref(String::new()), &mut 0);
			let name = format!("{bare}_clone_ref");
			self.native(
				&name,
				&[("jlong", "Long"); 4],
				("jbyteArray", "ByteArray"),
				&format!(
					"let mut status = 0;\n\t\tlet ret = crate::{u}_clone_ref({}, &mut status);\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"Ref.copy\");\n\t\t}}\n\t\tlet mut w = rt::Writer::default();\n\t\t{};\n\t\tw.array(env)",
					arg.rust_args[0],
					put(ty, "ret")
				),
			);
			let (kt, copy) = (self.kt(ty), self.read_value(ty, "r"));
			let open = arg.open.pop().expect("a borrow holds its handle");
			let (pinned, bridge) = self.copy_names(&of, "copy", &format!("copy_{bare}"), ty);
			self.top.push(format!(
				"/** A copy of the value borrowed, independent of it. */\n{pinned}fun {of}.copy(): {kt} = {open}\n\t_Native.__Reader(_Native.{name}({})).let {{ r -> {copy} }}\n}}.also {{ _ -> __Keep.fence(this) }}\n\n{bridge}",
				arg.exprs.join(", ")
			));
			if let Type::Tuple(parts) = ty {
				for (n, part) in parts.iter().enumerate() {
					let component = format!("component{}", n + 1);
					let kt = self.kt(part);
					let (pinned, bridge) = self.copy_names(&of, &component, &format!("{component}_{bare}"), part);
					self.top.push(format!(
						"/** Element {n} of a copy of the tuple borrowed. */\n{pinned}operator fun {of}.{component}(): {kt} = copy().{}\n\n{bridge}",
						ordinal(n)
					));
				}
			}
		}
		for m in [Mutability::Not, Mutability::Mut] {
			if self.converted.contains(&(ty.clone(), m)) {
				self.conversion(ty, m);
			}
		}
		let (methods, owner) = match ty {
			Type::Record(i) => (&abi.api.records[*i].methods, Ty::Struct(abi.record(*i))),
			Type::Enum(i) => (&abi.api.enums[*i].methods, abi.ty(ty)),
			_ => return,
		};
		let (members, jvm) = self.value_methods[ty].clone();
		for ((method, member), jvm) in methods.iter().zip(&members).zip(&jvm) {
			if self.on_loan(method, &owner) == OnLoan::Never {
				continue;
			}
			// The names the value's own form keeps, where it has one.
			let key = format!("{} / jvm", rust2_c::keys::function_key(method));
			let kept = self.locked.get(&key).cloned();
			let jvm = format!("{bare}_{jvm}");
			let (code, bridge) = self
				.function(method, (Some(&owner), Some(ty)), Place::Loan, (member, &jvm), &[])
				.expect("a borrow has the methods Rust lends it");
			if let Some(kept) = kept {
				self.locked.insert(key, kept);
			}
			self.top
				.extend([code].into_iter().chain(bridge).map(|code| code + "\n"));
		}
	}

	/// The annotation pinning the JVM name `jvm` of the function `name` on a borrow `of`, which
	/// returns a copy of type `ty`, and, where the JVM returns its bits, what Java calls instead.
	fn copy_names(&mut self, of: &str, name: &str, jvm: &str, ty: &Type) -> (String, String) {
		if !boxed(self.abi.api, ty) {
			return (format!("@kotlin.jvm.JvmName(\"{jvm}\")\n"), String::new());
		}
		let kt = self.kt(ty);
		(
			format!("@kotlin.jvm.JvmName(\"{jvm}-kotlin\")\n"),
			format!(
				"/** [{name}] as Java calls it, returning the value as its class. */\n@kotlin.jvm.JvmName(\"{jvm}\")\ninternal fun {of}.`{name}-java`(): {kt}? = {name}()\n\n"
			),
		)
	}

	/// The conversion of a value of `ty` into a borrow of a copy Rust holds, or of the value
	/// itself, moved to Rust, where it holds handles.
	fn conversion(&mut self, ty: &Type, m: Mutability) {
		let abi = self.abi;
		let stem = abi.value_stem(ty);
		let bare = self.bare(&stem).to_string();
		let u = format!("{}_{stem}", self.unwind);
		let mutable = m == Mutability::Mut;
		let (shared, exclusive) = abi.value_conversions(ty);
		let export = if mutable { exclusive } else { shared };
		let c = abi.ty(ty);
		self.params = Vec::new();
		self.suspends = false;
		self.room = room(c_slots(&c), false, false);
		self.lending = true;
		let arg = self.arg(ty, &c, "this", &mut 0, None);
		self.lending = false;
		let native = format!("{bare}_{export}");
		let params: Vec<(&str, &str)> = (arg.jni.iter().copied())
			.zip(arg.native.iter().map(String::as_str))
			.collect();
		let status = abi.value_status(ty);
		let member = format!(
			"{}{}",
			if status { "into" } else { "as" },
			if mutable { "Mut" } else { "Ref" }
		);
		// Where two Rust types share a Kotlin type, each names its own.
		let member = match self.exact(ty) {
			true => member,
			false => format!("{member}{}", pascal(&bare)),
		};
		self.native(
			&native,
			&params,
			("jlong", "Long"),
			&format!(
				"{}\n\t\t{}let ret = crate::{u}_{export}({}{});{}\n\t\tret.ptr as usize as jlong",
				arg.rust_pre.join("\n\t\t"),
				if status { "let mut status = 0;\n\t\t" } else { "" },
				arg.rust_args.join(", "),
				if status { ", &mut status" } else { "" },
				match status {
					true =>
						format!("\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"{member}\");\n\t\t}}"),
					false => String::new(),
				}
			),
		);
		let free = format!("{bare}_ref_free");
		if self.shared.insert(free.clone()) {
			self.native(
				&free,
				&[("jlong", "Long"); 2],
				("()", "Unit"),
				&format!("crate::{u}_ref_free(rt::loan(p0, 0, 0, p1))"),
			);
		}
		let kind = i32::from(mutable);
		let class = reference(m);
		let of = format!("{class}<{}>", self.referent(ty));
		let ptr = self.fresh("ptr");
		let call = match arg.after.is_empty() {
			true => format!("_Native.{native}({})", arg.exprs.join(", ")),
			false => {
				let moving = self.moving(&arg.exprs, |args| format!("_Native.{native}({args})"), &arg.after);
				self.refused_first(&native, moving)
			}
		};
		let call = arg.wrap(call);
		let kt = self.kt(ty);
		let rust = rust_name(abi, ty);
		let borrow = if mutable { "&mut" } else { "&" }.to_string() + if mutable { " " } else { "" };
		let doc = format!(
			"A checked `{borrow}{rust}` of {}, which Rust holds until the borrow closes, for calls to {}.",
			match status {
				true => "this value, which moves to Rust with the handles in it",
				false => "a copy of this value",
			},
			if mutable { "change" } else { "lend from or to share" }
		);
		// The JVM tells no list from another, and Kotlin mangles a function of an unsigned
		// number; Java passes a value class as its class, through a bridge.
		let api = abi.api;
		let nullable = kt.ends_with('?');
		let boxed = !nullable && boxed(api, ty);
		let erased = matches!(ty, Type::List(..)) || inline(api, ty) || nullable;
		let name = match erased && self.exact(ty) {
			true => format!("{member}_{bare}"),
			false => member.clone(),
		};
		let pinned = match (boxed, erased) {
			(true, _) => format!("@kotlin.jvm.JvmName(\"{name}-kotlin\")\n"),
			(false, true) => format!("@kotlin.jvm.JvmName(\"{name}\")\n"),
			(false, false) => String::new(),
		};
		self.top.push(format!(
			"{}{pinned}fun {kt}.{member}(): {of} {{\n\tval {ptr} = {}\n\treturn {class}(_Native, {ptr}, 0L, 0L, {kind}L, kind = \"{bare}\", free = __Drop {{ _Native.{free}(it, {kind}L) }})\n}}\n\n",
			docs(&doc, None, ""),
			call.replace('\n', "\n\t"),
		));
		if boxed {
			self.top.push(format!(
				"/** [{member}] as Java calls it, passing the value as its class. */\n@kotlin.jvm.JvmName(\"{name}\")\ninternal fun `{name}-java`(_v: {kt}?): {of} = _v!!.{member}()\n\n"
			));
		}
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		self.on = object.on;
		let c = abi.object(i);
		let u = format!("{}_{c}", self.unwind);
		let u_ = rust2_c::abi::stem(&u);
		let name = self.class(&c);
		let bare = self.bare(&c).to_string();
		let rust = abi.api.rust(&object.path, &object.args);
		let ty = Type::Object(i);
		self.native(
			&format!("{bare}_free"),
			&[("jlong", "Long")],
			("()", "Unit"),
			&format!("crate::{u_}_free(p0 as usize as _)"),
		);
		let mut body = vec![match abi.checked[i] {
			true => {
				self.native(
					&format!("{bare}_drop"),
					&[("jlong", "Long"), ("jobject", "__Handle?")],
					("()", "Unit"),
					&format!(
						"let mut status = 0;\n\t\tlet closing = rt::Closing::{closing}(env, p1, || crate::{u_}_free(p0 as usize as _));\n\t\tlet (commit, data) = closing.signal();\n\t\tcrate::{u_}_drop_signal(p0 as usize as _, &mut status, commit, data);\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"{name}.close\");\n\t\t}}",
						closing = match object.send {
							true => "here",
							false => "anywhere",
						}
					),
				);
				format!(
					"\tinternal val handle = __Handle(this, raw, if (lent) null else __Drop {{ _Native.{bare}_free(it) }}, \"{name}\", if (lent) null else _Native.__Close {{ p, closing -> _Native.{bare}_drop(p, closing) }})\n\n\t/** Drop the value now, as Rust's drop does, and free the handle once no call holds it: a call after this throws, and one still borrowing the value makes this throw. */\n\toverride fun close() = handle.close(this)\n"
				)
			}
			false => format!(
				"\tinternal val handle = __Handle(this, raw, if (lent) null else __Drop {{ _Native.{bare}_free(it) }}, \"{name}\")\n\n\t/** Free the handle now: a call after this throws, and one still running makes this throw. */\n\toverride fun close() = handle.close(this)\n"
			),
		}];
		let mut statics = Vec::new();
		self.traits(&ty, &c, object.traits, &mut body, &mut statics);
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		let mut shared: Vec<String> = Vec::new();
		if let Some([r, ..]) = self.capabilities.get(&i) {
			shared.extend(ordering(object.traits.ord, r, &bare));
		}
		let own = [&body[..], &shared].concat();
		let (own_members, own_statics) = (names(&own), names(&statics));
		let methods = self.methods_named(
			&object.methods,
			(Some(&owner), Some(&ty)),
			|place, declared| match place {
				Place::Member => own_members.iter().any(|m| m == declared),
				Place::Static => own_statics.iter().any(|m| m == declared),
				Place::Loan => unreachable!("a borrow's methods are named as its value's are"),
			},
		);
		let jvm_taken: Vec<String> = jvm_names(&own).chain(jvm_names(&statics)).collect();
		let jvm = self.jvm_named(&object.methods, (Some(&owner), Some(&ty)), &methods, &jvm_taken);
		let mut exclusive: Vec<String> = Vec::new();
		// What Java calls a borrowed method through, on each class rather than its interface,
		// where Kotlin has no `internal`: of a shared borrow, then of an exclusive one.
		let mut bridges: [Vec<String>; 2] = Default::default();
		if abi.refable(i) && object.traits.clone {
			let mut arg = self.object_arg("this", false, &Ty::Ref(String::new()), &mut 0);
			let raw = &arg.rust_args[0];
			self.native(&format!("{bare}_clone_ref"), &[("jlong","Long");4], ("jlong","Long"), &format!("let mut status=0;\n\t\tlet ret=crate::{u_}_clone_ref({raw},&mut status);\n\t\tif status != 0 {{return rt::refuse(env,status,\"{name}.clone\");}}\n\t\tret as usize as jlong"));
			let open = arg.open.pop().expect("a borrow holds its handle");
			shared.push(format!("\t/** Clone the borrowed value into a new handle. */\n\tfun clone(): {name} = {open}\n\t\t{}\n\t\t{name}(_Native.{bare}_clone_ref({})).also {{ __Keep.fence(this) }}\n\t}}\n",arg.inside[0],arg.exprs.join(", ")));
			body.retain(|m| !m.contains("fun clone():"));
		}
		for ((method, member), jvm) in object.methods.iter().zip(&methods).zip(&jvm) {
			let place = match method.receiver {
				Some(_) => Place::Member,
				None => Place::Static,
			};
			// What the type declares before it, which its name keeps apart from.
			let own = match method.receiver {
				Some(_) => names(&body),
				None => names(&statics),
			};
			if let Some(code) = self.function(method, (Some(&owner), Some(&ty)), place, (member, jvm), &own) {
				if abi.twin(method, Some(&owner)).and_then(|t| t.receiver).is_none() {
					put_function(code, place, false, &mut body, &mut statics);
					continue;
				}
				let (code, bridge) = code;
				let mutable = method.receiver == Some(Receiver::Mut);
				if mutable { &mut exclusive } else { &mut shared }.push(code);
				bridges[usize::from(mutable)].extend(bridge);
			}
		}
		body.extend(bridges.concat());
		// Each stream's flow, after every Rust method, so a Rust name keeps itself.
		for method in &object.methods {
			let key = rust2_c::keys::function_key(method);
			let (Some(item), Some(next)) = (method.stream(), self.locked.get(&key).cloned()) else {
				continue;
			};
			// A companion's `@JvmStatic` member shares the class's JVM methods.
			let jvm = jvm_names(&body).chain(jvm_names(&statics)).map(|j| format!("jvm {j}"));
			let taken: Vec<String> = names(&body).into_iter().chain(jvm).collect();
			let item = self.kt(item);
			body.push(flow(
				(&item, &next, method.deprecated.as_deref()),
				&key,
				&taken,
				&mut self.locked,
			));
		}
		// Borrowed objects keep the Rust trait surface through the checked reference ABI.
		// This avoids falling back to Kotlin identity strings while the lender is alive.
		let ref_raw = |p: usize| {
			format!(
				"crate::rt::Ref {{ ptr: p{p} as usize as _, len: p{} as usize, node: p{} as usize as _, epoch_and_kind: p{} as u64 }}",
				p + 1,
				p + 2,
				p + 3,
			)
		};
		let mut ref_text = |suffix: &str| {
			self.native(
				&format!("{bare}_{suffix}_ref"),
				&[("jlong", "Long"); 4],
				("jbyteArray", "ByteArray"),
				&format!(
					"let mut status = 0;\n\t\tlet ret = crate::{u_}_{suffix}_ref({}, &mut status);\n\t\tif status != 0 {{ return rt::refuse(env, status, \"{name}.{suffix}\"); }}\n\t\trt::owned(env, ret)",
					ref_raw(0)
				),
			);
		};
		if abi.refable(i) && object.traits.display {
			ref_text("to_string");
		}
		if abi.refable(i) && object.traits.debug {
			ref_text("debug");
		}
		if abi.refable(i) && object.traits.eq {
			self.native(
				&format!("{bare}_eq_ref"),
				&[("jlong", "Long"); 8],
				("jboolean", "Boolean"),
				&format!(
					"let mut status = 0; let ret = crate::{u_}_eq_ref({}, {}, &mut status); if status != 0 {{ return rt::refuse(env, status, \"{name}.equals\"); }} ret",
					ref_raw(0),
					ref_raw(4)
				),
			);
		}
		if abi.refable(i) && object.traits.hash {
			self.native(
				&format!("{bare}_hash_ref"),
				&[("jlong", "Long"); 4],
				("jlong", "Long"),
				&format!("let mut status = 0; let ret = crate::{u_}_hash_ref({}, &mut status); if status != 0 {{ return rt::refuse(env, status, \"{name}.hashCode\"); }} ret as jlong", ref_raw(0)),
			);
		}
		if abi.refable(i) && object.traits.ord != Order::None {
			for &(_, suffix) in rust2_c::header::comparisons(object.traits.ord) {
				let member = if suffix == "cmp" {
					"compareTo"
				} else {
					"partialCompareTo"
				};
				self.native(
					&format!("{bare}_{suffix}_ref"),
					&[("jlong", "Long"); 8],
					("jint", "Int"),
					&format!("let mut status = 0; let ret = crate::{u_}_{suffix}_ref({}, {}, &mut status); if status != 0 {{ return rt::refuse(env, status, \"{name}.{member}\"); }} ret as jint", ref_raw(0), ref_raw(4)),
				);
			}
		}
		if object.traits.debug {
			shared.push("\tfun debug(): kotlin.String\n".to_string());
		}
		self.distinct(&rust, &names(&body));
		self.distinct(&rust, &names(&statics));
		if !statics.is_empty() {
			body.push(format!("\tcompanion object {{\n{}\t}}\n", statics.join("\n")));
		}
		let capability = if let Some([r, m, b, bm]) = self.capabilities.get(&i) {
			let _ = write!(
				self.types,
				"/** Shared access to [{name}]. */\n@kotlin.Suppress(\"INAPPLICABLE_JVM_NAME\")\nsealed interface {r}{} {{\n{}}}\n\n/** Exclusive access to [{name}]. */\n@kotlin.Suppress(\"INAPPLICABLE_JVM_NAME\")\nsealed interface {m} : {r} {{\n{}}}\n\n",
				comparable(object.traits.ord, r, " : "),
				shared.join("\n"),
				exclusive.join("\n")
			);
			for (class, base, cap, bridges) in [(b, "Ref", r, &bridges[..1]), (bm, "RefMut", m, &bridges[..])] {
				let mut trait_methods = String::new();
				if object.traits.eq {
					trait_methods.push_str(&format!(
						"\n\toverride fun equals(other: kotlin.Any?): kotlin.Boolean = other is {r} && {}",
						compare_refs(&bare, "eq")
					));
				}
				if object.traits.hash {
					trait_methods.push_str(&format!("\n\toverride fun hashCode(): kotlin.Int = try {{ __borrow.hold {{ p -> _Native.{bare}_hash_ref(p, __len, __node, __epoch).hashCode() }} }} finally {{ __Keep.fence(this) }}"));
				} else if object.traits.eq {
					trait_methods.push_str("\n\toverride fun hashCode(): kotlin.Int = 0");
				}
				if object.traits.display {
					trait_methods.push_str(&format!(
						"\n\toverride fun toString(): kotlin.String = __borrow.hold {{ p -> _Native.{bare}_to_string_ref(p, __len, __node, __epoch).decodeToString() }}.also {{ __Keep.fence(this) }}"
					));
				}
				if object.traits.debug {
					trait_methods.push_str(&format!(
						"\n\toverride fun debug(): kotlin.String = __borrow.hold {{ p -> _Native.{bare}_debug_ref(p, __len, __node, __epoch).decodeToString() }}.also {{ __Keep.fence(this) }}"
					));
				}
				let _ = writeln!(
					self.types,
					"/** A checked borrow of [{name}]. */\nclass {class} internal constructor(ptr: Long, len: Long, node: Long, epoch: Long, lenders: kotlin.Array<kotlin.Any?> = emptyArray<kotlin.Any?>()) : {base}<{name}>(_Native, ptr, len, node, epoch, lenders), {cap} {{{trait_methods}\n{}}}\n",
					bridges.concat().join("\n")
				);
			}
			let _ = writeln!(
				self.types,
				"internal val {r}.__handle: __Handle get() = when (this) {{\n\tis {name} -> handle\n\tis {b} -> __borrow\n\tis {bm} -> __borrow\n}}\n"
			);
			format!(", {m}")
		} else {
			comparable(object.traits.ord, &name, ", ")
		};
		let text = format!("{rust}\n\n{}", object.docs);
		let _ = write!(
			self.types,
			"{}class {name} internal constructor(raw: Long, lent: Boolean = false) : AutoCloseable, _HandleBearing{capability} {{\n{}}}\n\n",
			docs(text.trim(), object.deprecated.as_deref(), ""),
			body.join("\n")
		);
	}

	fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		self.on = callback.on;
		let c = abi.callback(i);
		let c_ = rust2_c::abi::stem(&c);
		let name = self.class(&c);
		let bare = self.bare(&c).to_string();
		let rust = callback.path.join("::");
		let mut body = Vec::new();
		let mut table = vec!["free: Some(rt::free_callback)".to_string()];
		let mut members = Vec::new();
		// Apart from what `Any` or `java.lang.Object` declares of its signature, since no
		// `@JvmName` renames an interface's method, which is open.
		let spelled = (callback.methods.iter())
			.map(|method| {
				let types: Vec<String> = method.params.iter().map(|p| self.kt_param(&p.ty)).collect();
				let types: Vec<&str> = types.iter().map(String::as_str).collect();
				let mut member = member(&abi::snake(method.name()), &[]).trim_matches('`').to_string();
				while object_method(&member, &types)
					|| (types.is_empty() && ["toString", "hashCode"].contains(&member.as_str()))
				{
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
		for (n, (method, member)) in callback.methods.iter().zip(&named).enumerate() {
			let member = kw(member);
			rust2_c::keys::function(&mut self.locked, method, &member);
			members.push(format!("fun {member}"));
			let params: Vec<String> = (method.params.iter().zip(locals(&method.params)))
				.map(|(p, name)| format!("{name}: {}", self.kt_param(&p.ty)))
				.collect();
			let ret = self.kt(&method.ok);
			body.push(format!(
				"{}\tfun {member}({}){}",
				docs(
					&self.function_docs(method, doc::sections(&method.docs).body),
					method.deprecated.as_deref(),
					"\t"
				),
				params.join(", "),
				match method.ok {
					Type::Unit => String::new(),
					_ => format!(": {ret}"),
				}
			));
			let c_params: Vec<Ty> = method.params.iter().map(|p| abi.ty(&p.ty)).collect();
			let c_ret = abi.ty(&method.ok);
			let lent: Vec<Type> = method.params.iter().map(|p| p.ty.clone()).collect();
			let dispatcher = format!("{bare}__{}", abi::snake(method.name()));
			let trampoline = format!("kt_{c}_{n}");
			self.trampoline(
				&trampoline,
				&dispatcher,
				&format!("{rust}::{}", method.name()),
				(&lent, &method.ok, None),
				(&c_params, &c_ret),
				(&name, Some(&member)),
			);
			table.push(format!("{}: Some({trampoline})", abi::member(method)));
		}
		self.distinct(&rust, &members);
		body.extend(self.java_callback(&name, &callback.methods, &named));
		let text = format!(
			"{rust}: implemented in Kotlin. Rust calls its methods from any thread, and once it\ndrops the implementation, closes it if it is `AutoCloseable`.\n\n{}",
			callback.docs
		);
		let _ = write!(
			self.types,
			"{}interface {name} {{\n{}\n}}\n\n",
			docs(text.trim(), callback.deprecated.as_deref(), ""),
			body.join("\n\n")
		);
		let _ = write!(
			self.glue,
			"static VTABLE_{c}: crate::{c_}_vtable = crate::{c_}_vtable {{ {} }};\n\n",
			table.join(", ")
		);
	}

	/// What plain Java implements the callback interface `name` of `methods`, Kotlin's
	/// `named`, through, where it cannot implement the interface itself: Kotlin mangles the JVM
	/// name of a method taking or returning an inline class, and refuses `@JvmName` on one, as
	/// it is open, and Java names no method a keyword. A nested interface `Java` declares the
	/// methods without one, each unsigned integer as the signed one of its bits, and an
	/// `Ipv4Addr` or `SocketAddrV4` as the interface it implements, and a companion's `of`
	/// wraps one in the interface. None where Java implements the interface itself.
	fn java_callback(&mut self, name: &str, methods: &[Function], named: &[String]) -> Option<String> {
		let api = self.abi.api;
		let needed = (methods.iter().zip(named)).any(|(method, member)| {
			java_keyword(member) || inline(api, &method.ok) || method.params.iter().any(|p| inline(api, &p.ty))
		});
		if !needed {
			return None;
		}
		// Each type as Java's interface declares it, and, where it differs from Kotlin's, the
		// expressions converting a value `{e}` of Kotlin's to Java's and back, which checks it
		// as the runtime's type is made.
		let java = |g: &mut Self, ty: &Type| -> (String, Option<(String, String)>) {
			let (inner, optional) = match ty {
				Type::Option(inner) => (&**inner, "?"),
				_ => (ty, ""),
			};
			let base = match inner {
				Type::Box(inner) | Type::Ref(_, inner) if !inner.written() => &**inner,
				_ => inner,
			};
			let (java, convert) = match (lowered(inner), base) {
				(Some(primitive), Type::Int(int)) => (
					primitive.to_string(),
					Some((to_signed(*int, "{e}"), from_signed(*int, "{e}"))),
				),
				(_, Type::IpAddr(Family::V4)) => (g.own("IpAddr"), None),
				(_, Type::SocketAddr(Family::V4)) => (g.own("SocketAddr"), None),
				(_, Type::Char) => (
					"kotlin.Int".to_string(),
					Some(("{e}.value".to_string(), "_Scalar({e})".to_string())),
				),
				(_, Type::Int(int @ (Int::Usize | Int::Isize))) => (
					"kotlin.Long".to_string(),
					Some((to_signed(*int, "{e}"), from_signed(*int, "{e}"))),
				),
				(_, Type::NonZero(int)) => (
					format!("kotlin.{}", jvm_int(*int)),
					Some((to_signed(*int, "{e}.value"), non_zero(*int, &from_signed(*int, "{e}")))),
				),
				_ => return (g.kt_param(ty), None),
			};
			(format!("{java}{optional}"), convert)
		};
		// `convert` of the value `e`, which is null where `optional`.
		let converted = |convert: &str, e: &str, optional: bool| match optional {
			true => format!("{e}?.let {{ {} }}", convert.replace("{e}", "it")),
			false => convert.replace("{e}", e),
		};
		let mut types = Vec::new();
		for method in methods {
			let params: Vec<(String, Option<(String, String)>)> =
				method.params.iter().map(|p| java(self, &p.ty)).collect();
			types.push((params, java(self, &method.ok)));
		}
		// Apart from Java's keywords, and what `java.lang.Object` declares of the signature
		// Java's interface gives it.
		let rust: Vec<&str> = methods.iter().map(|method| method.name()).collect();
		let javas = abi::named(
			&rust,
			named.to_vec(),
			|rust, name| abi::snake(name) == rust,
			|k, name| {
				let params: Vec<&str> = types[k].0.iter().map(|(kt, _)| kt.as_str()).collect();
				java_keyword(name)
					|| object_method(name, &params)
					|| (params.is_empty() && ["toString", "hashCode"].contains(&name))
			},
			abi::underscored,
		);
		let (mut declared, mut wrapped) = (Vec::new(), Vec::new());
		for (k, (method, member)) in methods.iter().zip(named).enumerate() {
			let (params, (ret, ret_convert)) = &types[k];
			let java = kw(&javas[k]);
			// Named as the interface's, which Kotlin warns an override's differing from.
			let locals = locals(&method.params);
			let typed: Vec<String> = (params.iter().zip(&locals))
				.map(|((kt, _), local)| format!("{local}: {kt}"))
				.collect();
			let ret_kt = match method.ok {
				Type::Unit => String::new(),
				_ => format!(": {ret}"),
			};
			declared.push(format!(
				"{}\t\tfun {java}({}){ret_kt}",
				docs("", method.deprecated.as_deref(), "\t\t"),
				typed.join(", ")
			));
			let kotlin: Vec<String> = (method.params.iter().zip(&locals))
				.map(|(p, local)| format!("{local}: {}", self.kt_param(&p.ty)))
				.collect();
			let args: Vec<String> = (params.iter().zip(&locals).enumerate())
				.map(|(n, ((_, convert), local))| match convert {
					Some((to, _)) => converted(to, local, matches!(method.params[n].ty, Type::Option(_))),
					None => local.clone(),
				})
				.collect();
			let call = format!("this.__wrapped.{java}({})", args.join(", "));
			let call = match ret_convert {
				Some((_, from)) => converted(from, &call, matches!(method.ok, Type::Option(_))),
				None => call,
			};
			let ret_kt = match method.ok {
				Type::Unit => String::new(),
				_ => format!(": {}", self.kt(&method.ok)),
			};
			wrapped.push(format!(
				"{}\t\t\toverride fun {}({}){ret_kt} = {call}",
				docs("", method.deprecated.as_deref(), "\t\t\t"),
				kw(member),
				kotlin.join(", ")
			));
		}
		// Java forbids a nested class its outer one's name.
		let nested = match name == "Java" {
			true => "Java_",
			false => "Java",
		};
		Some(format!(
			"\t/**\n\t * [{name}] as Java implements it, which [of] wraps in one: each unsigned integer as the\n\t * signed one of its bits, an `Ipv4Addr` or `SocketAddrV4` as the interface it implements,\n\t * and the runtime's `Scalar`, `NonZero`, `USize`, or `ISize` as what it holds,\n\t * checked as Java's value is made one.\n\t */\n\tinterface {nested} {{\n{}\n\t}}\n\n\tcompanion object {{\n\t\t/** [java] as a [{name}], which closes it as Rust drops it, where it is `AutoCloseable`. */\n\t\t@kotlin.jvm.JvmStatic\n\t\tfun of(java: {nested}): {name} = object : {name}, _Native.__Wraps {{\n\t\t\t// Read through `this`, past any parameter of its name, and by a name no member\n\t\t\t// of the interface takes, as each is in camel case.\n\t\t\toverride val __wrapped: {nested} = java\n\n{}\n\t\t}}\n\t}}",
			declared.join("\n\n"),
			wrapped.join("\n\n")
		))
	}

	/// The Rust function C calls for a callback's method or a closure, named `trampoline`,
	/// which calls the Kotlin dispatcher `dispatcher` with the Kotlin value Rust holds:
	/// for a callback, an implementation of the interface `cast` whose method `method` it
	/// calls, and for a closure, a value of the function type `cast`. A closure returning a
	/// `Result` fails by throwing the exception `thrown`, whose error the glue writes
	/// through C's last out pointer, after the one its value goes through.
	fn trampoline(
		&mut self,
		trampoline: &str,
		dispatcher: &str,
		what: &str,
		(lent, ret, thrown): (&[Type], &Type, Option<&str>),
		(c_params, c_ret): (&[Ty], &Ty),
		(cast, method): (&str, Option<&str>),
	) {
		self.dispatchers.push(dispatcher.to_string());
		let mut rust_params = vec!["data: *mut c_void".to_string()];
		let mut jvalues = vec!["jvalue { l: data.cast() }".to_string()];
		let mut kt_params = vec!["o: Any".to_string()];
		let mut sig = String::from("(Ljava/lang/Object;");
		let mut pre = Vec::new();
		let mut args = Vec::new();
		let mut finally = Vec::new();
		for (k, (ty, c)) in lent.iter().zip(c_params).enumerate() {
			let rust_ty = rust_c(c);
			rust_params.push(format!("p{k}: {rust_ty}"));
			let (jni, native) = jni_type(self.abi, c, ty);
			sig.push_str(descriptor(jni));
			kt_params.push(format!("p{k}: {native}"));
			let (field, value) = match c {
				Ty::Bool => ("z", format!("p{k}")),
				Ty::Int(int) => (jvalue_field(jni), format!("p{k} as {}", jni_int(*int))),
				Ty::F32 => ("f", format!("p{k}")),
				Ty::F64 => ("d", format!("p{k}")),
				Ty::Char => ("i", format!("p{k} as jint")),
				Ty::Enum(_) => ("i", format!("p{k}")),
				Ty::Handle { .. } => ("j", format!("p{k} as usize as jlong")),
				Ty::Buf => ("l", format!("unsafe {{ rt::lent(env, p{k}) }}")),
				Ty::Struct(_)
					if let Some(opaque) = opaque_of(self.abi, c)
						&& one_word(&opaque) =>
				{
					("j", to_kotlin(&opaque, &format!("p{k}"), 0))
				}
				_ => (
					"l",
					format!("{{ let mut w = rt::Writer::default(); w.put(p{k}); w.array(env) }}"),
				),
			};
			jvalues.push(format!("jvalue {{ {field}: {value} }}"));
			match c {
				Ty::Handle { .. } => {
					let l = format!("l{k}");
					let lifted = self.lift(ty, c, &format!("p{k}"), true);
					pre.push(format!("val {l} = {lifted}"));
					finally.push(format!("{l}.handle.end()"));
					args.push(l);
				}
				_ => args.push(self.lift(ty, c, &format!("p{k}"), true)),
			}
		}
		let outs = &c_params[lent.len()..];
		let slot = match outs {
			[Ty::Slot(slot)] => {
				sig.push('J');
				kt_params.push("slot: Long".to_string());
				jvalues.push("jvalue { j: o0 as usize as jlong }".to_string());
				Some(slot)
			}
			_ => None,
		};
		sig.push(')');
		// A `Result` returns whether it is ok, writing its value and its error through the
		// out pointers after the parameters.
		for (k, c) in outs.iter().enumerate() {
			rust_params.push(format!("o{k}: {}", rust_c(c)));
		}
		// A slot's setter carries both sides. Only direct results use JNI's exception path.
		let thrown = thrown.filter(|_| slot.is_none());
		let c_ok = match (thrown, outs) {
			(None, _) => c_ret.clone(),
			(Some(_), [Ty::Out(ok), _]) => (**ok).clone(),
			(Some(_), _) => Ty::Void,
		};
		let (ret_jni, ret_native) = jni_type(self.abi, &c_ok, ret);
		sig.push_str(descriptor(ret_jni));
		let call_kind = call_method(ret_jni);
		let rust_ret = rust_c(c_ret);
		let back = match &c_ok {
			Ty::Void => String::new(),
			Ty::Bool => "ret".to_string(),
			Ty::Int(int) => from_jni(*int, "ret"),
			Ty::F32 | Ty::F64 => "ret".to_string(),
			Ty::Char => "ret as u32".to_string(),
			// A buffer Rust frees, as `buf_copy` makes one.
			Ty::Buf => "crate::rt::Buf::vec(rt::bytes(env, ret).unwrap_or_default())".to_string(),
			Ty::Struct(_)
				if let Some(opaque) = opaque_of(self.abi, &c_ok)
					&& one_word(&opaque) =>
			{
				from_kotlin(&opaque, &["ret".to_string()])
			}
			// Encoded, as an option of an opaque value or one past a word, which names no
			// array or text to refer to.
			Ty::Struct(_) => "rt::Reader::plain(&rt::bytes(env, ret).unwrap_or_default()).get()".to_string(),
			_ => unreachable!("a callback or closure returns no {c_ok:?}"),
		};
		let back = match thrown {
			None => format!("rt::unwinds(env, \"{what}\");\n\t\t{back}"),
			Some(_) => {
				let err = outs.len() - 1;
				let ok = match c_ok {
					Ty::Void => String::new(),
					_ => format!("unsafe {{ o0.write({back}) }};\n\t\t"),
				};
				format!(
					"if let Some(error) = rt::thrown(env, \"{what}\") {{\n\t\t\tunsafe {{ o{err}.write(crate::rt::Buf::vec(error)) }};\n\t\t\treturn false;\n\t\t}}\n\t\t{ok}true"
				)
			}
		};
		let invoke = format!(
			"let ret = unsafe {{ ((**env).v1_2.CallStatic{call_kind}MethodA)(env, rt::class(), id, args.as_ptr()) }};"
		);
		let types: Vec<&str> = rust_params
			.iter()
			.map(|p| p.split_once(": ").expect("a typed parameter").1)
			.collect();
		let types = types.join(", ");
		let _ = write!(
			self.glue,
			"static M_{trampoline}: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\n/// Its `C-unwind` body as the C function the C ABI takes, which calls it as `C-unwind`.\n/// The body is scoped to the initializer, so no other trampoline's name can clash with it.\n#[allow(non_upper_case_globals, reason = \"named as the function\")]\nconst {trampoline}: unsafe extern \"C\" fn({types}) -> {rust_ret} = {{\n\tunsafe extern \"C-unwind\" fn body({}) -> {rust_ret} {{\n\t\trt::upcall(\"{what}\", |env| {{\n\t\t\tlet id = rt::method(env, &M_{trampoline}, c\"{dispatcher}\", c\"{sig}\");\n\t\t\tlet args = [{}];\n\t\t\t{invoke}\n\t\t\tlet _ = &ret;\n\t\t\t{back}\n\t\t}})\n\t}}\n\tunsafe {{ std::mem::transmute::<unsafe extern \"C-unwind\" fn({types}) -> {rust_ret}, _>(body) }}\n}};\n\n",
			rust_params.join(", "),
			jvalues.join(", ")
		);
		if thrown.is_some() {
			self.fails = true;
		}
		let call = match method {
			Some(method) => format!("o.{method}"),
			None => "o".to_string(),
		};
		let result = format!("{call}({})", args.join(", "));
		let lowered = match slot {
			Some(slot) => format!("__output_{} {{ {result} }}.set(slot)", self.bare(slot)),
			None => self.lower_ret(&c_ok, ret, &result),
		};
		let ret_decl = match c_ok {
			Ty::Void => String::new(),
			_ => format!(": {ret_native}"),
		};
		// A closure's function type is erased, so the cast cannot check it.
		let cast_line = match method {
			Some(_) => format!("\t\tval o = o as {cast}\n"),
			None => format!("\t\t@kotlin.Suppress(\"UNCHECKED_CAST\")\n\t\tval o = o as {cast}\n"),
		};
		let body = match finally.is_empty() {
			true => format!("{cast_line}\t\treturn {lowered}"),
			false => format!(
				"{cast_line}\t\t{}\n\t\ttry {{\n\t\t\treturn {lowered}\n\t\t}} finally {{\n\t\t\t{}\n\t\t}}",
				pre.join("\n\t\t"),
				finally.join("\n\t\t\t")
			),
		};
		let body = match c_ok {
			Ty::Void => body.replacen("return ", "", 1),
			_ => body,
		};
		let _ = write!(
			self.natives,
			"\t@kotlin.jvm.JvmStatic private fun {dispatcher}({}){ret_decl} {{\n{body}\n\t}}\n\n",
			kt_params.join(", ")
		);
	}

	/// A native method `bare`, taking `params` and returning `ret` (JNI type, Kotlin
	/// type), whose glue runs `body` with each parameter named `p0`, `p1`, ...
	/// `code`, which closes moved arguments however the call ends, behind the check that
	/// refuses a call off its target, so a refused call leaves them open.
	fn refused_first(&self, bare: &str, code: String) -> String {
		let api = self.abi.api;
		match api.everywhere(self.on) {
			true => code,
			false => format!(
				"run {{\n\t_Native.check({}uL, \"{}_{bare}\")\n{}\n}}",
				self.on.0 & api.all().0,
				self.abi.prefix,
				indent_by(&code, 1)
			),
		}
	}

	/// Share one set of JNI methods between ready polls and synchronous closures.
	/// Capture the outcome first so only a producer's exception can become a Result error.
	fn slot_output(&mut self, stem: &str, output: &FutureOutput) {
		let abi = self.abi;
		let on = std::mem::replace(&mut self.on, abi.output_on(output));
		let kt = self.kt(&output.ok);
		let set = self.setter(&abi.slot_set(output), &output.ok, "value");
		let value = match output.ok {
			Type::Unit => "body()",
			_ => "val value = body()",
		};
		let body = match (&output.err, abi.slot_fail(output)) {
			(Some(err), Some(fail)) => {
				let thrown = self.exception(err);
				let failed = indent_by(&self.setter(&fail, err, "error"), 4);
				format!(
					"\t\ttry {{\n\t\t\t{value}\n\t\t\t__Setter {{ slot ->\n{}\n\t\t\t}}\n\t\t}} catch (e: {thrown}) {{\n\t\t\tval error = e.error\n\t\t\t__Setter {{ slot ->\n{failed}\n\t\t\t}}\n\t\t}}",
					indent_by(&set, 4)
				)
			}
			_ => format!("\t\t{value}\n\t\t__Setter {{ slot ->\n{}\n\t\t}}", indent_by(&set, 3)),
		};
		// Inline so a future can suspend in body(), while a synchronous closure runs
		// the same conversion immediately, inside its unwinding dispatcher.
		let name = format!("__output_{}", self.bare(&Abi::output_slot(stem)));
		let _ = write!(
			self.natives,
			"\tprivate inline fun {name}(body: () -> {kt}): __Setter = kotlin.run {{\n{body}\n\t}}\n\n"
		);
		if abi.futures.contains(stem) {
			let _ = write!(
				self.natives,
				"\tfun {}(body: suspend () -> {kt}): suspend () -> Any? = {{ {name} {{ body() }} }}\n\n",
				settable(self.bare(stem))
			);
		}
		self.on = on;
	}

	/// Kotlin statements calling the setter `sig` with the slot `slot` and the Kotlin value `e`
	/// of `ty`, as a call passes a parameter taken by value, with its native method.
	fn setter(&mut self, sig: &abi::Sig, ty: &Type, e: &str) -> String {
		let bare = self.bare(&sig.name).to_string();
		self.params = vec!["slot".to_string(), e.to_string()];
		self.room = room(sig.params.iter().map(|(_, c)| c_slots(c)).sum(), false, false);
		self.suspends = false;
		let mut n = 1;
		let mut args = vec![Arg {
			jni: vec!["jlong"],
			native: vec!["Long".to_string()],
			exprs: vec!["slot".to_string()],
			rust_args: vec!["p0 as usize as _".to_string()],
			..Arg::default()
		}];
		if *ty != Type::Unit {
			let (_, c) = &sig.params[1];
			args.push(self.arg(ty, c, e, &mut n, None));
		}
		let native: Vec<(&str, String)> = args
			.iter()
			.flat_map(|a| a.jni.iter().copied().zip(a.native.iter().cloned()))
			.collect();
		let params: Vec<(&str, &str)> = native.iter().map(|(j, k)| (*j, k.as_str())).collect();
		let rust_pre: Vec<String> = args.iter().flat_map(|a| a.rust_pre.clone()).collect();
		let mut rust_args: Vec<String> = args.iter().flat_map(|a| a.rust_args.clone()).collect();
		// A failed check aborts, naming the setter.
		if sig.status().is_some() {
			rust_args.push("std::ptr::null_mut()".to_string());
		}
		let body = format!(
			"{}\n\t\tcrate::{}_{}({})",
			rust_pre.join("\n\t\t"),
			self.unwind,
			sig.name,
			rust_args.join(", ")
		);
		self.native(&bare, &params, ("()", "Unit"), &body);
		let exprs: Vec<String> = args.iter().flat_map(|a| a.exprs.clone()).collect();
		let after: Vec<String> = args.iter().flat_map(|a| a.after.clone()).collect();
		let mut code = match after.is_empty() {
			true => format!("_Native.{bare}({})", exprs.join(", ")),
			false => self.moving(&exprs, |args| format!("_Native.{bare}({args})"), &after),
		};
		for arg in args.iter().rev() {
			code = arg.wrap(code);
		}
		code
	}

	fn native(&mut self, bare: &str, params: &[(&str, &str)], ret: (&str, &str), body: &str) {
		self.declare(bare, params, ret, body, false);
	}

	fn declare(&mut self, bare: &str, params: &[(&str, &str)], ret: (&str, &str), body: &str, fast: bool) {
		let kt: Vec<String> = params
			.iter()
			.enumerate()
			.map(|(n, (_, k))| format!("p{n}: {k}"))
			.collect();
		// On a target its item is not on, the native method throws before it calls in. The
		// methods a native declares beside its own name end in `$` and a suffix, which no C
		// name has, so they never take another's name.
		let api = self.abi.api;
		let external = match api.everywhere(self.on) {
			true => bare.to_string(),
			false => {
				let external = format!("{bare}$on");
				let args: Vec<String> = (0..params.len()).map(|n| format!("p{n}")).collect();
				let _ = write!(
					self.natives,
					"\t@kotlin.jvm.JvmStatic fun {bare}({}): {} {{\n\t\tcheck({}uL, \"{}_{bare}\")\n\t\treturn `{external}`({})\n\t}}\n\n",
					kt.join(", "),
					ret.1,
					self.on.0 & api.all().0,
					self.abi.prefix,
					args.join(", ")
				);
				external
			}
		};
		let bare = external.as_str();
		let plain = match fast {
			true => {
				let args: Vec<String> = (0..params.len()).map(|n| format!("p{n}")).collect();
				let (kt, args) = (kt.join(", "), args.join(", "));
				let _ = write!(
					self.natives,
					"\t@kotlin.jvm.JvmStatic fun {}({kt}): {ret} = if (proven) `{bare}$fast`({args}) else `{bare}$plain`({args})\n\n\t@dalvik.annotation.optimization.FastNative\n\t@kotlin.jvm.JvmStatic external fun `{bare}$fast`({kt}): {ret}\n\n",
					tick(bare),
					ret = ret.1
				);
				format!("{bare}$plain")
			}
			false => bare.to_string(),
		};
		let _ = write!(
			self.natives,
			"\t@kotlin.jvm.JvmStatic external fun {}({}): {}\n\n",
			tick(&plain),
			kt.join(", "),
			ret.1
		);
		let rust: Vec<String> = params
			.iter()
			.enumerate()
			.map(|(n, (j, _))| format!("p{n}: {j}"))
			.collect();
		let mut all = vec!["env: *mut JNIEnv".to_string(), "_: jclass".to_string()];
		all.extend(rust);
		let function = format!("Java_{}__1Native_{}", mangle(&self.abi.prefix), mangle(&plain));
		if fast {
			let jvm: String = params.iter().map(|(j, _)| descriptor(j)).collect();
			let _ = writeln!(
				self.fast,
				"\t\tJNINativeMethod {{ name: c\"{bare}$fast\".as_ptr() as _, signature: c\"({jvm}){}\".as_ptr() as _, fnPtr: {function} as *mut c_void }},",
				descriptor(ret.0)
			);
		}
		let head = format!(
			"#[unsafe(no_mangle)]\npub unsafe extern \"system\" fn {function}({}) -> {}",
			all.join(", "),
			ret.0
		);
		let _ = write!(
			self.glue,
			"{head} {{\n\trt::entry(env, move || -> {} {{\n\t\tunsafe {{\n\t\t\t{body}\n\t\t}}\n\t}})\n}}\n\n",
			ret.0
		);
	}

	/// `text`, a function's docs without its sections, then its `# Errors` as `@throws` of
	/// its exception, and its `# Panics` as when it aborts.
	fn function_docs(&mut self, function: &Function, text: String) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		if let Some(panics) = &sections.panics {
			let _ = write!(text, "\n\n# Aborts\n\n{panics}");
		}
		match (&sections.errors, &function.err) {
			(Some(errors), Some(err)) => {
				let thrown = self.exception(err);
				let _ = write!(text, "\n\n@throws {thrown} {errors}");
			}
			(Some(errors), None) => {
				let _ = write!(text, "\n\n# Errors\n\n{errors}");
			}
			(None, _) => {}
		}
		text.trim().to_string()
	}

	/// What a link in KDoc names for `target`, if Kotlin has it.
	fn link(&self, target: doc::Target<'_>) -> Option<String> {
		let abi = self.abi;
		let owner = |owner: doc::Owner| self.class(&abi.owner_c_name(owner));
		Some(match target {
			doc::Target::Record(i) => owner(doc::Owner::Record(i)),
			doc::Target::Enum(i) => owner(doc::Owner::Enum(i)),
			doc::Target::Object(i) => owner(doc::Owner::Object(i)),
			doc::Target::Callback(i) => owner(doc::Owner::Callback(i)),
			doc::Target::Variant(i, v) => {
				let e = &abi.api.enums[i];
				format!("{}.{}", owner(doc::Owner::Enum(i)), variant_names(e).swap_remove(v))
			}
			doc::Target::Field(i, n) => format!(
				"{}.{}",
				owner(doc::Owner::Record(i)),
				field_names(&abi.api.records[i].fields).swap_remove(n)
			),
			doc::Target::Constant(c) => self.locked.get(&format!("const {}", c.path.join("::")))?.clone(),
			doc::Target::Function(of, f) => {
				let member = self.locked.get(&rust2_c::keys::function_key(f))?;
				let lent = match of {
					Some(doc::Owner::Record(i)) => self.on_loan(f, &Ty::Struct(abi.record(i))),
					Some(doc::Owner::Enum(i)) => self.on_loan(f, &abi.ty(&Type::Enum(i))),
					_ => OnLoan::Never,
				};
				match of {
					// An extension of a borrow, which KDoc names bare.
					Some(of) if lent != OnLoan::Only => format!("{}.{member}", owner(of)),
					_ => member.clone(),
				}
			}
		})
	}

	/// The exception Kotlin throws for an error of type `e`, declared once.
	fn exception(&mut self, e: &Type) -> String {
		// A `()` error is the runtime's, holding no value.
		if *e == Type::Unit {
			rust2_c::keys::exception(&mut self.locked, self.abi, e, "kotlin.Unit", "UnitException");
			return self.own("UnitException");
		}
		let kt = self.kt(e);
		if let Some(name) = self.thrown.get(&kt) {
			rust2_c::keys::exception(&mut self.locked, self.abi, e, &kt, name);
			return name.clone();
		}
		// Named by the type as it reads unqualified, so qualifying it renames no exception, and
		// text, wherever it is held, named `String`, as Kotlin's own text is.
		let mut bare = String::new();
		for word in self
			.unqualified(&kt)
			.split_inclusive(|c: char| !c.is_alphanumeric() && c != '_')
		{
			let (ident, sep) = word.split_at(word.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '_').len());
			bare.push_str(if ident == "Str" { "String" } else { ident });
			bare.push_str(sep);
		}
		let name = format!("{}Exception", bare.replace(['?', '<', '>', ',', ' ', '.'], ""));
		let name = self.claim(&name, format!("the exception of `{kt}`"));
		rust2_c::keys::exception(&mut self.locked, self.abi, e, &kt, &name);
		self.exceptions.insert(name.clone(), e.clone());
		self.thrown.insert(kt, name.clone());
		name
	}

	/// Asserts that no two members of the type `rust`, each by its kind and Kotlin name, are
	/// one, as [`abi::assert_apart`] does.
	fn distinct(&self, rust: &str, members: &[String]) {
		abi::assert_apart(rust, "Kotlin", members, |a, b| a == b);
	}

	/// The name each of a type's `methods` takes, of `owner` (whose IR type is `owner_ty`),
	/// apart from the others of its place and from what `taken` holds of that place, as
	/// [`Gen::names`] keeps them.
	fn methods_named(
		&self,
		methods: &[Function],
		owner: (Option<&Ty>, Option<&Type>),
		taken: impl Fn(Place, &str) -> bool,
	) -> Vec<String> {
		let mut named = vec![String::new(); methods.len()];
		for place in [Place::Member, Place::Static] {
			let of: Vec<usize> = (0..methods.len())
				.filter(|&k| (methods[k].receiver.is_some()) == (place == Place::Member))
				.collect();
			let functions: Vec<&Function> = of.iter().map(|&k| &methods[k]).collect();
			for (k, name) in of
				.into_iter()
				.zip(self.names(&functions, owner, place, |d| taken(place, d)))
			{
				named[k] = name;
			}
		}
		named
	}

	/// The JVM method each of a type's `methods`, Kotlin's `named`, compiles to, of `owner`
	/// (whose IR type is `owner_ty`): apart across both places, since a companion's
	/// `@JvmStatic` member shares the class's names, from the JVM methods `taken` names,
	/// `java.lang.Object`'s, and Java's keywords, as [`abi::named`] keeps a scope's, so Rust's
	/// `new` is `new_` on the JVM. So of Rust's `count(&self)`
	/// and `count_()`, both Kotlin's `count`, the method keeps `count` on the JVM in either
	/// order.
	fn jvm_named(
		&mut self,
		methods: &[Function],
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		named: &[String],
		taken: &[String],
	) -> Vec<String> {
		let abi = self.abi;
		let (mut rust, mut spelled, mut getters, mut types) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
		for (method, member) in methods.iter().zip(named) {
			let place = match method.receiver {
				Some(_) => Place::Member,
				None => Place::Static,
			};
			let (name, declared) = self.spelled(method, (owner, owner_ty), place);
			let kind = declared.split_once(' ').map_or("fun", |(kind, _)| kind);
			// What `function_on` declares.
			let (back, export) = match (owner.zip(owner_ty)).and_then(|(o, ty)| abi.handed_back(method, o, ty)) {
				Some((back, export, _)) => (Some(back), export),
				None => (None, abi.export(method, owner)),
			};
			let function = back.as_ref().unwrap_or(method);
			// A value class's member is Java's as a static taking the value first, and a future's
			// takes its continuation last, neither of which `Object`'s methods do.
			let apart =
				export.future.is_some() || (place == Place::Member && owner_ty.is_some_and(|ty| boxed(abi.api, ty)));
			let params = (!apart).then(|| jvm_params(function));
			rust.push(name);
			spelled.push(jvm_name(&format!("{kind} {member}")));
			getters.push(kind == "val");
			types.push(params);
		}
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let own = |rust: &str, jvm: &str| jvm == rust || abi::snake(jvm) == rust;
		let taken = |k: usize, jvm: &str| {
			let object = types[k].as_ref().is_some_and(|params| object_method(jvm, params));
			taken.iter().any(|t| t == jvm) || java_keyword(jvm) || (!getters[k] && object)
		};
		abi::named(&rust, spelled, own, taken, abi::underscored)
	}

	/// The name each of `functions` takes in `place` of `owner` (whose IR type is
	/// `owner_ty`) if it has one, or at the top level, apart from each other and from what
	/// `taken` holds of a declaration's kind and name, such as `fun of`, as [`abi::named`]
	/// keeps a scope's.
	fn names(
		&self,
		functions: &[&Function],
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		place: Place,
		taken: impl Fn(&str) -> bool,
	) -> Vec<String> {
		let (rust, spelled): (Vec<String>, Vec<String>) = (functions.iter())
			.map(|function| self.spelled(function, (owner, owner_ty), place))
			.unzip();
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let unkind = |declared: &str| {
			declared
				.split_once(' ')
				.map_or(declared.to_string(), |(_, name)| name.to_string())
		};
		// A constant's upper case reads back as it is, and each other's camel case in snake case.
		let own = |rust: &str, declared: &str| {
			let name = unkind(declared);
			name == rust || abi::snake(&name) == rust
		};
		let quoted = |declared: &str| match declared.split_once(' ') {
			Some((kind, name)) => taken(&format!("{kind} {}", kw(name))),
			None => taken(declared),
		};
		(abi::named(&rust, spelled, own, |_, name| quoted(name), abi::underscored).iter())
			.map(|declared| kw(&unkind(declared)))
			.collect()
	}

	/// The declaration `function` makes in `place` of `owner` (whose IR type is `owner_ty`)
	/// if it has one, before it keeps apart from any other: the Rust name it spells, and its
	/// kind and Kotlin name, unquoted, such as `fun intoLabel`.
	fn spelled(
		&self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		place: Place,
	) -> (String, String) {
		let abi = self.abi;
		let (back, export) = match (owner.zip(owner_ty)).and_then(|(owner, ty)| abi.handed_back(function, owner, ty)) {
			Some((back, export, _)) => (Some(back), export),
			None => (None, abi.export(function, owner)),
		};
		let function = back.as_ref().unwrap_or(function);
		let owner_c = match owner {
			Some(Ty::Struct(n) | Ty::Enum(n) | Ty::Handle { name: n, .. }) => Some(n.as_str()),
			_ => None,
		};
		let own = owner_c.and_then(|o| export.named.strip_prefix(o)?.strip_prefix('_'));
		let reserved: &[&str] = match owner_ty {
			Some(Type::Object(_)) => &["close", "equals", "hashCode", "toString", "handle"],
			Some(Type::Record(_)) => &["copy", "equals", "hashCode", "toString"],
			// A plain enum is a Kotlin enum, which has its own.
			Some(Type::Enum(i)) if abi.api.enums[*i].plain() => &[
				"equals",
				"hashCode",
				"toString",
				"of",
				"value",
				"name",
				"ordinal",
				"compareTo",
			],
			Some(_) => &["equals", "hashCode", "toString"],
			None => &[],
		};
		// What a value converts to a borrow by, and what every borrow has.
		let lent: &[&str] = match (owner, owner_ty) {
			(Some(owner), Some(Type::Record(_) | Type::Enum(_))) if function.receiver.is_some() => {
				match self.on_loan(function, owner) {
					OnLoan::Never => &["asRef", "asMut", "intoRef", "intoMut"],
					_ => &["asRef", "asMut", "intoRef", "intoMut", "close", "copy"],
				}
			}
			_ => &[],
		};
		let reserved = &[reserved, lent].concat();
		// Named as Rust's path is, whatever C's clashes rename.
		let rust = own.unwrap_or_else(|| self.bare(&export.named)).to_string();
		let mut member = member(&rust, reserved).trim_matches('`').to_string();
		let receiver = function.receiver.filter(|_| owner.is_some());
		let property = matches!(
			(function.access, place, receiver),
			(Access::Field { .. }, Place::Member, _) | (Access::Const, _, None)
		) && function.params.is_empty();
		let borrowed_object_method = place == Place::Member
			&& matches!(owner_ty, Some(Type::Object(_)))
			&& receiver.is_some()
			&& !property
			&& export.future.is_none()
			&& abi.twin(function, owner).and_then(|t| t.receiver).is_some();
		if borrowed_object_method && object_method(&member, &jvm_params(function)) {
			member.push('_');
		}
		let member = member.as_str();
		let declared = match (property, function.access) {
			(true, Access::Const) => format!("val {}", member.to_uppercase()),
			(true, _) => format!("val {member}"),
			(false, _) => format!("fun {member}"),
		};
		(rust, declared)
	}

	/// `function`'s Kotlin form `member`, compiled to the JVM method `jvm`, of `owner` (whose
	/// IR type is `owner_ty`) if it has one, apart from the members `taken` names, with its
	/// native methods and glue, and the bridge Java calls it through, if it needs one: a
	/// static of the companion for a value class's member, else beside it.
	fn function(
		&mut self,
		function: &Function,
		owner: (Option<&Ty>, Option<&Type>),
		place: Place,
		(member, jvm): (&str, &str),
		taken: &[String],
	) -> Option<(String, Option<String>)> {
		let on = std::mem::replace(&mut self.on, function.on);
		let code = self.function_on(function, owner, place, (member, jvm), taken);
		self.on = on;
		code
	}

	fn function_on(
		&mut self,
		function: &Function,
		(owner, owner_ty): (Option<&Ty>, Option<&Type>),
		place: Place,
		(member, jvm): (&str, &str),
		taken: &[String],
	) -> Option<(String, Option<String>)> {
		let abi = self.abi;
		// A value is immutable in Kotlin, so its `&mut self` method returns it as the call
		// left it, calling the C function in place on a copy it hands back.
		let loan = place == Place::Loan;
		let twin = self.twin(function, owner, loan);
		let handed_back = (owner.zip(owner_ty).filter(|_| !loan)).and_then(|(owner, ty)| match &twin {
			Some(twin) => abi.handed_native(function, owner, ty, twin),
			None => abi.handed_back(function, owner, ty),
		});
		let (back, export, handed, borrowed, params, returns) = if let Some((back, export, handed)) = handed_back {
			// The value comes back before what Rust returns.
			let (params, returns) = twin.map_or_else(Default::default, |t| {
				let returns = match function.ok {
					Type::Unit => Vec::new(),
					_ => [vec![None], t.returns].concat(),
				};
				(t.params, returns)
			});
			(Some(back), export, Some(handed), None, params, returns)
		} else if let Some(t) = twin {
			(None, t.export, None, t.receiver, t.params, t.returns)
		} else {
			(None, abi.export(function, owner), None, None, Vec::new(), Vec::new())
		};
		let function = back.as_ref().unwrap_or(function);
		self.params = locals(&function.params);
		// Whether a parameter crosses as a borrow rather than as a value.
		let lent = |index: usize| params.get(index).is_some_and(Option::is_some);
		let written = (function.params.iter().enumerate()).any(|(index, p)| p.ty.written() && !lent(index));
		self.room = room(
			(export.call.params.iter())
				.map(|(_, c)| match c {
					// A view beside the borrow that may stand in its place.
					Ty::View(tag) => c_slots(&abi.views[tag].0) + 8,
					c => c_slots(c),
				})
				.sum(),
			export.future.is_some(),
			written,
		);
		let c_name = export.call.name.clone();
		let bare = self.bare(&c_name).to_string();
		// Its Kotlin name, which a failed check's error names the call by.
		let receiver = function.receiver.filter(|_| owner.is_some());
		let property = matches!(
			(function.access, place, receiver),
			(Access::Field { .. }, Place::Member | Place::Loan, _) | (Access::Const, _, None)
		) && function.params.is_empty();
		let top = owner.is_none();
		let kind = match property {
			true => "val",
			false => "fun",
		};
		let mut member = match top {
			true => self.claim(member, format!("fn `{}`", function.path.join("::"))),
			false => member.to_string(),
		};
		// A member its type declares already takes a trailing `_`.
		while taken.contains(&format!("{kind} {member}")) {
			member = format!("{}_", member.trim_matches('`'));
		}
		let host = match owner_ty {
			Some(ty) => {
				let kt = self.kt(ty);
				format!("{}.{}", self.unqualified(&kt), member.trim_matches('`'))
			}
			None => member.trim_matches('`').to_string(),
		};
		if export.call.status().is_some() && abi::holds(function) {
			self.holders.insert(export.held.clone(), abi::holder(function, &host));
		}

		let mut n = 0;
		let mut args: Vec<Arg> = Vec::new();
		let mut c_params = export.call.params.iter();
		self.suspends = export.future.is_some();
		if let Some(receiver) = receiver {
			let (_, c) = c_params.next().expect("a method has its receiver");
			let ty = owner_ty.expect("a method has its type").clone();
			let arg = match c {
				Ty::Ref(_) => {
					let lent = borrowed.as_ref().expect("a borrowed receiver has its referent");
					self.loan_arg(lent, receiver == Receiver::Mut, c, "this", &mut n)
				}
				Ty::Handle { .. } => {
					let mut arg = Arg::default();
					let p = format!("p{n}");
					n += 1;
					arg.jni.push("jlong");
					arg.native.push("Long".to_string());
					// Qualified, and named fresh, apart from the parameters in scope.
					let h = self.fresh("h");
					arg.open.push(format!("this.handle.hold {{ {h} ->"));
					arg.exprs.push(h);
					arg.rust_args.push(format!("{p} as usize as _"));
					let copy = matches!(ty, Type::Object(i) if abi.api.objects[i].copy);
					if receiver == Receiver::Owned && !copy {
						arg.after.push("this.handle.abandon()".to_string());
					}
					arg
				}
				_ => self.arg(&ty, c, "this", &mut n, None),
			};
			args.push(arg);
		}
		let mut kt_params = Vec::new();
		let mut closures = Vec::new();
		let names = self.params.clone();
		// What a borrow the call returns may borrow from, and all it borrows, by their Kotlin
		// names.
		let mut lenders: Vec<(ir::Arg, &str)> = borrowed.iter().map(|_| (ir::Arg::Receiver, "this")).collect();
		let mut fences: Vec<&str> = lenders.iter().map(|(_, name)| *name).collect();
		// Each parameter Rust writes back, by its Kotlin name, and what it holds.
		let mut written: Vec<(String, Type)> = Vec::new();
		for (index, (param, name)) in function.params.iter().zip(&names).enumerate() {
			let (_, c) = c_params.next().expect("each parameter has its C one");
			// The env of the thread calling, which JNI passes the native method.
			if param.ty == Type::Jni(Jni::Env) {
				args.push(Arg {
					rust_args: vec!["env as _".to_string()],
					..Arg::default()
				});
				continue;
			}
			if let Some(Some(lent)) = params.get(index) {
				let m = match param.ty {
					Type::Ref(m, _) => m,
					_ => unreachable!("only a reference is lent"),
				};
				fences.push(name);
				let kt = self.loan_param(lent, m);
				match c {
					Ty::View(tag) => {
						let ty = param.ty.base();
						let referent = match lent {
							Lent::Value(ty) => self.referent(ty),
							_ => self.kt(ty),
						};
						kt_params.push(format!("{name}: {}<{referent}>", self.own("Arg")));
						args.push(self.view_arg(ty, lent, tag, name, &mut n));
					}
					_ => {
						kt_params.push(format!("{name}: {kt}"));
						lenders.push((ir::Arg::Param(index), name));
						args.push(self.loan_arg(lent, m == Mutability::Mut, c, name, &mut n));
					}
				}
				continue;
			}
			kt_params.push(format!("{name}: {}", self.function_param(param)));
			let trampoline = match (&param.ty, c) {
				(Type::Closure(closure), Ty::Fn(..)) => {
					c_params.next().expect("a closure has its data");
					if closure.kept {
						c_params.next().expect("a kept closure has its free");
					}
					let t = format!("kt_{c_name}_{}", abi::escape(&param.name));
					closures.push((param, c.clone(), t.clone()));
					Some(t)
				}
				_ => None,
			};
			match &param.ty {
				Type::Ref(_, inner) if param.ty.written() => {
					written.push((name.clone(), (**inner).clone()));
					args.push(self.arg(inner, c, &format!("{name}.value"), &mut n, None));
				}
				_ => args.push(self.arg(&param.ty, c, name, &mut n, trampoline.as_deref())),
			}
		}
		for (param, c, trampoline) in closures {
			let (Type::Closure(closure_), Ty::Fn(c_lent, c_ret)) = (&param.ty, &c) else {
				unreachable!()
			};
			let (lent, ret) = (&closure_.params, &closure_.ok);
			let kt = self.kt(&param.ty);
			let dispatcher = format!("{bare}__{}", abi::snake(&param.name));
			// Its error is the exception Kotlin throws for a function's `String` one.
			let thrown = closure_.err.as_ref().map(|err| self.exception(err));
			self.trampoline(
				&trampoline,
				&dispatcher,
				&c_name,
				(lent, ret, thrown.as_deref()),
				(c_lent, c_ret),
				(&kt, None),
			);
		}
		let outs: Vec<(String, Ty)> = c_params.filter(|(_, ty)| !abi::is_status(ty)).cloned().collect();
		let status = export.call.status().is_some();
		let native_params: Vec<(&str, String)> = args
			.iter()
			.flat_map(|a| a.jni.iter().copied().zip(a.native.iter().cloned()))
			.collect();
		let mut exprs: Vec<String> = args.iter().flat_map(|a| a.exprs.clone()).collect();
		// ART's garbage collector waits on such a call, so it allocates nothing. Even a failed
		// borrow calls a Kotlin factory. Only the flat output path can add an array: its
		// SetLongArrayRegion writes a fixed number of words without an upcall.
		let primitive = |ty: &str| {
			matches!(
				ty,
				"()" | "jboolean" | "jbyte" | "jshort" | "jint" | "jlong" | "jfloat" | "jdouble"
			)
		};
		let fast_inputs = !status
			&& native_params.iter().all(|(ty, _)| primitive(ty))
			&& abi.call_class(function, owner_ty, None) == abi::CallClass::Bounded;
		// A future's call also takes the signal its waker parks, if its first poll pends.
		let signal = export.future.is_some().then(|| self.fresh("s"));
		exprs.extend(signal.clone());
		let mut rust_pre = Vec::new();
		for arg in &args {
			rust_pre.extend_from_slice(&arg.rust_pre);
		}
		if status {
			rust_pre.push("let mut status = 0;".to_string());
		}
		let rust_args: Vec<String> = args.iter().flat_map(|a| a.rust_args.clone()).collect();
		let after: Vec<String> = args.iter().flat_map(|a| a.after.clone()).collect();

		// A tuple of one returned whole crosses as its element, written through its one out
		// pointer, and is wrapped back into the tuple class its parameters take; one behind a
		// reference or `Box` is returned as a struct, so crosses as a tuple.
		let single = match &function.ok {
			Type::Tuple(elements) if elements.len() == 1 => Some(self.tuple_class(elements)),
			_ => None,
		};
		let ok = match &function.ok {
			Type::Tuple(elements) if elements.len() == 1 => strip_refs(&elements[0]),
			ok => strip_refs(ok),
		};
		let any_returned_ref = returns.iter().any(Option::is_some);
		// A borrow returned alone crosses as its words, set into this thread's slots.
		let returned_ref = match (outs.as_slice(), returns.as_slice()) {
			([], [Some(back)]) => Some(back),
			_ => None,
		};
		let check = match status {
			true => format!("\n\t\tif status != 0 {{\n\t\t\treturn rt::refuse(env, status, \"{host}\");\n\t\t}}"),
			false => String::new(),
		};
		// Keep every value that can lend each returned borrow strongly reachable, but no other,
		// whose close would end it too. The checked handles still decide whether using it is
		// valid after a lender closes.
		let lenders: Vec<String> = (function.slots())
			.map(|(_, from, _)| {
				let from: Vec<&str> = (lenders.iter())
					.filter(|(arg, _)| from.contains(arg))
					.map(|(_, name)| *name)
					.collect();
				format!("arrayOf<Any?>({})", from.join(", "))
			})
			.collect();
		let r = self.fresh("r");
		let compound = (any_returned_ref && returned_ref.is_none())
			.then(|| self.borrowed_return(function, &returns, &lenders, &r));
		let ret_kt = match (returned_ref, &compound) {
			(Some(back), _) => {
				let kt = self.loan_ty(&back.lent, back.m);
				if back.optional { format!("{kt}?") } else { kt }
			}
			(None, Some((kt, _))) => kt.clone(),
			(None, None) => self.kt(&strip_refs(&function.ok)),
		};
		// What crosses: a tuple of one's element, before it is wrapped.
		let ok_kt = self.kt(&ok);
		let err = function.err.as_ref().map(strip_refs);
		let borrowed_err = returns.last().and_then(Option::as_ref).filter(|_| err.is_some());
		let exception = err.as_ref().map(|e| match borrowed_err {
			Some(back) => self.borrowed_exception(back, e),
			None => self.exception(e),
		});
		// A record returned directly crosses as its scalars, set into slots the call takes,
		// and its other fields encoded into the `byte[]` it returns; an opaque value as its
		// words, unless it returns its one word itself.
		let flat = match (&export.future, outs.is_empty(), any_returned_ref) {
			(None, true, false) if self.room > 0 => direct_record(&ok)
				.filter(|(i, option)| *option || !abi.api.records[*i].opaque.is_some_and(|o| one_word(&o))),
			_ => None,
		};
		let flat = flat.map(|(i, option)| {
			let (a, r) = (self.fresh("a"), self.fresh("r"));
			let (mut slots, mut puts) = (Vec::new(), Vec::new());
			let v = match option {
				true => "ret.value",
				false => "ret",
			};
			let make = self.flat_out(i, v, (&a, &mut slots), (&r, &mut puts));
			if !slots.is_empty() {
				exprs.push(a.clone());
				self.slots = self.slots.max(slots.len());
			}
			Flat {
				option,
				a,
				r,
				slots,
				puts,
				make,
			}
		});
		// The native call, closing what it moves out however it ends, as a closure's failed
		// check unwinding out of it ends it after Rust took them.
		let call = match after.is_empty() {
			true => format!("_Native.{bare}({})", exprs.join(", ")),
			false => {
				let moving = self.moving(&exprs, |args| format!("_Native.{bare}({args})"), &after);
				self.refused_first(&bare, moving)
			}
		};
		// The value the function returns, or, returning nothing, its statement.
		let value;
		// The C call, with the out pointers after its arguments.
		let status_arg = status.then(|| "&mut status".to_string());
		// A future that is not `Send` made from none is made on a home, so a coroutine that
		// resumes on another thread still polls it there.
		let made = match (&export.future, export.homed_call()) {
			(Some(_), Some(homed)) => homed.name,
			_ => c_name.clone(),
		};
		let unwind = self.unwind.clone();
		let rust_call = |outs: &[String]| {
			let args: Vec<String> = rust_args.iter().chain(outs).chain(&status_arg).cloned().collect();
			let call = match &handed {
				// Through the body a closure's failed check unwinds out of.
				Some(h) => h.call(&args).replacen(
					&format!("crate::{}(", h.name),
					&format!("crate::{unwind}_{}(", h.name),
					1,
				),
				None => format!("crate::{unwind}_{made}({})", args.join(", ")),
			};
			// An exception the Rust left pending, which the C function dropped its result
			// for, is thrown once the native method returns with nothing else done.
			match function.jni() {
				true => format!("{{ let ret = {call}; if rt::pending(env) {{ return std::mem::zeroed(); }} ret }}"),
				false => call,
			}
		};
		if let Some(abi::Future { poll, free, .. }) = &export.future {
			// The call makes the future and polls it once, returning its result if ready, or
			// else the future, which a native poll and free take.
			let poll_bare = self.bare(&poll.name).to_string();
			let free_bare = self.bare(&free.name).to_string();
			// A future that is not `Send` takes a status its poll writes on another thread.
			let ps = match poll.status() {
				Some(_) => ", ps",
				None => "",
			};
			let poll_outs: Vec<(String, Ty)> = poll.params[2..]
				.iter()
				.filter(|(_, ty)| *ty != Ty::Out(Box::new(Ty::Status)))
				.cloned()
				.collect();
			let (decl, ptrs, write) = self.glue_outs(&poll_outs, &[], &function.ok, function.err.as_ref());
			let ok_set = match function.err.is_some() {
				true => "let ok = ret == 1;\n\t",
				false => "",
			};
			// A value's method and its borrow's share what polls and frees the future.
			let first = self.shared.insert(poll_bare.clone());
			if first {
				let _ = write!(
					self.glue,
					"unsafe fn jni_{}(f: *mut c_void, waker: crate::rt::Waker, w: &mut rt::Writer, ps: &mut i32) -> bool {{\n\tlet _ = (&w, &ps);\n\tunsafe {{\n\t{decl}\n\tlet ret = crate::{unwind}_{}(f as _, waker{}{ps});\n\tif ret == 0 {{\n\t\treturn false;\n\t}}\n\t{ok_set}{write}\n\ttrue\n\t}}\n}}\n\nunsafe fn jni_{}(f: *mut c_void) {{\n\tunsafe {{ crate::{unwind}_{}(f as _) }}\n}}\n\n",
					poll.name,
					poll.name,
					ptrs.iter().map(|p| format!(", {p}")).collect::<String>(),
					free.name,
					free.name,
				);
			}
			let mut params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			params.push(("jobject", "Waker"));
			let p_signal = format!("p{}", params.len() - 1);
			let start_factory = format!("{bare}__return");
			let poll_factory = format!("{poll_bare}__return");
			for (factory, pending) in [(&start_factory, true), (&poll_factory, false)] {
				if !pending && !first {
					continue;
				}
				self.dispatchers.push(factory.clone());
				let mut lines = self.lift_result(&ok, err.as_ref(), exception.as_deref(), "r");
				if ok == Type::Unit {
					lines.push("Unit".to_string());
				}
				let last = lines.pop().expect("a future has a value");
				let pending = if pending {
					"if (!r.bool()) return __Pending(r.i64(), r.i64())"
				} else {
					""
				};
				let _ = write!(
					self.natives,
					"\t@kotlin.Suppress(\"UNUSED_PARAMETER\")\n\t@kotlin.jvm.JvmStatic private fun {factory}(buffer: java.nio.ByteBuffer, back: kotlin.Array<Any>?): Any? {{\n\t\tval r = __Reader(buffer)\n\t\t{pending}\n{}\t\treturn __Ready({last})\n\t}}\n\n",
					lines.iter().map(|l| format!("\t\t{l}\n")).collect::<String>()
				);
			}
			self.native(&bare, &params, ("jobject", "Any?"), &format!(
				"{}\n\t\tlet f = {};{check}\n\t\tlet Some(w) = rt::start(env, f.cast(), {p_signal}, jni_{}, jni_{}, \"{}\") else {{ return std::ptr::null_mut() }};\n\t\tstatic FACTORY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\tw.value(env, &FACTORY, c\"{start_factory}\", std::ptr::null_mut())",
				rust_pre.join("\n\t\t"), rust_call(&[]), poll.name, free.name, host));
			if first {
				self.native(&poll_bare, &[("jlong", "Long"), ("jlong", "Long")], ("jobject", "Any?"), &format!(
					"match rt::poll(env, p0 as usize as _, p1 as usize as _, jni_{}, \"{}\") {{\n\t\t	Some(w) => {{\n\t\t\t\tstatic FACTORY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\t\t\tw.value(env, &FACTORY, c\"{poll_factory}\", std::ptr::null_mut())\n\t\t\t}},\n\t\t\tNone => std::ptr::null_mut(),\n\t\t}}", poll.name, host));

				self.native(
					&free_bare,
					&[("jlong", "Long")],
					("()", "Unit"),
					&format!("jni_{}(p0 as usize as _)", free.name),
				);
			}
			let call = if after.is_empty() {
				format!("_Native.{bare}({})", exprs.join(", "))
			} else {
				{
					let moving = self.moving(&exprs, |args| format!("_Native.{bare}({args})"), &after);
					self.refused_first(&bare, moving)
				}
			};
			let awaited = format!(
				"_Native.__Signal().let {{ {s} -> _Native.await({call}, {s}, {{ f, n -> _Native.{poll_bare}(f, n) }}, {{ _Native.{free_bare}(it) }}) }}",
				s = signal.as_deref().expect("a future takes a signal")
			);
			value = if ok == Type::Unit {
				format!("{awaited}.let {{ }}")
			} else {
				format!("({awaited}) as {ok_kt}")
			};
		} else if let Some(back) = returned_ref {
			let mut native = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect::<Vec<_>>();
			let slot = native.len();
			native.push(("jlongArray", "kotlin.LongArray"));
			self.slots = self.slots.max(4);
			self.native(
				&bare,
				&native,
				("()", "Unit"),
				&format!(
					"{}\n\t\tlet ret = {};{check}\n\t\trt::slots(env, p{slot}, &rt::words({}));",
					rust_pre.join("\n\t\t"),
					rust_call(&[]),
					carried(back, "ret")
				),
			);
			let a = self.fresh("loan");
			exprs.push(a.clone());
			let invoke = self.invoke(&bare, &exprs, &after);
			let make = self.made_loan(back, &std::array::from_fn(|k| format!("{a}[{k}]")), &lenders[0]);
			let make = match back.optional {
				true => format!("if ({a}[0] == 0L) null else {make}"),
				false => make,
			};
			value = format!("_Native.__slots.get()!!.let {{ {a} -> {invoke}; {make} }}");
		} else if let Some((_, make)) = compound {
			// What Rust wrote back, then each value and borrow it returned, or its error, encoded
			// in order: a borrow as its words.
			let elements = match &function.ok {
				Type::Unit => &[][..],
				Type::Tuple(elements) => elements.as_slice(),
				ok => std::slice::from_ref(ok),
			};
			// C returns a value beside what Rust wrote back itself, and any other through outs.
			let direct = function.err.is_none() && !matches!(function.ok, Type::Unit | Type::Tuple(_));
			let put_slot = |back: Option<&abi::Back>, ty: &Type, v: &str| match back {
				Some(back) => format!("rt::put_loan(&mut w, {});", carried(back, v)),
				None => format!("{};", put(ty, v)),
			};
			let out = |k: usize| format!("o_{}.assume_init()", outs[k].0);
			let mut puts = Vec::new();
			for (k, ty) in elements.iter().enumerate() {
				let v = match direct {
					true => "ret".to_string(),
					false => out(written.len() + k),
				};
				puts.push(put_slot(returns[k].as_ref(), ty, &v));
			}
			let backs: Vec<String> = (written.iter().enumerate())
				.map(|(k, (_, ty))| format!("{};", put(ty, &out(k))))
				.collect();
			let decl: Vec<String> = (outs.iter())
				.map(|(name, _)| format!("let mut o_{name} = std::mem::MaybeUninit::zeroed();"))
				.collect();
			let ptrs: Vec<String> = outs.iter().map(|(name, _)| format!("o_{name}.as_mut_ptr()")).collect();
			let mut native = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect::<Vec<_>>();
			let mut call = rust_call(&ptrs);
			if !written.is_empty() {
				let back = format!("p{}", native.len());
				native.push(("jobjectArray", "kotlin.Array<kotlin.Any>"));
				exprs.push(written_array(&written));
				call = self.unwound(&bare, &written, &outs, &call, &back);
			}
			let error = match &function.err {
				Some(err_ty) => format!(
					"\n\t\tif !ok {{\n\t\t\t{}\n\t\t\trt::raise(env, w);\n\t\t\treturn std::ptr::null_mut();\n\t\t}}",
					match borrowed_err {
						Some(_) => put_slot(borrowed_err, err_ty, &out(outs.len() - 1)),
						None => put_error(err_ty, &outs),
					}
				),
				None => String::new(),
			};
			let set = match (function.err.is_some(), direct) {
				(true, _) => "let ok = ",
				(false, true) => "let ret = ",
				(false, false) => "",
			};
			self.native(
				&bare,
				&native,
				("jbyteArray", "ByteArray"),
				&format!(
					"{}\n\t\t{}\n\t\t{set}{call};{check}\n\t\tlet mut w = rt::Writer::default();\n\t\t{}{error}\n\t\t{}\n\t\tw.array(env)",
					rust_pre.join("\n\t\t"),
					decl.join("\n\t\t"),
					backs.join("\n\t\t"),
					puts.join("\n\t\t"),
				),
			);
			let reads: String = (written.iter())
				.map(|(name, ty)| format!("{name}.value = {}; ", self.read_value(ty, &r)))
				.collect();
			let mut invoke = self.invoke(&bare, &exprs, &after);
			if let Some(err) = err.as_ref() {
				let exception = exception.as_deref().expect("a result's exception");
				let thrown = match borrowed_err {
					Some(back) => format!(
						"{exception}({})",
						self.read_loan(back, &r, lenders.last().expect("an error has a slot")).1
					),
					None => self.thrown(exception, err, &r),
				};
				invoke = format!(
					"try {{ {invoke} }} catch (f: _Native.__Failed) {{ _Native.__Reader(f.error).let {{ {r} -> {reads}throw {thrown} }} }}"
				);
			}
			value = format!("_Native.__Reader({invoke}).let {{ {r} -> {reads}{make} }}");
		} else if written.is_empty()
			&& matches!(&function.ok, Type::Tuple(elements) if elements.len() > 1 && elements.iter().map(|ty| match abi.ty(ty) { Ty::Int(Int::I64 | Int::U64 | Int::Isize | Int::Usize) | Ty::F64 | Ty::Handle { .. } => 2, _ => 1 }).sum::<usize>() + usize::from(err.is_some()) <= 255 && elements.iter().all(|ty| matches!(abi.ty(ty), Ty::Bool | Ty::Int(_) | Ty::F32 | Ty::F64 | Ty::Char | Ty::Enum(_) | Ty::Handle { .. })))
		{
			let Type::Tuple(elements) = &function.ok else {
				unreachable!()
			};
			let factory = format!("{bare}__return");
			self.dispatchers.push(factory.clone());
			let mut fields = Vec::new();
			let mut values = Vec::new();
			let mut lifted = Vec::new();
			let mut sig = "(".to_string();
			for (k, ty) in elements.iter().enumerate() {
				let c = abi.ty(ty);
				let (jni, native) = jni_type(abi, &c, ty);
				fields.push(format!("p{k}: {native}"));
				sig.push_str(descriptor(jni));
				lifted.push(self.lift(&strip_refs(ty), &c, &format!("p{k}"), false));
				let field = match c {
					Ty::Bool => "z",
					Ty::F32 => "f",
					Ty::F64 => "d",
					Ty::Char | Ty::Enum(_) => "i",
					_ => jvalue_field(jni),
				};
				values.push(format!(
					"jvalue {{ {field}: if success {{ let ret = o_{}.assume_init(); {} }} else {{ std::mem::zeroed() }} }}",
					outs[k].0,
					ret_expr(abi, &c, ty)
				));
			}
			let mut failure = String::new();
			let error = if let Some(err_ty) = function.err.as_ref() {
				fields.push("error: ByteArray?".to_string());
				sig.push_str("[B");
				values.push("jvalue { l: error }".to_string());
				let thrown = self.thrown(
					exception.as_deref().expect("a result's exception"),
					err.as_ref().expect("a result's error"),
					"r",
				);
				failure = format!("if (error != null) {{ val r = __Reader(error); throw {thrown} }}");
				format!(
					"let error = if success {{ std::ptr::null_mut() }} else {{ let mut w = rt::Writer::default(); {} w.array(env) }};",
					put_error(err_ty, &outs)
				)
			} else {
				String::new()
			};
			sig.push_str(")Ljava/lang/Object;");
			let make = self.tuple_class(elements);
			let _ = write!(
				self.natives,
				"\t@kotlin.jvm.JvmStatic private fun {factory}({}): Any {{\n\t\t{failure}\n\t\treturn {make}({})\n\t}}\n\n",
				fields.join(", "),
				lifted.join(", ")
			);
			let decl = outs
				.iter()
				.map(|(name, _)| format!("let mut o_{name} = std::mem::MaybeUninit::zeroed();"))
				.collect::<Vec<_>>()
				.join("\n\t\t");
			let ptrs = outs
				.iter()
				.map(|(name, _)| format!("o_{name}.as_mut_ptr()"))
				.collect::<Vec<_>>();
			let invoke = rust_call(&ptrs);
			let success = if err.is_some() {
				invoke
			} else {
				format!("{{ {invoke}; true }}")
			};
			let params = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect::<Vec<_>>();
			self.native(&bare, &params, ("jobject", "Any"), &format!("{}\n\t\t{decl}\n\t\tlet success = {success};{check}\n\t\t{error}\n\t\tlet args = [{}];\n\t\tstatic FACTORY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\tlet id = rt::method(env, &FACTORY, c\"{factory}\", c\"{sig}\");\n\t\t((**env).v1_2.CallStaticObjectMethodA)(env, rt::class(), id, args.as_ptr())", rust_pre.join("\n\t\t"), values.join(", ")));
			let raw = if after.is_empty() {
				format!("_Native.{bare}({})", exprs.join(", "))
			} else {
				{
					let moving = self.moving(&exprs, |args| format!("_Native.{bare}({args})"), &after);
					self.refused_first(&bare, moving)
				}
			};
			value = format!("({raw}) as {ok_kt}");
		} else if let Some(c_ok) = direct(abi, &outs, &written, &function.ok, function.err.as_ref())
			.filter(|c| self.room > 0 || opaque_of(abi, c).is_none_or(|o| one_word(&o)))
		{
			// A result of a scalar, a handle, an opaque value, or nothing returns its value
			// directly, raising its error as a `_Native.__Failed` Kotlin catches; an opaque
			// value past a word sets its words into this thread's slots.
			let err_ty = function.err.as_ref().expect("a direct return is a result's");
			let words = opaque_of(abi, &c_ok).filter(|o| !one_word(o));
			let (jni, native) = match words {
				Some(_) => ("()", "Unit"),
				None => jni_type(abi, &c_ok, &ok),
			};
			let mut params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			let a = self.fresh("a");
			if let Some(opaque) = &words {
				params.push(("jlongArray", "kotlin.LongArray"));
				exprs.push(a.clone());
				self.slots = self.slots.max(opaque.words() as usize);
			}
			let mut ptrs = Vec::new();
			let mut decl = Vec::new();
			for (name, _) in &outs {
				decl.push(format!("let mut o_{name} = std::mem::MaybeUninit::zeroed();"));
				ptrs.push(format!("o_{name}.as_mut_ptr()"));
			}
			let ok_name = &outs[0].0;
			let ret = match (&c_ok, &words) {
				(Ty::Void, _) => String::new(),
				(_, Some(opaque)) => format!(
					"let ret = o_{ok_name}.assume_init();\n\t\trt::slots(env, p{}, &rt::to_words::<_, {}>(ret));",
					params.len() - 1,
					opaque.words()
				),
				_ => format!(
					"let ret = o_{ok_name}.assume_init();\n\t\t{}",
					ret_expr(abi, &c_ok, &ok)
				),
			};
			self.native(
				&bare,
				&params,
				(jni, native),
				&format!(
					"{}\n\t\t{}\n\t\tlet ok = {};{check}\n\t\tif !ok {{\n\t\t\tlet mut w = rt::Writer::default();\n\t\t\t{}\n\t\t\trt::raise(env, w);\n\t\t\treturn std::mem::zeroed();\n\t\t}}\n\t\t{ret}",
					rust_pre.join("\n\t\t"),
					decl.join("\n\t\t"),
					rust_call(&ptrs),
					put_error(err_ty, &outs),
				),
			);
			let r = self.fresh("r");
			let exception = exception.as_deref().expect("a result's exception");
			let thrown = self.thrown(exception, err.as_ref().expect("a result's error"), &r);
			let caught = |args: &str| {
				format!(
					"try {{\n\t_Native.{bare}({args})\n}} catch (f: _Native.__Failed) {{\n\t_Native.__Reader(f.error).let {{ {r} -> throw {thrown} }}\n}}"
				)
			};
			let caught = match after.is_empty() {
				true => caught(&exprs.join(", ")),
				false => {
					let moving = self.moving(&exprs, caught, &after);
					self.refused_first(&bare, moving)
				}
			};
			value = match (&ok, &words) {
				(Type::Unit, _) => caught,
				(_, Some(opaque)) => {
					let words: Vec<String> = (0..opaque.words()).map(|k| format!("{a}[{k}]")).collect();
					let class = match &c_ok {
						Ty::Struct(name) => self.qualified(name),
						_ => unreachable!("an opaque value is a struct"),
					};
					let made = self.made(&class, opaque, &words);
					format!(
						"_Native.__slots.get()!!.let {{ {a} ->\n{}\n\t{made}\n}}",
						indent_by(&caught, 1)
					)
				}
				_ => self.lift(&ok, &c_ok, &format!("({caught})"), false),
			};
		} else if !outs.is_empty() {
			let types: Vec<&Type> = written.iter().map(|(_, ty)| ty).collect();
			let (decl, ptrs, write) = self.glue_outs(&outs, &types, &function.ok, function.err.as_ref());
			let params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			// Only a result's write reads whether it returned ok; a value C returns, beside
			// what Rust wrote back, follows what it wrote.
			let returned = function.err.is_none() && !matches!(function.ok, Type::Unit | Type::Tuple(_));
			let (ret_set, write) = match (function.err.is_some(), returned) {
				(true, _) => ("let ok = ", write),
				(false, true) => ("let ret = ", format!("{write}\n\t\t{};", put(&function.ok, "ret"))),
				(false, false) => ("", write),
			};
			let factory = format!("{bare}__return");
			self.dispatchers.push(factory.clone());
			let mut lines = Vec::new();
			// What Rust wrote back comes first, read whether or not the call failed.
			for (k, (_, ty)) in written.iter().enumerate() {
				let read = self.read_value(ty, "r");
				let kt = self.kt_param(ty);
				lines.push(format!("(back!![{k}] as Mut<{kt}>).value = {read}"));
			}
			lines.extend(self.lift_result(&ok, err.as_ref(), exception.as_deref(), "r"));
			if ok == Type::Unit {
				lines.push("return Unit".to_string());
			} else if let Some(last) = lines.last_mut() {
				*last = format!("return {last}");
			}
			let _ = write!(
				self.natives,
				"\t@kotlin.Suppress(\"UNCHECKED_CAST\", \"UNUSED_PARAMETER\")\n\t@kotlin.jvm.JvmStatic private fun {factory}(buffer: java.nio.ByteBuffer, back: kotlin.Array<Any>?): Any? {{\n\t\tval r = __Reader(buffer)\n{}\t}}\n\n",
				lines.iter().map(|l| format!("\t\t{l}\n")).collect::<String>()
			);
			let mut params = params;
			let back = if written.is_empty() {
				"std::ptr::null_mut()".to_string()
			} else {
				let arg = format!("p{}", params.len());
				params.push(("jobjectArray", "kotlin.Array<kotlin.Any>"));
				arg
			};
			let call = rust_call(&ptrs);
			let call = match written.is_empty() {
				true => call,
				false => self.unwound(&bare, &written, &outs, &call, &back),
			};
			self.native(
				&bare, &params, ("jobject", "Any?"),
				&format!(
					"{}\n\t\t{decl}\n\t\t{ret_set}{call};{check}\n\t\tlet mut w = rt::Writer::default();\n\t\t{write}\n\t\tstatic FACTORY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\tw.value(env, &FACTORY, c\"{factory}\", {back})",
					rust_pre.join("\n\t\t")),
			);
			let mut call_args = exprs.clone();
			if !written.is_empty() {
				call_args.push(written_array(&written));
			}
			let raw = if after.is_empty() {
				format!("_Native.{bare}({})", call_args.join(", "))
			} else {
				{
					let moving = self.moving(&call_args, |args| format!("_Native.{bare}({args})"), &after);
					self.refused_first(&bare, moving)
				}
			};
			value = match ok {
				Type::Unit => format!("{raw}.let {{ }}"),
				_ => format!("({raw}) as {ok_kt}"),
			};
		} else if let Some(flat) = flat {
			let mut params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			let rest = !flat.puts.is_empty();
			let mut body = vec![rust_pre.join("\n\t\t"), format!("let ret = {};{check}", rust_call(&[]))];
			if flat.option {
				body.push(format!(
					"if !ret.some {{\n\t\t\treturn {};\n\t\t}}",
					match rest {
						true => "std::ptr::null_mut()",
						false => "false",
					}
				));
			}
			// Encoding the other fields can drop an owner whose Kotlin `close()` returns a
			// record of its own into this thread's slots, so the slots are written after.
			if rest {
				body.push("let mut w = rt::Writer::default();".to_string());
				body.extend(flat.puts.iter().map(|p| format!("{p};")));
			}
			if !flat.slots.is_empty() {
				params.push(("jlongArray", "kotlin.LongArray"));
				body.push(format!(
					"rt::slots(env, p{}, &[{}]);",
					params.len() - 1,
					flat.slots.join(", ")
				));
			}
			if rest {
				body.push("w.array(env)".to_string());
			} else if flat.option {
				body.push("true".to_string());
			}
			let ret = match (rest, flat.option) {
				(false, false) => ("()", "Unit"),
				(false, true) => ("jboolean", "Boolean"),
				(true, false) => ("jbyteArray", "ByteArray"),
				(true, true) => ("jbyteArray", "ByteArray?"),
			};
			self.declare(&bare, &params, ret, &body.join("\n\t\t"), fast_inputs && !rest);
			let (make, r) = (&flat.make, &flat.r);
			let made = match (rest, flat.option) {
				(false, false) => format!("{call}.let {{ {make} }}"),
				(false, true) => format!("if ({call}) {make} else null"),
				(true, false) => format!("_Native.__Reader({call}).let {{ {r} -> {make} }}"),
				(true, true) => {
					let b = self.fresh("b");
					format!("{call}?.let {{ {b} -> _Native.__Reader({b}).let {{ {r} -> {make} }} }}")
				}
			};
			value = match flat.slots.is_empty() {
				true => made,
				false => format!("_Native.__slots.get()!!.let {{ {} -> {made} }}", flat.a),
			};
		} else if jni_type(abi, &export.call.ret, &ok).0 == "jbyteArray"
			&& export.call.ret != Ty::Buf
			&& ok.block().is_none()
		{
			let factory = format!("{bare}__return");
			self.dispatchers.push(factory.clone());
			let read = self.read_value(&ok, "r");
			let _ = write!(
				self.natives,
				"\t@kotlin.Suppress(\"UNUSED_PARAMETER\")\n\t@kotlin.jvm.JvmStatic private fun {factory}(buffer: java.nio.ByteBuffer, back: kotlin.Array<Any>?): Any? {{\n\t\tval r = __Reader(buffer)\n\t\treturn {read}\n\t}}\n\n"
			);
			let params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			self.native(&bare, &params, ("jobject", "Any?"), &format!(
				"{}\n\t\tlet ret = {};{check}\n\t\tlet mut w = rt::Writer::default();\n\t\t{};\n\t\tstatic FACTORY: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\tw.value(env, &FACTORY, c\"{factory}\", std::ptr::null_mut())",
				rust_pre.join("\n\t\t"), rust_call(&[]), put(&function.ok, "ret")));
			let raw = if after.is_empty() {
				format!("_Native.{bare}({})", exprs.join(", "))
			} else {
				{
					let moving = self.moving(&exprs, |args| format!("_Native.{bare}({args})"), &after);
					self.refused_first(&bare, moving)
				}
			};
			value = format!("({raw}) as {ok_kt}");
		} else {
			let c_ret = export.call.ret.clone();
			// A block returns as the primitive array of its width, copied in one call.
			let returned = ok.block().map(block).filter(|_| matches!(c_ret, Ty::Struct(_)));
			let (jni, native) = match c_ret {
				_ if let Some(b) = &returned => (b.jni, b.signed),
				// Bytes cross copied or as their owner.
				Ty::Buf if copied(&ok).is_none() => ("jobject", "Any?"),
				Ty::Waker => ("jlong", "Long"),
				_ => jni_type(abi, &c_ret, &ok),
			};
			let params: Vec<(&str, &str)> = native_params.iter().map(|(j, k)| (*j, k.as_str())).collect();
			let ret_expr = match &c_ret {
				_ if returned.is_some() => "rt::new_block(env, ret)".to_string(),
				_ => ret_expr(abi, &c_ret, &ok),
			};
			let body = format!(
				"{}\n\t\tlet ret = {};{check}\n\t\t{ret_expr}",
				rust_pre.join("\n\t\t"),
				rust_call(&[])
			);
			let fast = fast_inputs && !matches!(c_ret, Ty::Handle { .. } | Ty::Waker) && primitive(jni);
			self.declare(&bare, &params, (jni, native), &body, fast);
			value = match (&ok, &returned) {
				(Type::Unit, _) => call,
				(_, Some(b)) => b.unsigned(&call),
				_ => self.lift(&ok, &c_ret, &call, false),
			};
		}

		let value = match single.as_ref().filter(|_| !any_returned_ref) {
			Some(class) => format!("{class}({value})"),
			None => value,
		};
		// Wrap the value in each argument's holds, innermost last.
		let mut code = value;
		for arg in args.iter().rev() {
			code = arg.wrap(code);
		}
		// Keep every lender reachable through the native call, including a suspended call's
		// completion. The returned Ref also stores these values for its later uses.
		if !fences.is_empty() {
			let result = self.fresh("result");
			let keep = fences
				.iter()
				.map(|name| format!("__Keep.fence({name})"))
				.collect::<Vec<_>>()
				.join("; ");
			code = format!("run {{ val {result} = {code}; {keep}; {result} }}");
		}

		let mut text = doc::sections(&function.docs).body;
		if handed.is_some() {
			text.push_str(
				"\n\nRust changes a copy of this value, which it returns first, as the call left it: this one never changes.",
			);
		}
		for (param, name) in function.params.iter().zip(&names) {
			if let Type::Closure(closure_) = &param.ty {
				let lent = &closure_.params;
				text.push_str(&match closure_.kept {
					true => format!(
						"\n\nRust keeps `{name}` past the call, calling it from any thread, one call at a time, until it lets go of it."
					),
					false => format!("\n\nRust calls `{name}` only during the call, from any thread."),
				});
				if lent.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{name}`: keep none past it."
					));
				}
				if let Some(err) = &closure_.err {
					let thrown = self.exception(err);
					text.push_str(&format!(
						"\nIt fails by throwing [{thrown}], whose error Rust takes; any other exception aborts."
					));
				}
			}
			if param.ty == Type::Jni(Jni::Object) {
				text.push_str(&format!(
					"\n\nRust holds `{name}` only during the call, on this thread, as JNI lends it."
				));
			}
			if let Type::ValueFuture(output) = &param.ty
				&& let Some(err) = &output.err
			{
				let thrown = self.exception(err);
				text.push_str(&format!(
					"\n\nTo fail, `{name}` throws [{thrown}], whose error Rust takes; any other exception aborts."
				));
			}
			if param.ty == Type::Ref(Mutability::Mut, Box::new(Type::Reader)) {
				text.push_str(&format!(
					"\n\nRust reads and seeks `{name}` only during the call, from any thread, one call at a time. An `IOException` it throws is Rust's `io::Error` of its message; any other exception aborts."
				));
			}
		}
		let suspend = match export.future {
			Some(_) => "suspend ",
			None => "",
		};
		let ret = match ok {
			Type::Unit if single.is_none() => String::new(),
			_ => format!(": {ret_kt}"),
		};
		// Generic over the output of the futures it takes whose output it returns.
		let generic = match function.params.iter().any(|p| p.ty == Type::PayloadFuture(true)) {
			true => format!("<{OUTPUT}> "),
			false => String::new(),
		};
		rust2_c::keys::function(&mut self.locked, function, &member);

		// A borrow's method is its extension.
		let on = match (loan, owner_ty) {
			(true, Some(ty)) => {
				let m = match receiver {
					Some(Receiver::Mut) => Mutability::Mut,
					_ => Mutability::Not,
				};
				format!("{}<{}>.", reference(m), self.referent(ty))
			}
			_ => String::new(),
		};
		let (head, getter) = match property {
			true => (format!("val {on}{member}{ret}\n\tget()"), true),
			false => (
				format!("{suspend}fun {generic}{on}{member}({}){ret}", kt_params.join(", ")),
				false,
			),
		};
		let indent_level = match top || loan {
			true => 0,
			false => 1,
		};
		let code = match ok {
			Type::Unit => format!("{head} {{\n{}\n}}", indent_by(&code, 1)),
			// A getter's body continues a line below its property's.
			_ if getter => format!("{head} = {}", code.replace('\n', "\n\t")),
			_ => format!("{head} = {code}"),
		};
		// What plain Java needs to call it: a companion's member as the type's own static, and
		// the checked exception it throws declared, so javac accepts its `catch`.
		let mut annotations = String::new();
		if place == Place::Static && !top {
			annotations.push_str("@kotlin.jvm.JvmStatic\n");
		}
		// Kotlin mangles the JVM name of a function taking an inline class and of a member
		// returning one, as `count-pVg5ArA`, which Java cannot name, so it is pinned.
		let passed = |f: fn(&Api, &Type) -> bool| {
			(function.params.iter().enumerate()).any(|(index, p)| !lent(index) && f(abi.api, &p.ty))
		};
		let borrows = matches!(returns.as_slice(), [Some(_), ..]) && !matches!(function.ok, Type::Tuple(_));
		let mangled = passed(inline) || (!top && !borrows && inline(abi.api, &strip_refs(&function.ok)));
		// One passing a value class's bits, which Java would pass unchecked, or a value
		// class's member, which compiles to a static `@JvmName` cannot rename, is Java's
		// through a bridge passing the class instead, and itself pinned apart from the
		// others of its class to a name no Java identifier is.
		let value_member = place == Place::Member && owner_ty.is_some_and(|ty| boxed(abi.api, ty));
		let ret_boxed = !borrows && boxed(abi.api, &strip_refs(&function.ok));
		let bridged = value_member || ret_boxed || passed(boxed);
		let target = if getter { "get:" } else { "" };
		// A value class's member takes no `@JvmName`, and a JVM name [`Gen::jvm_named`] moved
		// leaves the Kotlin name alone.
		let pinned = match (value_member, bridged) {
			(true, _) => None,
			(false, true) => Some(format!("{jvm}-kotlin")),
			(false, false) => (mangled || jvm != jvm_name(&format!("{kind} {member}"))).then(|| jvm.to_string()),
		};
		if let Some(pinned) = pinned {
			let _ = writeln!(annotations, "@{target}kotlin.jvm.JvmName(\"{pinned}\")");
		}
		// Java calls it by its JVM name, which the lock keeps beside the Kotlin one, so a
		// member added beside it that moves it is a break even where it had none.
		let key = format!("{} / jvm", rust2_c::keys::function_key(function));
		self.locked.insert(key, jvm.to_string());
		let thrown = (exception.as_ref()).map(|exception| format!("kotlin.jvm.Throws({exception}::class)\n"));
		if let Some(thrown) = &thrown {
			let _ = write!(annotations, "@{target}{thrown}");
		}
		let bridge = bridged.then(|| {
			let throws = thrown.map(|thrown| format!("@{thrown}")).unwrap_or_default();
			// Its parameters, `_v` and `_0` on, are named as no function the call could
			// resolve to is, as no Rust function's camel-case name starts with `_`.
			let mut params = Vec::new();
			let mut args = Vec::new();
			if value_member {
				params.push(format!("_v: {}?", self.kt(owner_ty.expect("a member has its type"))));
			}
			let shown = (function.params.iter().enumerate()).filter(|(_, p)| p.ty != Type::Jni(Jni::Env));
			for (k, (index, p)) in shown.enumerate() {
				let kt = kt_params[k].split_once(": ").unwrap().1;
				let (optional, unwrap) = match !lent(index) && boxed(abi.api, &p.ty) {
					true => ("?", "!!"),
					false => ("", ""),
				};
				params.push(format!("_{k}: {kt}{optional}"));
				args.push(format!("_{k}{unwrap}"));
			}
			let ret = match (ret.is_empty(), ret_boxed) {
				(false, true) => format!("{ret}?"),
				_ => ret.clone(),
			};
			let receiver = match (value_member, top) {
				(true, _) => "_v!!.",
				(false, true) => "",
				(false, false) => "this.",
			};
			let call = match property {
				true => format!("{receiver}{member}"),
				false => format!("{receiver}{member}({})", args.join(", ")),
			};
			let statics = match (place == Place::Static && !top) || value_member {
				true => "@kotlin.jvm.JvmStatic\n",
				false => "",
			};
			let bridge = format!(
				"/** [{}] as Java calls it, passing each value class as its class. */\n{}{statics}@kotlin.jvm.JvmName(\"{jvm}\")\n{throws}internal {suspend}fun {generic}{on}`{jvm}-java`({}){ret} = {call}\n",
				member.trim_matches('`'),
				docs("", function.deprecated.as_deref(), ""),
				params.join(", ")
			);
			indent_by(&bridge, indent_level)
		});
		let text = self.function_docs(function, text);
		let code = format!(
			"{}{annotations}{code}\n",
			docs(&text, function.deprecated.as_deref(), "")
		);
		Some((indent_by(&code, indent_level), bridge))
	}

	/// The Kotlin call of the native method `bare` with `exprs`, closing what `after` does.
	fn invoke(&mut self, bare: &str, exprs: &[String], after: &[String]) -> String {
		if after.is_empty() {
			return format!("_Native.{bare}({})", exprs.join(", "));
		}
		let moving = self.moving(exprs, |args| format!("_Native.{bare}({args})"), after);
		self.refused_first(bare, moving)
	}

	/// The glue's `call` of the native method `bare`, writing back what Rust wrote into each of
	/// `written`, the first of `outs`, through Kotlin's array `back` of them, where a closure's
	/// failed check unwinds out of it: the C function wrote them back as it unwound, and a
	/// Kotlin caller catching what it throws sees them, as a Rust one catching the panic would.
	fn unwound(
		&mut self,
		bare: &str,
		written: &[(String, Type)],
		outs: &[(String, Ty)],
		call: &str,
		back: &str,
	) -> String {
		let unwound = format!("{bare}__unwound");
		self.dispatchers.push(unwound.clone());
		let reads: String = (written.iter())
			.enumerate()
			.map(|(k, (_, ty))| {
				format!(
					"\t\t(back!![{k}] as Mut<{}>).value = {}\n",
					self.kt_param(ty),
					self.read_value(ty, "r")
				)
			})
			.collect();
		let _ = write!(
			self.natives,
			"\t@kotlin.Suppress(\"UNCHECKED_CAST\")\n\t@kotlin.jvm.JvmStatic private fun {unwound}(buffer: java.nio.ByteBuffer, back: kotlin.Array<Any>?): Any? {{\n\t\tval r = __Reader(buffer)\n{reads}\t\treturn null\n\t}}\n\n"
		);
		let puts: String = (outs.iter().zip(written))
			.map(|((name, _), (_, ty))| format!("{}; ", put(ty, &format!("o_{name}.assume_init()"))))
			.collect();
		format!(
			"match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {call})) {{\n\t\t\tOk(called) => called,\n\t\t\tErr(unwound) => {{\n\t\t\t\tlet mut w = rt::Writer::default();\n\t\t\t\t{puts}\n\t\t\t\tstatic UNWOUND: std::sync::OnceLock<usize> = std::sync::OnceLock::new();\n\t\t\t\tw.value(env, &UNWOUND, c\"{unwound}\", {back});\n\t\t\t\trt::threw(env, \"{unwound}\");\n\t\t\t\tstd::panic::resume_unwind(unwound)\n\t\t\t}}\n\t\t}}"
		)
	}

	/// The glue's out values for `outs`, of a function returning `ok` or `err`, the
	/// pointers the C call takes after its parameters, and the statements writing them,
	/// `ok` saying whether it returned ok.
	/// The glue's out declarations, their pointers, and its writes of them: first what
	/// Rust wrote back into each of `written`, then the result.
	fn glue_outs(
		&mut self,
		outs: &[(String, Ty)],
		written: &[&Type],
		ok: &Type,
		err_ty: Option<&Type>,
	) -> (String, Vec<String>, String) {
		let mut decl = Vec::new();
		let mut ptrs = Vec::new();
		let mut back = Vec::new();
		let mut oks = Vec::new();
		let mut err = String::new();
		// Each out's type, in the order the C ABI lists them.
		let types: Vec<&Type> = match ok {
			Type::Unit => Vec::new(),
			Type::Tuple(elements) => elements.iter().collect(),
			ok => vec![ok],
		};
		let results = types.into_iter().chain(err_ty);
		for (k, ((name, _), ty)) in outs.iter().zip(written.iter().copied().chain(results)).enumerate() {
			decl.push(format!("let mut o_{name} = std::mem::MaybeUninit::zeroed();"));
			ptrs.push(format!("o_{name}.as_mut_ptr()"));
			let put = format!("{};", put(ty, &format!("o_{name}.assume_init()")));
			match name.as_str() {
				_ if k < written.len() => back.push(put),
				"err" => err = put,
				_ => oks.push(put),
			}
		}
		let write = match err_ty.is_some() {
			true => format!(
				"w.put(ok);\n\t\tif ok {{\n\t\t\t{}\n\t\t}} else {{\n\t\t\t{err}\n\t\t}}",
				oks.join("\n\t\t\t")
			),
			false => oks.join("\n\t\t"),
		};
		back.push(write);
		(decl.join("\n\t\t"), ptrs, back.join("\n\t\t"))
	}

	/// Kotlin statements reading a result from the reader `r`: throwing its error, then
	/// reading its value.
	fn lift_result(&mut self, ok: &Type, err: Option<&Type>, exception: Option<&str>, r: &str) -> Vec<String> {
		let mut lines = Vec::new();
		if let (Some(err), Some(exception)) = (err, exception) {
			let thrown = self.thrown(exception, err, r);
			lines.push(format!("if (!{r}.bool()) throw {thrown}"));
		}
		if *ok != Type::Unit {
			lines.push(self.read_value(ok, r));
		}
		lines
	}

	/// The Kotlin expression making `exception`, of the error `err` read from `r`: the
	/// runtime's `UnitException` holds none.
	fn thrown(&mut self, exception: &str, err: &Type, r: &str) -> String {
		match err {
			Type::Unit => format!("{exception}()"),
			err => format!("{exception}({})", self.read_value(err, r)),
		}
	}

	/// The glue's C value of the record `i` Kotlin passes as `e`: each scalar, nested
	/// records' too, and each word of an opaque value, a JNI parameter `arg` gains, numbered
	/// from `n`, and each other field read from `r`, which Kotlin writes into `w` with
	/// `writes`, in field order.
	fn flat_in(
		&mut self,
		i: usize,
		e: &str,
		(arg, n): (&mut Arg, &mut usize),
		(w, writes): (&str, &mut Vec<String>),
		r: &str,
	) -> String {
		let abi = self.abi;
		if let Some(opaque) = abi.api.records[i].opaque {
			let mut words = Vec::new();
			for h in holders(&opaque) {
				words.push(format!("p{n}"));
				*n += 1;
				arg.jni.push("jlong");
				arg.native.push("Long".to_string());
				arg.exprs.push(format!("{e}.{h}"));
			}
			return from_kotlin(&opaque, &words);
		}
		let mut fields = Vec::new();
		let names = field_names(&abi.api.records[i].fields);
		for (k, (field, name)) in abi.api.records[i].fields.iter().zip(&names).enumerate() {
			let e = format!("{e}.{name}");
			let value = match &field.ty {
				Type::Record(j) => self.flat_in(*j, &e, (&mut *arg, &mut *n), (w, &mut *writes), r),
				ty if scalar(abi, ty) => {
					let p = format!("p{n}");
					*n += 1;
					let (jni, native, kt, rust) = match ty {
						Type::Bool => ("jboolean", "Boolean", e, p),
						Type::Int(int) => {
							let (jni, native) = jni_type(abi, &Ty::Int(*int), ty);
							(jni, native, to_signed(*int, &e), from_jni(*int, &p))
						}
						Type::NonZero(int) => {
							let (jni, native) = jni_type(abi, &Ty::Int(*int), ty);
							(jni, native, to_signed(*int, &format!("{e}.value")), from_jni(*int, &p))
						}
						Type::F32 => ("jfloat", "Float", e, p),
						Type::F64 => ("jdouble", "Double", e, p),
						Type::Char => ("jint", "Int", format!("{e}.value"), format!("{p} as u32")),
						_ => ("jint", "Int", format!("{e}.value"), p),
					};
					arg.jni.push(jni);
					arg.native.push(native.to_string());
					arg.exprs.push(kt);
					rust
				}
				ty => {
					writes.push(self.write_value(ty, w, &e));
					format!("{r}.get()")
				}
			};
			fields.push(format!("f{k}: {value}"));
		}
		format!("crate::{} {{ {} }}", abi.record(i), fields.join(", "))
	}

	/// The Kotlin value of the record `i` Rust returned as the C value `v`: each scalar,
	/// nested records' too, and each word of an opaque value, from the next of the slots
	/// `a` the glue sets with `slots`, and
	/// each other field from `r`, which the glue writes with `puts`, in field order.
	fn flat_out(
		&mut self,
		i: usize,
		v: &str,
		(a, slots): (&str, &mut Vec<String>),
		(r, puts): (&str, &mut Vec<String>),
	) -> String {
		let abi = self.abi;
		let class = self.qualified(&abi.record(i));
		if let Some(opaque) = abi.api.records[i].opaque {
			let words: Vec<String> = (0..opaque.words())
				.map(|k| {
					let slot = format!("{a}[{}]", slots.len());
					slots.push(to_kotlin(&opaque, v, k));
					slot
				})
				.collect();
			return self.made(&class, &opaque, &words);
		}
		let mut fields = Vec::new();
		for (k, field) in abi.api.records[i].fields.iter().enumerate() {
			let v = format!("{v}.f{k}");
			fields.push(match &field.ty {
				Type::Record(j) => self.flat_out(*j, &v, (a, &mut *slots), (r, &mut *puts)),
				ty if scalar(abi, ty) => {
					let slot = format!("{a}[{}]", slots.len());
					let (rust, kt) = match ty {
						Type::Bool => (format!("{v} as i64"), format!("({slot} != 0L)")),
						Type::Int(int) | Type::NonZero(int) => {
							let narrow = match jni_int(*int) {
								"jbyte" => format!("{slot}.toByte()"),
								"jshort" => format!("{slot}.toShort()"),
								"jint" => format!("{slot}.toInt()"),
								_ => slot,
							};
							let int_ = from_signed(*int, &narrow);
							(
								format!("{v} as i64"),
								match ty {
									Type::NonZero(_) => non_zero(*int, &int_),
									_ => int_,
								},
							)
						}
						Type::F32 => (
							format!("{v}.to_bits() as i64"),
							format!("_Float.fromBits({slot}.toInt())"),
						),
						Type::F64 => (format!("{v}.to_bits() as i64"), format!("_Double.fromBits({slot})")),
						Type::Char => (format!("{v} as i64"), format!("_Scalar({slot}.toInt())")),
						Type::Enum(e) => {
							let class = self.qualified(&abi.enumeration(*e));
							(format!("{v} as i64"), format!("{class}.of({slot}.toInt())"))
						}
						_ => unreachable!("{ty:?} is no scalar"),
					};
					slots.push(rust);
					kt
				}
				ty => {
					puts.push(put(ty, &v));
					self.read_value(ty, r)
				}
			});
		}
		format!("{class}({})", fields.join(", "))
	}
}

/// Whether a record's field of type `ty` crosses as a JNI scalar of its own.
fn scalar(abi: &Abi<'_>, ty: &Type) -> bool {
	match ty {
		Type::Bool | Type::Int(_) | Type::NonZero(_) | Type::F32 | Type::F64 | Type::Char => true,
		Type::Enum(i) => abi.api.enums[*i].plain(),
		_ => false,
	}
}

/// Whether the record `i`, or one it nests, holds a field that crosses encoded: an opaque
/// value holds none.
fn rest(abi: &Abi<'_>, i: usize) -> bool {
	if abi.api.records[i].opaque.is_some() {
		return false;
	}
	abi.api.records[i].fields.iter().any(|f| match &f.ty {
		Type::Record(j) => rest(abi, *j),
		ty => !scalar(abi, ty),
	})
}

/// The JVM parameter slots the record `i` takes flattened: two for each `long` or `double`
/// scalar, one for any other, and two for its other fields, if any: their `byte[]` and the
/// arrays and text they name. An opaque value takes two for each word.
fn weight(abi: &Abi<'_>, i: usize) -> usize {
	if let Some(opaque) = abi.api.records[i].opaque {
		return 2 * opaque.words() as usize;
	}
	let fields = abi.api.records[i].fields.iter().map(|f| match &f.ty {
		Type::Record(j) => weight(abi, *j) - 2 * usize::from(rest(abi, *j)),
		Type::F64 => 2,
		Type::Int(int) | Type::NonZero(int) if jni_int(*int) == "jlong" => 2,
		ty if scalar(abi, ty) => 1,
		_ => 0,
	});
	fields.sum::<usize>() + 2 * usize::from(rest(abi, i))
}

/// The JVM slots of the 255 a method takes left past the `unflattened` its C parameters
/// take, a future's waker, and the array a written-back argument returns through: what
/// flattening records, then the slots a returned record crosses in, may spend.
fn room(unflattened: usize, future: bool, written: bool) -> usize {
	255usize.saturating_sub(unflattened + usize::from(future) + usize::from(written))
}

/// The JVM parameter slots the C parameter `c` takes as a native method's at most, before
/// a record or an opaque value is flattened: two for a `long` or `double`, none for what
/// never crosses, five for bytes (what holds them, a `long` owner, and two `int`s; text
/// takes one), two for an encoded value's `byte[]` and the arrays and text it names (a
/// callback takes one), and one for anything else.
fn c_slots(c: &Ty) -> usize {
	match c {
		Ty::Void | Ty::Out(_) | Ty::Data | Ty::Poll => 0,
		Ty::Int(int) if jni_int(*int) == "jlong" => 2,
		Ty::F64 | Ty::Handle { .. } | Ty::Future(_) | Ty::Slot(_) => 2,
		Ty::Ref(_) | Ty::BytesRef | Ty::StrRef => 8,
		Ty::Buf => 5,
		Ty::U128 | Ty::Duration | Ty::SocketAddr(_) | Ty::IpAddr(_) | Ty::Struct(_) | Ty::In(_) => 2,
		_ => 1,
	}
}

/// The record a function returns or takes directly, and whether in an `Option`.
fn direct_record(ok: &Type) -> Option<(usize, bool)> {
	match ok.base() {
		Type::Record(i) => Some((*i, false)),
		Type::Option(inner) => match inner.base() {
			Type::Record(i) => Some((*i, true)),
			_ => None,
		},
		_ => None,
	}
}

/// Kotlin's zero of the native parameter type `native`, which a `None` passes for each of
/// its value's scalars.
fn zero(native: &str) -> &'static str {
	match native {
		"Boolean" => "false",
		"Byte" => "(0).toByte()",
		"Short" => "(0).toShort()",
		"Int" => "0",
		"Long" => "0L",
		"Float" => "0f",
		"Double" => "0.0",
		native => unreachable!("{native} is no JNI scalar"),
	}
}

/// The keys and values crossing as a Kotlin map or set.
enum Native<'t> {
	/// A `HashMap`'s key and value.
	Map(&'t Type, &'t Type),
	/// A `HashSet`'s key.
	Set(&'t Type),
}

/// How `ty` crosses as a [`Native`] map or set, if it does.
fn native(ty: &Type) -> Option<Native<'_>> {
	let Type::List(c, inner) = ty else { return None };
	Some(match (c, &**inner) {
		(Collection::HashMap, Type::Tuple(pair)) => Native::Map(&pair[0], &pair[1]),
		(Collection::HashSet, _) => Native::Set(inner),
		_ => return None,
	})
}

/// How a block of numbers crosses: as Kotlin's primitive array of its element.
struct Block {
	/// The JNI array type.
	jni: &'static str,
	/// The Kotlin array type.
	kt: &'static str,
	/// The signed array of the same width, which JNI and the codec take.
	signed: &'static str,
	/// The Rust element.
	rust: &'static str,
	/// The codec reader's method.
	reader: &'static str,
}

impl Block {
	/// The Kotlin array `e` as its signed array, a view of the same memory.
	fn signed(&self, e: &str) -> String {
		match self.kt == self.signed {
			true => e.to_string(),
			false => format!("{e}.as{}()", self.signed),
		}
	}

	/// The signed array `e` as the Kotlin array, a view of the same memory.
	fn unsigned(&self, e: &str) -> String {
		match self.kt == self.signed {
			true => e.to_string(),
			false => format!("{e}.as{}()", self.kt),
		}
	}

	/// Reading the block of `n` numbers from the reader `r`.
	fn read(&self, r: &str, n: &str) -> String {
		self.unsigned(&format!("{r}.{}({n})", self.reader))
	}
}

/// How a block of `elem`s crosses.
fn block(elem: &Type) -> Block {
	let (jni, kt, signed, rust, reader) = match elem {
		Type::Int(Int::I8) => ("jbyteArray", "ByteArray", "ByteArray", "i8", "i8s"),
		Type::Int(Int::U8) => ("jbyteArray", "UByteArray", "ByteArray", "u8", "i8s"),
		Type::Int(Int::U16) => ("jshortArray", "UShortArray", "ShortArray", "u16", "i16s"),
		Type::Int(Int::I16) => ("jshortArray", "ShortArray", "ShortArray", "i16", "i16s"),
		Type::Int(Int::U32) => ("jintArray", "UIntArray", "IntArray", "u32", "i32s"),
		Type::Int(Int::I32) => ("jintArray", "IntArray", "IntArray", "i32", "i32s"),
		Type::Int(Int::U64) => ("jlongArray", "ULongArray", "LongArray", "u64", "i64s"),
		Type::Int(Int::I64) => ("jlongArray", "LongArray", "LongArray", "i64", "i64s"),
		Type::F32 => ("jfloatArray", "FloatArray", "FloatArray", "f32", "f32s"),
		Type::F64 => ("jdoubleArray", "DoubleArray", "DoubleArray", "f64", "f64s"),
		other => unreachable!("{other:?} is no block's element"),
	};
	Block {
		jni,
		kt,
		signed,
		rust,
		reader,
	}
}

/// The glue's statement writing the C value `e` of IR type `ty`, which Rust returns: its
/// bytes cross as their owner.
fn put(ty: &Type, e: &str) -> String {
	// The global reference to what its own future ended with, which Kotlin takes over.
	if *ty == Type::Payload {
		return format!("w.put(rt::payload_out({e}))");
	}
	match bytes(ty) {
		true => format!("w.put(rt::Owned({e}))"),
		false => format!("w.put({e})"),
	}
}

/// The glue's statement writing a call's error of type `err` into `w`, from the last of
/// `outs`: none for `()`, which C writes no out for.
fn put_error(err: &Type, outs: &[(String, Ty)]) -> String {
	match err {
		Type::Unit => String::new(),
		err => {
			let (name, _) = outs.last().expect("an error out");
			format!("{};", put(err, &format!("o_{name}.assume_init()")))
		}
	}
}

/// Whether `ty` is bytes, alone or in an `Option` or a list.
fn bytes(ty: &Type) -> bool {
	match ty {
		Type::Slice | Type::Vec | Type::Bytes => true,
		// An option of anything else is a struct, whose codec writes its bytes itself.
		Type::Option(inner) => Abi::nullable(inner) && bytes(inner),
		Type::Box(inner) | Type::Ref(_, inner) | Type::List(_, inner) => bytes(inner),
		_ => false,
	}
}

/// The glue's value of the C parameter `c` of the borrow `raw`, as the runtime's `Ref`.
fn carrier(c: &Ty, raw: &str) -> String {
	match c {
		Ty::StrRef => format!("crate::rt::StrRef {{ bytes: crate::rt::BytesRef {{ raw: {raw} }} }}"),
		Ty::BytesRef => format!("crate::rt::BytesRef {{ raw: {raw} }}"),
		_ => raw.to_string(),
	}
}

/// The runtime's `Ref` of the glue's value `v` of the borrow `back`, which [`carrier`] wraps
/// where it is shared, as an exclusive one's is it alone.
fn carried(back: &abi::Back, v: &str) -> String {
	match back.lent {
		_ if back.m == Mutability::Mut => v.to_string(),
		Lent::Str => format!("{v}.bytes.raw"),
		Lent::Bytes => format!("{v}.raw"),
		Lent::Object(_) | Lent::Value(_) => v.to_string(),
	}
}

/// The Kotlin array a call writes back each of `written` through.
fn written_array(written: &[(String, Type)]) -> String {
	let names: Vec<&str> = written.iter().map(|(name, _)| name.as_str()).collect();
	format!("_arrayOf({})", names.join(", "))
}

/// The Kotlin class of a checked borrow of a value.
fn reference(m: Mutability) -> &'static str {
	match m {
		Mutability::Not => "Ref",
		Mutability::Mut => "RefMut",
	}
}

/// `ty` as Rust names it, for docs.
fn rust_name(abi: &Abi<'_>, ty: &Type) -> String {
	let name = |ty: &Type| rust_name(abi, ty);
	match ty {
		Type::Str => "str".to_string(),
		Type::Slice => "[u8]".to_string(),
		Type::String => "String".to_string(),
		Type::Vec => "Vec<u8>".to_string(),
		Type::Bytes => "bytes::Bytes".to_string(),
		Type::Array(n) => format!("[u8; {n}]"),
		Type::Ref(_, inner) => format!("&{}", name(inner)),
		Type::Option(inner) => format!("Option<{}>", name(inner)),
		Type::Box(inner) => format!("Box<{}>", name(inner)),
		Type::Arc(inner) => format!("Arc<{}>", name(inner)),
		Type::List(Collection::Slice, inner) => format!("[{}]", name(inner)),
		Type::List(Collection::Vec, inner) => format!("Vec<{}>", name(inner)),
		Type::List(Collection::Array(n), inner) => format!("[{}; {n}]", name(inner)),
		Type::Tuple(parts) => match parts.as_slice() {
			[one] => format!("({},)", name(one)),
			parts => format!("({})", parts.iter().map(name).collect::<Vec<_>>().join(", ")),
		},
		Type::Record(i) => abi.api.records[*i].shown.join("::"),
		Type::Enum(i) => abi.api.enums[*i].shown.join("::"),
		Type::Object(i) => abi.api.objects[*i].shown.join("::"),
		ty => abi.value_stem(ty)[abi.prefix.len() + 1..].to_string(),
	}
}

/// Whether `ty` crosses as text, `Some(true)`, or a path, `Some(false)`, each a buffer
/// copied whole, or as neither.
fn copied(ty: &Type) -> Option<bool> {
	match ty.base() {
		Type::Option(inner) => copied(inner),
		Type::Str | Type::String => Some(true),
		Type::Path | Type::PathBuf => Some(false),
		_ => None,
	}
}

/// The suffix of the runtime's type, and of its codec's method, for an address of `family`.
fn family_suffix(family: Family) -> &'static str {
	match family {
		Family::Any => "",
		Family::V4 => "V4",
		Family::V6 => "V6",
	}
}

/// The runtime's `NonZero` class of `int`.
fn non_zero_class(int: Int) -> String {
	let suffix = match int {
		Int::Usize => "USize".to_string(),
		Int::Isize => "ISize".to_string(),
		int => int.rust().to_uppercase(),
	};
	format!("NonZero{suffix}")
}

/// The Kotlin statement checking that `size` items make a `[T; n]`, throwing
/// `IllegalArgumentException` unless they do, as no other number of items converts.
fn length(size: &str, n: usize) -> String {
	format!("_Native.__length({size}, {n})")
}

/// The runtime's `NonZero` of `int` holding the Kotlin integer `e`, which Rust returned, so
/// is never zero.
fn non_zero(int: Int, e: &str) -> String {
	format!("_{}({e})", non_zero_class(int))
}

/// The `_Native` function wrapping a Kotlin future of a value of the output whose names' stem
/// is `bare`, unprefixed, as a [`Gen::slot_output`] defines it.
fn settable(bare: &str) -> String {
	format!("__settable_{bare}")
}

/// The JNI type and the Kotlin native type of the C type `c`, of IR type `ty`.
fn jni_type(abi: &Abi<'_>, c: &Ty, ty: &Type) -> (&'static str, &'static str) {
	match c {
		Ty::Slot(_) => ("jlong", "Long"),
		Ty::View(_) | Ty::Ref(_) | Ty::BytesRef | Ty::StrRef => unreachable!("only C's `_ref` twins take a `std_ref`"),
		Ty::Struct(_) | Ty::In(_) if opaque_of(abi, c).is_some_and(|o| one_word(&o)) => ("jlong", "Long"),
		Ty::Void => ("()", "Unit"),
		Ty::Bool => ("jboolean", "Boolean"),
		Ty::Int(int) => match jni_int(*int) {
			"jbyte" => ("jbyte", "Byte"),
			"jshort" => ("jshort", "Short"),
			"jint" => ("jint", "Int"),
			_ => ("jlong", "Long"),
		},
		Ty::F32 => ("jfloat", "Float"),
		Ty::F64 => ("jdouble", "Double"),
		Ty::Char | Ty::Enum(_) => ("jint", "Int"),
		Ty::Handle { .. } | Ty::Future(_) => ("jlong", "Long"),
		Ty::StaticStr | Ty::StaticBytes | Ty::Buf => ("jbyteArray", "ByteArray?"),
		Ty::Struct(_) if matches!(ty.base(), Type::Callback(..)) => ("jobject", "Any"),
		Ty::U128 | Ty::Duration | Ty::SocketAddr(_) | Ty::IpAddr(_) | Ty::Struct(_) | Ty::In(_) => {
			("jbyteArray", "ByteArray")
		}
		Ty::Fn(..) => ("jobject", "Any"),
		Ty::Waker => ("jobject", "Waker"),
		Ty::ForeignReader => ("jobject", "java.nio.channels.SeekableByteChannel"),
		Ty::ForeignFuture | Ty::PayloadFuture | Ty::ValueFuture(_) => ("jobject", "Any"),
		Ty::Jni(Jni::Object) => ("jobject", "Any?"),
		Ty::Jni(Jni::Env) => unreachable!("the glue passes its own env"),
		Ty::Payload | Ty::Poll | Ty::Status | Ty::Out(_) | Ty::InOut(_) | Ty::Data => {
			unreachable!("{c:?} never crosses JNI")
		}
	}
}

/// The opaque value the C type `c` is, by value or as a receiver.
fn opaque_of(abi: &Abi<'_>, c: &Ty) -> Option<Opaque> {
	let name = match c {
		Ty::Struct(name) => name,
		Ty::In(inner) => match &**inner {
			Ty::Struct(name) => name,
			_ => return None,
		},
		_ => return None,
	};
	(0..abi.api.records.len())
		.find(|&i| &abi.record(i) == name)
		.and_then(|i| abi.api.records[i].opaque)
}

/// The `Comparable` a class ordered by `ord` implements, after `sep`: only a total order is.
fn comparable(ord: Order, name: &str, sep: &str) -> String {
	match ord {
		Order::Total => format!("{sep}kotlin.Comparable<{name}>"),
		_ => String::new(),
	}
}

/// The Kotlin call of an object `bare`'s native comparison `suffix` of `this` with `other`,
/// each the object itself or a borrow of it, which Rust checks.
fn compare_refs(bare: &str, suffix: &str) -> String {
	format!(
		"try {{ __handle.hold {{ p -> other.__handle.hold {{ q -> val a = this as? Ref<*>; val b = other as? Ref<*>; _Native.{bare}_{suffix}_ref(p, a?.__len ?: 0L, a?.__node ?: 0L, a?.__epoch ?: 0L, q, b?.__len ?: 0L, b?.__node ?: 0L, b?.__epoch ?: 0L) }} }} }} finally {{ __Keep.fence(this); __Keep.fence(other) }}"
	)
}

/// The members of an object `bare`'s interface `shared`, which it and its borrows are, that
/// order any two of them as `ord` does.
fn ordering(ord: Order, shared: &str, bare: &str) -> Vec<String> {
	(rust2_c::header::comparisons(ord).iter())
		.map(|&(_, suffix)| {
			let compared = compare_refs(bare, suffix);
			match suffix {
				"cmp" => format!(
					"\t/** Rust's `Ord`: -1, 0, or 1 as this is less than, equal to, or greater than `other`. */\n\toverride fun compareTo(other: {shared}): kotlin.Int = {compared}\n"
				),
				_ => format!(
					"\t/** Rust's `PartialOrd`: -1, 0, or 1 as this is less than, equal to, or greater than `other`, or null when the two are unordered. */\n\tfun partialCompareTo(other: {shared}): kotlin.Int? = {compared}.takeIf {{ it != 2 }}\n"
				),
			}
		})
		.collect()
}

/// The properties of an opaque value's class holding it, a word each: a value class's
/// `bits`, or `w0` and on.
fn holders(opaque: &Opaque) -> Vec<String> {
	match word(opaque) {
		true => vec!["bits".to_string()],
		false => (0..opaque.words()).map(|k| format!("w{k}")).collect(),
	}
}

/// Whether Kotlin holds `opaque` in a value class over a `Long`, with no allocation: it
/// fits one and is dense, so values Rust calls equal have equal bits, as the value class
/// compares them.
fn word(opaque: &Opaque) -> bool {
	opaque.compared()
}

/// Whether Kotlin's type of a parameter or return of type `ty` is an inline class, nullable
/// or not, which the JVM sees as its underlying type or a box, and which mangles the JVM
/// name of a function taking it.
fn inline(api: &Api, ty: &Type) -> bool {
	match ty {
		Type::Option(inner) | Type::Box(inner) => inline(api, inner),
		Type::Ref(_, inner) if !ty.written() => inline(api, inner),
		Type::List(..) => ty.block().is_some_and(|elem| block(elem).kt.starts_with('U')),
		_ => lowered(ty).is_some() || boxed(api, ty),
	}
}

/// The Kotlin type of the signed primitive the JVM passes for an unsigned integer of type
/// `ty`, such as `kotlin.Long` for a `kotlin.ULong`.
fn lowered(ty: &Type) -> Option<&'static str> {
	match ty {
		Type::Int(int) if !matches!(int, Int::Usize | Int::Isize) && kt_int(*int).starts_with('U') => Some(match int {
			Int::U8 => "kotlin.Byte",
			Int::U16 => "kotlin.Short",
			Int::U32 => "kotlin.Int",
			_ => "kotlin.Long",
		}),
		Type::Box(inner) => lowered(inner),
		// One Rust writes back is a `Mut`.
		Type::Ref(_, inner) if !ty.written() => lowered(inner),
		_ => None,
	}
}

/// Whether Kotlin holds a value of `ty` in a value class other than an unsigned integer's,
/// which the JVM passes as its bits where it is not null, and Java only as its class, so it
/// never passes bits Rust reads unchecked: an opaque value of a word, an `Ipv4Addr`, a
/// `SocketAddrV4`, or a checked wrapper, a `Scalar`, `NonZero`, `USize`, or `ISize`.
fn boxed(api: &Api, ty: &Type) -> bool {
	match ty {
		Type::Record(i) => api.records[*i].opaque.is_some_and(|o| word(&o)),
		Type::IpAddr(Family::V4) | Type::SocketAddr(Family::V4) => true,
		Type::Char | Type::NonZero(_) | Type::Int(Int::Usize | Int::Isize) => true,
		Type::Box(inner) => boxed(api, inner),
		Type::Ref(_, inner) if !ty.written() => boxed(api, inner),
		_ => false,
	}
}

/// Whether Java reads `name` as a keyword or a literal, so calls no method of that name, as
/// `new` and `default`, which most constructors are named.
fn java_keyword(name: &str) -> bool {
	const KEYWORDS: &[&str] = &[
		"_",
		"abstract",
		"assert",
		"boolean",
		"break",
		"byte",
		"case",
		"catch",
		"char",
		"class",
		"const",
		"continue",
		"default",
		"do",
		"double",
		"else",
		"enum",
		"extends",
		"false",
		"final",
		"finally",
		"float",
		"for",
		"goto",
		"if",
		"implements",
		"import",
		"instanceof",
		"int",
		"interface",
		"long",
		"native",
		"new",
		"null",
		"package",
		"private",
		"protected",
		"public",
		"return",
		"short",
		"static",
		"strictfp",
		"super",
		"switch",
		"synchronized",
		"this",
		"throw",
		"throws",
		"transient",
		"true",
		"try",
		"void",
		"volatile",
		"while",
	];
	KEYWORDS.contains(&name)
}

/// Whether `opaque` crosses JNI as one `long` wherever it crosses alone.
fn one_word(opaque: &Opaque) -> bool {
	opaque.words() == 1
}

/// The Rust expression taking the opaque value Kotlin passed as the `long`s `words`, as
/// its C struct.
fn from_kotlin(opaque: &Opaque, words: &[String]) -> String {
	format!("rt::from_words::<_, {}>([{}])", opaque.words(), words.join(", "))
}

/// The JNI `long` word `k` of the opaque value's C struct `e`, as Kotlin holds it.
fn to_kotlin(opaque: &Opaque, e: &str, k: u64) -> String {
	format!("rt::to_words::<_, {}>({e})[{k}]", opaque.words())
}

/// The Rust expression returning to Kotlin a value `ret` of type `ok` that C returns as `c`.
fn ret_expr(abi: &Abi<'_>, c: &Ty, ok: &Type) -> String {
	match c {
		Ty::Struct(_)
			if let Some(opaque) = opaque_of(abi, c)
				&& one_word(&opaque) =>
		{
			to_kotlin(&opaque, "ret", 0)
		}
		Ty::Void | Ty::Bool | Ty::F32 | Ty::F64 | Ty::Enum(_) => "ret".to_string(),
		Ty::Int(int) => format!("ret as {}", jni_int(*int)),
		Ty::Char => "ret as jint".to_string(),
		Ty::Handle { .. } => "ret as usize as jlong".to_string(),
		Ty::Waker => "rt::returned(ret)".to_string(),
		Ty::Buf if copied(ok).is_some() => "rt::owned(env, ret)".to_string(),
		Ty::Buf => "rt::hand(env, ret)".to_string(),
		_ => format!(
			"{{ let mut w = rt::Writer::default(); {}; w.array(env) }}",
			put(ok, "ret")
		),
	}
}

/// The C type of the value a call returns directly, raising its error, if it returns a
/// result of a scalar, a handle, an opaque value, or nothing and writes back no argument:
/// `Void` for nothing.
fn direct(
	abi: &Abi<'_>,
	outs: &[(String, Ty)],
	written: &[(String, Type)],
	ok: &Type,
	err: Option<&Type>,
) -> Option<Ty> {
	let err = err.filter(|_| written.is_empty())?;
	// The outs of the value, before the error's, which a `()` has none of.
	let outs = match err {
		Type::Unit => outs,
		_ => outs.split_last()?.1,
	};
	match outs {
		[] => Some(Ty::Void),
		[(_, Ty::Out(c))] if !matches!(ok, Type::Tuple(e) if e.len() > 1) => match &**c {
			Ty::Bool | Ty::Int(_) | Ty::F32 | Ty::F64 | Ty::Char | Ty::Enum(_) | Ty::Handle { .. } => {
				Some((**c).clone())
			}
			Ty::Struct(_) if opaque_of(abi, c).is_some() => Some((**c).clone()),
			_ => None,
		},
		_ => None,
	}
}

/// The JVM descriptor of a JNI type.
fn descriptor(jni: &str) -> &'static str {
	match jni {
		"()" => "V",
		"jboolean" => "Z",
		"jbyte" => "B",
		"jshort" => "S",
		"jint" => "I",
		"jlong" => "J",
		"jfloat" => "F",
		"jdouble" => "D",
		"jbyteArray" => "[B",
		"jlongArray" => "[J",
		_ => "Ljava/lang/Object;",
	}
}

/// The `CallStatic<Kind>MethodA` returning a JNI type.
fn call_method(jni: &str) -> &'static str {
	match jni {
		"()" => "Void",
		"jboolean" => "Boolean",
		"jbyte" => "Byte",
		"jshort" => "Short",
		"jint" => "Int",
		"jlong" => "Long",
		"jfloat" => "Float",
		"jdouble" => "Double",
		_ => "Object",
	}
}

/// The `jvalue` field of a JNI integer type.
fn jvalue_field(jni: &str) -> &'static str {
	match jni {
		"jbyte" => "b",
		"jshort" => "s",
		"jint" => "i",
		_ => "j",
	}
}

/// The JNI type of an integer.
fn jni_int(int: Int) -> &'static str {
	match int {
		Int::U8 | Int::I8 => "jbyte",
		Int::U16 | Int::I16 => "jshort",
		Int::U32 | Int::I32 => "jint",
		_ => "jlong",
	}
}

/// The Kotlin type of an integer: its own, or the runtime's `USize` or `ISize`, which
/// check the target's width as they are made.
fn int_kt(int: Int) -> String {
	match int {
		Int::Usize => "_USize".to_string(),
		Int::Isize => "_ISize".to_string(),
		int => format!("kotlin.{}", kt_int(int)),
	}
}

/// The JVM's primitive of an integer's bits.
fn jvm_int(int: Int) -> &'static str {
	match int {
		Int::U8 | Int::I8 => "Byte",
		Int::U16 | Int::I16 => "Short",
		Int::U32 | Int::I32 => "Int",
		_ => "Long",
	}
}

/// The Kotlin primitive type of an integer's bits.
fn kt_int(int: Int) -> &'static str {
	match int {
		Int::U8 => "UByte",
		Int::U16 => "UShort",
		Int::U32 => "UInt",
		Int::U64 | Int::Usize => "ULong",
		Int::I8 => "Byte",
		Int::I16 => "Short",
		Int::I32 => "Int",
		Int::I64 | Int::Isize => "Long",
	}
}

/// The Rust integer of type `int` the JNI integer `e` holds: of the same width, or checked
/// to fit a 32-bit target's `usize` and `isize`.
fn from_jni(int: Int, e: &str) -> String {
	match int {
		// A `long` holds a `usize`'s bits.
		Int::Usize => format!("rt::narrow::<usize, _>({e} as u64)"),
		Int::Isize => format!("rt::narrow::<isize, _>({e})"),
		_ => format!("{e} as {}", int.rust()),
	}
}

/// The codec's method for an integer, and its width.
fn wire_int(int: Int) -> (&'static str, usize) {
	match int {
		Int::U8 | Int::I8 => ("i8", 1),
		Int::U16 | Int::I16 => ("i16", 2),
		Int::U32 | Int::I32 => ("i32", 4),
		_ => ("i64", 8),
	}
}

/// The Kotlin integer `e` as the signed type JNI passes.
fn to_signed(int: Int, e: &str) -> String {
	match int {
		Int::U8 => format!("{e}.toByte()"),
		Int::U16 => format!("{e}.toShort()"),
		Int::U32 => format!("{e}.toInt()"),
		Int::U64 => format!("{e}.toLong()"),
		// A `USize` or `ISize` holds only what the target's does.
		Int::Usize => format!("{e}.value.toLong()"),
		Int::Isize => format!("{e}.value"),
		_ => e.to_string(),
	}
}

/// The signed JNI integer `e` as its Kotlin type.
fn from_signed(int: Int, e: &str) -> String {
	match int {
		Int::U8 => format!("{e}.toUByte()"),
		Int::U16 => format!("{e}.toUShort()"),
		Int::U32 => format!("{e}.toUInt()"),
		Int::U64 => format!("{e}.toULong()"),
		Int::Usize => format!("_USize({e}.toULong())"),
		Int::Isize => format!("_ISize({e})"),
		_ => e.to_string(),
	}
}

/// A Kotlin literal of an integer constant.
fn int_literal(int: Int, v: i128) -> String {
	match int {
		Int::U8 | Int::U16 | Int::U32 => format!("{v}u"),
		Int::U64 | Int::Usize => format!("{v}uL"),
		Int::I64 | Int::Isize if v == i64::MIN as i128 => "Long.MIN_VALUE".to_string(),
		Int::I64 | Int::Isize => format!("{v}L"),
		Int::I8 if v == i8::MIN as i128 => "Byte.MIN_VALUE".to_string(),
		Int::I16 if v == i16::MIN as i128 => "Short.MIN_VALUE".to_string(),
		Int::I32 if v == i32::MIN as i128 => "Int.MIN_VALUE".to_string(),
		_ => v.to_string(),
	}
}

/// The name of a tuple's field `k`, as `Pair`'s and `Triple`'s go on.
fn ordinal(k: usize) -> String {
	const ORDINALS: [&str; 12] = [
		"first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh",
		"twelfth",
	];
	ORDINALS
		.get(k)
		.map_or_else(|| format!("item{}", k + 1), |o| o.to_string())
}

/// The Kotlin names of parameters, in camel case, kept apart as [`abi::distinct`] keeps
/// them, and quoted if a keyword.
fn locals(params: &[Param]) -> Vec<String> {
	(abi::distinct(params, camel, |_| false).iter())
		.map(|name| kw(name))
		.collect()
}

/// The Kotlin names of the variants of `e`, one scope's as [`abi::named`] keeps them apart: a
/// plain enum's entries in upper snake case, and a data enum's classes in Pascal case.
fn variant_names(e: &crate::ir::Enum) -> Vec<String> {
	let rust: Vec<&str> = e.variants.iter().map(|v| v.name.as_str()).collect();
	match e.plain() {
		true => {
			let spelled = rust.iter().map(|name| abi::snake(name).to_uppercase()).collect();
			abi::named(
				&rust,
				spelled,
				|rust, name| pascal(&name.to_lowercase()) == rust,
				|_, _| false,
				abi::underscored,
			)
		}
		false => {
			let spelled = rust.iter().map(|name| pascal(name)).collect();
			abi::named(
				&rust,
				spelled,
				|rust, name| name == rust,
				|_, _| false,
				abi::underscored,
			)
		}
	}
}

/// The Kotlin names of `fields`, one scope's, in camel case as [`abi::named`] keeps them
/// apart, and quoted where a keyword.
fn field_names(fields: &[Field]) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = rust.iter().map(|name| camel(name)).collect();
	let names = abi::named(
		&rust,
		spelled,
		|rust, name| abi::snake(name) == rust,
		|_, _| false,
		abi::underscored,
	);
	names.iter().map(|name| kw(name)).collect()
}

/// Puts a function's code and the bridge Java calls it through, if any, as [`Gen::function`]
/// makes them, in `place` of its type's `body` or of its companion's `statics`: the bridge of
/// a `value` class's member is a static.
fn put_function(
	(code, bridge): (String, Option<String>),
	place: Place,
	value: bool,
	body: &mut Vec<String>,
	statics: &mut Vec<String>,
) {
	match place {
		Place::Member => body.push(code),
		Place::Static => statics.push(indent(&code)),
		Place::Loan => unreachable!("a borrow's methods are written beside it"),
	}
	match (place, value) {
		(Place::Member, false) => body.extend(bridge),
		_ => statics.extend(bridge.map(|b| indent(&b))),
	}
}

/// A member's Kotlin name: in camel case, quoted if a keyword, or with `_` appended if
/// Kotlin gives every such class a member of that name.
fn member(snake: &str, reserved: &[&str]) -> String {
	let name = camel(snake);
	match reserved.contains(&name.as_str()) {
		true => format!("{name}_"),
		false => kw(&name),
	}
}

/// A stream's `asFlow()`, over its `next` member `next` yielding `item`s, apart from the
/// members `taken` names, its name locked under `key`, the `next`'s own.
fn flow(
	(item, next, deprecated): (&str, &str, Option<&str>),
	key: &str,
	taken: &[String],
	locked: &mut BTreeMap<String, String>,
) -> String {
	let mut name = "asFlow".to_string();
	while taken.contains(&format!("fun {name}")) || taken.contains(&format!("jvm {name}")) {
		name.push('_');
	}
	locked.insert(format!("{key} / stream"), name.clone());
	let doc = format!(
		"Each item [{next}] yields, as a cold flow calling it once per item until it returns null, ending with what it throws. It checks for cancellation before each call, since a call ready at once never suspends, and reads nothing ahead, so a collector leaving early leaves the next item to the next call, and cancelling the collection cancels the pending [{next}], which loses an item only where its Rust future does when dropped."
	);
	format!(
		"{}\tfun {name}(): kotlinx.coroutines.flow.Flow<{item}> = kotlinx.coroutines.flow.flow {{\n\t\twhile (true) {{\n\t\t\tkotlinx.coroutines.currentCoroutineContext()._ensureActive()\n\t\t\temit({next}() ?: break)\n\t\t}}\n\t}}\n",
		docs(&doc, deprecated, "\t")
	)
}

/// A name Kotlin reads as a hard keyword, in backticks.
fn kw(name: &str) -> String {
	const KEYWORDS: &[&str] = &[
		"as",
		"break",
		"class",
		"continue",
		"do",
		"else",
		"false",
		"for",
		"fun",
		"if",
		"in",
		"interface",
		"is",
		"null",
		"object",
		"package",
		"return",
		"super",
		"this",
		"throw",
		"true",
		"try",
		"typealias",
		"typeof",
		"val",
		"var",
		"when",
		"while",
	];
	match KEYWORDS.contains(&name) {
		true => format!("`{name}`"),
		false => name.to_string(),
	}
}

/// A native method's name mangled as JNI's symbols spell it.
/// `name` as Kotlin source names it: in backticks when it holds a `$`, as the methods
/// [`Gen::declare`] adds beside a native do.
fn tick(name: &str) -> String {
	match name.contains('$') {
		true => format!("`{name}`"),
		false => name.to_string(),
	}
}

fn mangle(name: &str) -> String {
	let mut out = String::new();
	for c in name.chars() {
		match c {
			'_' => out.push_str("_1"),
			'/' => out.push('_'),
			c if c.is_ascii_alphanumeric() => out.push(c),
			c => {
				let _ = write!(out, "_0{:04x}", c as u32);
			}
		}
	}
	out
}

/// The JVM method a declaration as [`member_name`] gives it compiles to: a `val`'s getter,
/// `getX`, or `isX` as it is, and a `fun` its own name.
fn jvm_name(declared: &str) -> String {
	let (kind, name) = declared.split_once(' ').unwrap_or(("fun", declared));
	let name = name.trim_matches('`');
	if kind != "val" || name.starts_with("is") && name[2..].starts_with(|c: char| !c.is_ascii_lowercase()) {
		return name.to_string();
	}
	// ASCII alone, as Kotlin's `capitalizeAsciiOnly` does.
	let mut chars = name.chars();
	let first: String = chars.next().map(|c| c.to_ascii_uppercase()).into_iter().collect();
	format!("get{first}{}", chars.as_str())
}

/// Whether a JVM method `name` of the Kotlin parameter types `params` is one of
/// `java.lang.Object`'s that Kotlin's `Any` hides: a final one, which no class may declare,
/// or `finalize`, which one declared becomes the class's finalizer.
fn object_method(name: &str, params: &[&str]) -> bool {
	match name {
		"getClass" | "notify" | "notifyAll" | "finalize" => params.is_empty(),
		"wait" => matches!(params, [] | ["kotlin.Long"] | ["kotlin.Long", "kotlin.Int"]),
		_ => false,
	}
}

/// The Kotlin type of each `long` or `int` the JVM passes `function`, and nothing for a
/// parameter of any other type, as [`object_method`] reads them.
fn jvm_params(function: &Function) -> Vec<&'static str> {
	fn passed(ty: &Type) -> &'static str {
		match ty {
			Type::Int(Int::I64) => "kotlin.Long",
			Type::Int(Int::I32) => "kotlin.Int",
			Type::Box(inner) => passed(inner),
			Type::Ref(_, inner) if !ty.written() => passed(inner),
			_ => lowered(ty).unwrap_or_default(),
		}
	}
	(function.params.iter())
		.filter(|p| p.ty != Type::Jni(Jni::Env))
		.map(|p| passed(&p.ty))
		.collect()
}

/// The JVM method each of `code`'s members compiles to: the one its `@JvmName` names, or
/// else its declaration's, as [`jvm_name`] gives it.
fn jvm_names(code: &[String]) -> impl Iterator<Item = String> + '_ {
	code.iter().filter_map(|c| {
		let renamed = c.lines().find_map(|l| {
			let l = l.trim_start();
			let l = l.strip_prefix("@get:").or_else(|| l.strip_prefix('@'))?;
			l.strip_prefix("kotlin.jvm.JvmName(\"")?
				.strip_suffix("\")")
				.map(str::to_string)
		});
		renamed.or_else(|| member_name(c).map(|m| jvm_name(&m)))
	})
}

/// The kind and name each of `code`'s members declares.
fn names(code: &[String]) -> Vec<String> {
	code.iter().filter_map(|c| member_name(c)).collect()
}

/// The kind and name a member's code declares, for [`Gen::distinct`].
fn member_name(code: &str) -> Option<String> {
	let line = code.lines().find(|l| {
		let l = l.trim_start();
		!l.starts_with("/**") && !l.starts_with('*') && !l.starts_with("@")
	})?;
	let line = line
		.trim_start()
		.trim_start_matches("final ")
		.trim_start_matches("override ")
		.trim_start_matches("suspend ");
	let (kind, rest) = line.split_once(' ')?;
	if !matches!(kind, "fun" | "val") {
		return None;
	}
	let name: String = rest
		.chars()
		.take_while(|c| *c != '(' && *c != ':' && *c != ' ')
		.collect();
	Some(format!("{kind} {name}"))
}

/// Kotlin's KDoc holding `docs`, each line indented by `indent`, or nothing for none, and
/// `@kotlin.Deprecated` with its note where `deprecated` has one, qualified since an
/// exported `Deprecated` would shadow it.
/// A Kotlin block comment nests, so a `/*` or `*/` in the docs is escaped.
fn docs(docs: &str, deprecated: Option<&str>, indent: &str) -> String {
	let deprecated = match deprecated {
		Some(note) => format!("{indent}@kotlin.Deprecated({})\n", kt_string(note)),
		None => String::new(),
	};
	if docs.trim().is_empty() {
		return deprecated;
	}
	let escaped = docs.replace("/*", "/&#42;").replace("*/", "&#42;/");
	let mut out = format!("{indent}/**\n");
	for line in escaped.lines() {
		match line.is_empty() {
			true => {
				let _ = writeln!(out, "{indent} *");
			}
			false => {
				let _ = writeln!(out, "{indent} * {line}");
			}
		}
	}
	let _ = writeln!(out, "{indent} */");
	out + &deprecated
}

/// A Kotlin string literal of `text`, which no template reads.
fn kt_string(text: &str) -> String {
	let mut out = String::from("\"");
	for c in text.chars() {
		match c {
			'"' | '\\' | '$' => {
				out.push('\\');
				out.push(c);
			}
			'\n' => out.push_str("\\n"),
			'\r' => out.push_str("\\r"),
			'\t' => out.push_str("\\t"),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

#[cfg(test)]
mod test;
