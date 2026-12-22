"""rust2-std's Python types: what every rust2 export's Python module shares, whatever its
prefix, so two exports in one program agree on them. Each export's own CPython extension takes
and returns these types; this package names no export."""

from __future__ import annotations

import array
import enum
import ipaddress
import os
import sys
import asyncio
import datetime
import operator
import re
import typing

if typing.TYPE_CHECKING:
	import dataclasses

__all__ = [
	"ABI",
	"Key",
	"PathKey",
	"BTreeSetKey",
	"BTreeMapKey",
	"SocketAddr",
	"SocketAddrV4",
	"SocketAddrV6",
	"Const",
	"Duration",
	"Err",
	"ForeignReader",
	"Loan",
	"Mut",
	"NonZero",
	"Ok",
	"Option",
	"Record",
	"Result",
	"Scalar",
	"StaticBytes",
	"StaticStr",
	"Str",
	"UnitException",
	"Waker",
	"Ref",
	"RefMut",
	"register_node",
]

ABI = 2
"""The number of rust2-std's ABI these types are, which each export checks as it loads."""

_T = typing.TypeVar("_T")
# Covariant, as each value holding one is never changed: an `Ok[bool]` is an `Ok[int]`.
_T_co = typing.TypeVar("_T_co", covariant=True)
_E_co = typing.TypeVar("_E_co", covariant=True)


class _Node(typing.Protocol):
	"""What a `Waker` holds, which an export's extension makes: `wake` wakes it, and `std_waker`
	gives a new C waker of it in a capsule, which any rust2 export's extension takes."""

	def wake(self) -> None: ...

	def std_waker(self) -> object: ...


_nodes: list[typing.Callable[[typing.Callable[[], object], asyncio.AbstractEventLoop | None], _Node]] = []


def register_node(make: typing.Callable[[typing.Callable[[], object], asyncio.AbstractEventLoop | None], _Node]) -> None:
	"""Called by each rust2 export's module as it loads: how its extension makes a `Waker`'s
	node, which calls `wake` on the loop, or the running one if `None`. The first export's
	serves every `Waker`, as each export takes another's node through its C waker."""
	_nodes.append(make)


class Waker:
	"""Wakes a future's poller: Rust may wake it from any thread, any number of times, and
	each wake calls `wake` on the event loop it was made on, never inside Rust's wake. Wakes
	that land before the loop gets to them call it once. Any rust2 export takes it."""

	# Std ABI, though private: each export's extension reads and sets `_node`, and takes
	# another export's through its `std_waker()` capsule, `rust2_std.waker`.
	__slots__ = ("_node",)

	_node: _Node

	def __init__(self, wake: typing.Callable[[], object], loop: asyncio.AbstractEventLoop | None = None) -> None:
		if not _nodes:
			raise RuntimeError("a Waker wakes through a rust2 export's library, and none is imported")
		self._node = _nodes[0](wake, loop)

	def wake(self) -> None:
		"""Wake it, from any thread, as Rust does: one Rust returned wakes through Rust."""
		self._node.wake()


class Mut(typing.Generic[_T]):
	"""A value a call takes `&mut`, which Rust writes back into `value` once it returns,
	errors included."""

	__slots__ = ("value",)

	def __init__(self, value: _T) -> None:
		self.value = value


class Ref(typing.Generic[_T]):
	"""A shared borrow of a Rust `_T`, which Rust checks on each use: the class each export's
	own borrows of it share, such as its `FooRef` of its `Foo`. A use raises `ValueError` once
	what lent it changed, moved, or ended."""

	__slots__ = ()

	def __init__(self) -> None:
		raise TypeError("Ref values are made by Rust")


class RefMut(Ref[_T], typing.Generic[_T]):
	"""An exclusive borrow of a Rust `_T`, as a `Ref` of it is a shared one."""

	__slots__ = ()


class Loan(typing.Generic[_T]):
	"""A resource-holding Rust borrow, entered explicitly with ``with``."""

	__slots__ = ("_value", "_close", "_entered")
	_value: _T
	_close: typing.Callable[[_T], None]
	_entered: bool

	def __init__(self) -> None:
		raise TypeError("Loan values are made by Rust")

	@staticmethod
	def _from_native(value: _T, close: typing.Callable[[_T], None]) -> Loan[_T]:
		loan = typing.cast(Loan[_T], object.__new__(Loan))
		loan._value = value
		loan._close = close
		loan._entered = False
		return loan

	def __enter__(self) -> _T:
		if self._entered:
			raise ValueError("a loan can only be entered once")
		self._entered = True
		return self._value

	def __exit__(self, typ: object, value: object, traceback: object) -> None:
		if not self._entered:
			raise ValueError("a loan must be entered before it is exited")
		self._close(self._value)


