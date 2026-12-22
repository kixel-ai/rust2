//! Python over the API's Rust, through a CPython extension: `python/<prefix>.py`, and the
//! extension functions it calls, which the crate builds with its `python` feature on
//! CPython's stable ABI, so one build loads in every CPython from 3.11 with a GIL.
//!
//! Each name is its C name without the prefix, as Python spells it: `moq_track_producer`
//! is `moq.TrackProducer`, and its method `moq_track_producer_append_group` is
//! `TrackProducer.append_group`. A keyword, or a member Python gives every such class,
//! takes a trailing `_`. An object is a class owning its handle, freed once its last
//! reference goes, and a borrow of one a `FooRef` ([`refs`]); a record a class written as a
//! dataclass would make it; an enum an
//! `Enum`, or for one with data a class with such a record per variant; a trait an abstract
//! class; a closure any callable; a reader a `ForeignReader`; a future an awaitable; an
//! error an exception, with a subclass per variant of an enum. What every export shares,
//! `Duration`, `Waker`, `Mut`, `Loan`, `Ref`, `RefMut`, `ForeignReader`, a record's base, and
//! the `Option`, `Result`,
//! and unit error a value nests or a call raises, is the `rust2_std`
//! package's, [`runtime/std.py`](../runtime/std.py), which the module imports; the runtime
//! it writes, [`runtime/rt.py`](../runtime/rt.py), holds what binds its own extension: the
//! awaitable and the queue an event loop reads its wakes from. The glue's,
//! [`runtime/python.rs`](../runtime/python.rs), holds the conversions and the types the
//! extension defines.
//!
//! The glue is Rust too, so it calls the API itself, with no C value between ([`convert`]): a
//! function parses its arguments into Rust's own values, makes the call as
//! [`rust2_c::glue::Direct`] says, with the checks a C function makes, and makes what it
//! returned Python's. A record crosses as its fields, read from and stored in the slots of its
//! class, and bytes returned as a `memoryview` lending Rust's buffer. Each function but an
//! `async def` is the extension's own, which `_register` sets on its class or the module
//! binds, so Python calls it with no frame of its own; the Python only declares it, for type
//! checkers.

mod hash;
#[path = "../../hash_keys.rs"]
mod keys;
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Mode {
	Value,
	Payload,
	Key,
	Entry,
	TreeEntry,
}

const KOTLIN: bool = false;
mod convert;
mod refs;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::hash::Hasher;

use convert::{Hold, Steps, Upcall};
use refs::{Lender, Refs, mutability};
use rust2_c::abi::{self, Abi, CallClass, Lent, Ty, pascal};
use rust2_c::doc;
use rust2_c::glue::{Call, Direct};
use rust2_c::header::{deprecation, indent_by, strip_refs};
use rust2_ir::StableHasher;
use rust2_ir::ir::{
	self, Access, Collection, Family, Function, FutureOutput, Int, Literal, Mutability, On, Order, Param, Receiver,
	Traits, Type,
};

const RUNTIME: &str = include_str!("../runtime/rt.py");
/// The `rust2_std` package's module, which the export writes beside its own for rust2's tests,
/// as its Python package requires the published one.
pub const STD: &str = include_str!("../runtime/std.py");
const NATIVE: &str = include_str!("../runtime/native.py");
/// The Rust runtime the generated CPython extension imports.
pub const GLUE_RUNTIME: &str = concat!(
	include_str!("../runtime/python.rs"),
	include_str!("../../path_components.rs")
);

/// What the generator writes: the Python module, and the Rust module of the extension it
/// loads.
pub struct Output {
	/// Each item's Python name for the export's API lock.
	pub names: BTreeMap<String, String>,
	/// The Python module source.
	pub python: String,
	/// The Rust source of the CPython extension.
	pub glue: String,
}

/// The runtime's names the generated Python uses unqualified, which no exported item may
/// take. Its `Waker`, `Mut`, and `Bound` need no entry: the C ABI claims `<prefix>_waker`,
/// `<prefix>_mut`, and `<prefix>_bound` already.
const TAKEN: &[&str] = &[
	"_n",
	"_load",
	"_T",
	"_Future",
	"_Pollable",
	"_Wakeup",
	"_wakeups",
	"_wakeup",
	"_resume",
	"_drains",
	"_node",
	"_loan",
	"_std",
	"_Const",
	"_PENDING",
	"_consts",
	"_abc",
	"_array",
	"_asyncio",
	"_Record",
	"_NotImplemented",
	"_RuntimeError",
	"_StopAsyncIteration",
	"_same",
	"_U",
	"_all",
	"_any",
	"_dict",
	"_float",
	"_int",
	"_memoryview",
	"_TypeError",
	"_list",
	"_tuple",
	"_type",
	"_zip",
	"_ipaddress",
	"_inspect",
	"_enum",
	"_socket",
	"_sys",
	"_typing",
	"_weakref",
	"_get_running_loop",
	"_property",
	"_staticmethod",
	"_isinstance",
	"_repr",
	"_str",
	"_bytes",
	"_len",
	"_Exception",
	"_ValueError",
	"_AttributeError",
	"_BaseException",
	"_ImportError",
	"_NotImplementedError",
	"_bool",
	"_bytearray",
	"_object",
	"_range",
	"_set",
	"_deprecated",
	"_T",
	"ForeignReader",
	"Duration",
	"NonZero",
	"Scalar",
	"StaticBytes",
	"StaticStr",
	"Str",
	"Loan",
	"Ref",
	"RefMut",
];

/// The modules and builtins the generated Python names, each under a `_` alias [`TAKEN`] holds.
const IMPORTS: &str = "\
	import abc as _abc\n\
	import array as _array\n\
	import asyncio as _asyncio\n\
	import ipaddress as _ipaddress\n\
	import enum as _enum\n\
	import inspect as _inspect\n\
	import socket as _socket\n\
	import sys as _sys\n\
	import typing as _typing\n\
	import weakref as _weakref\n\
	import rust2_std as _std\n\
	from rust2_std import Const as _Const\n\
	from rust2_std import Duration, ForeignReader, Loan, Mut, NonZero, Ref, RefMut, Scalar, StaticBytes, StaticStr, Str, Waker\n\
	from rust2_std import Record as _Record\n\
	from builtins import AttributeError as _AttributeError\n\
	from builtins import BaseException as _BaseException\n\
	from builtins import Exception as _Exception\n\
	from builtins import ImportError as _ImportError\n\
	from builtins import NotImplemented as _NotImplemented\n\
	from builtins import NotImplementedError as _NotImplementedError\n\
	from builtins import RuntimeError as _RuntimeError\n\
	from builtins import StopAsyncIteration as _StopAsyncIteration\n\
	from builtins import TypeError as _TypeError\n\
	from builtins import ValueError as _ValueError\n\
	from builtins import all as _all\n\
	from builtins import any as _any\n\
	from builtins import bool as _bool\n\
	from builtins import bytearray as _bytearray\n\
	from builtins import bytes as _bytes\n\
	from builtins import dict as _dict\n\
	from builtins import float as _float\n\
	from builtins import int as _int\n\
	from builtins import isinstance as _isinstance\n\
	from builtins import len as _len\n\
	from builtins import list as _list\n\
	from builtins import memoryview as _memoryview\n\
	from builtins import object as _object\n\
	from builtins import property as _property\n\
	from builtins import range as _range\n\
	from builtins import set as _set\n\
	from builtins import staticmethod as _staticmethod\n\
	from builtins import repr as _repr\n\
	from builtins import str as _str\n\
	from builtins import tuple as _tuple\n\
	from builtins import type as _type\n\
	from builtins import zip as _zip\n\n";

/// The module's `@_deprecated`, which `TAKEN` keeps an export from shadowing.
const DEPRECATOR: &str = "_T = _typing.TypeVar(\"_T\")\n\nif _typing.TYPE_CHECKING:\n\tfrom typing_extensions import deprecated as _deprecated\nelse:\n\n\tdef _deprecated(message: _str, /) -> _typing.Callable[[_T], _T]:\n\t\t\"\"\"Marks a deprecated item for type checkers.\"\"\"\n\t\treturn lambda item: item\n";

/// Any buffer, as Python before 3.12's `collections.abc.Buffer` spells it.
const BUFFER: &str = "_bytes | _bytearray | _memoryview";

/// A socket address as Python's `socket` module holds it: IPv4's, and IPv6's.
const V4: &str = "_tuple[_str, _int]";
const V6: &str = "_tuple[_str, _int, _int, _int]";

/// The registry's first entries, the runtime's: the glue's `T_FUTURE`, `T_DURATION`,
/// `T_RESUME`, `T_WAKER`, `T_POLLABLE`, `T_IPV4`, `T_IPV6`, `T_DRAINS`, `T_STR`, `T_SCALAR`,
/// `T_NONZERO`, `T_STATIC_STR`, and `T_STATIC_BYTES`.
const RUNTIME_TYPES: &[&str] = &[
	"_Future",
	"Duration",
	"_resume",
	"Waker",
	"_Pollable",
	"_ipaddress.IPv4Address",
	"_ipaddress.IPv6Address",
	"_drains",
	"Str",
	"Scalar",
	"NonZero",
	"StaticStr",
	"StaticBytes",
];

