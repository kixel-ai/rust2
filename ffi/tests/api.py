# The api fixture's Python test: the script fixtures/api/examples/transcript.rs runs
# natively, through the Python tests/fixtures/transcript writes from it, which calls the
# functions here that transcript.rs defines. tests/fixtures.rs compares the transcripts.
#
# With an argument, it instead checks the futures' semantics, what frees what nobody
# closed, the values only Python's types bound, how Python calls into the extension, or
# what Python code expects of a package, under a debug CPython that all of those leak
# nothing, or breaks a contract, which must fail.

import array
import asyncio
import contextlib
import copy
import dataclasses
import datetime
import gc
import io
import ipaddress
import math
import os
import struct
import sys
import threading
import types
import typing
import weakref

# The extension caches the lookup during import. Count only its calls, leaving
# asyncio's own loop checks untouched and the leak test free of mock call records.
if sys.argv[1:] == ["futures"]:
	from unittest.mock import patch

	with patch.object(asyncio, "_get_running_loop", wraps=vars(asyncio)["_get_running_loop"]) as lookups:
		import api
else:
	lookups = None
	import api
import rust2_std

# The transcript's lines end and encode as Rust's do, which Windows' text mode and code
# page would turn into CRLF and the locale's encoding.
sys.stdout.reconfigure(encoding="utf-8", newline="\n")


class Print(api.Log):
	"""The Log callback: keeps even levels."""

	def log(self, level, line):
		print(f"log {level} {line}")
		return level % 2 == 0

	# Rust closes it once it drops the implementation.
	def close(self):
		print("freed")


class Eraser(api.ClashEraser):
	"""An eraser whose methods differ only by a trailing underscore."""

	def delete_(self, new_, new):
		return new_ * 10 + new

	def delete(self):
		return 3


class Count(api.ClashCount):
	"""A count named with a trailing underscore in Rust, whose C names join no `__`."""

	def next(self):
		return 4


class Edits(api.Undo):
	"""The Undo callback: each method returns its own digit."""

	def delete(self, n):
		return n - 1

	def free(self):
		return 2

	def type(self):
		return 3


def bound(b):
	match b.kind:
		case api.Bound.INCLUDED:
			return f"Included({b.value})"
		case api.Bound.EXCLUDED:
			return f"Excluded({b.value})"
		case api.Bound.UNBOUNDED:
			return "Unbounded"


def flag(value):
	"""A bool as Rust prints it."""
	return "true" if value else "false"


def data(view):
	"""The bytes a memoryview lends, releasing it."""
	with view:
		return bytes(view)


def text(view):
	return data(view).decode()


def debugs(values):
	return "[" + ", ".join(repr(v) for v in values) + "]"


def quoted(values):
	return "[" + ", ".join(f'"{v}"' for v in values) + "]"


def escaped(path):
	"""A path's bytes as Rust's `escape_ascii` prints them."""
	out = ""
	for b in os.fsencode(path):
		match b:
			case 0x09:
				out += "\\t"
			case 0x0D:
				out += "\\r"
			case 0x0A:
				out += "\\n"
			case 0x5C | 0x27 | 0x22:
				out += "\\" + chr(b)
			case b if 0x20 <= b < 0x7F:
				out += chr(b)
			case b:
				out += f"\\x{b:02x}"
	return out


def bits(floats, code):
	"""An array of floats' bits, as Rust's `to_bits` gives them."""
	return array.array(code, floats.tobytes()).tolist()


def numbers(what, n):
	"""Print each of `n`'s lists, its floats as their bits, as transcript.rs does."""
	for name, items in [
		("u16", n.u16s),
		("u32", n.u32s),
		("u64", n.u64s),
		("i8", n.i8s),
		("i16", n.i16s),
		("i32", n.i32s),
		("i64", n.i64s),
	]:
		print(f"{what} {name} {items.tolist()}")
	print(f"{what} f32 {bits(n.f32s, 'I')}")
	print(f"{what} f64 {bits(n.f64s, 'Q')}")
	print(f"{what} some {'None' if n.some is None else f'Some({n.some.tolist()})'}")


def millis(duration):
	"""A duration in whole milliseconds."""
	return duration.secs * 1000 + duration.nanos // 1_000_000


def socket_hex(addr):
	"""A socket address as the native script's socket_hex prints it."""
	ip = ipaddress.ip_address(addr[0]).packed.hex()
	return ":".join([ip] + [str(part) for part in addr[1:]])


def hex(data):
	return bytes(data).hex()


def path_hex(path):
	return os.fsencode(path).hex()


def seconds(duration):
	return f"{duration.secs}.{duration.nanos:09}"


def code(c):
	return ord(c)


def reversed(items):
	return items[::-1]


def f64_bits(floats):
	return bits(floats, "Q")


def ip_hex(ip):
	return ip.packed.hex()


def unspelled():
	"""A path no Rust string spells: on Unix, bytes that are not UTF-8; on Windows, a
	lone surrogate."""
	if os.name == "nt":
		return "\ud800"
	return api.stray()


# How long a wait may take before the run calls it a hang, enough for ThreadSanitizer's slowdown.
HANG = 60


def check(ok, what):
	if not ok:
		print(f"failed: {what}", file=sys.stderr)
		sys.exit(1)


def step(loop):
	"""Run the loop until what is ready has run."""
	loop.run_until_complete(asyncio.sleep(0))


def until(loop, done):
	"""Run the loop until `done()`."""

	async def wait():
		while not done():
			await asyncio.sleep(0)

	loop.run_until_complete(asyncio.wait_for(wait(), HANG))


def free_elsewhere(held, then=None):
	"""Free what `held` holds on another thread, which then calls `then`."""

	def free():
		held.clear()
		if then is not None:
			then()

	thread = threading.Thread(target=free)
	thread.start()
	thread.join()



def script():
	import transcript

	transcript.script()


def channel():
	"""A channel's futures, on a loop the script steps."""
	loop = asyncio.new_event_loop()
	channel = api.Channel.new()
	wakes = 0

	def wake():
		nonlocal wakes
		wakes += 1

	waker = api.Waker(wake, loop)
	# On a loop the script steps, so it sees the receive pend, and its wake resume it.
	got = None

	async def recv():
		nonlocal got
		got = await channel.recv()

	task = loop.create_task(recv())
	step(loop)
	print(f"recv pending {flag(got is None)}")
	channel.send(b"hi")
	check(got is None, "recv never resumes inside the wake")
	loop.run_until_complete(task)
	wakes += 1
	print(f"woken {wakes}")
	print(f"recv {text(got)}")

	async def block():
		channel.send(b"")
		try:
			with await channel.recv_nonempty() as payload:
				print(f"nonempty {payload.nbytes}")
		except api.ErrorException as e:
			print(f"nonempty err {e}")
		filled = await api.fill_4(api.Batch.new(), 9) + await api.fill_2(api.pair(), 1)
		print("fill " + " ".join(map(str, filled)))
		# The send happens at the call: the future is dropped unawaited.
		channel.send_later(b"eager")
		print(f"recv {text(await channel.recv())}")
		# The send happens at the call, and the future borrows the channel and the tag.
		with api.str_as_ref(api.Str("tag")) as tag:
			print(f"tagged {await channel.tagged(tag)}")
		print(f"itemized {await channel.itemized(array.array('I', [1, 2, 3]))}")
		with api.slice_u8_as_ref(b"abc") as data:
			print(f"byte_len {await api.byte_len(data)}")
		channel.send(b"sized")
		payload, size = await channel.recv_sized()
		print(f"sized {text(payload)} {size}")

	loop.run_until_complete(block())
	# The waker moves into Rust, which keeps it until the send wakes it.
	channel.notify(waker)
	channel.send(b"rung")
	until(loop, lambda: wakes == 2)
	print(f"woken {wakes}")

	async def polls():
		# A poll with no async twin is a future.
		print(f"take {text(await channel.poll_take())}")
		channel.send(b"measured")
		print(f"measure {await channel.poll_measure(2)}")

	loop.run_until_complete(polls())
	# A context is made of the waker, which Rust keeps until the send wakes it.
	channel.listen(waker)
	channel.send(b"heard")
	until(loop, lambda: wakes == 3)
	print(f"woken {wakes}")
	# A returned waker wakes the waiter's task through Rust until it is dropped.
	# Wakes before the loop gets to them call back once, so it runs between them.
	waiter = api.Waiter.new(waker)
	waiter.waker().wake()
	until(loop, lambda: wakes == 4)
	returned = waiter.context()
	returned.wake()
	until(loop, lambda: wakes == 5)
	print(f"woken {wakes}")
	# Passed back, a returned waker is Rust's own again.
	channel.notify(returned)
	del waiter, returned
	channel.send(b"again")
	until(loop, lambda: wakes == 6)
	channel.clear()
	loop.close()


def drive():
	"""A kept closure: called again at the instant it asks for, then once its waiter wakes."""
	start = api.Moment.new(0, 1000)
	calls = 0

	def kept(now, waiter):
		nonlocal calls
		calls += 1
		match calls:
			case 1:
				return now.after(5)
			case 2:
				print(f"drive {now.millis() - start.millis()}")
				waiter.waker().wake()
				return None
			case _:
				raise api.StringException(api.Str(f"stopped after {calls}"))

	print(f"drive {asyncio.run(api.drive(start, kept))}")


def readers():
	"""Readers over bytes, whose reads fail, and that seek past `i64::MAX`."""
	for file in (io.BytesIO(b"hello world"), Broken()):
		try:
			tail, at = api.tail(file, 5)
			print(f"tail {text(tail)} {at}")
		except api.IoErrorException as e:
			print(f"tail error {e}")
	# A seek from the start reaches the reader whole, past `i64::MAX`, as `Cursor` takes one.
	try:
		print(f"sought {api.seek_to(Far(), 2**64 - 1)}")
	except api.IoErrorException as e:
		print(f"sought error {e}")


def streams():
	"""Streams, each iterated by `async for`: to its end, left early, and to an error, past
	which the stream goes on."""

	async def run():
		counts = [str(count) async for count in api.Countdown.new(3)]
		print(f"countdown {' '.join(counts)}")
		# A loop left early takes nothing past the item it stopped at.
		countdown = api.Countdown.new(5)
		async for count in countdown:
			if count == 4:
				break
		print(f"countdown after break {await countdown.next()}")
		# Each payload sends the next, which `!` fails and an empty one ends.
		channel = api.Channel.new()
		feed = channel.feed()
		for first in ("a", "c"):
			channel.send(first.encode())
			try:
				async for payload in feed:
					got = text(payload)
					print(f"feed {got}")
					channel.send({"a": b"b", "b": b"!"}.get(got, b""))
				print("feed end")
			except api.ErrorException as e:
				print(f"feed error {e}")

	asyncio.run(run())


async def streamed():
	"""A stream's iteration cancelled while its `next` pends loses nothing: the payload
	sent after it is the next one `next` returns."""
	channel = api.Channel.new()
	feed = channel.feed()
	got = []

	async def iterate():
		async for payload in feed:
			got.append(text(payload))

	task = asyncio.ensure_future(iterate())
	await asyncio.sleep(0)
	check(not task.done(), "a stream's iteration waits for a payload")
	task.cancel()
	try:
		await task
		check(False, "a cancelled iteration raises")
	except asyncio.CancelledError:
		pass
	channel.send(b"kept")
	check(got == [], "a cancelled iteration took nothing")
	payload = await asyncio.wait_for(feed.next(), HANG)
	check(payload is not None and text(payload) == "kept", "a cancelled iteration loses nothing")
	check(aiter(feed) is feed, "a stream iterates itself")


def local_later(local):
	"""Futures of a value that is not `Send`, run on this thread."""
	loop = asyncio.new_event_loop()
	print(f"local later {loop.run_until_complete(api.local_or_new_later(local)).bump()}")
	print(f"local later fresh {loop.run_until_complete(api.local_or_new_later(None)).bump()}")
	loop.close()


def hash_collections():
	"""Compare maps and sets nested in each container against Rust."""
	g = api.grid(4)

	def rev(xs):
		if isinstance(xs, dict):
			return dict(list(xs.items())[::-1])
		if isinstance(xs, set):
			return set(list(xs)[::-1])
		return xs[::-1]

	def agree(a, b, equal, what):
		check((a == b) is equal and (b == a) is equal and (a != b) is not equal, what)
		check(api.same_grid(a, b) is equal, f"Rust agrees: {what}")

	permuted = dataclasses.replace(
		g,
		cells=rev(g.cells),
		marked=rev(g.marked),
		links={k: rev(v) for k, v in rev(list(g.links.items()))},
		layers=[rev(layer) for layer in g.layers],
		weights=types.MappingProxyType(rev(g.weights)),
		spare=rev(g.spare),
		layered=rust2_std.Option(rev(g.layered.value)),
		outcome=rust2_std.Ok(rev(g.outcome.value)),
		pair=(g.pair[0], rev(g.pair[1])),
		marks=api.Marks.Cells(rev(g.marks._0)),
	)
	check(list(permuted.cells) != list(g.cells), "map order changed")
	check(g.cells[rust2_std.Key(api.Cell(2, 4))] == 3 and (0, 1) in g.links[0], "native lookup")
	agree(g, permuted, True, "hash collections of non-native keys compare in any order")
	agree(api.grid(4), api.grid(4), True, "grids Rust iterates apart are equal")
	check(api.Marks.Cells(rev(g.marks._0)) == g.marks, "a variant's hash set compares in any order")

	# A changed value, a set's member another, or an ordered list reordered, is unequal.
	c, v = next(iter(g.cells.items()))
	agree(g, dataclasses.replace(g, cells={**g.cells, c: v + 1}), False, "a map's changed value")
	agree(g, dataclasses.replace(g, marked=g.marked - {c}), False, "a set of fewer members")
	agree(g, dataclasses.replace(g, marked=g.marked - {c} | {rust2_std.Key(api.Cell(99, 99))}), False, "a new member")
	agree(g, dataclasses.replace(g, weights={**g.weights, c: g.weights[c] + 0.5}), False, "changed weight")
	agree(g, dataclasses.replace(g, links={**g.links, 1: g.links[1] | {(9, 9)}}), False, "a nested set's other member")
	agree(g, dataclasses.replace(g, layers=rev(g.layers)), False, "a Vec of maps reordered")
	agree(g, dataclasses.replace(g, path=rev(g.path)), False, "a Vec of cells reordered")
	agree(g, dataclasses.replace(g, pair=(g.pair[0] + 1, g.pair[1])), False, "a tuple's other element")
	agree(g, dataclasses.replace(g, spare=None), False, "None beside a set")
	agree(g, dataclasses.replace(g, layered=rust2_std.Option(None)), False, "Some(None) beside Some of a set")
	agree(g, dataclasses.replace(g, layered=None), False, "None beside Some(Some) of a set")
	agree(g, dataclasses.replace(g, outcome=rust2_std.Err(api.Str("x"))), False, "Err beside Ok of a set")
	agree(g, dataclasses.replace(g, marks=api.Marks.Blank()), False, "another variant")
	nan = dataclasses.replace(g, weights={k: math.nan for k in g.weights})
	agree(nan, dataclasses.replace(nan, weights=rev(nan.weights)), False, "a NaN value is unequal")
	hash_keys()