class ForeignReader(typing.Protocol):
	"""A reader Rust reads and seeks during the call it is lent to, from any thread, one
	call at a time, as a binary file is, such as `open(path, "rb")` or `io.BytesIO`.
	`readinto` fills a `memoryview` of Rust's own buffer, released once it returns, and
	returns how many bytes it wrote, `0` only at the end; `seek` takes `os.SEEK_SET`,
	`SEEK_CUR`, or `SEEK_END` and returns the position from the start. An `OSError` either
	raises fails Rust's read or seek with its message; any other exception aborts."""

	def readinto(self, buffer: memoryview, /) -> int | None: ...

	def seek(self, offset: int, whence: int = 0, /) -> int: ...


# A lone surrogate, which a `str` may hold and UTF-8 has no form of.
_SURROGATE = re.compile("[\ud800-\udfff]")


def _text(text: object) -> str:
	"""`text`'s own characters as a plain `str`, whatever a subclass's `__str__` says, or a
	`TypeError` for anything else."""
	if not isinstance(text, str):
		raise TypeError(f"expected str, got {type(text).__name__}")
	return text[:]


class Str(str):
	"""Rust's text: a `str` with no lone surrogate, which UTF-8 has no form of, so a call taking
	one checks nothing. `Str(text)` raises `ValueError` for one with a lone surrogate, and
	`TypeError` for what is no `str`; Rust's text returns as one."""

	__slots__ = ()

	def __new__(cls, text: str = "") -> typing.Self:
		text = _text(text)
		if not text.isascii() and _SURROGATE.search(text):
			raise ValueError("a str holding a lone surrogate is no Rust text")
		return super().__new__(cls, text)


class Scalar(str):
	"""Rust's `char`: a `str` of one Unicode scalar value, one character that is no surrogate.
	`Scalar(text)` raises `ValueError` for any other `str`, and `TypeError` for what is none."""

	__slots__ = ()

	def __new__(cls, text: str) -> Scalar:
		text = _text(text)
		if len(text) != 1 or 0xD800 <= ord(text) <= 0xDFFF:
			raise ValueError(f"{text!r} is no Rust char, which is one Unicode scalar value")
		return super().__new__(cls, text)


class NonZero(int):
	"""Rust's `NonZero`: an `int` that is never zero. `NonZero(value)` raises `ValueError` for
	zero, and `TypeError` for what is no integer; a call checks it fits the integer Rust's
	takes, as it checks any `int`."""

	__slots__ = ()

	def __new__(cls, value: typing.SupportsIndex) -> NonZero:
		value = operator.index(value)
		if not value:
			raise ValueError("a NonZero is zero")
		return super().__new__(cls, value)


class Duration(typing.NamedTuple):
	"""Rust's `Duration`, as it holds one: whole seconds below 2**64, and the nanoseconds past
	them, below a billion, which Rust checks a call's are. A `datetime.timedelta` holds only
	whole microseconds, and none past 999,999,999 days, so each conversion checks it loses
	nothing."""

	secs: int
	nanos: int = 0

	@staticmethod
	def from_timedelta(delta: datetime.timedelta) -> Duration:
		"""`delta`, raising `ValueError` if it is negative, which no Rust `Duration` is."""
		if delta < datetime.timedelta(0):
			raise ValueError(f"{delta!r} is negative, which no Rust Duration is")
		return Duration(delta.days * 86_400 + delta.seconds, delta.microseconds * 1_000)

	def to_timedelta(self) -> datetime.timedelta:
		"""This as a `datetime.timedelta`, raising `ValueError` if it has a part of a
		microsecond, and `OverflowError` if it is past `timedelta.max`."""
		micros = self.nanos // 1_000
		if self.nanos % 1_000:
			raise ValueError(f"{self!r} has a part of a microsecond, which no timedelta holds")
		return datetime.timedelta(seconds=self.secs, microseconds=micros)


# `Option`, `Ok`, and `Err` refuse assignment once made, so each keeps its hash as a dict's key
# and its covariance: each sets its payload through `object.__setattr__`, as the glue does, and
# reduces to its constructor, so `copy` and `pickle` make one without assigning.