/// The Python for `abi`, whose header's contract is `contract`, or the names two items
/// claim alike. The Python's own contract hashes the header's with everything it and its
/// glue add, as their conversions change with no C declaration changing.
pub fn generate(abi: &Abi<'_>, packages: &str, facade: &rust2_ir::Package, contract: u64) -> Result<Output, String> {
	let mut g = Gen {
		rust: Direct::new(abi, facade),
		handles: false,
		locked: BTreeMap::new(),
		key_arrays: HashMap::new(),
		key_kinds: Default::default(),
		abi,
		classes: abi.classes(|_| (String::new(), 0), |name| TAKEN.contains(&name)),
		py: String::new(),
		top: String::new(),
		consts: Vec::new(),
		gated: Vec::new(),
		natives: Vec::new(),
		glue: String::new(),
		table: Vec::new(),
		members: Vec::new(),
		types: RUNTIME_TYPES.iter().map(|t| t.to_string()).collect(),
		index: BTreeMap::new(),
		keys: BTreeSet::new(),
		exceptions: BTreeMap::new(),
		thrown: HashMap::new(),
		names: BTreeMap::new(),
		helpers: BTreeSet::new(),
		errors: Vec::new(),
		on: On::ALL,
		refs: BTreeMap::new(),
		lent: Default::default(),
	};
	for name in TAKEN {
		g.names.insert(name.to_string(), "the runtime".to_string());
	}
	for name in g.classes.values() {
		g.names.insert(name.clone(), "a type".to_string());
	}
	g.locked = rust2_c::keys::types(abi, &g.classes);
	g.prepare_keys()?;
	g.name_refs();
	g.write();
	if !g.errors.is_empty() {
		return Err(g.errors.join("\n"));
	}
	let p = &abi.prefix;
	let registry: String = g.types.iter().map(|t| format!("\t\t{t},\n")).collect();
	let consts: String = g
		.consts
		.iter()
		.map(|c| format!("\t\t\"{}\": _n.{},\n", c.name, c.bare))
		.collect();
	let declared: String = match g.consts.is_empty() {
		true => "\tpass\n".to_string(),
		false => g
			.consts
			.iter()
			.map(|c| format!("\t{}: {}\n{}", c.name, c.ty, docstring(&c.docs, "\t")))
			.collect(),
	};
	// `import *` reads each name of `__all__`, which then holds no constant the library's
	// target lacks, whose read raises.
	let gated = match g.gated.is_empty() {
		true => String::new(),
		false => {
			let on: Vec<String> = g
				.gated
				.iter()
				.map(|(name, on)| format!("\"{name}\": 0x{on:x}"))
				.collect();
			format!(
				"\n\t# `import *` reads every name of `__all__`: none of a constant the library's target lacks.\n\t__all__ = [name for name in __all__ if {{{}}}.get(name, -1) >> _n.target() & 1]\n",
				on.join(", ")
			)
		}
	};
	// What only runs: the registry, and the module's constants, declared above for type
	// checkers and made by `__getattr__` on each read.
	let mut body = format!(
		"{RUNTIME}\n{}{}if _typing.TYPE_CHECKING:\n{declared}else:\n\t_n._register(\n{registry}\t)\n\t_std.register_node(_node)\n\t_std.register_path(_n._path_components)\n\n\t_consts = {{\n{consts}\t}}\n{gated}\n\tdef __getattr__(name: _str) -> _object:\n\t\t\"\"\"A constant, made anew each time it is read, as Rust makes it.\"\"\"\n\t\tget = _consts.get(name)\n\t\tif get is None:\n\t\t\traise _AttributeError(f\"module {{__name__!r}} has no attribute {{name!r}}\")\n\t\treturn get()\n",
		g.py, g.top
	);
	let mut hasher = StableHasher::new();
	hasher.write_u64(contract);
	for part in [&body, &g.glue, GLUE_RUNTIME] {
		hasher.write(part.as_bytes());
	}
	let contract = Hasher::finish(&hasher);
	// Every export, which pyright strict counts as used, so a stub of a Rust `pub fn _x` that
	// only type checkers read passes, and which `from <prefix> import *` reaches, a name
	// starting with `_` too. The runtime's public classes join them, as annotations name them.
	let exports: BTreeSet<&str> = (g.names.keys())
		.map(String::as_str)
		.filter(|name| !TAKEN.contains(name))
		.chain([
			"Duration",
			"ForeignReader",
			"Loan",
			"Mut",
			"Ref",
			"RefMut",
			"NonZero",
			"Scalar",
			"StaticBytes",
			"StaticStr",
			"Str",
			"Waker",
		])
		.collect();
	let all: String = exports.iter().map(|name| format!("\t\"{name}\",\n")).collect();
	let native = indent_by(NATIVE, 1);
	let natives: String = g.natives.iter().map(|n| format!("\n{}", indent_by(n, 2))).collect();
	let head = format!(
		"# Generated by rust2-ffi: Python for the pub API of {packages}. Do not edit.\n\
		\"\"\"The pub API of {packages}, over the CPython extension built into the library beside this file.\"\"\"\n\n\
		from __future__ import annotations\n\n\
		{IMPORTS}__all__ = [\n{all}]\n\n\
		_U = _typing.TypeVar(\"_U\")\n\
		_T = _typing.TypeVar(\"_T\")\n\n\n\
		def _get_running_loop() -> _asyncio.AbstractEventLoop:\n\
		\t\"\"\"The running asyncio event loop, which every future and `Waker` of this module runs on.\"\"\"\n\
		\ttry:\n\
		\t\treturn _asyncio.get_running_loop()\n\
		\texcept _RuntimeError:\n\
		\t\traise _RuntimeError(\"{p}'s futures and wakers run on a running asyncio event loop, and none is running: trio and other event loops are unsupported\") from None\n\n\n\
		def _same(a: _object, b: _object, /) -> _bool:\n\
		\t\"\"\"Whether a and b are equal as Rust's `==` compares them: never by identity, so a NaN\n\
		\tequals nothing, while a list's, tuple's, or dict's own `==` takes an item as equal to itself.\"\"\"\n\
		\tif _isinstance(a, (_list, _tuple)):\n\
		\t\txs = _typing.cast(\"_typing.Sequence[_object]\", a)\n\
		\t\tys = _typing.cast(\"_typing.Sequence[_object]\", b)\n\
		\t\treturn _type(xs) is _type(ys) and _len(xs) == _len(ys) and _all(_same(x, y) for x, y in _zip(xs, ys))\n\
		\tif _isinstance(a, _typing.Mapping):\n\
		\t\tif not _isinstance(b, _typing.Mapping):\n\
		\t\t\treturn False\n\
		\t\tm = _typing.cast(\"_typing.Mapping[_object, _object]\", a)\n\
		\t\tn = _typing.cast(\"_typing.Mapping[_object, _object]\", b)\n\
		\t\treturn m.keys() == n.keys() and _all(_same(v, n[k]) for k, v in m.items())\n\
		\tif _isinstance(a, (_std.Ok, _std.Option)):\n\
		\t\tx = _typing.cast(\"_std.Ok[_object] | _std.Option[_object]\", a)\n\
		\t\ty = _typing.cast(\"_std.Ok[_object] | _std.Option[_object]\", b)\n\
		\t\treturn _type(x) is _type(y) and _same(x.value, y.value)\n\
		\tif _isinstance(a, _std.Err):\n\
		\t\te = _typing.cast(\"_std.Err[_object]\", a)\n\
		\t\tf = _typing.cast(\"_std.Err[_object]\", b)\n\
		\t\treturn _isinstance(b, _std.Err) and _same(e.error, f.error)\n\
		\tif a is None or b is None or _isinstance(a, (_int, _float, _str, _set, _Record)):\n\
		\t\treturn a == b\n\
		\ttry:\n\
		\t\t# Any buffer, through a memoryview, which compares numbers as Rust does, where\n\
		\t\t# numpy's own `==` compares item by item into another array.\n\
		\t\treturn _memoryview(_typing.cast(\"_bytes\", a)) == _memoryview(_typing.cast(\"_bytes\", b))\n\
		\texcept _TypeError:\n\
		\t\treturn a == b\n\n\n\
		def _load() -> _object:\n\
		\timport importlib.machinery\n\
		\timport importlib.util\n\
		\timport os\n\
		\timport re\n\n\
		\t# Loading by path skips the filename tag that keeps a library out of an interpreter whose\n\
		\t# ABI it lacks, so a free-threaded CPython, which `abi3` has no layout for, would crash\n\
		\t# before 3.15 rather than refuse it as later ones do (PEP 793). Its extension suffixes\n\
		\t# carry the tag (`314t`, or `314td` on a POSIX debug build, after `_d` on a Windows one),\n\
		\t# where sysconfig's `Py_GIL_DISABLED` follows an overridden sysconfig data file, as a Nix\n\
		\t# shell sets.\n\
		\tif _any(re.match(r\"(?:_d)?\\.(?:cpython-|cp)\\d+td?[-.]\", s) for s in importlib.machinery.EXTENSION_SUFFIXES):\n\
		\t\traise _ImportError(\n\
		\t\t\t\"{p}.py loads a library for CPython's stable ABI with a GIL, which this one lacks: \"\n\
		\t\t\tf\"{{_sys.implementation.name}} {{_sys.version.partition(' ')[0]}}, free-threaded\"\n\
		\t\t)\n\n\
		\tname = {{\"win32\": \"{p}.dll\", \"darwin\": \"lib{p}.dylib\"}}.get(_sys.platform, \"lib{p}.so\")\n\
		\tbase = os.path.dirname(os.path.abspath(__file__))\n\
		\tpath = os.path.join(base, name)\n\
		\tif not os.path.isfile(path):\n\
		\t\tfrom pathlib import Path\n\
		\t\trelease = Path(base, \"_release\")\n\
		\t\tfor variant in (\"all\", \"default\"):\n\
		\t\t\tspec = importlib.util.find_spec(\"{p}_native_\" + variant)\n\
		\t\t\tif spec is None:\n\
		\t\t\t\tcontinue\n\
		\t\t\tfor root in spec.submodule_search_locations or ():\n\
		\t\t\t\tdirectory = Path(root)\n\
		\t\t\t\tcandidate = directory / name\n\
		\t\t\t\tversion = directory / \"_release\"\n\
		\t\t\t\tif candidate.is_file() and release.is_file() and version.is_file() and version.read_bytes() == release.read_bytes():\n\
		\t\t\t\t\tpath = _str(candidate)\n\
		\t\t\t\t\tbreak\n\
		\t\t\telse:\n\
		\t\t\t\tcontinue\n\
		\t\t\tbreak\n\
		\t\telse:\n\
		\t\t\traise _ImportError(\"no matching release of the {p} native library\")\n\
		\tloader = importlib.machinery.ExtensionFileLoader(\"_{p}\", path)\n\
		\tmodule = importlib.util.module_from_spec(importlib.machinery.ModuleSpec(\"_{p}\", loader, origin=path))\n\
		\tloader.exec_module(module)\n\
		\treturn module\n\n\n\
		if _typing.TYPE_CHECKING:\n\
		{native}{natives}\
		else:\n\
		\t_n = _load()\n\
		\t# Checked before any other call: a Python file and a library from different builds\n\
		\t# must not mix.\n\
		\tif _n.contract() != 0x{contract:016x}:\n\
		\t\traise _ImportError(\"{p}.py and the library are from different builds\")\n\
		\tif _n.std_abi() != {std_abi}:\n\
		\t\traise _ImportError(\"{p}.py and the library use different std ABIs\")\n\
		\tif _std.ABI != {std_abi}:\n\
		\t\traise _ImportError(f\"{p}.py needs rust2_std of std ABI {std_abi}, not {{_std.ABI}}\")\n\
		_PENDING = _n.PENDING\n\n\n",
		std_abi = rust2_c::glue::STD_ABI,
	);
	body.insert_str(0, &head);
	if body.contains("@_deprecated(") {
		// Type checkers flag each use of a deprecated item, which they read from
		// `typing_extensions`, whose stubs they bundle, as no CPython before 3.13 has
		// `warnings.deprecated`; a call warns from the library itself. The module's own uses are
		// no consumer's.
		body = body.replacen(
			"\n",
			"\n# pyright: reportDeprecated=false\n# mypy: disable-error-code=\"deprecated\"\n",
			1,
		);
		body = body.replacen("_T = _typing.TypeVar(\"_T\")\n", DEPRECATOR, 1);
	}
	// Each link once every name is final.
	let render = |link: &doc::Link<'_>| {
		let (role, target) = g.link(link.target)?;
		Some(match link.text {
			Some(text) => format!(":{role}:`{} <{target}>`", text.replace('`', "")),
			None => format!(":{role}:`{target}`"),
		})
	};
	let body = doc::links(&body, abi, render);
	// The library's target, which only `__all__` of a constant only some targets have reads.
	let (target, target_method) = match g.gated.is_empty() {
		true => (String::new(), None),
		false => (
			"unsafe extern \"C\" fn f_target(_: *mut PyObject, _: *mut *mut PyObject, _: Py_ssize_t) -> *mut PyObject {\n\tpy::wrap(|| py::uint_out(u64::from(crate::TARGET)))\n}\n\n".to_string(),
			Some("\tpy::method(c\"target\", f_target),\n".to_string()),
		),
	};
	let glue = format!(
		"//! Generated by rust2-ffi: the CPython extension `python/{p}.py` loads, calling {packages}.\n\n\
		#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_imports, unused_mut, unused_unsafe, unused_parens, unused_braces, unused_variables, clippy::all)]\n\n\
		#[path = \"rt.rs\"]\n\
		mod py;\n\n\
		use crate::rt;\n\
		use py::{{Obj, PyObject, Py_ssize_t, R, View, waker}};\n\n\
		unsafe extern \"C\" fn f_contract(_: *mut PyObject, _: *mut *mut PyObject, _: Py_ssize_t) -> *mut PyObject {{\n\
		\tpy::wrap(|| py::uint_out(0x{contract:016x}))\n\
		}}\n\n\
		unsafe extern \"C\" fn f_std_abi(_: *mut PyObject, _: *mut *mut PyObject, _: Py_ssize_t) -> *mut PyObject {{\n\
		\tpy::wrap(|| py::uint_out(u64::from(rt::ABI)))\n\
		}}\n\n\
		{target}{}\
		static METHODS: py::Methods<{}> = py::Methods::new([\n\
		\tpy::method(c\"contract\", f_contract),\n\
		\tpy::method(c\"std_abi\", f_std_abi),\n\
		{}\
		\tpy::END,\n\
		]);\n\n\
		static MEMBERS: py::Table<py::Member, {members}> = py::Table::new([\n\
		{}\
		]);\n\n\
		static EXPORT: py::Export = py::Export::new(c\"_{p}\", METHODS.ptr());\n\n\
		/// The module, as CPython from 3.15 loads it (PEP 793).\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"C\" fn PyModExport__{p}() -> *mut std::ffi::c_void {{\n\
		\tunsafe {{ py::export(&EXPORT, MEMBERS.ptr(), {members}) }}\n\
		}}\n\n\
		/// The module, as CPython before 3.15 loads it.\n\
		#[unsafe(no_mangle)]\n\
		pub unsafe extern \"C\" fn PyInit__{p}() -> *mut PyObject {{\n\
		\tunsafe {{ py::init(c\"_{p}\", METHODS.ptr(), MEMBERS.ptr(), {members}) }}\n\
		}}\n",
		{
			let keys: String = g
				.keys
				.iter()
				.map(|k| format!("static K_{k}: py::Key = py::Key::new(c\"{k}\");\n"))
				.collect();
			format!("{keys}\n{}{}", g.index_consts(), g.glue)
		},
		g.table.len() + 3 + usize::from(!g.gated.is_empty()),
		g.table
			.iter()
			.map(|t| format!("\t{t},\n"))
			.chain(target_method)
			.collect::<String>(),
		g.members.iter().map(|m| format!("\t{m},\n")).collect::<String>(),
		members = g.members.len(),
	);
	let glue = doc::links(&glue, abi, render);
	Ok(Output {
		names: g.locked,
		python: body,
		glue,
	})
}

/// How a function's Python form is held.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
	/// A method of a class, taking `self`.
	Member,
	/// A static method of a class.
	Static,
	/// A module-level function.
	Top,
}

/// What a native function Python calls directly is.
struct Native<'s> {
	/// Its Python name.
	member: &'s str,
	place: Place,
	/// Whether it is a read-only property.
	property: bool,
	/// The classes it is a member of, which `_register` sets it on: each one's index
	/// constant and name, the first naming the member.
	owners: &'s [(String, String)],
	/// Its parameters' Python names, after its `self`.
	params: &'s [String],
	docs: &'s str,
}

/// A module-level constant that is no literal, made by its native function on each read.
struct Const {
	name: String,
	bare: String,
	/// Its Python annotation.
	ty: String,
	docs: String,
}

/// A function's Python form.
enum Form {
	/// Python's own definition.
	Python(String),
	/// The glue's, declared for type checkers, and the statement binding it at run time
	/// unless `_register` sets it on its class.
	Native(String, Option<String>),
}

/// A class's members: those Python defines, and those the glue does, which the class
/// declares only for type checkers and binds in `runtime` unless `_register` does.
#[derive(Default)]
struct Body {
	python: Vec<String>,
	native: Vec<String>,
	runtime: Vec<String>,
}

impl Body {
	fn codes(&self) -> impl Iterator<Item = &String> {
		self.python.iter().chain(&self.native)
	}

	/// Each member's code, the glue's in one block.
	fn members(&self) -> Vec<String> {
		let mut members = self.python.clone();
		if !self.native.is_empty() {
			let native: Vec<String> = self.native.iter().map(|m| indent_by(m, 1)).collect();
			members.push(format!("\tif _typing.TYPE_CHECKING:\n{}", native.join("\n")));
		}
		if !self.runtime.is_empty() {
			let runtime: Vec<String> = self.runtime.iter().map(|m| indent_by(m, 1)).collect();
			members.push(format!("\telse:\n{}", runtime.join("")));
		}
		members
	}
}

struct Gen<'a> {
	locked: BTreeMap<String, String>,
	key_arrays: HashMap<(Type, usize), String>,
	key_kinds: std::cell::RefCell<keys::Cache>,
	abi: &'a Abi<'a>,
	/// What emits the Rust of each call.
	rust: Direct<'a>,
	/// Whether an object being lowered is its handle already.
	handles: bool,
	/// Each exported type's name, by its C name.
	classes: HashMap<String, String>,
	/// The classes, then the module-level functions.
	py: String,
	top: String,
	/// The module-level constants that are no literal.
	consts: Vec<Const>,
	/// Each constant only some targets have, with the targets it is on.
	gated: Vec<(String, u64)>,
	/// The glue's functions the Python calls by name, declared for type checkers.
	natives: Vec<String>,
	glue: String,
	/// The extension's method table entries.
	table: Vec<String>,
	/// The members `_register` sets on their classes.
	members: Vec<String>,
	/// The classes the glue makes values of, in the order the Python registers them.
	types: Vec<String>,
	/// Each registered class's index, by the C name or key it is registered under.
	index: BTreeMap<String, usize>,
	/// The attribute names the glue reads and sets.
	keys: BTreeSet<String>,
	/// The error type of each exception class, by name, and its Python annotation.
	exceptions: BTreeMap<String, (Type, String)>,
	/// Each exception class's name, by the name it would take but for a clash.
	thrown: HashMap<String, String>,
	/// Each module-level Python name, with what claimed it.
	names: BTreeMap<String, String>,
	/// The glue's helpers defined once, by name.
	helpers: BTreeSet<String>,
	errors: Vec<String>,
	/// The targets of the item being written, whose native functions check theirs.
	on: On,
	/// The classes of each type's borrows, by its C stem.
	refs: BTreeMap<String, Refs>,
	/// The members of the shared and the exclusive borrow of the type being written.
	lent: [Body; 2],
}