def hash_keys():
	from rust2_std import BTreeMapKey as TreeMap, BTreeSetKey as Tree, Key, PathKey, SocketAddrV4, SocketAddrV6

	def fails(error, action):
		try:
			action()
		except error:
			return
		raise AssertionError(f"expected {error}")

	def round_trip(call, key):
		got = call({key})
		check(type(got) is set and key in got and len(got) == 1, call.__name__)
		return next(iter(got))

	class Payload(bytes):
		pass

	check(not hasattr(PathKey, "decoded"), "native path decoder is private")
	check(len(Tree([b"x", Payload(b"x")])) == 1, "byte subclass content")
	for a, b in [("a//b", "a/b"), ("a/./b", "a/b"), ("a/b/", "a/b")]:
		p, q = PathKey(a), PathKey(b)
		check(p == q and hash(p) == hash(q) and round_trip(api.path_keys, p).path == a, "path spelling")
		tree = Tree([p, q])
		check([x.path for x in tree] == api.path_members([a, b]) == [b], "last set member")
		round_trip(api.path_sets, tree)
		names = TreeMap([(p, 1), (q, 2)])
		check([(x.path, v) for x, v in names.items()] == api.path_tree([(a, 1), (b, 2)]) == [(b, 2)], "last map entry")
		check(round_trip(api.path_maps, names)[p] == 2, "path key lookup")
		entry = Key(api.PathEntry(a, 1))
		with api.hash_set_path_entry_as_ref({entry}) as entries:
			check(api.has_entry(entries, api.PathEntry(b, 1)), "borrowed path entry")
		check(entry == Key(api.PathEntry(b, 1)), "path entry")
		check(round_trip(api.path_entries, entry).clone().path == a, "entry spelling")
	if os.name == "nt":
		check(PathKey("C:/a") == PathKey("c:\\a"), "drive and separators")
	else:
		check(os.fsencode(round_trip(api.path_keys, PathKey(os.fsdecode(b"\xff"))).path) == b"\xff", "Unix bytes")
	check(Tree([2, 1, 2]) == Tree([1, 2]) and len(Tree([2, 1, 2])) == 2, "immediate set conversion")
	check(TreeMap([(2, 3), (1, 1), (2, 4)]) == TreeMap([(2, 4), (1, 1)]), "immediate map conversion")
	round_trip(api.key_trees, Tree([Tree([1, 2]), Tree([2, 1])]))
	words = [api.Str(s) for s in ("b", "a", "b")]
	sequence = Key((Tree(words), words))
	words.clear()
	check(len(round_trip(api.key_sequences, sequence).clone()[1]) == 3, "vector retains order and repeats")
	a, b = api.Tagged(1, api.Str("first")), api.Tagged(1, api.Str("second"))
	check(a != b and Key(a) == Key(b) and api.tagged_map({Key(a): 8})[Key(b)] == 8, "custom equality")
	other = api.Tagged(2, api.Str("other"))
	ordered = round_trip(api.tagged_keys, Tree([Key(a), Key(other), Key(b)]))
	check([k.clone() for k in ordered] == api.tagged_tree([a, other, b]) == [other, b], "custom Ord and duplicates")
	check(round_trip(api.tagged_outers, Key(api.TaggedOuter(a, 5))) == Key(api.TaggedOuter(b, 5)), "nested custom key")
	check(round_trip(api.tag_choices, Key(api.TagChoice.Left(3))) == Key(api.TagChoice.Right(3)), "custom data enum")
	check(round_trip(api.tag_aliases, Key(api.TagAlias.FIRST)) == Key(api.TagAlias.SECOND), "custom plain enum")
	round_trip(api.tag_pairs, Key((a, api.ArrayTaggedx2([Key(a), Key(b)]))))
	point = round_trip(api.key_arrays, api.ArrayU32x2([1, 2]))
	round_trip(api.key_nested, Tree([TreeMap([(point, PathKey("a/b"))])]))
	round_trip(api.key_points, Key([point, None]))
	unbounded = api.BoundU64(api.Bound.UNBOUNDED, 1)
	limit = api.BoundsU64(unbounded, unbounded)
	check(round_trip(api.key_limits, Key(limit)).clone().start.value == 0, "canonical bounds")
	fails(TypeError, lambda: Tree([(1, [2])]))
	block = array.array("I", [2, 1, 2])
	key = Key(memoryview(block))
	block[0] = 3
	key.clone()[0] = 7
	check(round_trip(api.key_blocks, key).clone().tolist() == [2, 1, 2], "numeric snapshot")
	round_trip(api.key_vectors, Tree([key, Key(block)]))
	v4 = SocketAddrV4("127.0.0.1", 80)
	v6 = SocketAddrV6.from_tuple(("0:0::1", 80))
	check(v6 == SocketAddrV6.from_tuple(("::1", 80, 0, 0)), "canonical socket")
	round_trip(api.key_sockets, v6)
	round_trip(api.key_sockets_v4, v4)
	fails(TypeError, lambda: api.key_sockets_v4({v6}))
	fails(TypeError, lambda: api.key_sockets_v6({v4}))
	round_trip(api.key_sockets_v6, SocketAddrV6("::1", 80, 3, 4))
	round_trip(api.key_ips, ipaddress.IPv6Address("::1"))
	round_trip(api.key_bytes, b"abc")
	round_trip(api.key_fixed, api.ArrayU8x4(b"data"))
	round_trip(api.key_numbers, (api.Duration(1, 2), api.NonZero(3), 2**128-1, -(2**127)))
	round_trip(api.key_tuple, Key((block, rust2_std.Option(None), rust2_std.Ok(2), v6)))
	check(len(api.key_ranges({Key(range(0)), Key(range(2, 2))})) == 2, "empty ranges differ")
	check(len(api.key_bounds({Key(api.BoundU64(api.Bound.UNBOUNDED, i)) for i in (0, 1)})) == 1, "unbounded")
	data = bytearray(b"abc")
	view = memoryview(data)
	fields = api.KeyFields(["a//b", "a/b"], [("a//b", 1), ("a/b", 2)], array.array("I", [1, 2]), [a, b], ("0:0::1", 80), view, api.Duration(1, 2))
	frozen = Key(fields)
	view.release()
	fails(ValueError, lambda: Key(view))
	data.clear()
	fields.paths.clear()
	fields.point[0] = 8
	frozen.clone().point[0] = 9
	raw = round_trip(api.key_fields, frozen).clone()
	check(raw.paths == ["a/b"] and raw.names == [("a/b", 2)] and raw.tags == [b] and raw.bytes == b"abc" and raw.point[0] == 1 and raw.address == v6.to_tuple(), "record snapshot")
	for left, right in [(True, 1), (api.Duration(1, 2), (1, 2)), (api.ArrayU8x4(b"data"), b"data"), (api.NonZero(1), 1), (api.Str("x"), api.Scalar("x"))]:
		check(Key(left) != Key(right) and Tree([left]) != Tree([right]), "distinct key types")
	check(Key([1, 2]) != Key((1, 2)) and Key(array.array("B", b"a")) != Key(b"a") and Key(array.array("i", [1])) != Key(array.array("I", [1])), "ordered tags")
	for invalid in [1.0, {}, set(), api.Point(1, 2), array.array("f", [1]), memoryview(b"abcd")[::2], memoryview(b"abcd").cast("B", (2, 2))]:
		fails(TypeError, lambda: Key(invalid))
	for invalid in [range(0, 3, 2), api.Duration(-1), ipaddress.IPv6Address("::1%1")]:
		fails(ValueError, lambda: Key(invalid))
	for call, raw in [(api.path_keys, "a"), (api.path_sets, []), (api.path_maps, []), (api.key_blocks, block), (api.key_bytes, bytearray()), (api.key_sockets, ("::1", 80))]:
		fails(TypeError, lambda: call([raw]))
	fails(ValueError, lambda: api.ArrayU32x2([1]))
	fails(TypeError, lambda: api.ArrayU32x2([True, 2]))
	fails(ValueError, lambda: SocketAddrV6("::1%1", 0))
	fails(TypeError, lambda: SocketAddrV4("127.0.0.1", True))
	fails(ValueError, lambda: SocketAddrV4("localhost", 0))
	h1, h2 = [api.UniqueKey.new(api.Str("same")) for _ in range(2)]
	tree = Tree([h1, h2])
	check(len(tree) == 1 and next(iter(tree)) is h2, "last handle")
	api.unique_trees({tree})
	check(h1.name() == "same", "discarded handle stays live")
	fails(ValueError, lambda: hash(tree))
	api.unique_trees({Tree([h1, h1])})
	for call, make in [(api.key_handles, lambda h: h), (api.key_handle_lists, lambda h: Key([h])), (api.key_handle_pairs, lambda h: Key((h, block)))]:
		h = api.Key.new(api.Str("move"))
		k = make(h)
		alias = Key([h])
		check(alias.clone()[0] is h, "no hidden clone")
		mapping = TreeMap([(h, 1)])
		call({k})
		for stale in (k, alias, mapping):
			fails(ValueError, lambda: hash(stale))
	for call in (api.unique_keys, api.unique_map, api.unique_lists, api.key_handle_map):
		h = api.Key.new(api.Str("map")) if call is api.key_handle_map else api.UniqueKey.new(api.Str("map"))
		if call is api.unique_keys:
			result = next(iter(call({h})))
		elif call is api.unique_lists:
			result = next(iter(call({Key([h])}))).clone()[0]
		else:
			result = next(iter(call({h: 7})))
		fails(ValueError, lambda: hash(h))
		hash(result)
	query = api.Key.new(api.Str("shared"))
	index = api.KeyIndex.new({api.Key.new(api.Str("shared"))})
	check(index.contains(query) and index.contains(query), "borrowed handle and receiver")
	check(next(iter(api.shared_keys())) == query and api.shared_key_map()[query] == 7, "return-only Arc")
	bag = api.KeyBag.new(query)
	check(next(iter(api.key_bags({bag}))).key_get == api.Key.new(api.Str("shared")), "object wrapper")
	fails(ValueError, lambda: hash(bag))
	copy = api.CopyKey.new(7)
	left = api.IdKey(1, 1.25, "a", None)
	right = api.IdKey(1, 2.5, "b", copy)
	check(round_trip(api.id_keys, Key(right)).clone().ignored == 2.5, "custom float payload")
	check(Key(left) in api.id_keys({Key(right)}), "custom Rust equality")
	cached, live = (Key(([v], (3,))) for v in (left, right))
	check(cached == live and hash(cached) == hash(live) and live in {cached}, "cached and live nested hashes")
	key = Key(api.KeyRef(copy))
	check(round_trip(api.copy_keys, key).clone().key == copy and key.clone().key is copy, "shared Copy field")


def checks():
	"""What the transcript's script says only in Rust: Python's own errors and equality."""
	try:
		rust2_std.Loan()
		check(False, "Python makes no loan")
	except TypeError:
		pass
	try:
		api.Moment()
		check(False, "Python makes no opaque value")
	except TypeError:
		pass
	# What the transcript has no form for of the words borrowed inside what a method returns.
	lexicon = api.Lexicon.new()
	match [lexicon.either(n) for n in (1, 2, 4)]:
		case [rust2_std.Ok(word), rust2_std.Err(cow), None]:
			check((word, cow) == ("birch", "cedar"), "a borrow and a cow in a nested result")
		case other:
			check(False, f"a borrow and a cow in a nested result, not {other!r}")
	check(list(lexicon.pairs()) == [("cedar", "ash"), ("elm", "birch")], "a map of cows to borrows")
	book = api.Book.new(api.Str("title"), 1)
	for made in (api.Ref, api.RefMut, api.BookRef, api.BookRefMut, api.StrRef):
		try:
			made()
			check(False, "Python makes no borrow")
		except TypeError:
			pass
	check(book.same(book), "a method borrows a handle directly")
	# A draft borrows its ledger exclusively: the ledger refuses any other use meanwhile.
	ledger = api.Ledger.new()
	loan = ledger.edit()
	check(not hasattr(loan, "lines"), "a loan exposes no guard methods")
	with loan as draft:
		draft.lines()
		# lasting requires Draft<'static>.
		try:
			api.lasting(draft)
			check(False, "a scoped draft cannot satisfy a static lifetime")
		except RuntimeError:
			pass
		try:
			ledger.published()
			check(False, "a lent ledger refuses a read")
		except RuntimeError as e:
			check(str(e) == "Ledger.published: a handle is borrowed exclusively by the value Ledger.edit returned", repr(e))
	ledger.published()
	try:
		draft.lines()
		check(False, "an escaped guard must close on exit")
	except ValueError:
		pass
	try:
		with ledger.edit():
			raise LookupError
	except LookupError:
		pass
	ledger.published()
	# Each counter moves in, so a later call raises, naming no borrow an earlier call met.
	counters = api.counters([api.Str("x"), api.Str("y")])
	api.worth([counters[0]], [counters[1]])
	for counter in counters:
		try:
			counter.get()
			check(False, "a counter moved in is closed")
		except ValueError as e:
			check(str(e) == "Counter.get: a handle's value was moved out", repr(e))
	# A record compares a buffer passed in by its numbers, as Rust does, not by its own `==`.
	held = [api.Shadowed(Elementwise("i", items), 1, 2) for items in [[1, 2], [1, 2], [1, 3]]]
	check(held[0] == held[1] and not held[0] == held[2], "a record compares a buffer by its numbers")
	# A kept closure, called on another thread after the call that took it returned.
	check(api.Spawned.new(lambda: 7).join() == 7, "a kept closure runs on another thread")


