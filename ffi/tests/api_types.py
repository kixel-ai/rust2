# A typed caller of the api fixture's Python, which tests/fixtures.rs's `api_py_types`
# type-checks alongside it but never runs. Each list it passes in holds one alternative of
# a widened element type, or is no `list` at all, as a caller's own may be.

import array
import asyncio
import dataclasses
import io

import api
import rust2_std

v4s: list[tuple[str, int]] = [("127.0.0.1", 8080)]
ports: array.array[int] = api.ports(v4s)
ports = api.ports(addr for addr in v4s)

rows: list[array.array[int]] = [array.array("I", [1, 2]), array.array("I", [3])]
sums: array.array[int] = api.sums(rows)
sums = api.sums(memoryview(row) for row in rows)
floats: array.array[float] = api.boxed_floats(array.array("d", [0.5]))

names: tuple[api.Str, ...] = (api.Str("a"), api.Str("b"))
peer = api.Peer(v4s[0], names)
first: str = peer.names[0]

# A reader is any binary file, or a class of its own with readinto and seek.
with open(__file__, "rb") as opened:
	tail: tuple[memoryview, int] = api.tail(opened, 4)
tail = api.tail(io.BytesIO(b"abc"), 1)


class Reader:
	def readinto(self, buffer: memoryview, /) -> int:
		return 0

	def seek(self, offset: int, whence: int = 0, /) -> int:
		return 0


tail = api.tail(Reader(), 1)

# A method named as a builtin leaves the builtin its annotations name.
clash_bytes: memoryview = api.Clash.String(api.Str("hi")).bytes()


# Closures returning what Rust owns, or raising the exception of their error.
def drive(now: api.Moment, waiter: api.WaiterRef) -> api.Moment | None:
	if now.millis():
		raise api.StringException(api.Str("stopped"))
	return now.after(5)


start = api.Moment.new(0, 1000)
assert start is not None
stopped: str = asyncio.run(api.drive(start, drive))
made: str = api.made(3, lambda n: f"{n} times")
spawned: int = api.Spawned.new(lambda: 7).join()
polled: None = asyncio.run(api.Waiter.poll_future(asyncio.sleep(0)))


# A stream is an async iterator of its items.
async def streamed(feed: api.Feed) -> list[int]:
	payloads: list[memoryview] = [payload async for payload in feed]
	return [count async for count in api.Countdown.new(len(payloads))]


# A function generic over its input future's output returns what the input produces.
async def label(n: int) -> str:
	return f"#{n}"


async def generic() -> tuple[str, bytes, int]:
	text: str = await api.within(3, label(1))
	data: bytes = await api.awaited(asyncio.sleep(0, b"x"))
	# The first input's output, whatever it is, Rust drops.
	both: int = await api.both(label(2), api.awaited(asyncio.sleep(0, 5)))
	return text, data, both

# An error's variant is its own subclass, and a record a dataclass to `dataclasses`.
try:
	api.jam(0)
except api.FaultException.Busy as busy:
	fault: api.Fault = busy.error
except api.ErrorException.Overflow as overflow:
	error: api.Error = overflow.error
over: api.ErrorException.Overflow = api.ErrorException.Overflow(api.Error.Overflow())
moved: api.Point = dataclasses.replace(api.Point(1, 2), x=3)
named: tuple[str, ...] = tuple(f.name for f in dataclasses.fields(moved))

# A Result inside a value is rust2_std's Ok or Err, and an Option inside another its Option.
results: list[rust2_std.Result[int, api.Str]] = api.results(3)
for result in results:
	match result:
		case rust2_std.Ok(value):
			doubled: int = value * 2
		case rust2_std.Err(message):
			told: api.Str = message
described: str = api.described([rust2_std.Ok(1), rust2_std.Err(api.Str("e"))])
# Covariant, as its payload is read-only.
widened: rust2_std.Ok[int] = rust2_std.Ok(True)
counts: dict[api.Str, int] = api.word_counts(api.Str("a b"))
counted: int = api.count_of(counts, api.Str("a"))
given: str = api.given(rust2_std.Option(None))
wide: int = api.negated_wide(-(2**127))
summed: int = api.sum_three(array.array("H", [1, 2, 3]))
shared: api.Pinboard = api.shared_pinboard()

api.find(b"abc", bytearray(b"b"))
ledger = api.Ledger.new()
loan: api.Loan[api.Draft] = ledger.edit()
loan.lines()  # type: ignore[attr-defined]
with loan as draft:
	lines: int = draft.lines()
static_text = api.StaticStr(api.Str("hello"))
static_bytes = api.StaticBytes(b"der")
api.words(static_text)  # type: ignore[arg-type]
api.len(static_bytes)  # type: ignore[arg-type]
interned: api.Str = api.interned_name(static_text)
borrowed: api.Name = api.Name.borrowed(api.StaticStr("hello"))
der: api.Der = api.Der.from_slice(static_bytes)


# A handle, its borrow, and its exclusive one each stand for a shared borrow, and only the
# handle and the exclusive one for a `&mut`.
shelf = api.Shelf.new(api.Str("a"))
shelf.add(api.Book.new(api.Str("emma"), 5))
seen: api.BookRef = shelf.book(0)
wrapped: api.Ref[api.Book] = seen
same: bool = seen.same(seen) and seen.clone().same(seen)
edited: api.BookRefMut = shelf.book_mut(0)
exclusive: api.RefMut[api.Book] = edited
edited.retitle(api.Str("persuasion"))
seen.retitle(api.Str("x"))  # type: ignore[attr-defined]
shelf.add(seen)  # type: ignore[arg-type]
title: api.StrRef = seen.title()
titled: api.Str = title.clone()
seen = edited

# `&mut [u8]` and `&mut str` stand for their shared forms, and no shared one is exclusive.
scratch = api.Scratch.new(api.Str("ab cd"))
bytes_mut: api.SliceU8RefMut = scratch.bytes_mut()
bytes_shared: api.SliceU8Ref = bytes_mut
text_mut: api.StrRefMut = scratch.text_mut()
text_shared: api.StrRef = text_mut
text_exclusive: api.RefMut[api.Str] = text_mut
bytes_mut = scratch.bytes_past(title)
bytes_mut = api.head(bytes_shared, 1)  # type: ignore[assignment]
text_mut = api.first_word(text_shared)  # type: ignore[assignment]
scratch.text_past(api.Str("b"))  # type: ignore[arg-type]

# A conversion lends a value to its `with` alone: none of the borrow's methods before it,
# and no value where Rust keeps a borrow.
tag = api.Label(api.Str("a"), None, None)
lent: api.Loan[api.LabelRef] = tag.as_ref()
lent.clone()  # type: ignore[attr-defined]
api.label_name(tag)  # type: ignore[arg-type]
api.label_name(lent)  # type: ignore[arg-type]
with lent as label_ref:
	label_text: api.Str = api.label_name(label_ref).clone()
	api.rename_label(label_ref, api.Str("b"))  # type: ignore[arg-type]
with tag.as_mut() as label_mut:
	api.rename_label(label_mut, api.Str("b"))
	label_text = api.label_name(label_mut).clone()