impl<'a> Gen<'a> {
	/// A C name without the prefix.
	fn bare<'n>(&self, c: &'n str) -> &'n str {
		&c[self.abi.prefix.len() + 1..]
	}

	/// The Python class name of the C type `c`.
	fn class(&self, c: &str) -> String {
		self.classes.get(c).cloned().unwrap_or_else(|| pascal(self.bare(c)))
	}

	/// The module-level Python name `what` takes, `name` unless that is taken. Python
	/// defines `__x__` names, such as the module's own `__all__` and `__getattr__`, which
	/// one takes a trailing `_` past.
	fn claim(&mut self, name: &str, what: String) -> String {
		abi::claim(&mut self.names, dunder, name, what)
	}

	/// Register the class the Python expression `py` names under `key`, returning the
	/// glue's constant for its index.
	fn register(&mut self, key: &str, py: String) -> String {
		if !self.index.contains_key(key) {
			self.index.insert(key.to_string(), self.types.len());
			self.types.push(py);
		}
		format!("T_{key}")
	}

	/// The glue's constant for the index of the class registered under `key`.
	fn t(&self, key: &str) -> String {
		format!("T_{key}")
	}

	fn index_consts(&self) -> String {
		// A lent handle can release the last reference to its lender, whose
		// destructor is independent of the type exposed to Python.
		let api = self.abi.api;
		let mut lent = Vec::new();
		for f in api.objects.iter().flat_map(|o| &o.methods).filter(|f| f.lends) {
			api.handles(&f.ok, &mut lent, &mut Vec::new());
		}
		let trivial: Vec<_> = api
			.objects
			.iter()
			.enumerate()
			.filter(|(i, o)| o.trivial_drop && o.send && !self.abi.held[*i] && !lent.contains(i))
			.map(|(i, _)| self.t(&self.abi.object(i)))
			.collect();
		let test = if trivial.is_empty() {
			"false".to_string()
		} else {
			format!("matches!(index, {})", trivial.join(" | "))
		};
		let mut out = format!("fn trivial_drop(index: usize) -> bool {{ {test} }}\n\n");
		for (key, n) in &self.index {
			let _ = writeln!(out, "const T_{key}: usize = {n};");
		}
		out.push('\n');
		out
	}

	/// The glue's interned attribute name `name`.
	fn key(&mut self, name: &str) -> String {
		self.keys.insert(name.to_string());
		format!("&K_{name}")
	}

	/// The Python annotation of `ty` as a value, owning what it holds.
	fn py_ty(&self, ty: &Type) -> String {
		let abi = self.abi;
		match ty {
			Type::ValueFuture(output) => format!("_typing.Awaitable[{}]", self.py_handed(&output.ok)),
			Type::Const(_) => unreachable!("a const argument is no value"),
			Type::Jni(_) => unreachable!("only Kotlin exports what takes a JNI value"),
			Type::Js(_) => unreachable!("only the web binding exports what takes or returns a JavaScript object"),
			Type::Array(n) => Abi::array_class(*n),
			Type::Unit => "None".to_string(),
			Type::Bool => "_bool".to_string(),
			Type::Int(_) | Type::U128 | Type::I128 => "_int".to_string(),
			Type::NonZero(_) | Type::NonZeroU128 | Type::NonZeroI128 => "NonZero".to_string(),
			Type::F32 | Type::F64 => "_float".to_string(),
			Type::Char => "Scalar".to_string(),
			Type::Str | Type::String => "Str".to_string(),
			Type::Path | Type::PathBuf => "_str".to_string(),
			Type::Slice | Type::Vec | Type::Bytes => "_memoryview".to_string(),
			Type::Duration => "Duration".to_string(),
			Type::SocketAddr(family) => match family {
				Family::V4 => V4.to_string(),
				Family::V6 => V6.to_string(),
				Family::Any => format!("{V4} | {V6}"),
			},
			Type::IpAddr(Family::V4) => "_ipaddress.IPv4Address".to_string(),
			Type::IpAddr(Family::V6) => "_ipaddress.IPv6Address".to_string(),
			Type::IpAddr(Family::Any) => "_ipaddress.IPv4Address | _ipaddress.IPv6Address".to_string(),
			Type::List(Collection::HashMap, pair) => {
				let (key, value) = pair_of(pair);
				format!("_dict[{}, {}]", self.hash_key_ty(key), self.py_ty(value))
			}
			Type::List(Collection::HashSet, key) => format!("_set[{}]", self.hash_key_ty(key)),
			Type::List(_, inner) if ty.block().is_some() => format!("_array.array[{}]", self.py_ty(inner)),
			Type::List(_, inner) => format!("_list[{}]", self.py_ty(inner)),
			Type::Waker => "Waker".to_string(),
			Type::Reader => "ForeignReader".to_string(),
			Type::Future => "_typing.Awaitable[None]".to_string(),
			// A function generic over its input future's output returns what each such input
			// produces, `_T`; it takes an input whose output Rust only drops as one of anything.
			Type::PayloadFuture(true) => "_typing.Awaitable[_T]".to_string(),
			Type::PayloadFuture(false) => "_typing.Awaitable[_object]".to_string(),
			Type::Payload => "_T".to_string(),
			Type::Option(inner) => format!("{} | None", self.py_some(inner, &|ty| self.py_ty(ty))),
			Type::Result(ok, err) => format!("_std.Result[{}, {}]", self.py_ty(ok), self.py_ty(err)),
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.py_ty(inner),
			Type::Record(i) => self.class(&abi.record(*i)),
			Type::Enum(i) => self.class(&abi.enumeration(*i)),
			Type::Object(i) => self.class(&abi.object(*i)),
			Type::Callback(i, _) => self.class(&abi.callback(*i)),
			Type::Closure(closure_) => {
				let (params, ret) = (&closure_.params, &closure_.ok);
				let params: Vec<String> = params.iter().map(|p| self.py_lent(p)).collect();
				format!("_typing.Callable[[{}], {}]", params.join(", "), self.py_handed(ret))
			}
			Type::Range(_) => "_range".to_string(),
			Type::Bound(_) | Type::Bounds(_) => self.class(&abi.range(ty)),
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.py_ty(e)).collect();
				format!("_tuple[{}]", elements.join(", "))
			}
		}
	}

	/// The Python annotation of `Some` of an `Option<ty>`, each as `py` annotates it: an
	/// `Option` inside is the runtime's `Option`, which tells its `None` from the outer one's.
	fn py_some(&self, ty: &Type, py: &dyn Fn(&Type) -> String) -> String {
		match ty {
			Type::Box(inner) | Type::Ref(_, inner) => self.py_some(inner, py),
			Type::Option(inner) => format!("_std.Option[{}]", self.py_some(inner, py)),
			ty => py(ty),
		}
	}

	/// The Python annotation of a parameter of type `ty`, or of what Python returns to Rust:
	/// its bytes are any buffer, its path any path, and its list any iterable, which
	/// `py::list_in` reads once.
	fn py_param(&self, ty: &Type) -> String {
		self.py_in(ty, "_typing.Iterable")
	}

	/// The Python annotation of what Python hands back to Rust, a closure's return or an
	/// awaitable's output: as a parameter's, but text any `str`.
	fn py_handed(&self, ty: &Type) -> String {
		match ty {
			Type::Str | Type::String => "_str".to_string(),
			_ => self.py_param(ty),
		}
	}

	/// The Python annotation of a record's field of type `ty`: as a parameter's, but its list
	/// is a sequence, since the record keeps it and Rust may read it more than once.
	fn py_field(&self, ty: &Type) -> String {
		self.py_in(ty, "_typing.Sequence")
	}

	/// The Python annotation of a value of type `ty` that Python passes in, each list as the
	/// covariant container `list` names, so a caller's `list` of one alternative of a widened
	/// element type checks.
	fn py_in(&self, ty: &Type, list: &str) -> String {
		match ty {
			Type::Slice | Type::Vec | Type::Bytes => BUFFER.to_string(),
			Type::Path | Type::PathBuf => "_str".to_string(),
			// Python's own IPv6 address may leave out its flowinfo and scope_id.
			Type::SocketAddr(Family::V6) => format!("{V4} | {V6}"),
			// Covariant in its values, which any mapping's are.
			Type::List(Collection::HashMap, pair) => {
				let (key, value) = pair_of(pair);
				format!(
					"_typing.Mapping[{}, {}]",
					self.hash_key_ty(key),
					self.py_in(value, list)
				)
			}
			Type::List(Collection::HashSet, key) => format!("_typing.AbstractSet[{}]", self.hash_key_ty(key)),
			// Any buffer of its numbers, as numpy's arrays are too.
			Type::List(..) if ty.block().is_some() => format!("{} | _memoryview", self.py_ty(ty)),
			Type::List(_, inner) => format!("{list}[{}]", self.py_in(inner, list)),
			Type::Option(inner) => format!("{} | None", self.py_some(inner, &|ty| self.py_in(ty, list))),
			Type::Result(ok, err) => format!("_std.Result[{}, {}]", self.py_in(ok, list), self.py_in(err, list)),
			Type::Box(inner) | Type::Ref(_, inner) | Type::Arc(inner) => self.py_in(inner, list),
			Type::Tuple(elements) => {
				let elements: Vec<String> = elements.iter().map(|e| self.py_in(e, list)).collect();
				format!("_tuple[{}]", elements.join(", "))
			}
			_ => self.py_ty(ty),
		}
	}

	fn write(&mut self) {
		let abi = self.abi;
		let api = abi.api;
		let items = self.rust.items();
		self.glue.push_str(&items);
		self.glue.push('\n');

		for (bare, name) in [("_close_loan", "loan"), ("_path_components", "path")] {
			let _ = write!(
				self.glue,
				"unsafe extern \"C\" fn f_{bare}(_: *mut PyObject, a: *mut *mut PyObject, n: Py_ssize_t) -> *mut PyObject {{\n\tunsafe {{ py::entered(&py::Call {{ name: \"{bare}\", names: &[\"{name}\"], region: py::Region::Open }}, std::ptr::null_mut(), a, n, std::ptr::null_mut(), |a| py::{}(a.at(0))) }}\n}}\n\n",
				&bare[1..]
			);
			self.table.push(format!("py::method(c\"{bare}\", f_{bare})"));
		}
		self.natives
			.push("@_staticmethod\ndef _path_components(path: _str, /) -> _bytes: ...\n".into());
		self.write_key_arrays();
		if abi.ranges.values().any(|ty| matches!(ty, Type::Bound(_))) {
			let bound = abi.rt("bound");
			self.register(&bound, "Bound".to_string());
			self.names
				.insert("Bound".to_string(), "the runtime's range bound".to_string());
			self.py.push_str(
				"class Bound(_enum.Enum):\n\t\"\"\"What a range's start or end bound does: nothing, include its value, or exclude it.\"\"\"\n\n\tUNBOUNDED = 0\n\tINCLUDED = 1\n\tEXCLUDED = 2\n\n\n",
			);
		}
		for (c, ty) in &abi.ranges.clone() {
			self.range(c, ty);
		}
		for (c, n) in &abi.arrays {
			let name = Abi::array_class(*n);
			self.register(c, name.clone());
			self.names.insert(name.clone(), format!("the class of `[u8; {n}]`"));
			let _ = write!(
				self.py,
				"class {name}(_bytes):\n\t\"\"\"A Rust `[u8; {n}]`: exactly {n} bytes.\"\"\"\n\n\t__slots__ = ()\n\t_rust2_fixed_bytes = True\n\n\tdef __new__(cls, value: {BUFFER}) -> _typing.Self:\n\t\tself = _bytes.__new__(cls, value)\n\t\tif _len(self) != {n}:\n\t\t\traise _ValueError(f\"{{_len(self)}} bytes, not {n}\")\n\t\treturn self\n\n\n"
			);
		}
		for constant in &api.constants {
			let name = self.bare(&abi.name(&constant.path)).to_uppercase();
			let name = self.claim(&name, format!("const `{}`", constant.path.join("::")));
			self.locked
				.insert(format!("const {}", constant.path.join("::")), name.clone());
			let docs = deprecation(&constant.docs, constant.deprecated.as_deref());
			// One only some targets have is read from the library, which raises on any other,
			// as a function would.
			if !api.everywhere(constant.on) {
				// Apart from every function's glue, which the C prefix's case alone kept apart:
				// no C name's first segment is `const`, a C keyword.
				let bare = format!("const__{}", self.bare(&abi.constant(&constant.path)));
				let (ty, body) = match constant.value {
					Literal::Bool(b) => ("_bool", format!("py::bool_out({b})")),
					Literal::Int(Int::U64 | Int::Usize, v) => ("_int", format!("py::uint_out({v})")),
					Literal::Int(_, v) => ("_int", format!("py::int_out({v})")),
				};
				let cfg = abi.cfg(constant.on).expect("a constant only some targets have");
				let _ = write!(
					self.glue,
					"unsafe extern \"C\" fn f_{bare}(_: *mut PyObject, _: *mut *mut PyObject, _: Py_ssize_t) -> *mut PyObject {{\n\tpy::wrap(|| {{\n\t\tif !cfg!({cfg}) {{\n\t\t\treturn py::missing(\"{}\");\n\t\t}}\n\t\t{body}\n\t}})\n}}\n\n",
					abi.constant(&constant.path)
				);
				self.table.push(format!("py::method(c\"{bare}\", f_{bare})"));
				self.gated.push((name.clone(), constant.on.0 & api.all().0));
				self.consts.push(Const {
					name,
					bare,
					ty: ty.to_string(),
					docs,
				});
				continue;
			}
			let value = match constant.value {
				Literal::Bool(true) => "True".to_string(),
				Literal::Bool(false) => "False".to_string(),
				Literal::Int(_, v) => v.to_string(),
			};
			let _ = write!(self.top, "{name} = {value}\n{}\n", docstring(&docs, ""));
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
		// The glue's functions, declared for type checkers and bound to its own, kept apart
		// as one scope.
		let (mut declared, mut bound) = (Vec::new(), Vec::new());
		let (rust, spelled): (Vec<String>, Vec<String>) = (api.functions.iter())
			.map(|function| self.spelled(function, None, Place::Top, &[]))
			.unzip();
		let rust: Vec<&str> = rust.iter().map(String::as_str).collect();
		let named = abi::named(
			&rust,
			spelled,
			|rust, name| name == rust,
			|_, name| dunder(name) || self.names.contains_key(name),
			abi::underscored,
		);
		for (function, member) in api.functions.iter().zip(&named) {
			match self.function(function, None, Place::Top, member, false) {
				Some((Form::Native(code, binding), _)) => {
					bound.push(indent_by(&binding.expect("a module's function is bound"), 1));
					declared.push(indent_by(&code, 1));
				}
				Some((Form::Python(code), _)) => {
					self.top.push_str(&code);
					self.top.push_str("\n\n");
				}
				None => {}
			}
		}
		// A type of no class of its own has its borrows', and the functions that make them.
		let values = (self.refs.values().map(|refs| refs.lent.clone()))
			.filter(|lent| !matches!(lent, Lent::Object(_) | Lent::Value(Type::Record(_) | Type::Enum(_))));
		for lent in values.collect::<Vec<_>>() {
			self.ref_classes(&lent);
			for (code, binding) in self.conversions(&lent) {
				declared.push(indent_by(&code, 1));
				bound.push(indent_by(&binding.expect("a module's function is bound"), 1));
			}
		}
		if !declared.is_empty() {
			let _ = write!(
				self.top,
				"if _typing.TYPE_CHECKING:\n{}\nelse:\n{}\n\n",
				declared.join("\n\n"),
				bound.concat()
			);
		}
		for (name, (ty, py)) in &self.exceptions.clone() {
			self.exception_class(name, ty, py);
		}
	}

	/// The exception class `name` of an error of type `ty`: for an enum's, or an object's
	/// that is one, a subclass per variant, such as `ErrorException.Timeout`, which the
	/// class makes of a value of that variant.
	/// A borrowed one's is one class, as only an owned value tells its variant.
	fn exception_class(&mut self, name: &str, ty: &Type, py: &str) {
		let abi = self.abi;
		let key = rust2_c::keys::error_key(abi, ty);
		let ty = strip_box(ty);
		// The Rust type, its variants' names, how `__new__` picks the subclass of `error`, and
		// what the class declares for type checkers besides each subclass.
		let (rust, variants, pick, declared) = match ty {
			Type::Enum(i) if !abi.api.enums[i].variants.is_empty() => {
				let e = &abi.api.enums[i];
				// By what tells a variant apart: a plain enum's member, or the class of a
				// variant of one with data.
				let key = match e.plain() {
					true => "error",
					false => "_type(error)",
				};
				let names: Vec<&str> = e.variants.iter().map(|v| v.name.as_str()).collect();
				let pick = format!("_{name}_variants.get({key}, cls)");
				(abi.api.rust(&e.path, &e.args), names, pick, String::new())
			}
			Type::Object(i) if !abi.api.objects[i].variants.is_empty() => {
				let object = &abi.api.objects[i];
				let declared = self.variant(i, name, py);
				let names: Vec<&str> = object.variants.iter().map(|v| v.name.as_str()).collect();
				let pick = format!("_{name}_variants[{name}._variant(error)]");
				(abi.api.rust(&object.path, &object.args), names, pick, declared)
			}
			_ => {
				let _ = write!(
					self.py,
					"class {name}(_Exception):\n\t\"\"\"A `{py}` Rust returned as an error, in `error`, whose `str` is the exception's.\"\"\"\n\n\tdef __init__(self, error: {py}) -> None:\n\t\t_Exception.__init__(self, error)\n\t\tself.error = error\n\n\tdef __str__(self) -> _str:\n\t\treturn _str(self.error)\n\n\n"
				);
				return;
			}
		};
		let vnames = variant_classes(&variants);
		// A subclass's name is locked, so a variant added whose name it takes breaks the
		// baseline.
		for (variant, vname) in variants.iter().zip(&vnames) {
			self.locked
				.insert(format!("{key} / variant {variant}"), format!("{name}.{vname}"));
		}
		let aliases: String = (vnames.iter())
			.map(|v| format!("\t\t{v}: _typing.TypeAlias = \"_{name}_{v}\"\n"))
			.collect();
		let _ = write!(
			self.py,
			"class {name}(_Exception):\n\t\"\"\"A `{py}` Rust returned as an error, in `error`, whose `str` is the exception's.\n\n\tEach variant raises its own subclass, such as `{name}.{}`, which `{name}(error)`\n\tmakes too.\"\"\"\n\n\tdef __new__(cls, error: {py}) -> _typing.Self:\n\t\tvariant = {pick} if cls is {name} else cls\n\t\treturn _typing.cast(_typing.Self, _Exception.__new__(variant, error))\n\n\tdef __init__(self, error: {py}) -> None:\n\t\t_Exception.__init__(self, error)\n\t\tself.error = error\n\n\tdef __str__(self) -> _str:\n\t\treturn _str(self.error)\n\n\tif _typing.TYPE_CHECKING:\n{declared}{aliases}\n\n",
			vnames[0]
		);
		for (vname, variant) in vnames.iter().zip(&variants) {
			let class = format!("_{name}_{vname}");
			let _ = write!(
				self.py,
				"class {class}({name}):\n\t\"\"\"`{rust}::{variant}` Rust returned as an error.\"\"\"\n\n\n{class}.__name__ = \"{vname}\"\n{class}.__qualname__ = \"{name}.{vname}\"\nif not _typing.TYPE_CHECKING:\n\t{name}.{vname} = {class}\n\n\n"
			);
		}
		let classes: Vec<String> = vnames.iter().map(|v| format!("\t_{name}_{v},\n")).collect();
		let _ = match ty {
			// An object's variant is its index plus one, or `0` for one the export knows no
			// name of, which raises the class itself.
			Type::Object(_) => write!(
				self.py,
				"_{name}_variants: _tuple[_type[{name}], ...] = (\n\t{name},\n{})\n\n\n",
				classes.concat()
			),
			_ => {
				let e = match ty {
					Type::Enum(i) => &abi.api.enums[i],
					_ => unreachable!("an enum"),
				};
				let entries: Vec<String> = (e.variants.iter().zip(&vnames))
					.zip(values(e))
					.map(|((_, vname), value)| match e.plain() {
						true => format!("\t{py}.{value}: _{name}_{vname},\n"),
						false => format!("\t_{py}_{vname}: _{name}_{vname},\n"),
					})
					.collect();
				let by = match e.plain() {
					true => py.to_string(),
					false => format!("_type[{py}]"),
				};
				write!(
					self.py,
					"_{name}_variants: _dict[{by}, _type[{name}]] = {{\n{}}}\n\n\n",
					entries.concat()
				)
			}
		};
	}

	/// The static method `_variant` of the exception class `name` of object `i`'s errors,
	/// of Python type `py`, telling which variant one holds by its index plus one, or `0`
	/// for one the export knows no name of; returning its declaration, for type checkers.
	/// No Rust name reaches the exception class, so none clashes with it.
	fn variant(&mut self, i: usize, name: &str, py: &str) -> String {
		let ty = Type::Object(i);
		let c = self.abi.object(i);
		let bare = format!("{}_variant", self.bare(&c));
		let on = std::mem::replace(&mut self.on, self.abi.api.objects[i].on);
		let this = format!("{}?", self.lift(&ty, "a.at(0)", Hold::Lent));
		let arms = self.rust.variants(i);
		let made = (self.rust).reading(&ty, false, &["this"], |args| {
			format!("match {} {{{arms}\n\t}}", args[0])
		});
		let steps = Steps::new(&[("this", this)], CallClass::Open, made, "py::uint_out(r)".to_string());
		let entry = self.entry(
			&bare,
			&format!("{name}._variant"),
			&["error".to_string()],
			"std::ptr::null_mut(), a, n, kw",
			&steps,
		);
		let _ = write!(
			self.glue,
			"unsafe extern \"C\" fn variant_{c}(_: *mut PyObject, a: *const *mut PyObject, n: Py_ssize_t, kw: *mut PyObject) -> *mut PyObject {{\n\t{entry}\n}}\n\n"
		);
		let docs = "Which variant `error` holds, by its index plus one, or `0` for one no name is known of.";
		let doc = c_str(&format!("_variant(error)\n--\n\n{docs}"));
		let t = self.t(&format!("exc_{name}"));
		self.members.push(format!(
			"py::Member::Static({t}, py::function(c\"_variant\", {doc}, variant_{c}))"
		));
		self.on = on;
		format!(
			"\t\t@_staticmethod\n\t\tdef _variant(error: {py}, /) -> _int:\n\t\t\t\"\"\"{docs}\"\"\"\n\t\t\t...\n\n"
		)
	}

	/// A range's bound or pair of bounds as a record, and its glue; a `Range` is
	/// Python's `range`.
	fn range(&mut self, c: &str, ty: &Type) {
		let name = self.class(c);
		if let Type::Range(_) = ty {
			return;
		}
		self.register(c, name.clone());
		let (parsed, on) = (self.rust.parsed(ty), self.abi.on(ty));
		let (names, types) = match ty {
			Type::Bound(_) => (["kind", "value"], ["Bound".to_string(), "_int".to_string()]),
			Type::Bounds(int) => {
				let class = self.class(&self.abi.range(&Type::Bound(*int)));
				(["start", "end"], [class.clone(), class])
			}
			other => unreachable!("{other:?} is no range"),
		};
		let f = self.fields(c, &names.map(str::to_string));
		let (read, write) = match ty {
			Type::Bound(int) => {
				let t_bound = self.t(&self.abi.rt("bound"));
				let read = self.lift(&Type::Int(*int), "value.ptr()", Hold::Nested);
				let write = self.lower(&Type::Int(*int), "value");
				(
					format!("let [kind, value] = py::fields(o, {f})?;\n\tpy::bound_in(&kind, {t_bound}, {read})"),
					format!("let (kind, value) = py::bound_out(v, {t_bound});\n\tpy::record({f}, [kind, {write}])"),
				)
			}
			Type::Bounds(int) => {
				let bound = self.abi.range(&Type::Bound(*int));
				(
					format!(
						"let [start, end] = py::fields(o, {f})?;\n\tOk((r_{bound}(start.ptr())?, r_{bound}(end.ptr())?))"
					),
					format!("py::record({f}, [w_{bound}(v.0), w_{bound}(v.1)])"),
				)
			}
			other => unreachable!("{other:?} is no range"),
		};
		self.convert(c, on, false, (&parsed, &read), (&parsed, &write));
		self.names.insert(name.clone(), "a range's class".to_string());
		let fields: Vec<Slot> = (names.into_iter().zip(types))
			.map(|(name, ty)| Slot {
				name: name.to_string(),
				ty,
				docs: String::new(),
				eq: false,
			})
			.collect();
		let args = if matches!(ty, Type::Bound(_)) {
			"[Bound, _int], unbounded=Bound.UNBOUNDED".into()
		} else {
			format!("[{}, {}]", fields[0].ty, fields[1].ty)
		};
		let hook = format!("\tdef _key_snapshot(self) -> _std.Snapshot:\n\t\treturn _std.record_key(self, {args})\n");
		let _ = write!(self.py, "{}\n\n", record_class(&name, "_Record", "", &fields, &[hook]));
	}

	/// The Python members a type's std traits export beyond Python's own, with their glue:
	/// `__str__` from `Display`, `__repr__` from `Debug`, a static `default` from
	/// `Default`, and `clone`, `__eq__`, and `__hash__` from `Hash` for an object.
	fn traits(&mut self, ty: &Type, c: &str, t: Traits, body: &mut Body) {
		let bare = self.bare(c).to_string();
		let class = self.class(c);
		let object = matches!(ty, Type::Object(_));
		let opaque = matches!(ty, Type::Record(i) if self.abi.api.records[*i].opaque.is_some());
		// The receiver as the glue reads it: a handle, held for the call, or a value.
		let not = Mutability::Not;
		let lent = match ty {
			Type::Object(i) if self.abi.refable(*i) => Some(Lent::Object(*i)),
			_ => None,
		};
		let [own, this, other] = ["a.this", "a.at(0)", "a.at(1)"].map(|o| match &lent {
			Some(lent) => self.borrow(lent, not, o),
			None => format!("{}?", self.lift(ty, o, Hold::Lent)),
		});
		let path = self.rust.rust(ty);
		// An object's borrow has each of these too, through the same C functions.
		let borrow = lent.as_ref().and_then(|lent| self.ref_class(lent, not)).cloned();
		let owners: Vec<(String, String)> = std::iter::once((self.t(c), class.clone()))
			.chain((borrow.clone()).map(|name| (self.t(&format!("ref_{c}")), name)))
			.collect();
		let any = match &borrow {
			Some(name) => format!("({class}, {name})"),
			None => class.clone(),
		};
		let any_ty = match &lent {
			Some(lent) => self.borrow_ty(lent, not),
			None => class.clone(),
		};
		// Each names the call by its Python member.
		let unary = |g: &mut Self, suffix: &str, member: &str, docs: &str, made: rust2_c::glue::Body, lower: String| {
			let call = match suffix {
				"hash" => g.abi.trait_class(ty, true),
				_ => CallClass::Open,
			};
			let steps = Steps::new(&[("this", own.clone())], call, made, lower);
			let d = Native {
				member,
				place: Place::Member,
				property: false,
				owners: &owners,
				params: &[],
				docs,
			};
			g.direct(&format!("{bare}_{suffix}"), d, &steps);
		};
		let reading =
			|g: &Self, f: &dyn Fn(&str) -> String| g.rust.reading(ty, lent.is_some(), &["this"], |args| f(&args[0]));
		let compared = |g: &mut Self, call: CallClass, (suffix, member): (&str, &str), f: &str, lower: &str| {
			let made = g.rust.reading(ty, lent.is_some(), &["this", "other"], |args| {
				format!("{f}({}, {})", args[0], args[1])
			});
			let values = [("this", this.clone()), ("other", other.clone())];
			let steps = Steps::new(&values, call, made, lower.to_string());
			let names = ["this", "other"].map(str::to_string);
			g.native(
				&format!("{bare}_{suffix}"),
				&format!("{class}.{member}"),
				&names,
				&steps,
			);
		};
		let shown = self.abi.api.shown(ty);
		let python = body.python.len();
		if t.display {
			rust2_c::keys::trait_member(&mut self.locked, shown, "Display", "__str__");
			let made = reading(self, &|this| format!("::std::string::ToString::to_string({this})"));
			unary(self, "to_string", "__str__", "", made, "py::text_out(&r)".to_string());
			body.native.push("\tdef __str__(self) -> _str: ...\n".to_string());
		}
		if t.debug {
			rust2_c::keys::trait_member(&mut self.locked, shown, "Debug", "__repr__");
			let made = reading(self, &|this| format!("::std::format!(\"{{:?}}\", {this})"));
			unary(self, "debug", "__repr__", "", made, "py::text_out(&r)".to_string());
			body.native.push("\tdef __repr__(self) -> _str: ...\n".to_string());
		}
		if object && t.clone {
			rust2_c::keys::trait_member(&mut self.locked, shown, "Clone", "clone");
			let Type::Object(i) = *ty else {
				unreachable!("an object")
			};
			let made = self.rust.clone(i, lent.is_some());
			self.handles = made.handles;
			let lower = self.lower(ty, "r");
			self.handles = false;
			let docs = "A new handle to a clone.";
			unary(self, "clone", "clone", docs, made, lower);
			body.native.push(format!(
				"\tdef clone(self) -> {class}:\n\t\t\"\"\"{docs}\"\"\"\n\t\t...\n"
			));
		}
		// An opaque value compares through Rust, as an object does; a record compares its
		// fields, as `record_class` writes.
		let custom = !object
			&& !opaque
			&& t.eq
			&& t.hash
			&& !(t.derived_eq && t.derived_hash)
			&& self.key_kind(ty) != keys::Kind::Refused;
		if custom {
			let made = reading(self, &|this| format!("rt::hash::<{path}>({this})"));
			let steps = Steps::new(
				&[("this", this.clone())],
				CallClass::Open,
				made,
				"py::uint_out(r)".to_string(),
			);
			let names = ["this".to_string()];
			self.native(&format!("{bare}_hash"), &format!("{class}.hash"), &names, &steps);
			self.natives.push(format!(
				"@_staticmethod\ndef {bare}_hash(this: {class}, /) -> _int: ...\n"
			));
		}
		if (object || opaque || custom) && t.eq {
			let class = self.abi.trait_class(ty, false);
			let eq = format!("<{path} as ::std::cmp::PartialEq>::eq");
			compared(self, class, ("eq", "__eq__"), &eq, "py::bool_out(r)");
			if !custom {
				rust2_c::keys::trait_member(&mut self.locked, shown, "PartialEq", "__eq__");
				// Python makes a class that defines `__eq__` alone unhashable, as `Eq` without `Hash` is.
				body.python.push(format!(
				"\tdef __eq__(self, other: _object) -> _bool:\n\t\treturn _isinstance(other, {any}) and _n.{bare}_eq(self, other)\n"
			));
			}
			self.natives.push(format!(
				"@_staticmethod\ndef {bare}_eq(this: {any_ty}, other: {any_ty}, /) -> _bool: ...\n"
			));
		}
		// Every type orders through Rust's `partial_cmp`, as Rust's own `<` and its kin do:
		// -1, 0, 1, or 2 when unordered, which none of them is.
		if t.ord != Order::None {
			let cmp = format!("rt::partial_cmp::<{path}>");
			compared(
				self,
				CallClass::Open,
				("partial_cmp", "partial_cmp"),
				&cmp,
				"py::int_out(r.into())",
			);
			for (dunder, test) in [
				("__lt__", "== -1"),
				("__le__", "in (-1, 0)"),
				("__gt__", "== 1"),
				("__ge__", "in (0, 1)"),
			] {
				body.python.push(format!(
					"\tdef {dunder}(self, other: _object) -> _bool:\n\t\tif not _isinstance(other, {any}):\n\t\t\treturn _NotImplemented\n\t\treturn _n.{bare}_partial_cmp(self, other) {test}\n"
				));
			}
			self.natives.push(format!(
				"@_staticmethod\ndef {bare}_partial_cmp(this: {any_ty}, other: {any_ty}, /) -> _int: ...\n"
			));
		}
		// Rust's `Hash` makes it hashable again, agreeing with its `__eq__`.
		if (object || opaque) && t.hash {
			rust2_c::keys::trait_member(&mut self.locked, shown, "Hash", "__hash__");
			let made = reading(self, &|this| format!("rt::hash::<{path}>({this})"));
			unary(self, "hash", "__hash__", "", made, "py::uint_out(r)".to_string());
			body.native.push("\tdef __hash__(self) -> _int: ...\n".to_string());
		}
		if borrow.is_some() {
			self.lent[0].python.extend(body.python[python..].iter().cloned());
			self.lent[0].native.extend(body.native.iter().cloned());
		}
		if t.default {
			rust2_c::keys::trait_member(&mut self.locked, shown, "Default", "default");
			let lower = self.lower(ty, "r");
			let made = rust2_c::glue::Body {
				code: format!("<{path} as ::std::default::Default>::default()"),
				fallible: false,
				handles: false,
			};
			let docs = "Rust's `Default`.";
			let d = Native {
				member: "default",
				place: Place::Static,
				property: false,
				owners: &owners[..1],
				params: &[],
				docs,
			};
			self.direct(
				&format!("{bare}_default"),
				d,
				&Steps::new(&[], CallClass::Open, made, lower),
			);
			body.native.push(format!(
				"\t@_staticmethod\n\tdef default() -> {class}:\n\t\t\"\"\"{docs}\"\"\"\n\t\t...\n"
			));
		}
	}

	/// The methods of a type, each a member or a static method by its receiver, after its
	/// members `body`, checked to differ from them and its data's names `data`, which a
	/// method's name takes a trailing `_` to keep apart from, as from those of `reserved`.
	fn methods(
		&mut self,
		methods: &[Function],
		(ty, owner, rust): (&Type, &Ty, &str),
		data: &[String],
		reserved: &[&str],
		body: &mut Body,
	) {
		// A stream's async iteration takes its protocol's names, whichever method comes first.
		let streams = matches!(ty, Type::Object(_)) && methods.iter().any(|m| m.stream().is_some());
		let protocol: &[&str] = match streams {
			true => &["__aiter__", "__anext__"],
			false => &[],
		};
		// A name its data or a member its traits made takes, its own takes a trailing `_`
		// against, and the methods, of either place, keep apart as one scope.
		let made: Vec<String> = body.codes().filter_map(|code| member_name(code)).collect();
		let reserved: Vec<&str> = (reserved.iter().copied())
			.chain(protocol.iter().copied())
			.chain(data.iter().map(String::as_str))
			.chain(made.iter().map(String::as_str))
			.collect();
		let place = |method: &Function| match method.receiver {
			Some(_) => Place::Member,
			None => Place::Static,
		};
		let (names, spelled): (Vec<String>, Vec<String>) = (methods.iter())
			.map(|method| self.spelled(method, Some((owner, ty)), place(method), &reserved))
			.unzip();
		let own: Vec<&str> = names.iter().map(String::as_str).collect();
		let taken = |name: &str| reserved.contains(&name) || TAKEN.contains(&name);
		let named = abi::named(
			&own,
			spelled,
			|rust, name| name == rust,
			|_, name| taken(name),
			abi::underscored,
		);
		for (method, member) in methods.iter().zip(&named) {
			let place = place(method);
			// A value's method borrows the value for its call, or one its borrow's class has too
			// names what lends it.
			for loan in [false, true] {
				let Some((form, borrowed)) = self.function(method, Some((owner, ty)), place, member, loan) else {
					continue;
				};
				let item = (method.stream().filter(|_| matches!(ty, Type::Object(_)))).map(|item| self.py_ty(item));
				let mut bodies: Vec<&mut Body> = Vec::new();
				if !loan {
					bodies.push(body);
				}
				if let Some(m) = borrowed {
					bodies.push(&mut self.lent[usize::from(m == Mutability::Mut)]);
				}
				for body in bodies {
					let code = match &form {
						Form::Native(code, binding) => {
							body.native.push(indent_by(code, 1));
							body.runtime.extend(binding.iter().map(|b| indent_by(b, 1)));
							code
						}
						Form::Python(code) => {
							body.python.push(indent_by(code, 1));
							code
						}
					};
					if let Some(item) = &item {
						let stream = stream(
							&member_name(code).expect("a method has a name"),
							item,
							method.deprecated.as_deref(),
						);
						body.python.extend(stream.iter().map(|code| indent_by(code, 1)));
					}
				}
			}
		}
		self.distinct(rust, data, body.codes());
	}

	/// Asserts that the members `codes` of the type `rust` and its data's names `data`
	/// differ, as [`abi::assert_apart`] does.
	fn distinct<'c>(&self, rust: &str, data: &[String], codes: impl Iterator<Item = &'c String>) {
		let members: Vec<String> = data
			.iter()
			.cloned()
			.chain(codes.filter_map(|code| member_name(code)))
			.collect();
		abi::assert_apart(rust, "Python", &members, |a, b| a == b);
	}

	fn record(&mut self, i: usize) {
		let abi = self.abi;
		let record = &abi.api.records[i];
		self.on = record.on;
		let c = abi.record(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&record.path, &record.args);
		let t = self.register(&c, name.clone());
		let ty = Type::Record(i);
		let mut body = Body::default();
		if record.opaque.is_some() {
			body.python
				.push("\t__slots__ = ()\n\t_rust2_opaque = True\n".to_string());
		}
		self.traits(&ty, &c, record.traits, &mut body);
		let owner = Ty::Struct(c.clone());
		// A field yields to a member its traits made, as a method does.
		let lent = Lent::Value(ty.clone());
		let reserved = self.converts(&lent, &mut body);
		let made: Vec<String> = body.codes().filter_map(|code| member_name(code)).collect();
		let data = field_names(&record.fields, |name| made.iter().any(|m| m == name));
		self.methods(&record.methods, (&ty, &owner, &rust), &data, &reserved, &mut body);
		self.ref_classes(&lent);
		if record.opaque.is_some() {
			let text = format!(
				"{rust}\n\n{}\n\nIts bytes, which only Rust makes or reads: copy it, but never make one.",
				record.docs
			);
			let _ = write!(
				self.py,
				"{}class {name}(_n.Value):\n{}{}\n\n",
				deprecator(record.deprecated.as_deref()),
				docstring(&deprecation(text.trim(), record.deprecated.as_deref()), "\t"),
				body.members().join("\n")
			);
			// Generic, since an `impl Trait` return hides the type it writes, which the collector
			// checked is this.
			let (path, gate) = (self.rust.rust(&ty), self.gate(record.on));
			let _ = write!(
				self.glue,
				"{gate}fn r_{c}(o: *mut PyObject) -> R<{path}> {{\n\tpy::value_in(o, {t})\n}}\n\n{gate}fn w_{c}<T>(v: T) -> R<Obj> {{\n\tconst {{ assert!(size_of::<T>() == size_of::<{path}>() && align_of::<T>() == align_of::<{path}>()) }};\n\t// SAFETY: a `{path}`, which is `Copy`, under a name of its own.\n\tpy::value_out({t}, unsafe {{ ::std::mem::transmute_copy::<T, {path}>(&v) }})\n}}\n\n"
			);
			return;
		}
		let fields: Vec<Slot> = (record.fields.iter().zip(&data))
			.map(|(f, name)| Slot {
				name: {
					rust2_c::keys::field(&mut self.locked, &record.shown, &f.name, name);
					name.clone()
				},
				ty: self.py_field(&f.ty),
				docs: deprecation(&f.docs, f.deprecated.as_deref()),
				eq: abi.api.holds_float(&f.ty) || f.ty.holds_block(),
			})
			.collect();
		body.python
			.extend(self.key_hook(&ty, &c, record.traits, &record.fields));
		let docs = deprecation(&format!("{rust}\n\n{}", record.docs), record.deprecated.as_deref());
		let _ = write!(
			self.py,
			"{}{}\n\n",
			deprecator(record.deprecated.as_deref()),
			record_class(&name, "_Record", &docs, &fields, &body.members())
		);
		let types: Vec<&Type> = record.fields.iter().map(|f| &f.ty).collect();
		let (bind, reads, write) = self.class_glue(&c, &data, &types);
		let read = format!("{bind}\n\tOk({})", self.rust.record(i, &reads));
		let write = format!("let {} = v;\n\t{write}", self.rust.record_pattern(i));
		let (parsed, path) = (self.rust.parsed(&ty), self.rust.rust(&ty));
		self.convert(&c, record.on, self.keeps(&ty), (&parsed, &read), (&path, &write));
	}

	fn enumeration(&mut self, i: usize) {
		let abi = self.abi;
		let e = &abi.api.enums[i];
		self.on = e.on;
		let c = abi.enumeration(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&e.path, &e.args);
		let t = self.register(&c, name.clone());
		let ty = Type::Enum(i);
		let mut body = Body::default();
		self.traits(&ty, &c, e.traits, &mut body);
		let lent = Lent::Value(ty.clone());
		let mut reserved = self.converts(&lent, &mut body);
		let owner = abi.ty(&ty);
		if e.plain() {
			// A member of a variant the library's target lacks is refused as it crosses.
			let reads: String = (e.variants.iter().enumerate())
				.map(|(n, v)| {
					let d = v.discriminant;
					let value = self.rust.variant(i, n, &[]);
					match abi.cfg(v.on) {
						None => format!("\n\t\t{d} => Ok({value}),"),
						Some(cfg) => format!(
							"\n\t\t#[cfg({cfg})]\n\t\t{d} => Ok({value}),\n\t\t#[cfg(not({cfg}))]\n\t\t{d} => py::missing(\"{c}.{}\"),",
							v.name
						),
					}
				})
				.collect();
			let read = format!(
				"match py::member_in(o, {t})? {{{reads}\n\t\t_ => rt::fail(\"python\", \"an enum's discriminant is invalid\"),\n\t}}"
			);
			let arms = (self.rust).arms(i, |n| format!("{}i64", e.variants[n].discriminant));
			let write = format!("py::member({t}, match v {{{arms}\n\t}})");
			let path = self.rust.rust(&ty);
			self.convert(&c, e.on, false, (&path, &read), (&path, &write));
			let data = values(e);
			// An `Enum`'s members have these.
			reserved.extend(["name", "value"]);
			self.methods(&e.methods, (&ty, &owner, &rust), &data, &reserved, &mut body);
			self.ref_classes(&lent);
			for (v, member) in e.variants.iter().zip(&data) {
				rust2_c::keys::variant(&mut self.locked, &e.shown, &v.name, &format!("{name}.{member}"));
			}
			body.python.extend(self.key_hook(&ty, &c, e.traits, &[]));
			let entries: String = (e.variants.iter().zip(&data))
				.map(|(v, member)| format!("\t{member} = {}\n", v.discriminant))
				.collect();
			let _ = write!(
				self.py,
				"{}class {name}(_enum.Enum):\n{}{entries}{}\n\n",
				deprecator(e.deprecated.as_deref()),
				docstring(
					&deprecation(&format!("{rust}\n\n{}", e.docs), e.deprecated.as_deref()),
					"\t"
				),
				body.members().iter().map(|m| format!("\n{m}")).collect::<String>()
			);
			return;
		}
		// Each variant's class, and its fields, which on an instance hide the enum's members.
		let vnames = variant_classes(&e.variants.iter().map(|v| v.name.as_str()).collect::<Vec<_>>());
		for (variant, vname) in e.variants.iter().zip(&vnames) {
			rust2_c::keys::variant(&mut self.locked, &e.shown, &variant.name, &format!("{name}.{vname}"));
		}
		// A field yields to a member its traits made, as a method does, and to a variant's class,
		// which a name of no case, such as `名`, spells alike.
		let made: Vec<String> = body.codes().filter_map(|code| member_name(code)).collect();
		let named: Vec<Vec<String>> = (e.variants.iter())
			.map(|v| field_names(&v.fields, |name| made.iter().chain(&vnames).any(|m| m == name)))
			.collect();
		let mut data = vnames.clone();
		data.extend(named.iter().flatten().cloned().collect::<BTreeSet<String>>());
		self.methods(&e.methods, (&ty, &owner, &rust), &data, &reserved, &mut body);
		self.ref_classes(&lent);
		// Each variant's class is bound on the enum's once made, after the enum's own.
		for vname in &vnames {
			body.native
				.push(format!("\t{vname}: _typing.TypeAlias = \"_{name}_{vname}\"\n"));
		}
		let _ = write!(
			self.py,
			"{}class {name}:\n{}\t__slots__ = ()\n{}\n\n",
			deprecator(e.deprecated.as_deref()),
			docstring(
				&deprecation(&format!("{rust}\n\n{}", e.docs), e.deprecated.as_deref()),
				"\t"
			),
			body.members().iter().map(|m| format!("\n{m}")).collect::<String>()
		);
		let mut reads = Vec::new();
		let mut writes = Vec::new();
		for (n, ((variant, vname), names)) in e.variants.iter().zip(&vnames).zip(&named).enumerate() {
			let class = format!("_{name}_{vname}");
			let key = abi::payload(&c, &variant.name);
			let tv = self.register(&key, class.clone());
			let fields: Vec<Slot> = (variant.fields.iter().zip(names))
				.map(|(f, name)| Slot {
					name: {
						rust2_c::keys::variant_field(&mut self.locked, &e.shown, &variant.name, &f.name, name);
						name.clone()
					},
					ty: self.py_field(&f.ty),
					docs: f.docs.clone(),
					eq: abi.api.holds_float(&f.ty) || f.ty.holds_block(),
				})
				.collect();
			let _ = write!(
				self.py,
				"{}\n\n{class}.__name__ = \"{vname}\"\n{class}.__qualname__ = \"{name}.{vname}\"\nif not _typing.TYPE_CHECKING:\n\t{name}.{vname} = {class}\n\n\n",
				record_class(
					&class,
					&format!("{name}, _Record"),
					"",
					&fields,
					&self.key_hook(&ty, &c, e.traits, &variant.fields)
				)
			);
			let types: Vec<&Type> = variant.fields.iter().map(|f| &f.ty).collect();
			let (bind, values, write) = self.class_glue(&key, names, &types);
			let value = self.rust.variant(i, n, &values);
			// A value of a variant the library's target lacks is refused as it crosses.
			let read = match abi.cfg(variant.on) {
				None => format!("{bind}\n\t\treturn Ok({value});"),
				Some(cfg) => format!(
					"#[cfg(not({cfg}))]\n\t\treturn py::missing(\"{c}.{}\");\n\t\t#[cfg({cfg})]\n\t\t{{\n\t\t{bind}\n\t\treturn Ok({value});\n\t\t}}",
					variant.name
				),
			};
			reads.push(format!("if py::is(o, {tv}) {{\n\t\t{read}\n\t}}"));
			writes.push(write);
		}
		let read = format!(
			"{}\n\tpy::check(o, {t})?;\n\trt::fail(\"python\", \"a variant is of no class of its enum\")",
			reads.join("\n\t")
		);
		let write = format!("match v {{{}\n\t}}", self.rust.arms(i, |n| writes[n].clone()));
		let (parsed, path) = (self.rust.parsed(&ty), self.rust.rust(&ty));
		self.convert(&c, e.on, self.keeps(&ty), (&parsed, &read), (&path, &write));
	}

	fn object(&mut self, i: usize) {
		let abi = self.abi;
		let object = &abi.api.objects[i];
		self.on = object.on;
		let c = abi.object(i);
		let name = self.class(&c);
		let rust = abi.api.rust(&object.path, &object.args);
		self.register(&c, name.clone());
		let ty = Type::Object(i);
		let mut body = Body {
			python: vec!["\t__slots__ = ()\n\t_rust2_handle = True\n".to_string()],
			..Body::default()
		};
		self.traits(&ty, &c, object.traits, &mut body);
		let owner = Ty::Handle {
			name: c.clone(),
			constant: false,
		};
		self.methods(&object.methods, (&ty, &owner, &rust), &[], &[], &mut body);
		self.ref_classes(&Lent::Object(i));
		let text = format!(
			"{rust}\n\n{}\n\nIts handle is freed once its last reference goes. A call after one that moved its value out raises.",
			object.docs
		);
		let _ = write!(
			self.py,
			"{}class {name}(_n.Object):\n{}{}\n\n",
			deprecator(object.deprecated.as_deref()),
			docstring(&deprecation(text.trim(), object.deprecated.as_deref()), "\t"),
			body.members().join("\n")
		);
	}

	fn callback(&mut self, i: usize) {
		let abi = self.abi;
		let callback = &abi.api.callbacks[i];
		self.on = callback.on;
		let c = abi.callback(i);
		let name = self.class(&c);
		let rust = callback.path.join("::");
		self.register(&c, name.clone());
		let mut body = Vec::new();
		let mut bodies = Vec::new();
		// One scope, kept apart as [`abi::named`] keeps it: beside Rust's `from_`, `from`, a
		// keyword in Python, takes `from__`, in either order.
		let rust_names: Vec<&str> = callback.methods.iter().map(|method| method.name()).collect();
		let spelled = rust_names.iter().map(|name| member(&abi::snake(name), &[])).collect();
		let named = abi::named(
			&rust_names,
			spelled,
			|rust, name| name == rust,
			|_, name| TAKEN.contains(&name),
			abi::underscored,
		);
		for (method, member) in callback.methods.iter().zip(named) {
			rust2_c::keys::function(&mut self.locked, method, &member);
			let params: Vec<String> = std::iter::once("self".to_string())
				.chain(
					param_names(&method.params)
						.into_iter()
						.zip(&method.params)
						.map(|(name, p)| format!("{name}: {}", self.py_lent(&p.ty))),
				)
				.collect();
			// Type checkers flag a call of a deprecated method of an implementation too.
			let deprecated = match deprecator(method.deprecated.as_deref()) {
				d if d.is_empty() => d,
				d => format!("\t{d}"),
			};
			let thrown = method.err.as_ref().map(|err| self.thrown(err));
			body.push(format!(
				"{deprecated}\t@_abc.abstractmethod\n\tdef {member}({}) -> {}:\n{}\t\t...\n",
				params.join(", "),
				self.py_param(&method.ok),
				docstring(
					&deprecation(
						&self.function_docs(method, doc::sections(&method.docs).body, thrown.as_deref()),
						method.deprecated.as_deref(),
					),
					"\t\t"
				)
			));
			let key = self.key(&member);
			let of = Upcall {
				what: &format!("{rust}::{}", method.name()),
				lent: method.params.iter().map(|p| &p.ty).collect(),
				ret: &method.ok,
				exception: None,
			};
			bodies.push(self.upcall(of, |args| format!("py::call_method(self.0.get(), {key}, [{args}])")));
		}
		self.distinct(&rust, &[], body.iter());
		let text = format!(
			"{rust}: implemented in Python. Rust calls its methods from any thread, and once it\ndrops the implementation, calls its `close()` if it has one.\n\n{}",
			callback.docs
		);
		let _ = write!(
			self.py,
			"{}class {name}(_abc.ABC):\n{}\t__slots__ = ()\n\n{}\n\n",
			deprecator(callback.deprecated.as_deref()),
			docstring(&deprecation(text.trim(), callback.deprecated.as_deref()), "\t"),
			body.join("\n")
		);
		let gate = self.gate(callback.on);
		let implement = self.rust.implement(i, &format!("Py_{c}"), |n| bodies[n].clone());
		let _ = write!(self.glue, "{gate}struct Py_{c}(py::Given);\n\n{gate}{implement}\n");
	}

	/// The Python annotation of a value Rust lends a callback or closure: its bytes copied, and
	/// a borrowed object its borrow.
	fn py_lent(&self, ty: &Type) -> String {
		if let Some((lent, m)) = self.lent_object(ty) {
			return self.ref_class(&lent, m).expect("each lent borrow has a class").clone();
		}
		match ty.base() {
			Type::Slice | Type::Vec | Type::Bytes => "_bytes".to_string(),
			Type::Option(inner) if matches!(inner.base(), Type::Slice | Type::Vec | Type::Bytes) => {
				"_bytes | None".to_string()
			}
			_ => self.py_ty(ty),
		}
	}

	/// `text`, a function's docs without its sections, then its `# Errors` as `thrown`, what it
	/// raises, and its `# Panics` as when it aborts.
	fn function_docs(&mut self, function: &Function, text: String, thrown: Option<&str>) -> String {
		let sections = doc::sections(&function.docs);
		let mut text = text.trim().to_string();
		let section = |title: &str, body: &str| {
			let body: String = body
				.lines()
				.map(|l| format!("\n    {l}").trim_end().to_string())
				.collect();
			format!("\n\n{title}:{body}")
		};
		match (&sections.errors, &function.err) {
			(Some(errors), Some(_)) => {
				let thrown = thrown.expect("an error has its exception");
				text.push_str(&section("Raises", &format!("{thrown}: {errors}")));
			}
			(Some(errors), None) => text.push_str(&section("Errors", errors)),
			(None, _) => {}
		}
		if let Some(panics) = &sections.panics {
			text.push_str(&section("Aborts", panics));
		}
		text.trim().to_string()
	}

	/// The Sphinx role and target a link names for `target`, if Python has it.
	fn link(&self, target: doc::Target<'_>) -> Option<(&'static str, String)> {
		let abi = self.abi;
		let owner = |owner: doc::Owner| self.class(&abi.owner_c_name(owner));
		Some(match target {
			doc::Target::Record(i) => ("class", owner(doc::Owner::Record(i))),
			doc::Target::Enum(i) => ("class", owner(doc::Owner::Enum(i))),
			doc::Target::Object(i) => ("class", owner(doc::Owner::Object(i))),
			doc::Target::Callback(i) => ("class", owner(doc::Owner::Callback(i))),
			doc::Target::Variant(i, v) => {
				let e = &abi.api.enums[i];
				match e.plain() {
					true => (
						"attr",
						format!("{}.{}", owner(doc::Owner::Enum(i)), values(e).swap_remove(v)),
					),
					// As its class is named, apart from its siblings'.
					false => (
						"class",
						format!(
							"{}.{}",
							owner(doc::Owner::Enum(i)),
							variant_classes(&e.variants.iter().map(|v| v.name.as_str()).collect::<Vec<_>>())
								.swap_remove(v)
						),
					),
				}
			}
			// As the record named it, apart from its traits' members.
			doc::Target::Field(i, n) => {
				let record = &abi.api.records[i];
				let key = rust2_c::keys::field_key(&record.shown, &record.fields[n].name);
				(
					"attr",
					format!("{}.{}", owner(doc::Owner::Record(i)), self.locked.get(&key)?),
				)
			}
			doc::Target::Constant(c) => (
				"data",
				self.locked.get(&format!("const {}", c.path.join("::")))?.clone(),
			),
			doc::Target::Function(of, f) => {
				let member = self.locked.get(&rust2_c::keys::function_key(f))?;
				let role = match f.access {
					Access::Field { .. } | Access::Const => "attr",
					_ => "meth",
				};
				match of {
					Some(of) => (role, format!("{}.{member}", owner(of))),
					None => ("func", member.clone()),
				}
			}
		})
	}

	/// The registry's index of the exception class an error of type `e` raises.
	fn exception(&mut self, e: &Type) -> String {
		// Upper case, as the runtime's `OPTION`, `OK`, and `ERR` are: no C name or `exc_` key of
		// an export's own is.
		if *e == Type::Unit {
			return self.register("UNIT_EXCEPTION", "_std.UnitException".to_string());
		}
		let name = self.thrown(e);
		self.t(&format!("exc_{name}"))
	}

	/// The name of the exception class an error of type `e` raises, made once per type: a
	/// `()`'s is the runtime's, which every export shares.
	fn thrown(&mut self, e: &Type) -> String {
		self.thrown_as(e, self.py_ty(e), rust2_c::keys::exception)
	}

	/// [`Gen::thrown`] of an error Python holds as a `py`, which `key` locks.
	fn thrown_as(
		&mut self,
		e: &Type,
		py: String,
		key: fn(&mut BTreeMap<String, String>, &abi::Abi<'_>, &Type, &str, &str),
	) -> String {
		if *e == Type::Unit {
			return "rust2_std.UnitException".to_string();
		}
		// Named for Rust's type, as Python's `str` reads as no type of its own.
		let name = match e {
			Type::Str | Type::String => "StringException".to_string(),
			_ => format!("{}Exception", pascal_type(&py)),
		};
		let thrown = match self.thrown.get(&name) {
			Some(thrown) => thrown.clone(),
			None => {
				let thrown = self.claim(&name, format!("the exception of `{py}`"));
				self.thrown.insert(name, thrown.clone());
				self.exceptions.insert(thrown.clone(), (e.clone(), py.clone()));
				self.register(&format!("exc_{thrown}"), thrown.clone());
				thrown
			}
		};
		key(&mut self.locked, self.abi, e, &py, &thrown);
		thrown
	}

	/// A native function `bare`, which the generated Python calls by position with an argument
	/// for each of `names`, running `steps`, whose failed check names `host`.
	fn native(&mut self, bare: &str, host: &str, names: &[String], steps: &Steps) {
		let entry = self.entry(
			bare,
			host,
			names,
			"std::ptr::null_mut(), a, n, std::ptr::null_mut()",
			steps,
		);
		let _ = write!(
			self.glue,
			"unsafe extern \"C\" fn f_{bare}(_: *mut PyObject, a: *mut *mut PyObject, n: Py_ssize_t) -> *mut PyObject {{\n\t{entry}\n}}\n\n"
		);
		self.table.push(format!("py::method(c\"{bare}\", f_{bare})"));
	}

	/// A native function `bare` that Python calls as `d` describes, with no Python
	/// frame between, running `steps` like a [`Gen::native`]'s, with its `self`, if it has one,
	/// as `a.this`.
	fn direct(&mut self, bare: &str, d: Native<'_>, steps: &Steps) {
		let member = d.member;
		let method = d.place == Place::Member;
		let host = match d.owners.first() {
			Some((_, name)) => format!("{name}.{member}"),
			None => member.to_string(),
		};
		if d.property {
			let passed = "this, std::ptr::null(), 0, std::ptr::null_mut()";
			let entry = self.entry(bare, &host, &[], passed, steps);
			let _ = write!(
				self.glue,
				"unsafe extern \"C\" fn f_{bare}(this: *mut PyObject, _: *mut std::ffi::c_void) -> *mut PyObject {{\n\t{entry}\n}}\n\n"
			);
			let doc = match d.docs.trim() {
				"" => "None".to_string(),
				docs => format!("Some({})", c_str(docs)),
			};
			self.members.extend(
				(d.owners.iter())
					.map(|(t, _)| format!("py::Member::Get({t}, py::property(c\"{member}\", {doc}, f_{bare}))")),
			);
			return;
		}
		let passed = match method {
			true => "this, a, n, kw",
			false => "std::ptr::null_mut(), a, n, kw",
		};
		let entry = self.entry(bare, &host, d.params, passed, steps);
		let _ = write!(
			self.glue,
			"unsafe extern \"C\" fn f_{bare}(this: *mut PyObject, a: *const *mut PyObject, n: Py_ssize_t, kw: *mut PyObject) -> *mut PyObject {{\n\t{entry}\n}}\n\n"
		);
		// The signature `inspect.signature` reads, before the docstring.
		let params: Vec<&str> = method
			.then_some("$self")
			.into_iter()
			.chain(d.params.iter().map(String::as_str))
			.collect();
		let doc = c_str(&format!("{member}({})\n--\n\n{}", params.join(", "), d.docs.trim()));
		let def = format!("py::function(c\"{member}\", {doc}, f_{bare})");
		let kind = match d.place {
			Place::Member => "Method",
			Place::Static => "Static",
			Place::Top => return self.table.push(def),
		};
		(self.members).extend((d.owners.iter()).map(|(t, _)| format!("py::Member::{kind}({t}, {def})")));
	}

	/// The Python name `function` spells in `place` of `owner` (with its IR type) if it has
	/// one, before it keeps apart from another's: the Rust name it spells, and its own, with
	/// `_` appended until none of `reserved`. A constant's is in upper case, which can join
	/// two Rust names, as icu_properties' `SentenceBreak::Sp` and its alias `SP`.
	fn spelled(
		&self,
		function: &Function,
		owner: Option<(&Ty, &Type)>,
		place: Place,
		reserved: &[&str],
	) -> (String, String) {
		let abi = self.abi;
		let export = abi.export(function, owner.map(|(owner, _)| owner));
		let own = match owner {
			Some((Ty::Struct(o) | Ty::Enum(o) | Ty::Handle { name: o, .. }, _)) => {
				export.named.strip_prefix(o.as_str()).and_then(|r| r.strip_prefix('_'))
			}
			_ => None,
		};
		// Named as Rust's path is, whatever C's clashes rename.
		let rust = own.unwrap_or_else(|| self.bare(&export.named)).to_string();
		let member = member(&abi::snake(&rust), reserved);
		let constant = function.access == Access::Const && function.params.is_empty() && place != Place::Member;
		let member = match (place, constant) {
			(Place::Top, true) => member.to_uppercase(),
			(Place::Static, true) => self::member(&member.to_uppercase(), reserved),
			_ => member,
		};
		(rust, member)
	}

	/// `function`'s Python form `member`, of `owner` (with its IR type) if it has one, with
	/// its native function and glue, and the class of its type's borrows that has it too, if
	/// any: `&T`'s or `&mut T`'s. With `loan`, the form of a record's or enum's method on a
	/// borrow of it alone, if it has one.
	fn function(
		&mut self,
		function: &Function,
		owner: Option<(&Ty, &Type)>,
		place: Place,
		member: &str,
		loan: bool,
	) -> Option<(Form, Option<Mutability>)> {
		let on = std::mem::replace(&mut self.on, function.on);
		let form = self.function_on(function, owner, place, member, loan);
		self.on = on;
		form
	}

	fn function_on(
		&mut self,
		function: &Function,
		owned: Option<(&Ty, &Type)>,
		place: Place,
		member: &str,
		loan: bool,
	) -> Option<(Form, Option<Mutability>)> {
		let abi = self.abi;
		let (owner, owner_ty) = (owned.map(|(owner, _)| owner), owned.map(|(_, ty)| ty));
		let value = owner_ty.filter(|ty| !matches!(ty, Type::Object(_)));
		let twin = abi.twin(function, owner);
		// The checked call: with a value's method, on a borrow of it for `loan`, and else on the
		// value, which can lend nothing.
		let twin = match (value, twin) {
			(_, None) if loan => return None,
			(_, None) => None,
			(None, Some(_)) if loan => return None,
			(Some(_), Some(twin)) if loan => match &twin.receiver {
				Some(lent) if self.ref_class(lent, mutability(function.receiver)).is_some() => Some(twin),
				_ => return None,
			},
			(Some(_), Some(twin)) if twin.receiver.is_some() => {
				if Self::lends_receiver(function, &twin) {
					return None;
				}
				abi.native_receiver(function, owner.expect("a value's method"), &twin)
			}
			(_, twin) => twin,
		};
		let borrowed = twin.as_ref().and_then(|twin| {
			let m = mutability(function.receiver);
			self.ref_class(twin.receiver.as_ref()?, m).map(|_| m)
		});
		let class = abi.call_class(function, owner_ty, twin.as_ref());
		let plain;
		let (export, lent_self, lent_params) = match &twin {
			Some(twin) => (&twin.export, twin.receiver.clone(), twin.params.clone()),
			None => {
				plain = abi.export(function, owner);
				(&plain, None, Vec::new())
			}
		};
		let future = export.future.is_some();
		let c_name = export.call.name.clone();
		let bare = self.bare(&c_name).to_string();
		let owner_c = match owner {
			Some(Ty::Struct(n) | Ty::Enum(n) | Ty::Handle { name: n, .. }) => Some(n.clone()),
			_ => None,
		};
		// The classes it is a member of: its type's, and that of its type's borrows.
		let mut owners: Vec<(String, String)> = Vec::new();
		if let Some(c) = &owner_c {
			if !loan {
				owners.push((self.t(c), self.class(c)));
			}
			if let (Some(m), Some(lent)) = (borrowed, &lent_self) {
				let class = self.ref_class(lent, m).expect("just found").clone();
				let prefix = match m {
					Mutability::Not => "ref",
					Mutability::Mut => "ref_mut",
				};
				owners.push((self.t(&format!("{prefix}_{}", self.ref_stem(lent))), class));
			}
		}
		let constant = function.access == Access::Const && function.params.is_empty() && place != Place::Member;
		let member = match (place, constant) {
			(Place::Top, true) => self.claim(member, format!("const `{}`", function.path.join("::"))),
			(Place::Top, false) => self.claim(member, format!("fn `{}`", function.path.join("::"))),
			_ => member.to_string(),
		};

		rust2_c::keys::function(&mut self.locked, function, &member);
		// Its Python name, which a failed check's error names the call by.
		let host = match owners.first() {
			Some((_, class)) => format!("{class}.{member}"),
			None => member.clone(),
		};
		// The glue: each argument parsed, the call, and its value lowered.
		let mut stmts = Vec::new();
		let mut values = Vec::new();
		let mut py_params = Vec::new();
		let mut py_args = Vec::new();
		// Its native function's parameters, declared for type checkers by position, so no
		// Rust name clashes with the receiver's.
		let mut native_params = Vec::new();
		let mut n = 0;
		let mut c_params = export.call.params.iter();
		let receiver = function.receiver.filter(|_| owner.is_some());
		let mut changed: Option<(String, String)> = None;
		// A future owns what it was passed, which its function borrows.
		let own = match function.future && (!function.eager || function.holds) {
			true => Hold::Owned,
			false => Hold::Lent,
		};
		// An `async def` stays Python's, as callers may need a coroutine.
		let direct = !constant && (!future || function.eager);
		// Its `self` comes apart from what Python passes a function of the glue's own.
		let skip = usize::from(direct && place == Place::Member);
		let arg = |n: usize| match n.checked_sub(skip) {
			Some(n) => format!("a.at({n})"),
			None => "a.this".to_string(),
		};
		let lenders = (twin.as_ref()).map_or_else(Vec::new, |twin| Self::lenders(function, twin, arg));
		if let Some(receiver) = receiver {
			c_params.next().expect("a method has its receiver");
			let ty = owner_ty.expect("a method has its type").clone();
			py_params.push("self".to_string());
			py_args.push("self".to_string());
			native_params.push(format!(
				"p0: {}",
				match &lent_self {
					Some(lent) => self.borrow_ty(lent, mutability(function.receiver)),
					None => self.py_ty(&ty),
				}
			));
			match &lent_self {
				Some(lent) => {
					let borrow = self.borrow(lent, mutability(function.receiver), &arg(0));
					stmts.push(format!("let this = {borrow};"));
				}
				None => {
					stmts.push(format!("let this = {}?;", self.lift(&ty, &arg(0), own)));
					// A value is immutable in Python, so its `&mut self` method returns it as the call
					// left it, first.
					if receiver == Receiver::Mut && !matches!(ty, Type::Object(_)) {
						changed = Some((self.py_ty(&ty), self.lower(&ty, "w_self")));
					}
				}
			}
			values.push("this".to_string());
			n += 1;
		}
		// Each parameter Rust writes back, by its index and its argument's, and what it holds.
		let mut written: Vec<(usize, usize, Type)> = Vec::new();
		for (k, (param, name)) in function.params.iter().zip(param_names(&function.params)).enumerate() {
			let (_, c) = c_params.next().expect("each parameter has its C one");
			if let (Type::Ref(m, inner), Some(Some(lent))) = (&param.ty, lent_params.get(k)) {
				let o = arg(n);
				let (annotation, read) = match c {
					Ty::View(_) => self.view(lent, inner, &o),
					_ => (self.borrow_ty(lent, *m), self.borrow(lent, *m, &o)),
				};
				stmts.push(format!("let p{k} = {read};"));
				values.push(format!("p{k}"));
				py_params.push(format!("{name}: {annotation}"));
				native_params.push(format!("p{}: {annotation}", native_params.len()));
				py_args.push(name);
				n += 1;
				continue;
			}
			let annotation = match &param.ty {
				_ if c == &Ty::StaticStr => "StaticStr".to_string(),
				_ if c == &Ty::StaticBytes => "StaticBytes".to_string(),
				Type::Ref(_, inner) if param.ty.written() => format!("Mut[{}]", self.py_ty(inner)),
				ty => self.py_param(ty),
			};
			py_params.push(format!("{name}: {annotation}"));
			native_params.push(format!("p{}: {annotation}", native_params.len()));
			py_args.push(name.clone());
			values.push(format!("p{k}"));
			match (&param.ty, c) {
				(_, Ty::StaticStr) => stmts.push(format!("let p{k} = py::static_str({})?;", arg(n))),
				(_, Ty::StaticBytes) => stmts.push(format!("let p{k} = py::static_bytes({})?;", arg(n))),
				(Type::Ref(_, inner), _) if param.ty.written() => {
					let mut_type = self.register("MUT", "Mut".into());
					stmts.push(format!(
						"let h{k} = py::mut_value({}, {mut_type})?;\n\t\tlet p{k} = {}?;",
						arg(n),
						self.lift(inner, &format!("h{k}.ptr()"), Hold::Nested)
					));
					written.push((k, n, (**inner).clone()));
				}
				(Type::Closure(closure), Ty::Fn(..)) => {
					c_params.next().expect("a closure has its data");
					let read = match closure.kept {
						true => {
							c_params.next().expect("a kept closure has its free");
							"kept"
						}
						false => "closure",
					};
					let closure = self.closure(closure, &host);
					stmts.push(format!(
						"let p{k} = {{\n\t\tlet f = py::{read}({})?;\n\t\t{closure}\n\t\t}};",
						arg(n)
					));
				}
				_ => stmts.push(format!("let p{k} = {}?;", self.lift(&param.ty, &arg(n), own))),
			}
			n += 1;
		}

		let err = function.err.as_ref().map(strip_refs);
		// An error that is a borrow is held as one, by an exception of its own.
		let lent_err = err.as_ref().and_then(|_| lenders.last().and_then(Option::as_ref));
		let thrown = match (lent_err, &function.err) {
			(Some((back, _)), Some(ty)) => Some(self.thrown_as(ty, self.back_ty(back), rust2_c::keys::lent_exception)),
			_ => err.as_ref().map(|err| self.thrown(err)),
		};
		let exception = match &err {
			Some(Type::Unit) => err.as_ref().map(|e| self.exception(e)),
			_ => thrown.as_ref().map(|name| self.t(&format!("exc_{name}"))),
		};
		let made = self.rust.call(Call {
			function,
			owner: owned.map(|(owner, ty)| (owner, ty.clone())),
			twin,
			holder: abi::holder(function, &host),
		});
		let handles = made.handles;
		let lower = if future {
			self.outcome(function, exception.as_deref(), None, &[], false)
		} else {
			// What the call left of each argument Rust writes back, before what it returned.
			let mut left = String::new();
			if changed.is_some() || !written.is_empty() {
				let names: String = (changed.iter().map(|_| "w_self, ".to_string()))
					.chain(written.iter().map(|(k, ..)| format!("w{k}, ")))
					.collect();
				left.push_str(&format!("let (r, {names}) = r;\n\t\t"));
			}
			for (k, n, ty) in &written {
				let value = self.lower(ty, &format!("w{k}"));
				left.push_str(&format!("py::set_mut({}, {value})?;\n\t\t", arg(*n)));
			}
			let first = changed.as_ref().map(|(_, value)| value.as_str());
			let value = self.outcome(function, exception.as_deref(), first, &lenders, handles);
			let value = if function.lends_mut {
				let maker = self.register("LOAN", "_loan".into());
				format!("py::loan({value}?, {maker})")
			} else {
				value
			};
			match left.is_empty() {
				true => value,
				false => format!("{{ {left}{value} }}"),
			}
		};
		// The Python.
		let mut text = doc::sections(&function.docs).body;
		if changed.is_some() {
			text.push_str(
				"\n\nRust changes a copy of this value, which it returns first, as the call left it: this one never changes.",
			);
		}
		for (param, name) in function.params.iter().zip(param_names(&function.params)) {
			if let Type::Closure(closure_) = &param.ty {
				let lent = &closure_.params;
				match closure_.kept {
					true => text.push_str(&format!(
						"\n\nRust keeps `{name}` past the call, and calls it from any thread, one call at a time, until it lets go of it."
					)),
					false => text.push_str(&format!(
						"\n\nRust calls `{name}` only during the call, from any thread."
					)),
				}
				if lent.iter().any(|p| matches!(p.base(), Type::Object(_))) {
					text.push_str(&format!(
						"\nAn object it lends lives only for that call of `{name}`: keep none past it."
					));
				}
				if let Some(err) = &closure_.err {
					let name = self.thrown(err);
					text.push_str(&format!(
						"\nTo fail, it raises `{name}`, whose error Rust takes; any other exception aborts."
					));
				}
			}
			if let Type::ValueFuture(output) = &param.ty
				&& let Some(err) = &output.err
			{
				let thrown = self.thrown(err);
				text.push_str(&format!(
					"\n\nTo fail, `{name}` raises `{thrown}`, whose error Rust takes; any other exception aborts."
				));
			}
			if param.ty == Type::Ref(Mutability::Mut, Box::new(Type::Reader)) {
				text.push_str(&format!(
					"\n\nRust reads and seeks `{name}` only during the call, from any thread, one call at a time: an `OSError` either raises fails Rust's read or seek with its message."
				));
			}
		}
		let text = deprecation(
			&self.function_docs(function, text, thrown.as_deref()),
			function.deprecated.as_deref(),
		);
		// A call of a deprecated function warns, as Python's own deprecations do.
		if let Some(note) = &function.deprecated {
			let what = format!("{host}() is deprecated");
			let warning = match note.is_empty() {
				true => what,
				false => format!("{what}: {note}"),
			};
			// The caller's frame is the first, or the second past the Python that calls the
			// glue: an `async def`'s, or a constant's getter.
			let level = match direct {
				true => 1,
				false => 2,
			};
			stmts.insert(0, format!("py::deprecated({}, {level})?;", c_str(&warning)));
		}
		let steps = Steps {
			parse: stmts,
			values,
			class,
			body: made,
			lower,
			// A payload's value may itself be a `_Future`, which the wrapper could not tell from
			// a call that pends, so such a call always returns its future, unpolled.
			future: future.then_some(function.eager || function.ok == Type::Payload),
		};
		let property = matches!(function.access, Access::Field { set: false, .. }) && place == Place::Member;
		match direct {
			true => {
				let names = param_names(&function.params);
				let d = Native {
					member: &member,
					place,
					property,
					owners: &owners,
					params: &names,
					docs: &text,
				};
				self.direct(&bare, d, &steps);
			}
			false => {
				let names: Vec<String> = (receiver.map(|_| "self".to_string()).into_iter())
					.chain(param_names(&function.params))
					.collect();
				self.native(&bare, &host, &names, &steps);
			}
		}
		let native = format!("_n.{bare}({})", py_args.join(", "));
		let mut slots: Vec<String> = match &function.ok {
			Type::Tuple(elements) => elements.iter().collect(),
			ok => vec![ok],
		}
		.into_iter()
		.enumerate()
		.map(|(k, ty)| match lenders.get(k) {
			Some(Some((back, _))) => self.back_ty(back),
			_ => self.py_ty(ty),
		})
		.collect();
		let mut ret = match (&changed, &function.ok) {
			(Some((this, _)), Type::Unit) => this.clone(),
			(this, ok) if this.is_some() || matches!(ok, Type::Tuple(_)) => {
				slots.splice(..0, this.iter().map(|(this, _)| this.clone()));
				format!("_tuple[{}]", slots.join(", "))
			}
			_ => slots.swap_remove(0),
		};
		if function.lends_mut {
			ret = format!("Loan[{ret}]");
		}
		let docs = docstring(text.trim(), "\t");
		let params = py_params.join(", ");
		// The glue's own is only declared, for type checkers.
		let code = match (future, function.eager) {
			(true, false) if function.ok == Type::Payload => {
				if !native_params.is_empty() {
					native_params.push("/".to_string());
				}
				self.natives.push(format!(
					"@_staticmethod\ndef {bare}({}) -> _Future[{ret}]: ...\n",
					native_params.join(", ")
				));
				format!("async def {member}({params}) -> {ret}:\n{docs}\treturn await {native}")
			}
			(true, false) => {
				if !native_params.is_empty() {
					native_params.push("/".to_string());
				}
				self.natives.push(format!(
					"@_staticmethod\ndef {bare}({}) -> {ret} | _Future[{ret}]: ...\n",
					native_params.join(", ")
				));
				format!(
					"async def {member}({params}) -> {ret}:\n{docs}\tr = {native}\n\treturn (await r) if _isinstance(r, _Future) else r"
				)
			}
			(true, true) => format!("def {member}({params}) -> _typing.Awaitable[{ret}]:\n{docs}\t..."),
			(false, _) => format!("def {member}({params}) -> {ret}:\n{docs}\t..."),
		};
		let code = format!("{}{code}", deprecator(function.deprecated.as_deref()));
		let code = match (function.access, place) {
			(Access::Const, Place::Top) if constant => {
				let name = member.clone();
				self.consts.push(Const {
					name,
					bare,
					ty: ret,
					docs: text,
				});
				return None;
			}
			(Access::Const, Place::Static) if constant => {
				let name = member.clone();
				self.natives
					.push(format!("@_staticmethod\ndef {bare}() -> {ret}: ...\n"));
				// An `Enum` makes a member of any other value, to a type checker as at run time.
				let value = match owner_ty {
					Some(Type::Enum(i)) if abi.api.enums[*i].plain() => format!("_enum.nonmember(_n.{bare}())"),
					_ => format!("_n.{bare}()"),
				};
				return Some((
					Form::Native(
						format!("{name} = {value}\n{}", docstring(text.trim(), "")),
						Some(format!("{name} = _Const(_n.{bare})\n")),
					),
					None,
				));
			}
			_ if property => format!("@_property\n{code}"),
			(_, Place::Static) => format!("@_staticmethod\n{code}"),
			_ => code,
		};
		let form = match (direct, place) {
			(true, Place::Top) => Form::Native(code, Some(format!("{member} = _n.{member}\n"))),
			(true, _) => Form::Native(code, None),
			(false, _) => Form::Python(code),
		};
		Some((form, borrowed))
	}
}