def raises(exception, call, message=""):
	"""Whether `call` raises `exception` naming `message`."""
	try:
		call()
	except exception as e:
		return message in str(e)
	return False


def borrows():
	"""The borrows Rust returns, lends, and takes: what each allows, keeps, and refuses."""
	shelf = api.Shelf.new(api.Str("a"))
	shelf.add(api.Book.new(api.Str("emma"), 5))
	shelf.add(api.Book.new(api.Str("ulysses"), 9))
	first = shelf.book(0)
	check(type(first) is api.BookRef and isinstance(first, api.Ref), "a returned borrow is a Ref")
	check(first.pages() == 5 and first.title() == "emma" and str(first.title()) == "emma", "a borrow has its type's reads")
	check(not hasattr(first, "retitle"), "a shared borrow has no &mut self method")
	# A handle, its borrow, and its exclusive one each stand for a shared borrow.
	own = first.clone()
	check(type(own) is api.Book and own == first and first == own and first == shelf.book(0), "a borrow compares as its value")
	check(own.same(first) and first.same(own) and first.same(first), "a shared borrow takes either")
	check(raises(TypeError, lambda: own.same(shelf), "expected Book, got Shelf"), "a borrow of another type")
	check(raises(TypeError, lambda: api.pair_mut(first), "expected Shelf, got BookRef"), "another type's borrow")
	# A borrow moves nothing out of what lent it.
	check(raises(TypeError, lambda: shelf.add(first), "expected Book, got BookRef"), "a borrow owns no value to move")
	# An exclusive use of the lender ends the borrow, and what it lent.
	title = first.title()
	second = shelf.book_mut(1)
	check(type(second) is api.BookRefMut and isinstance(second, api.BookRef), "a &mut return is a RefMut")
	check(raises(ValueError, first.pages, "Book.pages: ") and raises(ValueError, title.clone), "a lender's &mut use ends what it lent")
	second.retitle(api.Str("finnegans"))
	lent = second.title()
	check(lent == "finnegans", "an exclusive borrow lends too")
	second.retitle(api.Str("wake"))
	check(raises(ValueError, lent.clone) and own.same(own) and shelf.book(1).title() == "wake", "and ends it")
	a, b = api.pair_mut(shelf)
	a.retitle(api.Str("a"))
	b.retitle(api.Str("b"))
	check([str(r.title()) for r in (a, b)] == ["a", "b"], "two disjoint exclusive borrows")
	# Each keeps its lender, however long the chain, and only what owns something.
	kept = weakref.ref(shelf)
	step_ref = weakref.ref(chained := shelf.book(0))
	title = chained.title()
	del shelf, first, second, lent, a, b, chained
	check(title == "a" and kept() is not None and step_ref() is None, "a borrow keeps its owner alone")
	del title
	check(kept() is None, "the last borrow frees its lender")
	thin, thick = api.Book.new(api.Str("x"), 1), api.Book.new(api.Str("y"), 2)
	owners = [weakref.ref(thin), weakref.ref(thick)]
	either = api.thicker(thin, thick)
	del thin, thick
	check(either.pages() == 2 and all(o() is not None for o in owners), "a borrow of two keeps both")
	either = api.thicker(either, either)
	check(either.pages() == 2 and all(o() is not None for o in owners), "through a borrow too")
	del either
	check(all(o() is None for o in owners), "and frees both")
	check(api.classic().title() == "iliad", "a static borrow has no lender")
	# An absent borrow, one beside others, and one that is an error.
	shelf = api.Shelf.new(api.Str("b"))
	check(shelf.find(api.Str("none")) is None and shelf.first_title() is None, "no borrow")
	x, y = api.Book.new(api.Str("x"), 1), api.Book.new(api.Str("y"), 2)
	left, right, pages = api.catalog(x, y, False)
	check((left.title(), right.title(), pages) == ("x", "y", 1), "borrows in a tuple")
	try:
		api.catalog(x, y, True)
		check(False, "a borrowed error raises")
	except api.BookRefException as e:
		check(type(e.error) is api.BookRef and e.error == y, "its exception holds the borrow")

	# A value Python holds is lent by a conversion, for its `with` alone.
	label = api.Label(api.Str("first"), None, None)
	check(raises(TypeError, lambda: api.label_name(label), "expected LabelRef, got Label"), "a lender must outlast its call")
	loan = label.as_ref()
	check(type(loan) is api.Loan and not hasattr(loan, "clone"), "a conversion waits for its with")
	with loan as borrowed:
		check(borrowed == label and borrowed.clone() == label, "a value's borrow copies out")
		check(str(borrowed) == str(label) and repr(borrowed) == repr(label), "a borrow prints as its value")
		name = api.label_name(borrowed)
		check(type(name) is api.StringRef and name == "first" and api.text_of(name) == "first", "a lent field")
		check(raises(TypeError, lambda: api.rename_label(borrowed, api.Str("x")), "expected LabelRefMut, got LabelRef"), "a shared borrow is not exclusive")
	check(raises(ValueError, borrowed.clone, "LabelRef is closed") and raises(ValueError, name.clone), "a loan ends what it lent")
	check(raises(ValueError, loan.__enter__), "a loan is entered once")
	with label.as_mut() as edited:
		before = api.label_name(edited)
		api.rename_label(edited, api.Str("second"))
		check(raises(ValueError, before.clone) and edited.clone().name == "second", "a change through an exclusive borrow")
	check(label.name == "first", "the value converted never changes")
	with api.str_as_ref(api.Str("two words")) as text_ref:
		check(api.first_word(text_ref) == "two", "a lent word")
		check(raises(TypeError, lambda: api.first_word(label), "expected StrRef, got Label"), "and of text alone")
	with api.slice_u8_as_ref(bytearray(b"abc")) as bytes_ref:
		check(data(api.head(bytes_ref, 2).clone()) == b"ab", "lent bytes")
	# A value's method lends a tuple, an option and an error from its receiver.
	with api.Label(api.Str("red cedar"), None, None).as_ref() as cedar:
		first, rest = cedar.words()
		check(type(first) is api.StrRef and (first, rest) == ("red", "cedar"), "a method lends a tuple from its receiver")
		check(api.first_word(rest) == "cedar", "what a method lent lends on")
	check(raises(ValueError, first.clone, "LabelRef is closed") and raises(ValueError, rest.clone), "a loan ends what its methods lent")
	check(raises(ValueError, cedar.words, "LabelRef is closed"), "a closed borrow's method lends nothing")
	with api.Label(api.Str("ash"), None, None).as_ref() as ash:
		check(ash.words() == ("ash", None), "an optional borrow is None")
	with api.Label(api.Str(""), None, None).as_ref() as blank:
		try:
			blank.words()
			check(False, "an error lent from the receiver raises")
		except api.StringRefException as e:
			error = e.error
			check(type(error) is api.StringRef and error == "", "its exception holds the borrow")
	check(raises(ValueError, error.clone, "LabelRef is closed"), "and the borrow ends with its lender")
	# A method that changes a record hands it back beside what it lends from its argument.
	walk = api.Walk(0, api.Str(""))
	check(raises(TypeError, lambda: walk.feed(api.Str("one two")), "expected StrRef, got Str"), "fed text must outlast its call")
	with api.str_as_ref(api.Str("one held it")) as fed:
		walked, rest = walk.feed(fed)
		check(walked == api.Walk(1, api.Str("one")) and rest == "held it", "a method changes its record and lends from its argument")
		check(walk == api.Walk(0, api.Str("")), "the record passed never changes")
		again, last = walked.feed(rest)
		check(again == api.Walk(2, api.Str("held")) and last == "it", "what it lent feeds it again")
	check(raises(ValueError, rest.clone) and raises(ValueError, last.clone), "a loan ends all that was fed from it")
	check(raises(ValueError, lambda: walk.feed(fed), "StrRef is closed"), "ended text feeds nothing")
	# A list of records holding handles moves in with them, and lends one.
	near, far = api.Mark.of(3), api.Mark.of(1)
	with api.slice_seat_into_ref([api.Seat(far, 9), api.Seat(near, 2)]) as seats:
		check(raises(ValueError, near.count) and raises(ValueError, far.count), "the handles a lent list holds move")
		front = api.front_seat(seats)
		check(type(front) is api.SeatRef and front.count() == 3, "a list lends what it holds")
		seat = front.clone()
		check(seat.row == 2 and seat.mark.count() == 3, "a lent record copies out, handle and all")
	check(raises(ValueError, front.count, "SliceSeatRef is closed") and seat.count() == 3, "a copy outlives the loan")
	check(raises(ValueError, lambda: api.front_seat(seats), "SliceSeatRef is closed"), "an ended list lends nothing")
	with api.slice_seat_into_ref([]) as seats:
		check(api.front_seat(seats) is None, "an empty list lends no seat")
	# One moved handle refuses the list, and leaves the others where they were.
	kept = api.Mark.of(5)
	check(raises(ValueError, lambda: api.slice_seat_into_ref([api.Seat(kept, 1), api.Seat(near, 2)]).__enter__()), "a moved handle is lent to nothing")
	check(kept.count() == 5, "a refused list moves no handle")
	# `&mut [u8]` and `&mut str` lend on as shared ones, and end at the next `&mut` use.
	scratch = api.Scratch.new(api.Str("ab cd"))
	raw = scratch.bytes_mut()
	check(type(raw) is api.SliceU8RefMut and isinstance(raw, api.RefMut) and isinstance(raw, api.SliceU8Ref), "a &mut [u8] is a RefMut")
	check(data(api.head(raw, 2).clone()) == b"ab", "bytes lent mutably lend on")
	text = scratch.text_mut()
	check(type(text) is api.StrRefMut and isinstance(text, api.RefMut) and isinstance(text, api.StrRef), "a &mut str is a RefMut")
	check(raises(ValueError, raw.clone) and raises(ValueError, lambda: api.head(raw, 2)), "bytes end at the next &mut use")
	word = api.first_word(text)
	check(word == "ab" and text == "ab cd", "text lent mutably lends on")
	raw, rest = scratch.parts_mut()
	check(raises(ValueError, text.clone) and raises(ValueError, word.clone), "text ends with what it lent")
	check(data(raw.clone()) == b"ab cd" and rest == "ab cd", "two disjoint halves live together")
	check(api.Scratch.new(api.Str("")).parts_mut() == (None, None), "no half")
	# One a text argument lends too ends with that argument's loan.
	with api.str_as_ref(api.Str("b ")) as mark, api.str_as_ref(api.Str("z")) as missing:
		check(raises(TypeError, lambda: scratch.bytes_past(api.Str("b ")), "expected StrRef, got Str"), "a mark must outlast its call")
		check(data(scratch.bytes_past(missing).clone()) == b"" and scratch.text_past(missing) is None, "nothing past no mark")
		raw = scratch.bytes_past(mark)
		check(data(raw.clone()) == b"cd", "bytes past a mark")
		rest = scratch.text_past(mark)
		check(rest == "cd" and raises(ValueError, raw.clone), "text past a mark")
	check(raises(ValueError, rest.clone), "a borrow of two ends with either")
	kept = weakref.ref(scratch)
	rest = scratch.text_mut()
	del scratch, raw, text, word
	check(rest == "ab cd" and kept() is not None, "text lent mutably keeps its lender")
	del rest
	check(kept() is None, "and frees it")
	# A loan nobody enters frees its value as it goes.
	loan = label.as_ref()
	del loan

	# Rust lends a callback a borrow, which has no `self` method, and ends with it.
	def edit(counter):
		check(type(counter) is api.CounterRefMut and not hasattr(counter, "into_label"), "a lent borrow")
		counter.add(2)
		check(counter.get() == 2, "a lent borrow's calls")
		edit.kept = counter
		return True

	registry = api.Registry.new(api.Counter.new(api.Str("c"), 0))
	registry.edit(edit)
	check(raises(ValueError, edit.kept.get, "CounterRefMut is closed"), "a lent borrow ends")

	# A future holds the borrow it took until it ends, though the loan ends first.
	async def held():
		channel = api.Channel.new()
		with api.str_as_ref(api.Str("tag")) as tag:
			tagged = channel.tagged(tag)
			waiting = asyncio.ensure_future(tagged)
			await asyncio.sleep(0)
		return await waiting

	# Nor need what lent the borrow be named, or its loan still be open.
	async def derived(leave):
		channel = api.Channel.new()

		def start():
			if leave:
				with api.str_as_ref(api.Str("two words")) as words:
					return channel.tagged(api.first_word(words))
			return channel.tagged(api.Book.new(api.Str("two"), 1).title())

		tagged = start()
		gc.collect()
		return await tagged

	check([asyncio.run(derived(leave)) for leave in (False, True)] == ["two two"] * 2, "a future keeps what lent its borrow")
	check(asyncio.run(held()) == "tag tag", "a future keeps what it borrowed")
	print("borrows ok")


class Elementwise(array.array):
	"""A buffer whose `==` compares item by item into an object of no truth, as numpy's does.
	A native buffer, since CPython before 3.12 takes no `__buffer__` written in Python."""

	def __eq__(self, other):
		return NoTruth()


class NoTruth:
	def __bool__(self):
		raise ValueError("the truth value of an array is ambiguous")


class Broken:
	"""A reader whose reads fail, as the transcript's: each seek lands at 0."""

	def readinto(self, buffer):
		raise OSError("broken")

	def seek(self, offset, whence=0):
		return 0


class Far:
	"""A reader of nothing, which seeks anywhere from its start, as Rust's `Cursor` does."""

	def readinto(self, buffer: memoryview, /) -> int:
		return 0

	def seek(self, offset: int, whence: int = 0, /) -> int:
		return offset