@typing.final
class Option(typing.Generic[_T_co]):
	"""Rust's `Option<T>` inside another `Option`, whose `None` Python's alone would merge with
	the outer one's: `value` is the `T`, or `None` for Rust's `None`. So `Option<Option<u32>>`
	is `Option[int] | None`, and its `Some(None)` is `Option(None)`."""

	__match_args__ = ("value",)

	# A slot type checkers see as a property, which no assignment type-checks.
	if typing.TYPE_CHECKING:

		@property
		def value(self) -> _T_co | None: ...

	else:
		__slots__ = ("value",)

	def __init__(self, value: _T_co | None) -> None:
		object.__setattr__(self, "value", value)

	def __setattr__(self, name: str, value: object) -> None:
		raise AttributeError(f"Option's {name} is read-only")

	def __delattr__(self, name: str) -> None:
		raise AttributeError(f"Option's {name} is read-only")

	def __reduce__(self) -> tuple[object, tuple[object]]:
		return (Option, (self.value,))

	def __eq__(self, other: object) -> bool:
		return type(other) is Option and self.value == typing.cast("Option[object]", other).value

	def __hash__(self) -> int:
		return hash((Option, self.value))

	def __repr__(self) -> str:
		return f"Option({self.value!r})"


@typing.final
class Ok(typing.Generic[_T_co]):
	"""A Rust `Result`'s `Ok`, holding its `value`, where the `Result` is a value inside another
	type rather than what a call returns, which returns or raises."""

	__match_args__ = ("value",)

	# A slot type checkers see as a property, which no assignment type-checks.
	if typing.TYPE_CHECKING:

		@property
		def value(self) -> _T_co: ...

	else:
		__slots__ = ("value",)

	def __init__(self, value: _T_co) -> None:
		object.__setattr__(self, "value", value)

	def __setattr__(self, name: str, value: object) -> None:
		raise AttributeError(f"Ok's {name} is read-only")

	def __delattr__(self, name: str) -> None:
		raise AttributeError(f"Ok's {name} is read-only")

	def __reduce__(self) -> tuple[object, tuple[object]]:
		return (Ok, (self.value,))

	def __eq__(self, other: object) -> bool:
		return type(other) is Ok and self.value == typing.cast("Ok[object]", other).value

	def __hash__(self) -> int:
		return hash((Ok, self.value))

	def __repr__(self) -> str:
		return f"Ok({self.value!r})"


@typing.final
class Err(typing.Generic[_E_co]):
	"""A Rust `Result`'s `Err`, holding its `error`, as `Ok` holds its value."""

	__match_args__ = ("error",)

	# A slot type checkers see as a property, which no assignment type-checks.
	if typing.TYPE_CHECKING:

		@property
		def error(self) -> _E_co: ...

	else:
		__slots__ = ("error",)

	def __init__(self, error: _E_co) -> None:
		object.__setattr__(self, "error", error)

	def __setattr__(self, name: str, value: object) -> None:
		raise AttributeError(f"Err's {name} is read-only")

	def __delattr__(self, name: str) -> None:
		raise AttributeError(f"Err's {name} is read-only")

	def __reduce__(self) -> tuple[object, tuple[object]]:
		return (Err, (self.error,))

	def __eq__(self, other: object) -> bool:
		return type(other) is Err and self.error == typing.cast("Err[object]", other).error

	def __hash__(self) -> int:
		return hash((Err, self.error))

	def __repr__(self) -> str:
		return f"Err({self.error!r})"


Result: typing.TypeAlias = Ok[_T_co] | Err[_E_co]
"""Rust's `Result<T, E>` inside another type: `Ok[T] | Err[E]`, told apart by `match` or
`isinstance`."""


class UnitException(Exception):
	"""Rust's `()` returned as an error, which holds nothing: its `error` is `None`, and its `str`
	is `()`, as Rust's `Debug` prints it."""

	error: None

	def __init__(self, error: None = None) -> None:
		Exception.__init__(self)
		self.error = error

	def __str__(self) -> str:
		return "()"


class Const:
	"""A constant an export's class names, made anew each time it is read, as Rust makes it."""

	__slots__ = ("get",)

	def __init__(self, get: typing.Callable[[], object]) -> None:
		self.get = get

	def __get__(self, obj: object, cls: object = None) -> object:
		return self.get()