/// An object's async iteration over its stream's method `next`, yielding `item`s.
/// Deprecated as `next` is, by `deprecated`'s note.
fn stream(next: &str, item: &str, deprecated: Option<&str>) -> [String; 2] {
	let aiter = "def __aiter__(self) -> _typing.Self:\n\t\"\"\"This stream, which `async for` iterates through `__anext__`.\"\"\"\n\treturn self";
	let anext = format!(
		"async def __anext__(self) -> {item}:\n\t\"\"\"The next item, awaiting `{next}` once: `StopAsyncIteration` at `None`, and its error raised.\n\n\t\
		It reads nothing ahead, so a loop left early leaves the next item to the next call, and\n\t\
		cancelling the awaiting task drops `{next}`'s future, as dropping it in Rust would: it loses\n\t\
		an item only where that future does when dropped, as one that is not cancel-safe does.\"\"\"\n\t\
		item = await self.{next}()\n\tif item is None:\n\t\traise _StopAsyncIteration\n\treturn item"
	);
	[aiter.to_string(), format!("{}{anext}", deprecator(deprecated))]
}

/// The glue's name for a socket address family.
/// The runtime's name for the converters of a socket or IP address of `family`, before
/// `_in` or `_out`.
fn addr_fn(ty: &Type, family: Family) -> &'static str {
	match (ty, family) {
		(Type::SocketAddr(_), Family::Any) => "addr",
		(Type::SocketAddr(_), Family::V4) => "addr_v4",
		(Type::SocketAddr(_), Family::V6) => "addr_v6",
		(_, Family::Any) => "ip",
		(_, Family::V4) => "ipv4",
		(_, Family::V6) => "ipv6",
	}
}