def futures():
	"""The futures' semantics beyond the transcript, each checked by an assertion."""
	channel = api.Channel.new()

	# The send lands from another thread while the receive waits.
	async def threaded():
		sender = threading.Thread(target=lambda: channel.send(b"blocked"))
		sender.start()
		payload = await asyncio.wait_for(channel.recv(), HANG)
		sender.join()
		check(text(payload) == "blocked", "recv returns the payload another thread sent")

	asyncio.run(threaded())

	loop = asyncio.new_event_loop()

	# Resumed on its loop, never inside the wake.
	got = None

	async def recv():
		nonlocal got
		got = text(await channel.recv())

	task = loop.create_task(recv())
	step(loop)
	check(got is None, "recv waits for a send")

	async def while_waiting():
		if lookups is not None:
			lookups.reset_mock()
		check(api.same_u64(2**64 - 1) == 2**64 - 1, "a callback-free call while recv waits")
		check(api.Plain.new(7, True).steps() == 7, "a callback-free loop and a trivial drop")
		if lookups is not None:
			lookups.assert_not_called()

	loop.run_until_complete(while_waiting())
	if lookups is not None:
		lookups.reset_mock()
	channel.send(b"then")
	if lookups is not None:
		lookups.assert_called()
	check(got is None, "recv never polls inside the wake")
	loop.run_until_complete(asyncio.wait_for(task, HANG))
	check(got == "then", "recv resumes with the payload")

	# A wake that lands while the future polls, before it returns pending, is kept: the
	# future polls again rather than waiting for a wake that already happened.
	check(loop.run_until_complete(asyncio.wait_for(api.yielded(7), HANG)) == 7, "a wake during the poll polls again")
	check(loop.run_until_complete(api.corner_later()) == (1, 1), "a future's borrowed tuple returns whole")
	# A future's error borrowing its argument crosses as its message, as `parse_cert`'s does.
	with api.str_as_ref(api.Str("cert")) as borrowed:
		parsed = loop.run_until_complete(api.parse_later(borrowed))
	check(parsed == 4, "a future with a borrowing error returns Ok")
	try:
		with api.str_as_ref(api.Str("")) as borrowed:
			loop.run_until_complete(api.parse_later(borrowed))
		check(False, "a future's borrowing error raises")
	except api.StringException as e:
		check(e.error == "malformed: ", "a future's borrowing error is its message")
	# A future returning a `Cow` that borrows its text owns it before the future ends.
	for unescape, escaped, plain, what in (
		(api.unescaped_later, "a\\b", "ab", "owned"),
		(api.unescaped_later, "plain", "plain", "borrowed"),
	):
		with api.str_as_ref(api.Str(escaped)) as borrowed:
			check(loop.run_until_complete(unescape(borrowed)) == plain, f"a future's {what} Cow crosses")
	check(loop.run_until_complete(api.unescaped_maybe(api.Str("c\\d"))) == "cd", "a future's optional Cow crosses")
	check(loop.run_until_complete(api.unescaped_maybe(None)) is None, "a future's absent Cow crosses")

	# A future whose error is an object: pending, then raising the handle its poll wrote,
	# whose kind reads where it was caught and which Rust then takes back by value.
	check(loop.run_until_complete(api.found_later(4)) == 8, "a fallible future returns Ok")
	missing = api._n.found_later(0)
	assert isinstance(missing, api._Future), "a future failing with an object pends"

	async def awaited(future: api._Future[int]) -> int:
		return await future

	try:
		loop.run_until_complete(asyncio.wait_for(awaited(missing), HANG))
		raise AssertionError("a future fails with an object")
	except api.IoErrorException as e:
		error = e.error
	try:
		api.attempt_io(0, api.Str(""), False)
		check(False, "attempt_io fails")
	except api.IoErrorException as e:
		check(error.kind() == e.error.kind() and repr(error.kind()) == "NotFound", "a future's object error reads its kind")
	check(api.failure_kind(error) == "NotFound", "a future's object error goes back to Rust")
	try:
		error.kind()
		check(False, "a future's object error moved back is closed")
	except ValueError:
		pass
	del missing, error

	# A value that is not Send stays on the thread that made it: a use elsewhere raises, and
	# its future polls on its thread alone. Freed elsewhere, it drops there at its next call.
	local = api.Local.new()
	shared = local.share()
	local.bump()
	check(shared.bump() == 2, "a shared local counts together")
	check(loop.run_until_complete(local.later()) == 3, "a local's future runs on its thread")
	check(loop.run_until_complete(api.local_later(5)) == 10, "a future that is not Send runs on its thread")
	raised = []

	def elsewhere():
		try:
			local.bump()
		except RuntimeError as e:
			raised.append(str(e))

	thread = threading.Thread(target=elsewhere)
	thread.start()
	thread.join()
	check(raised == ["Local.bump: a value that is not Send is used on another thread than the one that made it"], "a local used elsewhere raises")
	before = api.locals_dropped()
	held = [local]
	del local
	free_elsewhere(held)
	check(api.locals_dropped() == before, "a local freed elsewhere waits for its thread")
	check(shared.bump() == 4 and api.locals_dropped() == before + 1, "a local freed elsewhere drops on its thread")

	# Made while a loop runs, one freed elsewhere drops on the loop's next turn, though the
	# loop calls nothing into Rust meanwhile.
	# One made with no loop running and freed elsewhere waits, until a value made while one
	# runs gives the thread its wake.
	early = [api.Local.new()]
	before = api.locals_dropped()
	free_elsewhere(early)
	check(api.locals_dropped() == before, "a local freed elsewhere with no wake waits")

	async def idle() -> None:
		before = api.locals_dropped()
		held = [api.Local.new()]
		await asyncio.sleep(0)
		await asyncio.sleep(0)
		check(api.locals_dropped() == before + 1, "a drop queued before its thread's wake drains once it is set")
		before += 1
		freed = loop.create_future()
		free_elsewhere(held, lambda: loop.call_soon_threadsafe(freed.set_result, None))
		await freed
		check(api.locals_dropped() == before + 1, "a local freed elsewhere drops on its idle loop")

	loop.run_until_complete(idle())

	# In a loop of its own, whose thread has no wake yet, one made as the last call into Rust
	# has the wake already, so its drop waits for no other call.
	async def last() -> None:
		before = api.locals_dropped()
		held = [api.Local.new()]
		freed = asyncio.get_running_loop().create_future()
		free_elsewhere(held, lambda: freed.get_loop().call_soon_threadsafe(freed.set_result, None))
		await freed
		check(api.locals_dropped() == before + 1, "a local made by the last call drops on its idle loop")

	asyncio.run(last())

	# Cancelled between its wake and its poll, a receive loses nothing: the payload stays
	# for the next.
	called = False

	async def cancelled():
		nonlocal called
		await channel.recv()
		called = True

	task = loop.create_task(cancelled())
	step(loop)
	channel.send(b"kept")
	task.cancel()
	until(loop, task.done)
	check(not called and task.cancelled(), "a cancelled receive never resumes")
	payload = loop.run_until_complete(asyncio.wait_for(channel.recv(), HANG))
	check(text(payload) == "kept", "a cancelled receive loses nothing")

	# An object whose last reference goes while a call awaits on it is freed once the
	# call ends.
	other = api.Channel.new()
	sender = other.clone()
	task = loop.create_task(other.recv())
	step(loop)
	del other
	sender.send(b"held")
	got = loop.run_until_complete(asyncio.wait_for(task, HANG))
	check(text(got) == "held", "the call awaiting on an object holds it")

	# An awaitable from Rust is awaited once, as a coroutine is.
	later = channel.send_later(b"once")

	async def wait(awaitable):
		return await awaitable

	loop.run_until_complete(asyncio.wait_for(wait(later), HANG))
	try:
		loop.run_until_complete(wait(later))
		check(False, "a second await raises")
	except RuntimeError:
		pass
	check(text(loop.run_until_complete(asyncio.wait_for(channel.recv(), HANG))) == "once", "the send landed once")

	# Closed while a task awaits it parked, a future ends the await, rather than leave it
	# waiting for a wake that never comes.
	waiting = api._n.Channel_recv_ref(channel)
	check(isinstance(waiting, api._Future), "an empty channel's receive pends")
	task = loop.create_task(wait(waiting))
	step(loop)
	waiting.close()
	until(loop, task.done)
	check(isinstance(task.exception(), ValueError), "a future closed while awaited ends the await")

	# Python run while a closing future is freed, as by its drop's callback, finds it ended.
	class Polls(api.Log):
		def log(self, level, line):
			return True

		def close(self):
			try:
				later.poll(api._n.Queue(loop))
				check(False, "a future polled while it is freed raises")
			except ValueError:
				pass

	later = api.log_later(Polls())
	later.close()

	# A future closed by what its own poll runs is freed once that poll returns, which
	# raises, and polls no more.
	class Closes(api.Log):
		def log(self, level, line):
			closing.close()
			return True

	closing = api.log_later(Closes())
	queue = api._n.Queue(loop)
	for polled_after in (False, True):
		try:
			closing.poll(queue)
			check(False, "a future closed as it polls raises")
		except ValueError as e:
			want = "ended" if polled_after else "closed while it polled"
			check(want in str(e), f"a future closed as it polls raises {want!r}, not {e!r}")

	# A waker woken from another thread calls back on its loop, once for wakes that land
	# before the loop gets to them.
	wakes = []
	waker = api.Waker(lambda: wakes.append(threading.get_ident()), loop)
	channel.notify(waker)
	sender = threading.Thread(target=lambda: channel.send(b"rung"))
	sender.start()
	sender.join()
	until(loop, lambda: wakes)
	check(wakes == [threading.get_ident()], "a waker calls back on its loop's thread")
	loop.run_until_complete(asyncio.wait_for(on_loop(), HANG))
	loop.run_until_complete(asyncio.wait_for(foreign(), HANG))
	loop.run_until_complete(asyncio.wait_for(polled(), HANG))
	loop.run_until_complete(asyncio.wait_for(kept(), HANG))
	loop.run_until_complete(asyncio.wait_for(streamed(), HANG))
	loop.close()
	reading()
	print("futures ok")


async def polled():
	"""A poll of a waiter, made of each poll's waker, of an awaitable Rust owns and lends it
	pinned: closed once it finishes, or once the future is dropped first."""
	gate = asyncio.get_running_loop().create_future()
	ran = []

	async def lent():
		await gate
		ran.append("lent")

	task = asyncio.ensure_future(api.Waiter.poll_future(lent()))
	for _ in range(3):
		await asyncio.sleep(0)
	check(not task.done() and not ran, "a polled future waits on the awaitable it owns")
	gate.set_result(None)
	await task
	check(ran == ["lent"], "a polled future finishes once its awaitable does")

	cancelled = []

	async def never():
		try:
			await asyncio.get_running_loop().create_future()
		except asyncio.CancelledError:
			cancelled.append(True)
			raise

	try:
		await asyncio.wait_for(api.Waiter.poll_future(never()), 0.05)
		check(False, "a polled future that never ends times out")
	except asyncio.TimeoutError:
		pass
	for _ in range(3):
		await asyncio.sleep(0)
	check(cancelled == [True], "dropping a polled future cancels the awaitable it owns")


class Drive:
	"""drive's closure, which only ever waits, or stops at once."""

	def __init__(self, stop):
		self.stop = stop

	def __call__(self, now, waiter):
		if self.stop:
			raise api.StringException(api.Str("stopped"))
		return None


async def kept():
	"""Closures Rust keeps past the call, which it lets go of once it drops them."""
	start = api.Moment.new(0, 1000)
	stopping = Drive(True)
	ref = weakref.ref(stopping)
	check(await api.drive(start, stopping) == "stopped", "a kept closure's error ends its future")
	del stopping
	gc.collect()
	check(ref() is None, "a finished future lets go of its closure")

	# Dropped before it finishes, it lets go of the closure it kept. Cancelled without
	# awaiting it, as a traceback through its frame would keep the closure.
	idle = Drive(False)
	ref = weakref.ref(idle)
	task = asyncio.ensure_future(api.drive(start, idle))
	for _ in range(3):
		await asyncio.sleep(0)
	check(not task.done(), "a drive that only waits pends")
	task.cancel()
	for _ in range(3):
		await asyncio.sleep(0)
	check(task.cancelled(), "a drive is cancelled")
	del idle, task
	gc.collect()
	check(ref() is None, "a dropped future lets go of its closure")

	# Refused at the call, before Rust takes it.
	try:
		await api.drive(start, 42)  # type: ignore[arg-type]
		check(False, "a value that is not callable is refused")
	except TypeError:
		pass

	# Called on Rust's own thread, after the call that took it returned.
	threads = []

	class Task:
		def __call__(self):
			threads.append(threading.get_ident())
			return 9

	task = Task()
	ref = weakref.ref(task)
	spawned = api.Spawned.new(task)
	del task
	check(spawned.join() == 9, "a spawned closure returns to Rust")
	gc.collect()
	check(threads != [threading.get_ident()] and ref() is None, "a spawned closure runs elsewhere, then is let go")

	# What a closure returns, Rust owns: a copy of a moment.
	later = start.after(7)
	calls = 0

	def ask(now, waiter):
		nonlocal calls
		calls += 1
		if calls == 1:
			return later
		check(now == later, "Rust's copy of a returned moment is its value")
		raise api.StringException(api.Str("done"))

	check(await api.drive(start, ask) == "done", "a closure's returned moment is Rust's own copy")
	check(later.millis() == 7, "a returned moment stays the caller's")


def reading():
	"""Readers Rust reads and seeks during the call."""
	data = bytes(range(256)) * 64
	file = io.BytesIO(data)
	tail, at = api.tail(file, 1000)
	check(bytes(tail) == data[-1000:] and at == len(data) - 1000, "a long tail reads in several reads")
	check(file.tell() == at, "Rust's seeks move the reader")

	with open(__file__, "rb") as opened:
		size = os.fstat(opened.fileno()).st_size
		tail, at = api.tail(opened, 10)
		check(len(tail) == 10 and at == size - 10, "a file opened for reading is a reader")

	class Seeks(io.BytesIO):
		def seek(self, offset, whence=0, /):
			if whence == os.SEEK_END:
				raise OSError("no end")
			return super().seek(offset, whence)

	try:
		api.tail(Seeks(b"abc"), 1)
		check(False, "a failed seek fails the call")
	except api.IoErrorException as e:
		check(str(e) == "no end", "a failed seek's message crosses")

	try:
		api.tail(object(), 1)  # type: ignore[arg-type]
		check(False, "a value with no readinto is refused")
	except TypeError:
		pass


class Countdown:
	"""An awaitable whose task steps `ready` times before it returns `output`, or raises
	`RuntimeError(raises)`, which says when it is freed, as `fixtures/api/examples/payloads.rs`'s
	`Countdown` says when it drops. Rust's polls of it are not its task's steps: any that
	pends at Rust's first poll is ready at its second, the end of its task waking Rust."""

	def __init__(self, name, ready, output=None, raises=None):
		self.name, self.ready, self.output, self.raises = name, ready, output, raises

	def __await__(self):
		for _ in range(self.ready - 1):
			yield
		if self.raises is not None:
			raise RuntimeError(self.raises)
		return self.output

	def __del__(self):
		print(f"drop {self.name}")