class _Dataclass:
	"""A record class's `__dataclass_fields__` or `__dataclass_params__`, which `dataclasses`
	makes on the first read of either, so `dataclasses` takes a record, or a subclass of
	one, as the dataclass it was, while no record pays for `dataclasses` at import."""

	__slots__ = ("name",)

	def __init__(self, name: str) -> None:
		self.name = name

	def __get__(self, obj: object, cls: type[Record]) -> object:
		import dataclasses

		# The record that declares the fields, which a subclass of it inherits: the export's,
		# the nearest `Record`, as a subclass made elsewhere may set its own `__match_args__`.
		owner: typing.Any = Record
		for c in reversed(cls.__mro__):
			if c is not Record and issubclass(c, Record) and "__match_args__" in c.__dict__:
				owner = c
				break
		hints = owner.__annotations__
		shape: typing.Any = type(owner.__name__, (), {"__annotations__": {name: hints[name] for name in owner.__match_args__}})
		shape = dataclasses.dataclass(shape, slots=True, weakref_slot=True)
		made = {name: getattr(shape, name) for name in ("__dataclass_fields__", "__dataclass_params__")}
		# `Record`'s own stay, as each record reads them.
		if owner is not Record:
			for name, value in made.items():
				type.__setattr__(owner, name, value)
		return made[self.name]


class Record:
	"""What each export's record shares besides the `__init__` and `__eq__` it writes out as a
	dataclass would: a dataclass's `repr`, `__dataclass_fields__`, `__dataclass_params__`,
	and `__replace__`."""

	__slots__ = ()

	__match_args__: typing.ClassVar[tuple[str, ...]] = ()
	if typing.TYPE_CHECKING:
		__dataclass_fields__: typing.ClassVar[dict[str, dataclasses.Field[typing.Any]]]
	else:
		__dataclass_fields__ = _Dataclass("__dataclass_fields__")
		__dataclass_params__ = _Dataclass("__dataclass_params__")

	def __repr__(self) -> str:
		fields = ", ".join(f"{name}={getattr(self, name)!r}" for name in self.__match_args__)
		return f"{type(self).__qualname__}({fields})"

	def __replace__(self, /, **changes: object) -> typing.Self:
		import dataclasses

		return dataclasses.replace(self, **changes)


	def _key_rebuild(self) -> typing.Self:
		"""Rebuild a validated record without normalizing its fields again."""
		return type(self)(*(_rebuild(getattr(self, name)) for name in self.__match_args__))


class _Frozen:
	__slots__ = ()

	def __setattr__(self, name: str, value: object) -> typing.NoReturn:
		raise AttributeError("immutable Rust value")

	def __delattr__(self, name: str) -> typing.NoReturn:
		raise AttributeError("immutable Rust value")


@typing.final
class StaticStr(_Frozen):
	"""An immutable text snapshot to intern permanently in each receiving export."""

	__slots__ = ("_value",)
	_value: Str

	def __init__(self, text: str) -> None:
		object.__setattr__(self, "_value", text if type(text) is Str else Str(text))

	def __eq__(self, other: object) -> bool:
		return isinstance(other, StaticStr) and self._value == other._value

	def __hash__(self) -> int:
		return hash(self._value)

	def __repr__(self) -> str:
		return f"StaticStr({self._value!r})"


@typing.final
class StaticBytes(_Frozen):
	"""An immutable byte snapshot to intern permanently in each receiving export."""

	__slots__ = ("_value",)
	_value: bytes

	def __init__(self, data: bytes | bytearray | memoryview) -> None:
		with memoryview(data) as view:
			object.__setattr__(self, "_value", view.tobytes())

	def __eq__(self, other: object) -> bool:
		return isinstance(other, StaticBytes) and self._value == other._value

	def __hash__(self) -> int:
		return hash(self._value)

	def __repr__(self) -> str:
		return f"StaticBytes({self._value!r})"


_components: typing.Callable[[str], bytes] | None = None


def register_path(components: typing.Callable[[str], bytes]) -> None:
	"""Install the platform's native path comparison, shared across exports."""
	global _components
	_components = components


@typing.final
class PathKey(_Frozen):
	"""A path compared by Rust components, preserving its original spelling."""

	__slots__ = ("path", "_parts")
	path: str
	_parts: bytes

	def __init__(self, path: str | os.PathLike[str]) -> None:
		if _components is None:
			raise RuntimeError("import a rust2 export before constructing a PathKey")
		text = _text(os.fspath(path))
		object.__setattr__(self, "path", text)
		object.__setattr__(self, "_parts", _components(text))

	@staticmethod
	def _decoded(path: str, parts: bytes) -> PathKey:
		"""Build a path already decomposed by the native decoder."""
		key = object.__new__(PathKey)
		object.__setattr__(key, "path", path)
		object.__setattr__(key, "_parts", parts)
		return key

	def __eq__(self, other: object) -> bool:
		return isinstance(other, PathKey) and self._parts == other._parts

	def __hash__(self) -> int:
		return hash(self._parts)