fn signed(int: Int) -> bool {
	matches!(int, Int::I8 | Int::I16 | Int::I32 | Int::I64 | Int::Isize)
}

/// `ty` without its `Box`es.
fn strip_box(ty: &Type) -> Type {
	match ty {
		Type::Box(inner) => strip_box(inner),
		ty => ty.clone(),
	}
}

/// A Python annotation as the start of a class name: `list[str] | None` is `ListStrNone`.
fn pascal_type(py: &str) -> String {
	py.split(|c: char| !c.is_ascii_alphanumeric())
		.map(|word| {
			let mut chars = word.chars();
			match chars.next() {
				Some(first) => first.to_uppercase().chain(chars).collect(),
				None => String::new(),
			}
		})
		.collect()
}

/// Python's hard keywords, and the builtin constants.
const KEYWORDS: &[&str] = &[
	"False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
	"elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
	"not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// A name with `_` appended if Python reads it as a keyword.
fn kw(name: &str) -> String {
	match KEYWORDS.contains(&name) {
		true => format!("{name}_"),
		false => name.to_string(),
	}
}

/// A member's Python name: its snake-case name, with `_` appended if a keyword, and until
/// it is none of `reserved`, such as one Python gives every such class, nor of [`TAKEN`]:
/// a member named as a runtime alias, such as `_int`, would be what a later annotation
/// `-> _int` names in the class body.
fn member(snake: &str, reserved: &[&str]) -> String {
	// A positional field's accessor, `0_get`, is `_0_get`, as its field is `_0`.
	let digit = snake
		.starts_with(|c: char| c.is_ascii_digit())
		.then(|| format!("_{snake}"));
	// A keyword's `_` first, so a reservation is checked against the name the class emits.
	let snake = kw(digit.as_deref().unwrap_or(snake));
	let taken = |name: &str| reserved.contains(&name) || TAKEN.contains(&name);
	if !taken(&snake) {
		return snake;
	}
	let mut name = format!("{snake}_");
	while taken(&name) {
		name.push('_');
	}
	name
}

/// Whether a module-level `name` is a `__x__` name Python defines, such as `__all__`, which
/// one ending in `___` is not.
fn dunder(name: &str) -> bool {
	name.len() > 4 && name.starts_with("__") && name.ends_with("__") && !name.ends_with("___")
}

/// The class names of variants `names`, as Python spells them, `FooBar` for Rust's `FooBar`
/// and `Foo_Bar` alike, kept apart as [`abi::named`] keeps a scope's.
fn variant_classes(names: &[&str]) -> Vec<String> {
	let spelled = names.iter().map(|name| kw(&pascal(name))).collect();
	abi::named(
		names,
		spelled,
		|rust, name| name == rust,
		|_, _| false,
		abi::underscored,
	)
}

/// The Python names of the plain enum `e`'s values, in upper snake case, kept apart as
/// [`abi::named`] keeps a scope's.
fn values(e: &crate::ir::Enum) -> Vec<String> {
	let rust: Vec<&str> = e.variants.iter().map(|v| v.name.as_str()).collect();
	value_names(&rust)
}

/// [`values`] of the variants `rust`, clear of the names an `_enum.Enum`'s body makes no
/// member of: it refuses a `_X_` name, skips a `__X__` one, and the class body mangles a `__X`
/// one private.
fn value_names(rust: &[&str]) -> Vec<String> {
	let spelled = rust.iter().map(|name| abi::snake(name).to_uppercase()).collect();
	// `enum`'s own `_is_sunder` and `_is_dunder`, and the compiler's mangling.
	let between = |name: &str, ends: &str| {
		let inner = name.strip_prefix(ends).and_then(|name| name.strip_suffix(ends));
		inner.is_some_and(|inner| !inner.is_empty() && !inner.starts_with('_') && !inner.ends_with('_'))
	};
	let private = |name: &str| name.starts_with("__") && !name.ends_with("__");
	let unmember = |name: &str| between(name, "_") || between(name, "__") || private(name);
	abi::named(
		rust,
		spelled,
		|rust, name| pascal(&name.to_lowercase()) == rust,
		|_, name| unmember(name),
		abi::underscored,
	)
}

/// The Python names of `fields`, one scope's, kept apart from each other and from what
/// `taken` holds as [`abi::named`] keeps them.
fn field_names(fields: &[crate::ir::Field], taken: impl Fn(&str) -> bool) -> Vec<String> {
	let rust: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
	let spelled = rust.iter().map(|name| field_name(name)).collect();
	abi::named(
		&rust,
		spelled,
		|rust, name| name == rust,
		|_, name| taken(name),
		abi::underscored,
	)
}

/// A field's Python name: a positional one's is `_0`, `_1`, ...
fn field_name(name: &str) -> String {
	match name.starts_with(|c: char| c.is_ascii_digit()) {
		true => format!("_{name}"),
		false => kw(&abi::snake(name)),
	}
}

/// A parameter's Python name, apart from the runtime's names a body reads: not `_any`, which
/// only `_load` reads, and it has no parameter.
fn param_name(name: &str) -> String {
	let name = kw(&abi::snake(name));
	match (TAKEN.contains(&name.as_str()) && name != "_any") || name == "self" {
		true => format!("{name}_"),
		false => name,
	}
}

/// The Python names of `params`, kept apart as [`abi::named`] keeps a scope's: beside Rust's
/// `_all_`, which keeps its name, `_all`, which the runtime's `_all` renames to `_all_`, takes
/// `_all__`, in either order.
fn param_names(params: &[Param]) -> Vec<String> {
	let rust: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
	let spelled = rust.iter().map(|name| param_name(name)).collect();
	abi::named(
		&rust,
		spelled,
		|rust, name| name == rust,
		|_, _| false,
		abi::underscored,
	)
}

/// The name a member's code declares, for [`Gen::distinct`].
fn member_name(code: &str) -> Option<String> {
	let line = code.lines().find(|l| {
		let l = l.trim_start();
		!l.starts_with('@') && !l.is_empty()
	})?;
	let line = line.trim_start();
	let line = line.strip_prefix("async ").unwrap_or(line);
	if let Some(rest) = line.strip_prefix("def ") {
		return Some(rest.chars().take_while(|c| *c != '(').collect());
	}
	let name: String = line.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
	(!name.is_empty()).then_some(name)
}

/// A C string literal of `text`.
fn c_str(text: &str) -> String {
	format!("c{text:?}")
}

/// `@_deprecated` with `deprecated`'s note, which type checkers read, where it has one.
fn deprecator(deprecated: Option<&str>) -> String {
	match deprecated {
		Some(note) => format!("@_deprecated({})\n", py_str(note)),
		None => String::new(),
	}
}

/// A Python string literal of `text`.
fn py_str(text: &str) -> String {
	let mut out = String::from("\"");
	for c in text.chars() {
		match c {
			'"' | '\\' => {
				out.push('\\');
				out.push(c);
			}
			c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
			c => out.push(c),
		}
	}
	out.push('"');
	out
}

/// A docstring holding `docs`, each line indented by `indent`, or nothing for none.
fn docstring(docs: &str, indent: &str) -> String {
	let docs = docs.trim();
	if docs.is_empty() {
		return String::new();
	}
	let escaped = docs.replace('\\', "\\\\").replace("\"\"\"", "\\\"\\\"\\\"");
	let mut out = format!("{indent}\"\"\"");
	for (n, line) in escaped.lines().enumerate() {
		if n > 0 {
			out.push('\n');
			if !line.is_empty() {
				out.push_str(indent);
			}
		}
		out.push_str(line);
	}
	if escaped.ends_with('"') {
		out.push(' ');
	}
	out.push_str("\"\"\"\n");
	out
}

/// The Rust type of a block's number.
fn number(ty: &Type) -> &'static str {
	match ty {
		Type::Int(int) => int.rust(),
		Type::F32 => "f32",
		Type::F64 => "f64",
		other => unreachable!("{other:?} is no block's number"),
	}
}

