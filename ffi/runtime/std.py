"""rust2-std's Python types: what every rust2 export's Python module shares, whatever its
prefix, so two exports in one program agree on them. Each export's own CPython extension takes
and returns these types; this package names no export."""

from __future__ import annotations

import asyncio
import datetime
import operator
import re
import typing

if typing.TYPE_CHECKING:
	import dataclasses

__all__ = ["ABI", "Const", "Duration", "ForeignReader", "Mut", "NonZero", "Record", "Scalar", "Str", "Waker", "register_node"]

ABI = 2
"""The number of rust2-std's ABI these types are, which each export checks as it loads."""

_T = typing.TypeVar("_T")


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

	def __new__(cls, text: str = "") -> Str:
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