def _unsigned(value: int, limit: int) -> int:
	if type(value) is not int:
		raise TypeError("expected an integer")
	if not 0 <= value < limit:
		raise ValueError(f"expected an integer in [0, {limit})")
	return value


class SocketKey(_Frozen):
	__slots__ = ("_tuple",)
	_tuple: tuple[str, int] | tuple[str, int, int, int]

	def __eq__(self, other: object) -> bool:
		return isinstance(other, SocketKey) and self._tuple == other._tuple

	def __hash__(self) -> int:
		return hash(self._tuple)


@typing.final
class SocketAddrV4(SocketKey):
	"""An immutable numeric IPv4 address and port."""

	__slots__ = ()

	def __init__(self, ip: str, port: int) -> None:
		object.__setattr__(self, "_tuple", (str(ipaddress.IPv4Address(_text(ip))), _unsigned(port, 1 << 16)))

	@staticmethod
	def from_tuple(value: tuple[str, int]) -> SocketAddrV4:
		return SocketAddrV4(*value)

	def to_tuple(self) -> tuple[str, int]:
		return typing.cast(tuple[str, int], self._tuple)


@typing.final
class SocketAddrV6(SocketKey):
	"""An immutable numeric IPv6 address with an explicit scope ID."""

	__slots__ = ()

	def __init__(self, ip: str, port: int, flowinfo: int = 0, scope_id: int = 0) -> None:
		address = ipaddress.IPv6Address(_text(ip))
		if address.scope_id is not None:
			raise ValueError("pass the scope ID separately")
		object.__setattr__(self, "_tuple", (
			str(address), _unsigned(port, 1 << 16), _unsigned(flowinfo, 1 << 32), _unsigned(scope_id, 1 << 32)
		))

	@staticmethod
	def from_tuple(value: tuple[str, int] | tuple[str, int, int, int]) -> SocketAddrV6:
		if len(value) == 2:
			return SocketAddrV6(value[0], value[1])
		ip, port, flowinfo, scope_id = value
		return SocketAddrV6(ip, port, flowinfo, scope_id)

	def to_tuple(self) -> tuple[str, int, int, int]:
		return typing.cast(tuple[str, int, int, int], self._tuple)


SocketAddr = SocketAddrV4 | SocketAddrV6


def socket_key(value: tuple[str, int] | tuple[str, int, int, int]) -> SocketAddr:
	"""Convert a socket tuple to its canonical Rust key."""
	if len(value) == 2 and ":" not in value[0]:
		return SocketAddrV4.from_tuple(value)
	return SocketAddrV6.from_tuple(value)


class _CustomKey:
	__slots__ = ("raw", "eq", "hash_fn")

	def __init__(self, raw: typing.Any, eq: typing.Callable[..., bool], hash_fn: typing.Callable[..., int]):
		self.raw, self.eq, self.hash_fn = raw, eq, hash_fn

	def __eq__(self, other: object) -> bool:
		return isinstance(other, _CustomKey) and self.eq is other.eq and self.eq(self.raw, other.raw)

	def __hash__(self) -> int:
		return self.hash_fn(self.raw)


class Snapshot:
	"""A private payload and its independent Rust comparison view."""

	__slots__ = ("raw", "eq", "handles")

	def __init__(self, raw: typing.Any, eq: typing.Any, handles: bool = False):
		self.raw, self.eq, self.handles = raw, eq, handles


def _block(value: typing.Any, code: str | None = None) -> array.array[int]:
	with memoryview(value) as view:
		fmt = view.format
		if len(fmt) == 2 and fmt[0] in ("@=<" if sys.byteorder == "little" else "@=>!"):
			fmt = fmt[1:]
		if code in ("f", "d") and fmt == code and view.c_contiguous and view.ndim == 1:
			block: array.array[typing.Any] = array.array(fmt)
			block.frombytes(view.tobytes())
			return block
		if not view.c_contiguous or view.ndim != 1 or len(fmt) != 1 or fmt.lower() not in "bhilqn":
			raise TypeError("expected a contiguous native integer vector")
		canonical = {1: "b", 2: "h", 4: "i", 8: "q"}[view.itemsize]
		if fmt.isupper():
			canonical = canonical.upper()
		if code is not None and code != canonical:
			raise TypeError(f"expected a buffer of {code}")
		result: array.array[int] = array.array(canonical)
		result.frombytes(view.tobytes())
		return result