/// The key and value of a map's pair.
fn pair_of(pair: &Type) -> (&Type, &Type) {
	match pair {
		Type::Tuple(kv) if kv.len() == 2 => (&kv[0], &kv[1]),
		other => unreachable!("a map's pair is {other:?}"),
	}
}

/// A field of a record's class.
struct Slot {
	/// Its Python name.
	name: String,
	/// Its Python annotation.
	ty: String,
	docs: String,
	/// Whether to compare through _same.
	eq: bool,
}

/// The class `name` of a record, subclassing `bases`, as `@dataclass(slots=True,
/// weakref_slot=True)` would make it but written out, so no `dataclass` runs at import: its
/// `fields` slotted beside a weak reference and in `__match_args__`, an `__init__` taking
/// each, and an `__eq__` comparing each as Rust's `==` does; then its `members`.
/// `_Record`, among `bases`, adds a dataclass's `repr`, `__dataclass_fields__`, and
/// `__replace__`.
fn record_class(name: &str, bases: &str, docs: &str, fields: &[Slot], members: &[String]) -> String {
	let quoted: Vec<String> = fields.iter().map(|f| format!("\"{}\"", f.name)).collect();
	let tuple = |items: &[String]| match items {
		[one] => format!("({one},)"),
		items => format!("({})", items.join(", ")),
	};
	let slots: Vec<String> = quoted.iter().cloned().chain(["\"__weakref__\"".to_string()]).collect();
	let mut out = format!(
		"class {name}({bases}):\n{}\t__slots__ = {}\n\t__match_args__ = {}\n",
		docstring(docs, "\t"),
		tuple(&slots),
		tuple(&quoted),
	);
	for f in fields {
		let _ = write!(out, "\t{}: {}\n{}", f.name, f.ty, docstring(&f.docs, "\t"));
	}
	if !fields.is_empty() {
		let params: Vec<String> = fields.iter().map(|f| format!(", {}: {}", f.name, f.ty)).collect();
		// pyright takes a name with no lower case letter, such as a tuple's `_0`, for a
		// constant, which `__init__` would redefine.
		let sets: Vec<String> = (fields.iter())
			.map(|f| match f.name.chars().any(char::is_lowercase) {
				true => format!("\t\tself.{0} = {0}\n", f.name),
				false => format!(
					"\t\tself.{0} = {0}  # pyright: ignore[reportConstantRedefinition]\n",
					f.name
				),
			})
			.collect();
		let _ = write!(
			out,
			"\n\tdef __init__(self{}) -> None:\n{}",
			params.concat(),
			sets.concat()
		);
	}
	// As a dataclass's, `__eq__` takes only its own class, not a subclass; the `isinstance` is for
	// the type checkers. A dataclass's own `__eq__` compares tuples of its fields before Python 3.13, which take
	// a value as equal to itself, so a NaN would equal itself and a numpy array would raise.
	let eq: Vec<String> = fields
		.iter()
		.map(|f| {
			if f.eq {
				format!("_same(self.{0}, other.{0})", f.name)
			} else {
				format!("self.{0} == other.{0}", f.name)
			}
		})
		.collect();
	let eq = match eq.is_empty() {
		true => "True".to_string(),
		false => eq.join(" and "),
	};
	let _ = write!(
		out,
		"\n\tdef __eq__(self, other: _object) -> _bool:\n\t\tif not _isinstance(other, {name}) or other.__class__ is not self.__class__:\n\t\t\treturn _NotImplemented\n\t\treturn {eq}\n"
	);
	for m in members {
		let _ = write!(out, "\n{m}");
	}
	out
}

#[cfg(test)]
mod test;