class Done(asyncio.Future):
	"""A future already done, which Rust's first poll finds ready, and which says when it is
	freed."""

	def __init__(self, name, output=None, raises=None):
		super().__init__()
		self.name = name
		if raises is None:
			self.set_result(output)
		else:
			self.set_exception(RuntimeError(raises))

	def __del__(self):
		print(f"drop {self.name}")
		super().__del__()


async def settled(name, awaitable, shown=lambda value: f" {value}"):
	"""Print what `awaitable` produces, or the message of the `RuntimeError` it raises, once
	each awaitable Rust dropped is freed: a few turns of the loop after Rust closes it."""
	try:
		line = f"{name} ok{shown(await awaitable)}"
	except RuntimeError as e:
		line = f"{name} error {e}"
	except api.ErrorException.Overflow:
		line = f"{name} timeout"
	for _ in range(8):
		await asyncio.sleep(0)
	print(line)


def payloads():
	"""`within` and the other functions generic over their input future's output, over
	awaitables of several outputs, each line as `fixtures/api/examples/payloads.rs` prints it
	natively. Each deadline is one Rust's polls reach as the native ones do: `late` never
	wakes Rust, so it runs out at its first poll, and `unit` is done before it."""

	def nothing(_):
		return ""

	async def run():
		await settled("value", api.within(3, Countdown("value", 2, 7)))
		await settled("late", api.within(0, Countdown("late", 1000, 1)))
		await settled("text", api.within(1, Countdown("text", 2, "moved")))
		await settled("unit", api.within(0, Done("unit")), nothing)
		await settled("awaited", api.awaited(Countdown("awaited", 2, 9)))
		await settled("awaited unit", api.awaited(Countdown("awaited unit", 2)), nothing)
		await settled("nested", api.awaited(api.awaited(Countdown("nested", 2, 4))))
		await settled("sent", api.awaited_send(Countdown("sent", 2, 6)))
		await settled("both", api.both(Countdown("first", 2, "dropped"), Countdown("second", 1, 5)))
		await settled("failed", api.within(3, Countdown("failed", 2, raises="boom")))
		await settled("got", api.within(3, Done("got", raises="boom")))

	asyncio.run(run())


def outputs():
	"""Functions taking a future of a concrete output, over coroutines of that output, each
	line as `fixtures/api/examples/outputs.rs` prints it natively: a `Result`'s error raises
	the exception it is the error of."""

	async def value(output):
		return output

	async def failed(error):
		raise api.ErrorException(error)

	async def run():
		print(f"widened {await api.widened(value(21))}")
		print(f"quoted {await api.quoted(value('moved'))}")
		home = api.Label(name=api.Str("home"), at=api.Point(x=1, y=-2), ttl=api.Duration(1, 500_000_000))
		print(f"located {await api.located(value(home))}")
		print(f"located {await api.located(value(api.Label(name=api.Str(''), at=None, ttl=None)))}")
		print(f"adopted {await api.adopted(value(api.Counter.new(api.Str('kept'), 41)))}")
		print(f"placed {await api.placed(value(api.Point(x=3, y=4)))}")
		print(f"placed {await api.placed(failed(api.Error.Underflow(by=5)))}")
		for outcome in [value(None), failed(api.Error.Overflow())]:
			try:
				print(f"verified ok {await api.verified(outcome)}")
			except api.ErrorException as e:
				print(f"verified error {e}")
		print(f"framed {await api.framed(value(bytes([1, 2, 3])))}")
		print(f"chunked {await api.chunked(value(bytes([255, 0])))}")
		print(f"spanned {await api.spanned(value(range(3, 7)))}")
		print(f"gauged {await api.gauged(value(api.NeedleF32(level=3.25)))}")
		def packet(seq):
			return api.Packet(seq, b"ab")

		def batch(seq):
			return api.PacketBatch(packet(seq), [api.Str("a"), api.Str("bc")], array.array("H", [1, 2, 3]))

		def fail(_):
			raise api.StringException(api.Str("oops"))

		print(f"packet {api.call_packet(lambda: packet(1))}")
		print(f"batch {api.call_batch(batch)} {api.call_batch(lambda _: None)} {api.call_batch(fail)}")

	asyncio.run(run())


async def foreign():
	"""Awaitables Rust polls as futures, each run as a task on the loop it was passed on."""
	ran = []

	async def ready():
		ran.append("ready")

	check(await api.after(ready(), 4) == 8 and ran == ["ready"], "Rust awaits a coroutine")

	finished: asyncio.Future[None] = asyncio.get_running_loop().create_future()
	finished.set_result(None)
	await api.within(0, finished)
	now, past = api.Stamp.from_millis(2**64 - 1), api.Stamp.from_millis(1)
	await api.within_at(now, past, finished)
	pending: asyncio.Future[None] = asyncio.get_running_loop().create_future()
	try:
		await api.within_at(now, past, pending)
	except api.ErrorException.Overflow:
		pass
	else:
		raise AssertionError("a pending future must lose at an expired deadline")
	await asyncio.sleep(0)
	check(pending.cancelled(), "the deadline cancels the supplied future")
	# A value that is itself a Rust future, done before the first poll, comes back as is,
	# never awaited in its place.
	inner = api.within(5, asyncio.sleep(0, 3))
	holding: asyncio.Future[typing.Awaitable[int]] = asyncio.get_running_loop().create_future()
	holding.set_result(inner)
	check(await api.awaited(holding) is inner, "a payload that is a Rust future returns as is")
	check(await inner == 3, "a Rust future a payload carried still runs")
	untaken: asyncio.Future[None] = asyncio.get_running_loop().create_future()
	try:
		await api.after(untaken, "not a u32")  # type: ignore[arg-type]
	except TypeError:
		pass
	else:
		raise AssertionError("a str is no u32")
	await asyncio.sleep(0)
	check(not untaken.cancelled(), "a call that fails before Rust takes a future leaves it alone")
	# Nor does Rust take it if the call then fails a check of its other arguments.
	moved = api.Counter.new(api.Str("moved"), 1)
	api.worth([moved], [])
	try:
		await api.after_counter(moved, untaken)
		check(False, "a counter moved in is closed")
	except ValueError:
		pass
	for _ in range(3):
		await asyncio.sleep(0)
	check(not untaken.cancelled(), "a call that fails a check leaves a future alone")
	untaken.cancel()

	# Rust waits on a coroutine that waits, which wakes it once it ends.
	gate = asyncio.get_running_loop().create_future()

	async def later():
		await gate
		ran.append("later")

	task = asyncio.ensure_future(api.after(later(), 5))
	for _ in range(3):
		await asyncio.sleep(0)
	check(not task.done() and ran == ["ready"], "Rust waits on a coroutine that waits")
	gate.set_result(None)
	check(await task == 10 and ran == ["ready", "later"], "a coroutine's end wakes Rust")

	# Given up on before it starts, a coroutine is closed, never run.
	try:
		await api.within(0, ready())
		check(False, "within gives up on a coroutine")
	except api.ErrorException as e:
		check(str(e) == "overflow", "within gives up on a coroutine")
	for _ in range(3):
		await asyncio.sleep(0)
	check(ran == ["ready", "later"], "a coroutine Rust gave up on before it started never runs")

	# Dropped while it runs, its task is cancelled.
	cancelled = []

	async def never():
		try:
			await asyncio.get_running_loop().create_future()
		except asyncio.CancelledError:
			cancelled.append(True)
			raise

	try:
		await asyncio.wait_for(api.within(1, never()), 0.05)
		check(False, "a coroutine that never ends times out")
	except asyncio.TimeoutError:
		pass
	for _ in range(3):
		await asyncio.sleep(0)
	check(cancelled == [True], "dropping a future Rust polls cancels its task")

	# Refused at the call, before Rust takes it: what is not awaitable, and a future of
	# another loop, which Rust's first poll could not start.
	try:
		await api.after(42, 1)  # type: ignore[arg-type]
		check(False, "a value that is not awaitable is refused")
	except TypeError:
		pass
	other = asyncio.new_event_loop()
	try:
		await api.after(other.create_future(), 1)
		check(False, "a future of another loop is refused")
	except ValueError:
		pass
	other.close()