def _snapshot(value: typing.Any, *, payload: bool = False) -> Snapshot:
	cls: typing.Any = value.__class__
	handles = getattr(value, "_has_handle", False)
	hook = getattr(cls, "_key_snapshot", None)
	if hook is not None:
		return typing.cast(Snapshot, hook(value))
	if payload and cls is float:
		return Snapshot(value, None)
	if payload and cls is array.array and value.typecode in ("f", "d"):
		return Snapshot(value[:], None)
	if cls is Duration:
		_unsigned(value.secs, 1 << 64)
		_unsigned(value.nanos, 1_000_000_000)
	elif cls is range:
		if value.step != 1:
			raise ValueError("Rust ranges have step one")
		return Snapshot(value, (range, value.start, value.stop))
	elif cls in (tuple, list):
		children = [_snapshot(v, payload=payload) for v in typing.cast(typing.Iterable[typing.Any], value)]
		return Snapshot(cls(v.raw for v in children), (cls, tuple(v.eq for v in children)), any(v.handles for v in children))
	elif cls in (Ok, Err, Option):
		child = _snapshot(value.error if cls is Err else value.value, payload=payload)
		return Snapshot(cls(child.raw), (cls, child.eq), child.handles)
	elif cls in (array.array, memoryview, bytearray):
		block = _block(value)
		return Snapshot(block, (array.array, block.typecode, block.tobytes()))
	elif cls is ipaddress.IPv6Address and value.scope_id is not None:
		raise ValueError("a scoped IPv6 address is no Rust IpAddr")
	elif isinstance(value, bytes) and not getattr(cls, "_rust2_fixed_bytes", False):
		return Snapshot(value, (bytes, bytes.__bytes__(value)))
	elif getattr(cls, "_rust2_handle", False):
		return Snapshot(value, (cls, value), True)
	elif not (value is None or cls in (bool, int, Scalar, Str, NonZero, ipaddress.IPv4Address, ipaddress.IPv6Address)
			or isinstance(value, (bytes, enum.Enum, PathKey, SocketKey, Key, BTreeSetKey, BTreeMapKey, ArrayKey))
			or getattr(cls, "_rust2_opaque", False)):
		raise TypeError(f"{cls.__name__} is no Rust key")
	return Snapshot(value, (cls, value), handles)


def _rebuild(value: typing.Any) -> typing.Any:
	# Raw fields have already been validated and deduplicated. Never deepcopy
	# handles, or run a second path component extraction when cloning a record.
	cls: typing.Any = value.__class__
	if isinstance(value, Record):
		return getattr(value, "_key_rebuild")()
	if cls in (list, tuple):
		return typing.cast(typing.Any, cls(_rebuild(v) for v in typing.cast(typing.Iterable[typing.Any], value)))
	if cls in (Ok, Err, Option):
		return typing.cast(typing.Any, cls(_rebuild(value.error if cls is Err else value.value)))
	if cls is array.array:
		return value[:]
	return value


def _live_hash(value: typing.Any) -> int:
	# Rebuild every tuple level. CPython can cache tuple hashes even after a handle moves.
	if value.__class__ is tuple:
		return hash(tuple(_live_hash(v) for v in typing.cast(typing.Iterable[typing.Any], value)))
	return hash(value)


@typing.final
class Key(_Frozen, typing.Generic[_T]):
	"""Snapshot a Rust key. Containers are copied, Rust handles stay shared and may move."""

	__slots__ = ("_raw", "_eq", "_has_handle", "_hash")
	_raw: _T
	_eq: typing.Any
	_has_handle: bool
	_hash: int | None

	def __init__(self, value: _T) -> None:
		snap = _snapshot(value)
		object.__setattr__(self, "_raw", snap.raw)
		object.__setattr__(self, "_eq", snap.eq)
		object.__setattr__(self, "_has_handle", snap.handles)
		object.__setattr__(self, "_hash", None if snap.handles else _live_hash(snap.eq))

	def clone(self) -> _T:
		"""Rebuild the payload, copying containers and retaining the very same Rust handles."""
		return typing.cast(_T, _rebuild(self._raw))

	def __hash__(self) -> int:
		return _live_hash(self._eq) if self._hash is None else self._hash

	def __eq__(self, other: object) -> bool:
		return isinstance(other, Key) and bool(self._eq == other._eq)


def _has_handle(key: Key[typing.Any]) -> bool:
	return bool(getattr(key, "_has_handle"))


def _immutable(value: typing.Any) -> None:
	cls: typing.Any = value.__class__
	if cls is tuple:
		for item in typing.cast(typing.Iterable[typing.Any], value):
			_immutable(item)
	elif cls in (Ok, Err, Option):
		_immutable(value.error if cls is Err else value.value)
	elif isinstance(value, (list, bytearray, memoryview, array.array, Record, range)) or hasattr(cls, "_key_snapshot"):
		raise TypeError("use an explicit Key for a non-native member")


def _member(value: typing.Any) -> Key[typing.Any]:
	_immutable(value)
	return Key(value)


_K = typing.TypeVar("_K")
_V = typing.TypeVar("_V")


@typing.final
class BTreeSetKey(_Frozen, typing.Generic[_T]):
	"""A Rust set key. Equal members keep the last spelling and handle. Rust owns sorting."""

	__slots__ = ("_table", "_has_handle")
	_table: dict[Key[typing.Any], _T]
	_has_handle: bool

	def __init__(self, items: typing.Iterable[_T]) -> None:
		table: dict[Key[typing.Any], _T] = {}
		for item in items:
			key = _member(item)
			table.pop(key, None)
			table[key] = item
		object.__setattr__(self, "_table", table)
		object.__setattr__(self, "_has_handle", any(_has_handle(k) for k in table))

	def __len__(self) -> int:
		return len(self._table)

	def __contains__(self, item: object) -> bool:
		return _member(item) in self._table

	def __iter__(self) -> typing.Iterator[_T]:
		return iter(self._table.values())

	def to_list(self) -> list[_T]:
		return list(self)

	def __eq__(self, other: object) -> bool:
		return isinstance(other, BTreeSetKey) and self._table.keys() == typing.cast("BTreeSetKey[_T]", other)._table.keys()

	def __hash__(self) -> int:
		return sum(hash(k) for k in self._table)


@typing.final
class BTreeMapKey(_Frozen, typing.Generic[_K, _V]):
	"""A Rust map key retaining the last equal key and its value, in Rust order on return."""

	__slots__ = ("_table", "_has_handle")
	_table: dict[Key[typing.Any], tuple[_K, _V, Key[typing.Any]]]
	_has_handle: bool

	def __init__(self, entries: typing.Iterable[tuple[_K, _V]]) -> None:
		table: dict[Key[typing.Any], tuple[_K, _V, Key[typing.Any]]] = {}
		for k, v in entries:
			key = _member(k)
			table.pop(key, None)
			table[key] = (k, v, _member(v))
		object.__setattr__(self, "_table", table)
		object.__setattr__(self, "_has_handle", any(_has_handle(k) or _has_handle(v) for k, (_, _, v) in table.items()))

	def __len__(self) -> int:
		return len(self._table)

	def __contains__(self, k: object) -> bool:
		return _member(k) in self._table

	def __getitem__(self, k: _K) -> _V:
		return self._table[_member(k)][1]

	def get(self, k: _K, default: _V | None = None) -> _V | None:
		entry = self._table.get(_member(k))
		return default if entry is None else entry[1]

	def __iter__(self) -> typing.Iterator[_K]:
		return self.keys()

	def keys(self) -> typing.Iterator[_K]:
		return (k for k, _, _ in self._table.values())

	def values(self) -> typing.Iterator[_V]:
		return (v for _, v, _ in self._table.values())

	def items(self) -> typing.Iterator[tuple[_K, _V]]:
		return ((k, v) for k, v, _ in self._table.values())

	def to_list(self) -> list[tuple[_K, _V]]:
		return list(self.items())

	def __eq__(self, other: object) -> bool:
		if not isinstance(other, BTreeMapKey):
			return False
		other = typing.cast("BTreeMapKey[_K, _V]", other)
		if len(self) != len(other):
			return False
		return all(k in other._table and v == other._table[k][2] for k, (_, _, v) in self._table.items())

	def __hash__(self) -> int:
		return sum(hash((k, v)) for k, (_, _, v) in self._table.items())


class ArrayKey(_Frozen, typing.Generic[_T]):
	"""An export's fixed-length Rust array of immutable key elements."""

	__slots__ = ("_items", "_key", "_has_handle")
	_items: tuple[_T, ...]
	_key: Key[tuple[_T, ...]]
	_has_handle: bool

	def _init_array(self, items: typing.Iterable[_T], size: int, shape: typing.Any) -> None:
		values = tuple(items)
		if len(values) != size:
			raise ValueError(f"expected {size} array elements")
		for v in values:
			_adapt(v, shape, False)
			_immutable(v)
		key = Key(values)
		object.__setattr__(self, "_items", values)
		object.__setattr__(self, "_key", key)
		object.__setattr__(self, "_has_handle", _has_handle(key))

	def __len__(self) -> int:
		return len(self._items)

	def __iter__(self) -> typing.Iterator[_T]:
		return iter(self._items)

	def __getitem__(self, index: int) -> _T:
		return self._items[index]

	def to_list(self) -> list[_T]:
		return list(self._items)

	def __eq__(self, other: object) -> bool:
		return type(self) is type(other) and self._key == typing.cast("ArrayKey[typing.Any]", other)._key

	def __hash__(self) -> int:
		return hash(self._key)