async def on_loop():
	"""Wakes during a call on the running loop's own thread, which write no byte to its
	socket and dispatch once the call returns, beside wakes from other threads, which do."""
	channel = api.Channel.new()
	got = []

	async def recv():
		got.append(text(await channel.recv()))

	async def parked():
		task = asyncio.ensure_future(recv())
		await asyncio.sleep(0)
		return task

	def signaled():
		return wakeup.queue.signaled()

	async def settle():
		for _ in range(4):
			await asyncio.sleep(0)

	task = await parked()
	wakeup = api._wakeups[asyncio.get_running_loop()]
	channel.send(b"near")
	check(not got, "a wake on the loop's thread never resumes inside the call")
	check(not signaled(), "a wake on the loop's thread writes no byte")
	await task
	check(got == ["near"], "a wake on the loop's thread resumes the receive")

	task = await parked()
	sender = threading.Thread(target=lambda: channel.send(b"far"))
	sender.start()
	sender.join()
	check(signaled(), "a wake from another thread writes a byte")
	await task
	check(got == ["near", "far"], "a wake from another thread resumes the receive")

	# Before the first await, the call's poll with no waker leaves nothing to wake.
	early = channel.recv()
	channel.send(b"early")
	check(text(await early) == "early", "a send before the first await is received")

	# Cancelled after its wake, or before it, in the same step, a receive never resumes and
	# leaves the payload.
	for send_first in (True, False):
		task = await parked()
		if send_first:
			channel.send(b"kept")
			task.cancel()
		else:
			task.cancel()
			channel.send(b"kept")
		await settle()
		check(task.cancelled() and len(got) == 2, "a cancelled receive never resumes")
		check(text(await channel.recv()) == "kept", "a cancelled receive loses nothing")
	check(not signaled(), "wakes on the loop's thread wrote no byte")

	# Wakes that land before the loop gets to them call the waker once.
	wakes = []
	waker = api.Waker(lambda: wakes.append(1))
	for _ in range(2):
		channel.notify(waker)
		channel.send(b"rung")
	check(not wakes, "a waker is never called inside the call")
	check(not signaled(), "a waker's wakes on the loop's thread, with nothing parked, write no byte")
	await settle()
	check(wakes == [1], "wakes on the loop's thread call the waker once")
	await channel.recv()

	# Another export's `Waker`, whose node this one's extension does not know, wakes through
	# the C waker its node's `std_waker` gives; anything else with a node is no `Waker`.
	class Foreign:
		def __init__(self, node: typing.Any, waker: typing.Any) -> None:
			self.node, self.waker = node, waker

		def wake(self) -> None:
			self.node.wake()

		def std_waker(self) -> object:
			return self.waker(self.node)

	check(api.Waker is rust2_std.Waker and api.Duration is rust2_std.Duration, "the module's std types are rust2_std's")
	returned = api.Waiter.new(api.Waker(lambda: wakes.append(3))).waker()
	for node in (api.Waker(lambda: wakes.append(2))._node, returned._node):
		foreign = object.__new__(rust2_std.Waker)
		foreign._node = Foreign(node, lambda node: node.std_waker())
		channel.notify(foreign)
		channel.send(b"foreign")
		await channel.recv()
	await settle()
	check(sorted(wakes[1:]) == [2, 3], "another export's waker wakes through its own library")
	node.std_waker()
	# A capsule taken once is spent: taken again it would never wake.
	capsule = node.std_waker()
	foreign._node = Foreign(node, lambda node: capsule)
	channel.notify(foreign)
	for spent in (lambda node: capsule, lambda node: object()):
		foreign._node = Foreign(node, spent)
		try:
			channel.notify(foreign)
			check(False, "a node with no C waker to take is no Waker")
		except TypeError as e:
			check("expected Waker" in str(e), str(e))

	# Many receives, each woken once from the loop's thread or another, while both wake.
	channels = [api.Channel.new() for _ in range(64)]
	for _ in range(20):
		tasks = [asyncio.ensure_future(c.recv()) for c in channels]
		await asyncio.sleep(0)
		sender = threading.Thread(target=lambda: [c.send(b"far") for c in channels[1::2]])
		sender.start()
		for c in channels[::2]:
			c.send(b"near")
		payloads = await asyncio.gather(*tasks)
		sender.join()
		expected = ["near", "far"] * (len(channels) // 2)
		check([text(p) for p in payloads] == expected, "every receive resumes once with its payload")


def owned():
	"""What frees an object or bytes: its last reference going, or the cycle collector.
	Rust's bytes cross lent, until they and every view of them are released."""
	for n in range(1023, 1026):
		payload = bytes(i % 256 for i in range(n))
		packet = api.next_packet(api.Packet(1, payload))
		check(packet.seq == 2 and data(packet.payload) == payload, f"a record's {n} bytes cross both ways")
	freed = api.dropped()
	for n in range(1023, 1026):
		view = api.token_bytes(n, n)
		check(api.dropped() == freed, f"{n} bytes are lent, not copied")
		check(bytes(view) == bytes([n % 256]) * n, f"{n} bytes read back")
		view.release()
		freed += 1
		check(api.dropped() == freed, f"releasing {n} bytes frees them")
		view.release()
		check(api.dropped() == freed, f"releasing {n} bytes again frees nothing")
		try:
			bytes(view)
			check(False, f"released {n} bytes refuse a read")
		except ValueError:
			pass

	before = api.dropped()
	api.Token.new(3)
	api.token_bytes(4, 1025)
	check(api.dropped() == before + 2, "the last reference going frees at once")

	# A view kept past what it was read from keeps Rust's buffer.
	part = api.token_bytes(7, 1025)[1:]
	packet = api.next_packet(api.Packet(1, bytes(range(256)) * 5))
	payload = packet.payload
	del packet
	check(api.dropped() == before + 2, "a view keeps Rust's buffer")
	check(bytes(part) == bytes([7]) * 1024, "a slice outlives the bytes it was cut from")
	check(bytes(payload) == bytes(range(256)) * 5, "bytes outlive their record")
	del part
	check(api.dropped() == before + 3, "the last view going frees Rust's buffer")

	cycle = [api.Token.new(5), api.token_bytes(6, 1)]
	cycle.append(cycle)
	del cycle
	gc.collect()
	check(api.dropped() == before + 5, "the cycle collector frees what a cycle held")
	forwarding()
	released_mid_call()


def released_mid_call():
	"""Rust's bytes a call reads in place stay Rust's until it returns, though the view
	passed is released while the arguments are still being read."""
	kept = []

	def parts():
		before = api.dropped()
		with api.token_bytes(9, 2048) as view:
			yield view
		kept.append(api.dropped() == before)
		yield b"x"

	before = api.dropped()
	joined = bytes(api.joined(parts()))
	check(kept == [True], "a call keeps Rust's bytes it was passed a released view of")
	check(joined == bytes([9]) * 2048 + b"x", "a released view's bytes read back")
	check(api.dropped() == before + 1, "Rust's bytes drop once the call returns")
	print("owned ok")


def forwarding():
	"""Rust's bytes, read and passed back, cross in place: whole, sliced, kept while passed
	on, and in a record. The token's drop shows no copy stood in for them: it comes once,
	only when the last view of the bytes Rust put it in goes."""
	loop = asyncio.new_event_loop()
	channel = api.Channel.new()
	before = api.dropped()
	payload = api.token_bytes(3, 64)
	channel.send(payload)
	del payload
	payload = loop.run_until_complete(channel.recv())
	channel.send(payload[1:63])
	del payload
	payload = loop.run_until_complete(channel.recv())
	check(bytes(payload) == bytes([3]) * 62, "a slice of Rust's bytes crosses as itself")
	channel.send(payload)
	kept = loop.run_until_complete(channel.recv())
	del payload
	packet = api.next_packet(api.Packet(1, kept))
	del kept
	check(api.dropped() == before and len(packet.payload) == 62, "Rust's bytes cross back without a copy")
	del packet
	check(api.dropped() == before + 1, "Rust's bytes drop once, with their last view")
	# Bytes of Python's own cross copied once, and a view of Rust's only read stays theirs.
	packet = api.next_packet(api.Packet(1, bytearray(b"abc")))
	check(bytes(packet.payload) == b"abc", "a bytearray crosses copied")
	loop.close()


def values():
	"""The values Python's types bound: integers checked against their Rust type's range,
	durations and their conversions to and from `timedelta`, which raise rather than lose
	anything, a key hashing by Rust's `Hash`, a zero passed for a `NonZero`, which raises, and on Unix, a path whose bytes are not UTF-8, which crosses as `os.fsdecode` decodes it,
	and back as it came. Also a borrowed tuple, returned whole."""

	def raises(error, f, what):
		try:
			f()
			check(False, what)
		except error:
			pass

	source = bytearray(b"abc")
	snapshot = api.StaticBytes(memoryview(source))
	source[0] = 0
	check(api.Der.from_slice(snapshot).bytes() == b"abc", "StaticBytes snapshots its input")
	text = api.StaticStr(api.Str("abc"))
	check(text == api.StaticStr("abc") and snapshot == api.StaticBytes(b"abc"), "static snapshots compare by value")
	raises(TypeError, lambda: api.words(text), "StaticStr is no Str")
	raises(TypeError, lambda: api.len(snapshot), "StaticBytes is no byte buffer")
	raises(TypeError, lambda: rust2_std.Key(text), "StaticStr is no Rust key")
	raises(TypeError, lambda: rust2_std.Key(snapshot), "StaticBytes is no Rust key")
	raises(ValueError, lambda: api.StaticStr("\ud800"), "StaticStr rejects lone surrogates")
	raises(TypeError, lambda: api.Name.borrowed(api.Str("dynamic")), "only explicit text is interned")
	raises(TypeError, lambda: api.Der.from_slice(b"dynamic"), "only explicit bytes are interned")
	raises(ValueError, lambda: api.ArrayU8x4(b"abc"), "3 bytes are no [u8; 4]")
	raises(OverflowError, lambda: api.widths(2**64), "an int past u64 raises")
	raises(OverflowError, lambda: api.widths(-1), "a negative int for a u64 raises")
	raises(TypeError, lambda: api.title(1), "an int is no bool")
	raises(OverflowError, lambda: api.scaled(2**128, 1), "an int past u128 raises")
	raises(OverflowError, lambda: api.scaled(-1, 1), "a negative int for a u128 raises")
	# An i128 is an int of its range, both ends exact.
	check(api.negated_wide(-(2**127)) == -(2**127), "i128's min negates to itself")
	check(api.negated_wide(2**64) == -(2**64) and api.negated_wide(-1) == 1, "an i128 crosses its halves")
	raises(OverflowError, lambda: api.negated_wide(2**127), "an int past i128 raises")
	raises(OverflowError, lambda: api.negated_wide(-(2**127) - 1), "an int below i128 raises")
	# An array's length is checked once, where it converts, before Rust runs.
	raises(ValueError, lambda: api.sum_three(array.array("H", [1, 2])), "two items are no [u16; 3]")
	raises(ValueError, lambda: api.sum_three(array.array("H", [1, 2, 3, 4])), "four items are no [u16; 3]")
	# A Result inside a value is rust2_std's Ok or Err, and a `()` error rust2_std's exception.
	results = api.results(2)
	check(results == [rust2_std.Ok(0), rust2_std.Err("odd 1")], "a Result inside a list is Ok or Err")
	check(api.described([rust2_std.Err(api.Str("x")), rust2_std.Ok(5)]) == "[x] 5", "Ok and Err cross in")
	raises(TypeError, lambda: api.described([5]), "an int is no Result")
	# Their payloads are read-only, so one keeps its hash as a dict's key.
	key = rust2_std.Ok(1)
	raises(AttributeError, lambda: setattr(key, "value", 2), "an Ok's value is read-only")
	raises(AttributeError, lambda: setattr(rust2_std.Err(1), "error", 2), "an Err's error is read-only")
	raises(AttributeError, lambda: setattr(rust2_std.Option(1), "value", 2), "an Option's value is read-only")
	check({key: 1}[rust2_std.Ok(1)] == 1 and copy.copy(key) == key, "an Ok hashes and copies by its value")
	# A HashMap keyed by a str is a dict, compared by content whatever its order, and any
	# mapping passed in.
	counts = api.word_counts(api.Str("a b a c"))
	check(type(counts) is dict and counts == {"c": 1, "b": 1, "a": 2}, "a HashMap<String, u32> is a dict")
	check(api.count_of(types.MappingProxyType({api.Str("a"): 3}), api.Str("a")) == 3, "any mapping is a HashMap")
	raises(TypeError, lambda: api.count_of([(api.Str("a"), 3)], api.Str("a")), "a list of pairs is no mapping")
	hash_collections()
	try:
		api.halve(7)
		check(False, "an odd half raises")
	except rust2_std.UnitException as e:
		check(e.error is None and str(e) == "()", "a () error holds None")
	# An Option inside another is rust2_std's, whose None stays apart from the outer one's.
	check(api.given(rust2_std.Option(None)) == "null", "Some(None) crosses")
	raises(TypeError, lambda: api.given(3), "an int is no Option inside an Option")
	# An Arc is its object's handle: an owned one moves into a new Arc, so it is closed after,
	# and one sharing an Arc stays open.
	board = api.Pinboard.new()
	check(not api.is_shared_pinboard(board, api.Str("x")), "an owned pinboard is no shared one")
	raises(ValueError, lambda: board.posts(), "an owned pinboard moved into its Arc")
	shared = api.shared_pinboard()
	check(api.is_shared_pinboard(shared, api.Str("y")) and "y" in shared.posts().split(","), "a shared pinboard stays open")
	raises(RuntimeError, lambda: shared.clear(), "an Arc lends its pinboard only shared")

	# An object reclassed in Python is still what Rust made: its methods refuse it.
	stamp = api.Stamp.from_millis(5)
	stamp.__class__ = api.Moment
	raises(TypeError, lambda: stamp.millis(), "a Stamp reclassed as a Moment is no Moment")
	counter = api.Counter.new(api.Str("r"), 1)
	counter.__class__ = api.Berth
	raises(TypeError, lambda: counter.at(), "a Counter reclassed as a Berth is no Berth")

	# A list of numbers is any buffer of exactly its numbers, one dimension and contiguous,
	# and returns as an array of them.
	edges = api.Numbers.edges()
	check(type(edges.u32s) is array.array and edges.u32s.typecode == "I", "a u32 list is an array of 'I'")
	# A short one and a long one are made apart, from 16 KiB.
	for n in (0, 1, 2047, 2048, 5000):
		doubled = api.doubled_i64(array.array("q", range(n)))
		check(type(doubled) is array.array and doubled == array.array("q", range(0, 2 * n, 2)), f"{n} numbers return")
	raises(TypeError, lambda: api.sum_u32(array.array("i", [1])), "an i32 buffer is no u32 list")
	raises(TypeError, lambda: api.sum_u32(array.array("H", [1])), "a u16 buffer is no u32 list")
	raises(TypeError, lambda: api.sum_u32(b"\0\0\0\0"), "bytes are no u32 list")
	raises(TypeError, lambda: api.sum_u32([1]), "a list is no buffer")
	square = memoryview(struct.pack("=4I", 1, 2, 3, 4)).cast("B").cast("I", [2, 2])
	raises(TypeError, lambda: api.sum_u32(square), "a 2D buffer is no list")
	raises(BufferError, lambda: api.sum_u32(memoryview(array.array("I", [1, 2, 3, 4]))[::2]), "a strided buffer")
	check(api.sum_u32(memoryview(struct.pack("=2I", 5, 6)).cast("I")) == 11, "a memoryview cast to u32s is one")
	# The same numbers under another code of their width and kind, as numpy's may be.
	code = "L" if struct.calcsize("L") == 4 else "I"
	check(api.sum_u32(memoryview(struct.pack(f"={2}I", 5, 6)).cast(code)) == 11, "a buffer of another u32 code")
	n = api.Numbers.edges()
	n.some = None
	check(n.reversed().some is None, "a missing list is None")
	n.some = array.array("i")
	check(n.reversed().some == array.array("i"), "an empty list is not None")

	# A borrowed tuple is one C value, not one out per element.
	check(api.corner(True) == (1, 1), "a borrowed tuple returns whole")
	raises(api.ErrorException, lambda: api.corner(False), "a borrowed tuple's error raises")

	td = datetime.timedelta
	longest = api.Duration(2**64 - 1, 999_999_999)
	check(api.doubled_ttl(api.Duration(1, 5)) == api.Duration(2, 10), "a duration crosses")
	check(api.doubled_ttl(api.Duration(1, 5)) in {api.Duration(2, 10)}, "a returned duration hashes as one Python makes")
	check(api.doubled_ttl(longest) == longest, "the longest crosses")
	check(api.Duration(1, 2) < api.Duration(1, 3) < api.Duration(2), "durations order as Rust's")
	check(api.Duration.from_timedelta(td(days=1, microseconds=5)) == api.Duration(86_400, 5_000), "from a timedelta")
	check(api.Duration(86_400, 5_000).to_timedelta() == td(days=1, microseconds=5), "to a timedelta")
	check(api.Duration.from_timedelta(td.max).to_timedelta() == td.max, "timedelta's max round trips")
	raises(ValueError, lambda: api.Duration.from_timedelta(td(seconds=-1)), "a negative timedelta raises")
	raises(ValueError, lambda: api.Duration(0, 1).to_timedelta(), "a part of a microsecond raises")
	raises(OverflowError, lambda: api.Duration(2**64 - 1).to_timedelta(), "past timedelta's max raises")
	raises(ValueError, lambda: api.doubled_ttl(api.Duration(0, 10**9)), "a billion nanoseconds raises")
	raises(OverflowError, lambda: api.doubled_ttl(api.Duration(2**64)), "seconds past u64 raise")
	raises(OverflowError, lambda: api.doubled_ttl(api.Duration(-1)), "negative seconds raise")
	raises(TypeError, lambda: api.doubled_ttl(td(seconds=1)), "a timedelta is no Duration")
	raises(ValueError, lambda: api.next_hop(api.NonZero(0)), "a zero NonZero raises")
	raises(ValueError, lambda: api.farther_hop(api.PairNonZeroU16(api.NonZero(0), api.NonZero(1))), "a zero NonZero field raises")
	# Text, a char, and a NonZero are checked once, as the runtime's Str, Scalar, and NonZero
	# are made, and a call takes only those: one made bypassing the check still raises.
	raises(ValueError, lambda: api.Str("a\ud800"), "a lone surrogate is no Str")
	raises(TypeError, lambda: api.same_string("plain"), "a plain str is no Str")
	raises(ValueError, lambda: api.same_string(str.__new__(api.Str, "\udfff")), "a forged Str raises")
	check(api.same_string(api.Str("é")) == "é" and type(api.same_string(api.Str(""))) is api.Str, "text crosses as a Str")
	for text in ["", "ab", "\ud800"]:
		raises(ValueError, lambda: api.Scalar(text), f"{text!r} is no Scalar")
	raises(TypeError, lambda: api.same_char("é"), "a plain str is no Scalar")
	raises(TypeError, lambda: api.Scalar(b"a"), "bytes are no Scalar")
	raises(TypeError, lambda: api.Str(None), "None is no Str")
	raises(TypeError, lambda: api.NonZero(1.5), "a float is no NonZero")
	check(api.made(2, lambda n: f"{n}x") == "2x", "a closure hands back a plain str")
	raises(TypeError, lambda: api.same_char(str.__new__(api.Scalar, "ab")), "a forged Scalar of two raises")
	raises(ValueError, lambda: api.same_char(str.__new__(api.Scalar, "\ud800")), "a forged surrogate Scalar raises")
	check(type(api.same_char(api.Scalar("é"))) is api.Scalar, "a char crosses as a Scalar")
	raises(TypeError, lambda: api.next_hop(7), "a plain int is no NonZero")
	raises(ValueError, lambda: api.next_hop(int.__new__(api.NonZero, 0)), "a forged zero NonZero raises")
	hop = api.next_hop(api.NonZero(7))
	check(hop == 8 and type(hop) is api.NonZero, "a NonZero crosses as a NonZero")
	key = api.Key.new(api.Str("a"))
	check(len({key, api.Key.new(api.Str("a")), api.Key.new(api.Str("b"))}) == 2, "equal keys are one set member")
	check(hash(api.Url.parse(api.Str("https://a/"))) == hash(api.Url.parse(api.Str("https://a/"))), "a URL hashes by Rust's Hash")

	# The module serves wasm32 too: what only wasm32 has raises on the host's library.
	check(api.pointer_bits(api.platform()) == api.pointer_bits(api.Platform.Native(64)) == 64, "the host is native")
	check(api.is_family(api.Family.NATIVE), "and of the native family")
	check(api.WORD == 2**64 - 1, "a 64-bit host has WORD")
	for f, what in [
		(api.wasm_only, "api_wasm_only"),
		(lambda: api.WASM_PAGE, "API_WASM_PAGE"),
		(lambda: api.pointer_bits(api.Platform.Wasm(32)), "api_Platform.Wasm"),
		(lambda: api.is_family(api.Family.WASM), "api_Family.Wasm"),
		(api.Page.default, "api_Page_default"),
		(lambda: repr(api.Page(size=1)), "api_Page_debug"),
		(lambda: repr(api.Booth(mark=api.Mark.of(1))), "api_Booth_debug"),
	]:
		try:
			f()
			check(False, f"{what} raises")
		except NotImplementedError as e:
			check(str(e) == f"{what}: it is not on this library's target", repr(e))

	if os.name == "posix":
		path = api.stray()
		check(os.fsencode(path) == b"\xff", "a path that is not UTF-8 keeps its bytes")
		check(api.parents([path, os.fsdecode(b"\xfe/\xff")])[1] == os.fsdecode(b"\xfe"), "and crosses back")
	check(bytes(api.Clash.String(api.Str("hi")).bytes()) == b"hi", "a method named as a builtin runs")
	# Names that differ only by trailing underscores, each reaching its own Rust: a name Python
	# spells as Rust does keeps it, whichever comes first.
	underscored = api.ClashUnderscored(new_=1, new=2, debug=3, default_=4)
	check(api.clash_underscored(underscored, api.ClashOp.DELETE, api.ClashChange.Set(new_=5, new=6)) == 2_561_234, "names apart by trailing underscores cross")
	check(
		api.clash_underscored_next(underscored, api.ClashChange.Set(new_=5, new=6))
		== (api.ClashUnderscored(new_=2, new=3, debug=4, default_=5), api.ClashChange.Set(new_=6, new=5)),
		"names apart by trailing underscores cross back",
	)
	check(api.clash_erased(Eraser()) == 123, "a callback's methods apart by a trailing underscore")
	check(api.ClashEscaped(new=3).delete() == 3 and api.ClashEscaped(new=3).delete_(1, 2) == 213, "methods apart by a trailing underscore")
	check(api.clash_erase_() == 2 and api.clash_erase() == 1, "functions apart by a trailing underscore")
	# Items whose Rust names end in `_`, so every C name joined to them keeps one `_`.
	notch = api.ClashNotch.new(3)
	check(notch.count() == 3 and notch.clone() == notch and hash(notch.clone()) == hash(notch), "a class named with a trailing underscore")
	check(api.ClashNotch.default() < notch, "a class named with a trailing underscore orders")
	check(str(notch) == "notch 3" and repr(notch) == "Notch_ { count: 3 }", "a class named with a trailing underscore prints")
	check(len(api.clash_notches(2)) == 2, "a list of a class named with a trailing underscore")
	check(api.clash_shifted(1, api.ClashShift.Up(2)) == 3 and api.clash_shifted(1, api.ClashShift.Down()) == 0, "an enum named with a trailing underscore")
	check(api.clash_shifted(5, api.ClashShift.Tag(2)) == 3, "a variant named as the tag")
	check(api.clash_counted(Count()) == 5, "a callback named with a trailing underscore")
	check(api.ClashStore.open_().open() == 7, "a static function and a method apart by a trailing underscore")
	print("values ok")


def calls():
	"""Calls Python makes straight into the extension, with no Python frame between, as a
	`def` of the same signature takes them: by position or keyword, raising its errors,
	with its docstring and the signature `inspect` reads."""
	import inspect

	def raises(f, message):
		try:
			f()
			check(False, message)
		except TypeError as e:
			check(str(e) == message, f"{e!r} is {message!r}")

	kinds = {
		(api.Counter, "get"): "method_descriptor",
		(api.Counter, "new"): "staticmethod",
		(api.Counter, "__repr__"): "method_descriptor",
		(api.Registry, "first_get"): "getset_descriptor",
		(api.Point, "offset"): "method_descriptor",
		(api.Channel, "send_later"): "method_descriptor",
		# An `async def` stays a coroutine function.
		(api.Gauge, "later"): "function",
	}
	for (cls, name), kind in kinds.items():
		got = type(inspect.getattr_static(cls, name)).__name__
		check(got == kind, f"{cls.__name__}.{name} is a {got}")
	check(type(api.has_text).__name__ == "builtin_function_or_method", "a function is the extension's")

	c = api.Counter.new(start=2, name=api.Str("c"))
	check(c.add(n=3) == 5 and c.sub(1) == 4, "a method takes its arguments by keyword")
	check(api.Point(1, 2).offset(dy=3, dx=4) == api.Point(5, 5), "a record's method takes keywords")
	check(api.has_text(note=api.Note.default()) is False, "a function takes keywords")
	check(api.Registry.new(first=c).edit(edit=lambda counter: True), "a closure passes by keyword")
	loop = asyncio.new_event_loop()
	check(loop.run_until_complete(api.halved(n=4)) == 2, "an async def takes keywords")
	channel = api.Channel.new()
	loop.run_until_complete(channel.send_later(payload=b"kw"))
	check(bytes(loop.run_until_complete(channel.recv())) == b"kw", "an eager future takes keywords")
	check(loop.run_until_complete(api.either_later(api.Str("ab"))) == 2, "a future owns an optional borrow")
	check(loop.run_until_complete(api.either_later(None)) == 0, "a future owns a None borrow")
	two, three = api.Counter.new(api.Str("two"), 2), api.Counter.new(api.Str("three"), 3)
	check(loop.run_until_complete(two.plus_later(three)) == 5, "a future holds an optional handle")
	check(loop.run_until_complete(two.plus_later(None)) == 2, "a future holds a None handle")
	loop.close()

	# C callers may pass no argument array at all for no arguments.
	import ctypes

	no_args = ctypes.pythonapi.PyObject_CallNoArgs
	no_args.restype, no_args.argtypes = ctypes.py_object, [ctypes.py_object]
	check(no_args(api.Note.default) == api.Note.default(), "a call with no argument array")

	raises(lambda: c.add(), "Counter.add() missing 1 required positional argument: 'n'")
	raises(lambda: c.add(1, 2), "Counter.add() takes 2 positional arguments but 3 were given")
	raises(lambda: c.add(1, n=2), "Counter.add() got multiple values for argument 'n'")
	raises(lambda: c.add(m=1), "Counter.add() got an unexpected keyword argument 'm'")
	raises(lambda: c.get(1), "Counter.get() takes 1 positional argument but 2 were given")
	raises(lambda: api.Counter.new(), "Counter.new() missing 2 required positional arguments: 'name' and 'start'")
	raises(lambda: api.has_text(1, 2), "has_text() takes 1 positional argument but 2 were given")

	check(str(inspect.signature(c.add)) == "(n)", "a bound method's signature")
	check(str(inspect.signature(api.Counter.new)) == "(name, start)", "a static method's signature")
	check(api.has_text.__doc__ == "Whether `note` has text, even empty.", "a function's docstring")
	check(api.Gauge.set.__doc__ == "Set the level each clone reads.", "a method's docstring")
	check(api.Counter.get.__doc__ is None, "a method without docs has no docstring")
	check(api.Registry.first_get.__doc__ is None, "a property without docs has no docstring")

	# A deprecated function warns at each call, as Python's own do, and still runs.
	import warnings

	with warnings.catch_warnings(record=True) as caught:
		warnings.simplefilter("always")
		knob = api.knob(api.Dial(level=3, before=0))
		dial = api.Dial(level=3, before=0).max()
		turned = api.Dial(level=3, before=0).turn(2)
		# An `async def`'s warns at its await.

		async def awaits():
			return await api.level_later(api.Dial(level=4, before=0))

		later = asyncio.run(awaits())
	warned = [(w.category, str(w.message), w.filename == __file__) for w in caught]
	check(
		warned
		== [
			(DeprecationWarning, "knob() is deprecated", True),
			(DeprecationWarning, "Dial.max() is deprecated: turn it by `LIMIT` with `Dial::turn`", True),
			(DeprecationWarning, "level_later() is deprecated: read its `level`", True),
		],
		f"deprecated calls warn at the caller: {warned}",
	)
	check(knob.level == 3 and dial == api.Dial(level=api.LIMIT, before=3), "a deprecated call runs")
	check(turned == api.Dial(level=5, before=3), "a turn")
	check(later == 4, "a deprecated future runs")
	print("calls ok")


def idioms():
	"""What Python code expects of a package: an error's exception per variant, weak
	references to objects and records, records `dataclasses` takes as its own, and an await
	off asyncio's loop refused with a message naming asyncio."""

	def raised(f):
		try:
			f()
		except Exception as e:
			return e
		check(False, f"{f} raises")

	# An enum's variants, each raised as its own subclass of the error's exception.
	c = api.Counter.new(api.Str("c"), 5)
	e = raised(lambda: c.add(2000))
	check(type(e) is api.ErrorException.Overflow, repr(type(e)))
	check(isinstance(e, api.ErrorException) and e.error == api.Error.Overflow(), "an overflow is the error's")
	check(type(e).__qualname__ == "ErrorException.Overflow", type(e).__qualname__)
	e = raised(lambda: c.sub(20))
	check(type(e) is api.ErrorException.Underflow and e.error == api.Error.Underflow(by=15), repr(e))
	check(not isinstance(e, api.ErrorException.Overflow), "an underflow is no overflow")
	try:
		api.divide(7, 0)
		check(False, "a division by zero raises")
	except api.ErrorException.Underflow:
		check(False, "a division by zero is no underflow")
	except api.ErrorException.Overflow:
		pass
	# Python makes the same subclass of a variant, as a closure raising it to Rust does.
	check(type(api.ErrorException(api.Error.Overflow())) is api.ErrorException.Overflow, "made by its variant")
	check(type(api.ErrorException.Underflow(api.Error.Underflow(by=1))) is api.ErrorException.Underflow, "made as itself")

	# An object that is an enum, whose fields no binding reads, raises by its variant too.
	for n, variant, text in [
		(0, api.FaultException.Busy, "busy"),
		(1, api.FaultException.Lost, "lost frame"),
		(2, api.FaultException.Late, "late by 7"),
	]:
		e = raised(lambda: api.jam(n))
		check(type(e) is variant and str(e) == text, f"{n}: {e!r} {e}")
		check(type(api.FaultException(e.error)) is variant, f"{n}: made by its variant")
	check(api.jam(3) == 3, "no fault")

	# Weak references to an object, an opaque value, a record, a variant, and a range's bound.
	for make in [
		lambda: api.Counter.new(api.Str("w"), 1),
		lambda: api.Stamp.from_millis(5),
		lambda: api.Point(1, 2),
		lambda: api.Error.Underflow(by=1),
		lambda: api.BoundU64(api.Bound.INCLUDED, 3),
	]:
		value = make()
		gone = []
		ref = weakref.ref(value, gone.append)
		check(ref() is value, f"{value!r} is weakly referenced")
		del value
		check(ref() is None and gone == [ref], "a weak reference dies with its referent")
	# An opaque value's item count, which CPython keeps beside its header, counts its bytes,
	# whatever its weak references.
	stamp = api.Stamp.from_millis(5)
	size = sys.getsizeof(stamp)
	ref = weakref.ref(stamp)
	check(sys.getsizeof(stamp) == size > type(stamp).__basicsize__, "a value's size counts its bytes alone")

	# A record is a dataclass to `dataclasses`, `copy`, and `match`, as `@dataclass` made it.
	# A subclass's fields are its record's, read first through either, and a dataclass may
	# subclass a record.
	class Hidden(api.Point):
		__match_args__ = ()

	check(dataclasses.asdict(Hidden(1, 2)) == {"x": 1, "y": 2}, "a subclass's own __match_args__")

	class Sub(api.Point):
		pass

	check(dataclasses.asdict(Sub(1, 2)) == {"x": 1, "y": 2}, "a subclass's fields")

	@dataclasses.dataclass
	class Tagged(api.Weighted):
		tag: str = ""

	tagged = Tagged(api.Score.of(1), 2, "t")
	check([f.name for f in dataclasses.fields(tagged)] == ["score", "weight", "tag"], "a dataclass subclass")
	weighted = api.Weighted(tagged.score, 2)
	check(weighted == api.Weighted(tagged.score, 2) and weighted != tagged and tagged != weighted, "== only its own class")
	p = api.Point(1, 2)
	check(dataclasses.is_dataclass(p) and [f.name for f in dataclasses.fields(api.Point)] == ["x", "y"], "fields")
	check(dataclasses.replace(p, x=5) == api.Point(5, 2) and p == api.Point(1, 2), "replace")
	check(dataclasses.asdict(api.Platform.Native(64)) == {"_0": 64}, "asdict")
	if sys.version_info >= (3, 13):
		check(copy.replace(p, y=7) == api.Point(1, 7), "copy.replace")
	check(copy.copy(p) == p and copy.copy(p) is not p, "copy")
	match api.Platform.Native(64):
		case api.Platform.Native(bits):
			check(bits == 64, "matched positionally")
		case _:
			check(False, "a variant matches its class")
	check(repr(api.Platform.Native(64)) == "Platform.Native(_0=64)", repr(api.Platform.Native(64)))
	check(p != api.Point(1, 3) and p != (1, 2) and api.Point.__eq__(p, (1, 2)) is NotImplemented, "eq")
	check(api.Platform.Native(64) != api.Platform.Wasm(64), "variants differ")
	check(api.Point.__hash__ is None, "a record is unhashable, as Rust's without Hash")

	# An await or a waker off a running asyncio loop names asyncio.
	coro = api.Local.default().later()
	e = raised(lambda: coro.send(None))
	check(type(e) is RuntimeError and "asyncio" in str(e) and "trio" in str(e), str(e))
	e = raised(lambda: api.Waker(lambda: None))
	check(type(e) is RuntimeError and "asyncio" in str(e), str(e))

	# `import *` reaches every export: a `pub fn _deprecated` too, which takes a trailing `_`
	# beside the module's own `_deprecated`, as `pub fn __all__` does beside the name Python
	# reserves, past `pub fn __all___`, which keeps its own, and each constant `__getattr__`
	# makes, but one the library's target lacks, whose read raises, such as wasm32's
	# `WASM_PAGE`; and no import: what the module binds without a leading `_` but its
	# `__future__` import.
	star = {}
	exec("from api import *", star)
	del star["__builtins__"]
	check(star["_deprecated_"](1) == 2, "a pub fn named with a leading underscore")
	check(star["__all____"](1) == 3, "a pub fn named as a name Python reserves")
	check(star["__all___"](1) == 4, "a pub fn named as the one Python reserves would take")
	public = {name for name in vars(api) if not name.startswith("_")} - {"annotations"}
	expected = public | {"_deprecated_", "__all___", "__all____"} | set(api._consts) - {"WASM_PAGE"}
	check(set(star) == expected, f"import * reaches the exports: {sorted(set(star) ^ expected)}")
	print("idioms ok")


def leaf():
	"""Calls proven to reach no user code keep the GIL; one that only looks like them
	releases it, which a hook Rust calls from another thread, which takes the GIL, proves:
	had the call kept it, the hook would deadlock against it."""
	plain = api.Plain.new(3, True)
	plain.n_set(4)
	check(plain.n_get == 4 and plain.on_get, "a leaf getter reads what a leaf setter wrote")
	check(plain == api.Plain.new(4, True) and plain != api.Plain.new(4, False), "a leaf equality")
	check(hash(plain) == hash(api.Plain.new(4, True)), "a leaf hash")
	plain.recount(5)
	check(plain.count() == 5, "a leaf method reads what a leaf method wrote")
	check(plain.steps() == 5, "a method that loops")
	wrapped = api.Wrapped.new(3)
	wrapped.n_set(4)
	check(wrapped.n_get == 4 and wrapped.count() == 4, "a leaf through a Deref")
	labeled = api.Labeled.new(api.Str("a" * 100))
	check(labeled == api.Labeled.new(api.Str("a" * 100)) and labeled != api.Labeled.new(api.Str("b")), "a leaf equality over a string")
	check(hash(labeled) == hash(api.Labeled.new(api.Str("a" * 100))), "a leaf hash over a string")
	check(labeled.label() == api.Str("a" * 100), "a leaf returning text it lends")
	# What it returns allocates a handle, or holds one.
	again = wrapped.again()
	check(again.n_get == 4 and again.again_if_on() is None, "a leaf returning a handle")
	on = api.Plain.new(6, True)
	check(on.again_if_on() == on, "a leaf returning an optional handle")
	check(on.fields() == api.PlainFields(n=6, on=True), "a leaf returning a record")
	check(on.state() == on.state() and on.state() != again.state(), "a leaf returning an enum")
	check(list(on.beside(api.Str("four"))) == [6, 4], "a leaf taking text and returning a list")
	check(on.visit() + 1 == on.visit(), "a leaf counting in a static")
	# Through a borrow its handle lent.
	tagged = api.Relabeled.new(api.Str("tag"))
	check(tagged.labeled().label() == api.Str("tag") and tagged.labeled() == api.Labeled.new(api.Str("tag")), "a leaf on a borrow")
	buffer = api.Buffer.new(100)
	buffer.blank()
	check(buffer.zeroed(), "a fill the caller sized")

	hooked = []
	api.hook(lambda: hooked.append(threading.get_ident()))
	# A derived equality over a field whose own is written by hand.
	check(api.Hooked.new(1) == api.Hooked.new(1), "a hooked equality")
	check(len(hooked) == 1 and hooked[0] != threading.get_ident(), "a hooked equality releases the GIL")
	# A hand-written equality that claims to be derived.
	check(api.Forged.new(1) == api.Forged.new(1), "a forged equality")
	check(len(hooked) == 2 and hooked[1] != threading.get_ident(), "a forged equality releases the GIL")
	# A getter of a value kept on its thread, after another thread freed one of its values:
	# the getter first drops that one, whose drop runs the hook.
	pinned = api.Pinned.new(5)
	free_elsewhere([api.Pinned.new(6)])
	check(len(hooked) == 2, "a value freed elsewhere waits for its thread")
	check(pinned.value_get == 5 and len(hooked) == 3, "a getter that drains releases the GIL")
	# A `Send` part it lends, whose getter and equality borrow it too, so drain the same.
	part = pinned.part()
	for use in [lambda: part.value_get == 5, lambda: part == part]:
		free_elsewhere([api.Pinned.new(6)])
		count = len(hooked)
		check(use() and len(hooked) == count + 1, "a use of a part that drains releases the GIL")
	count = len(hooked)
	check(api.Hooked.new(1).count() == 1 and len(hooked) == count + 1, "a hooked method")
	check(hooked[-1] != threading.get_ident(), "a hooked method releases the GIL")
	guarded = api.Guarded.new(2)
	check(guarded.n_get == 2 and guarded.count() == 2, "a hooked Deref")
	check(len(hooked) == count + 3, "a hooked Deref releases the GIL")
	# Each of the shapes above, reached by the same Deref.
	uses = {
		"handle": lambda: guarded.again().n_get == 2,
		"optional handle": lambda: guarded.again_if_on() is None,
		"record": lambda: guarded.fields().n == 2,
		"enum": lambda: guarded.state() != on.state(),
		"list": lambda: list(guarded.beside(api.Str("four"))) == [2, 4],
		"static": lambda: guarded.visit() > 0,
	}
	for name, use in uses.items():
		count = len(hooked)
		check(use() and len(hooked) == count + 1, f"a hooked {name} releases the GIL")
	# Bodies as short, whose glue runs a Clone or an Ord written by hand.
	tolled = api.Tolled.new(3)

	def ordered():
		with api.set_rung_as_ref([api.Rung(n=1), api.Rung(n=2)]) as rungs:
			return api.Tolled.rungs(rungs) == 2

	glue = {
		"Clone": lambda: [one.n() for one in tolled.alone()] == [3],
		"Ord": ordered,
	}
	for name, use in glue.items():
		count = len(hooked)
		check(use() and len(hooked) > count, f"glue running a hooked {name} releases the GIL")
	# Values freed first, so none runs a hook let go.
	del tolled, glue
	api.unhook()
	del part
	del pinned
	print("leaf ok")


def threads():
	"""The runtime's shared state used from many threads at once: each first use, an object's
	calls, its borrows, values made and freed, and futures on a loop per thread."""
	# Fewer rounds than a counter holds, `api::LIMIT`.
	n, rounds = 8, 100
	start = threading.Barrier(n)
	meter = api.Meter.default()
	counter = api.Counter.new(api.Str("shared"), 0)
	added = [0] * n
	refused = [0] * n
	failures = []
	# A buffer every thread rewrites whole while others copy it into calls.
	shared = bytearray(4096)

	async def wakes(channel):
		# Each payload sent from another thread while the receive waits.
		for i in range(10):
			sender = threading.Thread(target=channel.send, args=(bytes([i]),))
			sender.start()
			got = await asyncio.wait_for(channel.recv(), HANG)
			sender.join()
			check(data(got) == bytes([i]), "a receive gets what another thread sent")

	def run(k):
		try:
			start.wait()
			# First uses race: interned names, an enum's members, and the runtime's types.
			check([shape for _, shape, _ in api.rows([api.Point(1, 1), api.Point(1, 2)])] == [api.Shape.SQUARE, api.Shape.CIRCLE], "an enum's members")
			for _ in range(rounds):
				# A leaf on a shared object, which no call detaches from.
				meter.add(1)
				# Borrows of one object, which Rust refuses while an exclusive one runs, and an
				# exclusive one while any other does.
				try:
					check(counter.name() == "shared", "a shared borrow")
				except RuntimeError as e:
					# The add holding it is named unless it ended as the check met it.
					call, _, why = str(e).removesuffix(" by a running call of Counter.add").partition(": ")
					check(call in ("Counter.name", "StrRef.clone") and why == "a handle is borrowed exclusively", repr(e))
				except ValueError as e:
					# An add that ran since moved the name's lender on.
					check(str(e).startswith("StrRef.clone: a handle or borrow lent from another is invalid"), repr(e))
				try:
					counter.add(1)
					added[k] += 1
				except RuntimeError as e:
					check(str(e).removesuffix(" by a running call of Counter.add") == "Counter.add: a handle is already borrowed", repr(e))
					refused[k] += 1
				own = api.Counter.new(api.Str(f"own{k}"), k)
				check(own.get() == k and api.only(own)[0].get() == k, "an object moved through a call")
				check(api.Point(k, 1).offset(1, 1) == api.Point(k + 1, 2), "a record")
				check(data(api.boxed_tuple(bytes([k]))[0]) == bytes([k]), "bytes Rust returned")
				shared[:] = bytes([k]) * len(shared)
				for passed in [shared, memoryview(shared), memoryview(memoryview(shared))]:
					check(len(set(data(api.boxed_tuple(passed)[0]))) == 1, "a bytearray another thread rewrites crosses whole")
			asyncio.run(wakes(api.Channel.new()))
			check(api.Spawned.new(lambda: k).join() == k, "a kept closure called on another thread")
		except BaseException as e:
			failures.append(e)
			raise

	workers = [threading.Thread(target=run, args=(k,)) for k in range(n)]
	for worker in workers:
		worker.start()
	for worker in workers:
		worker.join()
	check(not failures, f"every thread finished: {failures!r}")
	check(meter.count() == n * rounds, "a leaf loses no update")
	check(counter.get() == sum(added) and sum(added) + sum(refused) == n * rounds, "each exclusive borrow either ran or was refused")
	print("threads ok")


def broken(which):
	"""Each breaks a contract, which must fail with a message naming it."""
	if sys.platform == "linux":
		# Non-dumpable, an expected abort writes no core and never starts the host's crash
		# handler. PR_SET_DUMPABLE is 4.
		import ctypes

		if ctypes.CDLL(None, use_errno=True).prctl(4, 0, 0, 0, 0) != 0:
			raise OSError(ctypes.get_errno(), "prctl")
	match which:
		case "moved":
			c = api.Counter.new(api.Str("c"), 0)
			c.into_label(None)
			c.get()
		case "boxed moved":
			tail = api.Node.new(1, None)
			api.Node.new(2, tail)
			tail.sum()
		case "outlived":
			meters = api.Meters.new()
			first = meters.first()
			meters.clear()
			first.count()
		case "lent kept":
			kept = []
			api.Registry.new(api.Counter.new(api.Str("c"), 0)).edit(lambda counter: kept.append(counter) or False)
			kept[0].get()
		# A thread holds the lent counter while converting an argument, which waits, the GIL
		# released, until the lend has ended; the call would then reach a freed handle.
		case "lent held":
			converting, ended = threading.Event(), threading.Event()

			class Slow:
				def __index__(self):
					converting.set()
					ended.wait()
					return 1

			def edit(counter):
				edit.thread = threading.Thread(target=counter.add, args=(Slow(),))
				edit.thread.start()
				converting.wait()
				return False

			api.Registry.new(api.Counter.new(api.Str("c"), 0)).edit(edit)
			ended.set()
			edit.thread.join()
		# An IPv6 address where Rust takes `SocketAddrV4`.
		case "family":
			api.nexts(("::", 1, 0, 0), ("::", 1, 0, 0))
		# An IPv6 address where Rust takes `Ipv4Addr`.
		case "ip family":
			api.next_ips(ipaddress.IPv6Address("::1"), ipaddress.IPv6Address("::1"))
		# An IPv6 address with a scope, which Rust's `IpAddr` has no room for.
		case "ip scope":
			api.flip(ipaddress.IPv6Address("fe80::1%3"))
		# A future Rust polls, cancelled by its owner rather than by Rust.
		case "foreign cancelled":

			async def cancel():
				gate = asyncio.get_running_loop().create_future()
				task = asyncio.ensure_future(api.after(gate, 1))
				await asyncio.sleep(0)
				gate.cancel()
				await task

			asyncio.run(cancel())
		case "callback threw":

			class Threw(api.Log):
				def log(self, level, line):
					raise RuntimeError("a log failed")

			api.emit(Threw(), bytes([1]))
		# A kept closure raising what is not its error, on Rust's own thread.
		case "kept threw":
			api.Spawned.new(lambda: 1 // 0).join()
		# A closure returning what Rust does not take.
		case "returned":
			api.made(1, lambda n: n)  # type: ignore[arg-type, return-value]
		# A reader keeping a slice of Rust's buffer, which would write it once it is gone.
		case "reader kept":

			class Keeps(io.BytesIO):
				def readinto(self, buffer, /):
					self.kept = buffer[1:]
					return super().readinto(buffer)

			api.tail(Keeps(b"abc"), 1)
		case _:
			raise ValueError(f"no case {which}")


def leaks():
	"""The other runs' checks, looped under a debug CPython: once two rounds warm the
	interpreter, five more leave its references and memory blocks exactly as they were."""
	check(hasattr(sys, "gettotalrefcount"), "leaks runs under a debug CPython")

	def counts():
		# Printed lines wait in the stream's buffer, and attribute lookups in the
		# interpreter's caches, until they fill.
		sys.stdout.flush()
		sys._clear_internal_caches()
		gc.collect()
		return sys.gettotalrefcount(), sys.getallocatedblocks()

	def rounds(n):
		for _ in range(n):
			for run in (script, checks, borrows, futures, owned, values, calls, idioms):
				run()

	with open(os.devnull, "w") as null, contextlib.redirect_stdout(null):
		rounds(2)
		first = counts()
		# Each measurement held is counted by the next one.
		before = counts()
		rounds(5)
		after = counts()
	held = [b - f for b, f in zip(before, first)]
	grown = [a - b for a, b in zip(after, before)]
	check(grown == held, f"five rounds left the references and blocks {before} as {after}")


def run_case(which):
	"""Runs the case `which`, `transcript` naming the script."""
	match which:
		case "transcript":
			script()
		case "leaks":
			leaks()
		case "futures":
			futures()
		case "payloads":
			payloads()
		case "outputs":
			outputs()
		case "owned":
			owned()
		case "values":
			values()
		case "calls":
			calls()
		case "checks":
			checks()
		case "borrows":
			borrows()
		case "leaf":
			leaf()
		case "idioms":
			idioms()
		case "threads":
			threads()
		case _:
			broken(which)


match sys.argv[1:]:
	case []:
		script()
	# Each case named after `batch`, in one interpreter, each after a line naming it, which
	# the test splits what they print by.
	case ["batch", *cases]:
		for which in cases:
			print(f"\x1ecase {which}")
			run_case(which)
	case [which]:
		run_case(which)