def _adapt(x: typing.Any, shape: typing.Any, wrap: bool) -> typing.Any:
	"""Convert ordinary record fields to explicit key payloads and back."""
	if shape == "path":
		if wrap:
			return PathKey(x)
		if not isinstance(x, PathKey):
			raise TypeError("expected PathKey")
		return x.path
	if shape == "bytes":
		if not isinstance(x, (bytes, bytearray, memoryview)):
			raise TypeError("expected a byte buffer")
		with memoryview(typing.cast(typing.Any, x)) as view:
			if not view.c_contiguous or view.ndim != 1 or view.itemsize != 1:
				raise TypeError("expected contiguous bytes")
			return view.tobytes()
	if not isinstance(shape, tuple):
		if not isinstance(x, shape) or (shape is int and type(x) is not int):
			raise TypeError(f"expected {shape}")
		return x
	kind, *args = typing.cast(typing.Sequence[typing.Any], shape)
	a = args[0]
	if kind == "key":
		if wrap:
			return Key(_adapt(x, a, True))
		if x.__class__ is not Key:
			raise TypeError("expected Key")
		return _adapt(getattr(x, "_raw"), a, False)
	if kind == "socket":
		if wrap:
			x = socket_key(x)
		if not isinstance(x, a):
			raise TypeError(f"expected {a}")
		return x if wrap else x.to_tuple()
	if kind == "block":
		return _block(x, a)
	if kind == "tuple":
		if x.__class__ is not tuple or len(x) != len(args):
			raise TypeError("expected a tuple of the declared length")
		return tuple(_adapt(v, t, wrap) for v, t in zip(x, args))
	if kind == "option":
		return None if x is None else _adapt(x, a, wrap)
	if kind == "nested":
		if x is not None and x.__class__ is not Option:
			raise TypeError("expected an Option")
		return None if x is None else Option(_adapt(x.value, a, wrap))
	if kind == "result":
		if x.__class__ is Ok:
			return Ok(_adapt(x.value, a, wrap))
		if x.__class__ is Err:
			return Err(_adapt(x.error, args[1], wrap))
		raise TypeError("expected Ok or Err")
	if kind == "map":
		if not wrap and x.__class__ is not BTreeMapKey:
			raise TypeError("expected BTreeMapKey")
		pairs = [(_adapt(k, a, wrap), _adapt(v, args[1], wrap)) for k, v in (x if wrap else x.items())]
		return BTreeMapKey(pairs) if wrap else pairs
	if kind == "array":
		if wrap:
			items = _block(x, args[2]) if args[2] else x
			return a(_adapt(v, args[1], True) for v in items)
		if not isinstance(x, a):
			raise TypeError(f"expected {a}")
		values = [_adapt(v, args[1], False) for v in x]
		if args[2]:
			result: array.array[int] = array.array(str(args[2]))
			result.extend(values)
			return result
		return values
	if kind == "set" and not wrap and x.__class__ is not BTreeSetKey:
		raise TypeError("expected BTreeSetKey")
	sequence = [_adapt(v, a, wrap) for v in x]
	return BTreeSetKey(sequence) if kind == "set" and wrap else sequence


def record_key(
	value: typing.Any,
	shapes: list[typing.Any],
	eq: typing.Callable[..., bool] | None = None,
	hash_fn: typing.Callable[..., int] | None = None,
	*,
	unbounded: object | None = None,
) -> Snapshot:
	"""Snapshot each field by its declared Rust type and rebuild its ordinary representation."""
	if isinstance(value, enum.Enum):
		raw, fields = value, []
	else:
		names = value.__match_args__
		fields = [_snapshot(_adapt(getattr(value, name), t, True), payload=eq is not None) for name, t in zip(names, shapes, strict=True)]
		if unbounded is not None and fields[0].raw is unbounded:
			fields[1] = _snapshot(0)
		raw = type(value)(*(_adapt(f.raw, t, False) for f, t in zip(fields, shapes)))
	view: typing.Any = _CustomKey(raw, eq, hash_fn) if eq is not None and hash_fn is not None else (value.__class__, tuple(f.eq for f in fields))
	return Snapshot(raw, view, any(f.handles for f in fields))
