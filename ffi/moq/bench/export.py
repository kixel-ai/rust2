# bench/export.c's cases through the generated Python, so the two differ by what CPython
# and the Python wrapper add. Each round runs twice, the first to warm CPython's caches.
# Each case prints its wall time and the process's CPU time, or under Valgrind, runs once
# for swole to count. Its argument is moq/bench/hooks.h's shared library.

import array
import asyncio
import ctypes
import sys
import threading
import time

import moq

hooks = ctypes.CDLL(sys.argv[1])
hooks.hooks_init.argtypes = [ctypes.c_char_p]
hooks.hooks_init.restype = ctypes.c_bool
hooks.hooks_start.argtypes = []
hooks.hooks_start.restype = None
hooks.hooks_stop.argtypes = [ctypes.c_char_p]
hooks.hooks_stop.restype = None
start_case = hooks.hooks_start
stop_case = hooks.hooks_stop
measured = hooks.hooks_init(b"ffi/moq/bench/export.py::python")

# A tenth under Valgrind, which counts every call exactly.
GROUPS = 100 if measured else 1000
FRAMES = 100
N = GROUPS * FRAMES
THREADS = 4
SIZES = [100, 1024, 16384, 65536, 1048576]


def now():
	"""Wall and process CPU nanoseconds."""
	return time.perf_counter_ns(), time.process_time_ns()


def per(start, n=N):
	"""Wall and CPU nanoseconds per call since `start`, over `n` calls."""
	wall, cpu = now()
	return (wall - start[0]) / n, (cpu - start[1]) / n


def begin():
	"""A case's start: now, and Valgrind counting from here."""
	start = now()
	start_case()
	return start


def end(start, name, n=N):
	"""The case `name`'s nanoseconds per call since `start`, over `n` calls."""
	stop_case(name)
	return per(start, n)


def concurrent(calls):
	"""Each of `calls`, a bound method, made N times on a thread of its own, all at once:
	wall nanoseconds per call on one thread, and CPU nanoseconds per call."""
	ready = threading.Barrier(len(calls) + 1)
	go = threading.Event()
	failures = []

	def work(call):
		ready.wait()
		go.wait()
		try:
			for _ in range(N):
				call()
		except BaseException as error:
			failures.append(error)

	threads = [threading.Thread(target=work, args=(call,)) for call in calls]
	for thread in threads:
		thread.start()
	ready.wait()
	begin = now()
	go.set()
	for thread in threads:
		thread.join()
	# A worker that died early would otherwise report a time for fewer than N calls.
	if failures:
		raise failures[0]
	wall, cpu = per(begin)
	return wall, cpu / len(calls)


def create_track(broadcast, name):
	"""A timed track named `name` on `broadcast`. It caches every group written to it until it
	is freed, as the broadcast's pool, which nothing polls, evicts none, so each case that
	writes groups writes them to a track of its own, freed once it ends: a round holds one
	case's frames at a time instead of every case's, about 2 GB."""
	return broadcast.create_track(name, moq.TrackInfo.default().with_timescale(moq.Timescale.MICRO))


async def throughput(broadcast, micros, size):
	"""Groups of 100 frames of `size` bytes written and each read back, its payload's first
	byte touched, in about 64 MiB and at least 300 frames, each group starting at the next
	of `micros`: megabytes a wall and a CPU second, and the next start."""
	groups = min(max((64 << 20) // (size * FRAMES), 3), 2000)
	frame = bytes(size)
	name = f"throughput[{size}]"
	track = create_track(broadcast, name)
	subscriber = await track.consume().subscribe(None)
	total = 0
	start = begin()
	for _ in range(groups):
		at = moq.Timestamp.from_micros(micros)
		micros += 1
		group = track.append_group(at)
		reader = await subscriber.recv_group()
		for _ in range(FRAMES):
			group.write_frame(at, frame)
			read = await reader.read_frame()
			with read.payload_get as payload:
				total += payload[0]
		group.finish()
	wall, cpu = end(start, name.encode(), groups * FRAMES * size)
	return (1e3 / wall, 1e3 / cpu), micros


def round(loop, measured):
	broadcast = moq.BroadcastInfo.new().produce()
	track = create_track(broadcast, "bench")
	frame = bytes(100)
	out = {}
	# Each group's start, in microseconds: a track's appended starts strictly increase, so
	# every group takes the next, and each frame of a group is written at its start, as
	# moq's own bench does.
	micros = 0

	start = begin()
	for _ in range(N):
		track.is_closed()
	out["call"] = end(start, b"call")

	# A bound method called in a loop, as bench/ffi/README.md timed BoltFFI's
	# `group.sequence()`, which a group's start has replaced. BoltFFI holds the GIL through
	# the call, where the export releases it so Rust may call Python back from another
	# thread.
	demanded = track.append_group(moq.Timestamp.from_micros(micros))
	micros += 1
	demand = demanded.demand()
	group_start = demand.start
	start = begin()
	for _ in range(N):
		group_start()
	out["getter"] = end(start, b"getter")

	# The handle call and the getter from THREADS threads: on one shared handle, then on a
	# clone each, a handle of its own to the same value. Valgrind runs one thread
	# at a time, which contends for nothing, so it skips them.
	if not measured:
		out["shared:call"] = concurrent([track.is_closed] * THREADS)
		out["own:call"] = concurrent([track.clone().is_closed for _ in range(THREADS)])
		out["shared:getter"] = concurrent([group_start] * THREADS)
		out["own:getter"] = concurrent([demand.clone().start for _ in range(THREADS)])
	demanded.finish()

	start = begin()
	for _ in range(N):
		track.largest()
	out["record"] = end(start, b"record")

	start = begin()
	for _ in range(N):
		track.info()
	out["object"] = end(start, b"object")

	# A primitive pub field read, which reaches no user code, so it keeps the GIL.
	info = track.info()
	start = begin()
	for _ in range(N):
		info.priority_get
	out["field"] = end(start, b"field")
	del info

	# Each frame stamped through a fresh timestamp, as a caller holding an int must.
	track = create_track(broadcast, "stamped")
	start = begin()
	for _ in range(GROUPS):
		group = track.append_group(moq.Timestamp.from_micros(micros))
		for _ in range(FRAMES):
			group.write_frame(moq.Timestamp.from_micros(micros), frame)
			micros += 1
		group.finish()
	out["stamped"] = end(start, b"stamped")

	# Each group's frames written at its start, converted once a group.
	track = create_track(broadcast, "write")
	start = begin()
	for _ in range(GROUPS):
		at = moq.Timestamp.from_micros(micros)
		micros += 1
		group = track.append_group(at)
		for _ in range(FRAMES):
			group.write_frame(at, frame)
		group.finish()
	out["write"] = end(start, b"write")
	del track

	async def reads():
		nonlocal micros

		# Each frame written, then read through an awaitable ready at its first poll, so it
		# never suspends.
		track = create_track(broadcast, "ready")
		subscriber = await track.consume().subscribe(None)
		last = None
		start = begin()
		for _ in range(GROUPS):
			at = moq.Timestamp.from_micros(micros)
			micros += 1
			group = track.append_group(at)
			reader = await subscriber.recv_group()
			for _ in range(FRAMES):
				group.write_frame(at, frame)
				last = await reader.read_frame()
			group.finish()
		out["ready"] = end(start, b"ready")

		# Each read awaited before its frame is written, so it pends, and the write's wake
		# resumes it through the loop.
		track = create_track(broadcast, "woken")
		subscriber = await track.consume().subscribe(None)
		start = begin()
		for _ in range(GROUPS):
			at = moq.Timestamp.from_micros(micros)
			micros += 1
			group = track.append_group(at)
			reader = await subscriber.recv_group()
			for _ in range(FRAMES):
				pending = asyncio.ensure_future(reader.read_frame())
				await asyncio.sleep(0)
				group.write_frame(at, frame)
				await pending
			group.finish()
		out["woken"] = end(start, b"woken")

		# One writer task, with one outstanding permit, for the whole reader loop.
		track = create_track(broadcast, "loop")
		subscriber = await track.consume().subscribe(None)
		start = begin()
		permits = asyncio.Queue(maxsize=1)

		async def write_loop():
			nonlocal micros
			for _ in range(GROUPS):
				at = moq.Timestamp.from_micros(micros)
				micros += 1
				group = track.append_group(at)
				for _ in range(FRAMES):
					await permits.get()
					group.write_frame(at, frame)
				await permits.get()
				group.finish()

		writer = asyncio.create_task(write_loop())
		for _ in range(GROUPS):
			reader = await subscriber.recv_group()
			for _ in range(FRAMES):
				permits.put_nowait(None)
				await reader.read_frame()
			permits.put_nowait(None)
		await writer
		out["loop"] = end(start, b"loop")
		del track, subscriber

		for size in SIZES:
			out[f"mbps:{size}"], micros = await throughput(broadcast, micros, size)
		return last

	last = loop.run_until_complete(reads())

	# The last frame's 100 bytes, lent without a copy, then released.
	start = begin()
	for _ in range(N):
		with last.payload_get as payload:
			payload[0]
	out["payload"] = end(start, b"payload")
	return out


def spike(loop):
	"""bench/ffi/README.md's rs.* spike: each container as today's copied value, then as a
	handle a newtype object stands in for, in ns per op, per element for the sized cases."""
	out = {}
	total = 0

	cur = moq.Mut(bytes())
	start = begin()
	for _ in range(N):
		moq.spike_fill_u8(cur, 100)
		total += cur.value[0]
	out["rs:fill8:copy"] = end(start, b"rs:fill8:copy")
	v8 = moq.SpikeVecU8.new()
	start = begin()
	for _ in range(N):
		moq.spike_fill_u8_in(v8, 100)
		total += v8.get(0)
	out["rs:fill8:handle"] = end(start, b"rs:fill8:handle")
	start = begin()
	for _ in range(N):
		moq.spike_fill_u8_in(v8, 100)
		total += v8.to_vec()[0]
	out["rs:fill8:bulk"] = end(start, b"rs:fill8:bulk")

	cur = moq.Mut(array.array("I"))
	start = begin()
	for _ in range(N):
		moq.spike_fill_u32(cur, 100)
		total += cur.value[0]
	out["rs:fill32:copy"] = end(start, b"rs:fill32:copy")
	v32 = moq.SpikeVecU32.new()
	start = begin()
	for _ in range(N):
		moq.spike_fill_u32_in(v32, 100)
		total += v32.get(0)
	out["rs:fill32:handle"] = end(start, b"rs:fill32:handle")
	start = begin()
	for _ in range(N):
		moq.spike_fill_u32_in(v32, 100)
		total += v32.to_vec()[0]
	out["rs:fill32:bulk"] = end(start, b"rs:fill32:bulk")

	for n in (10, 100, 10000):
		reps = N // n
		name = f"rs:iter:{n}:list"
		start = begin()
		for _ in range(reps):
			total += sum(moq.spike_make_u32(n))
		out[name] = end(start, name.encode(), reps * n)
		name = f"rs:iter:{n}:get"
		start = begin()
		for _ in range(reps):
			h = moq.spike_make_u32_vec(n)
			get = h.get
			for i in range(h.len()):
				total += get(i)
		out[name] = end(start, name.encode(), reps * n)
		name = f"rs:iter:{n}:bulk"
		start = begin()
		for _ in range(reps):
			h = moq.spike_make_u32_vec(n)
			total += sum(h.to_vec())
		out[name] = end(start, name.encode(), reps * n)

	for n in (100, 10000):
		reps = N // n
		name = f"rs:pass:vec:{n}:copy"
		start = begin()
		for _ in range(reps):
			v = moq.Mut(moq.spike_make_u32(n))
			moq.spike_bump_u32(v)
			total += moq.spike_sum_u32(v.value)
		out[name] = end(start, name.encode(), reps * n)
		name = f"rs:pass:vec:{n}:handle"
		start = begin()
		for _ in range(reps):
			h = moq.spike_make_u32_vec(n)
			moq.spike_bump_u32_vec(h)
			total += moq.spike_sum_u32_vec(h)
		out[name] = end(start, name.encode(), reps * n)
		name = f"rs:pass:map:{n}:copy"
		start = begin()
		for _ in range(reps):
			m = moq.Mut(moq.spike_make_map(n))
			moq.spike_bump_map(m)
			total += moq.spike_sum_map(m.value)
		out[name] = end(start, name.encode(), reps * n)
		name = f"rs:pass:map:{n}:handle"
		start = begin()
		for _ in range(reps):
			h = moq.spike_make_map_handle(n)
			moq.spike_bump_map_handle(h)
			total += moq.spike_sum_map_handle(h)
		out[name] = end(start, name.encode(), reps * n)

	async def batches():
		nonlocal total
		batches = N // 32
		reader = moq.SpikeReader.new(100)
		start = begin()
		for _ in range(batches):
			for at, payload, _ in await reader.read_batch(32):
				total += payload[0]
		out["rs:batch:owned"] = end(start, b"rs:batch:owned", batches * 32)
		batch = moq.SpikeBatch.new()
		start = begin()
		for _ in range(batches):
			await reader.read_batch_into(batch, 32)
			for i in range(batch.len()):
				batch.timestamp(i)
				total += batch.payload(i)[0]
		out["rs:batch:get"] = end(start, b"rs:batch:get", batches * 32)
		start = begin()
		for _ in range(batches):
			await reader.read_batch_into(batch, 32)
			for at, payload, _ in batch.to_vec():
				total += payload[0]
		out["rs:batch:bulk"] = end(start, b"rs:batch:bulk", batches * 32)

	loop.run_until_complete(batches())
	return out


# Under Valgrind, one round, which prints nothing: swole counts each case.
loop = asyncio.new_event_loop()
if measured:
	round(loop, True)
	spike(loop)
else:
	round(loop, False)
	spike(loop)
	for case, (wall, cpu) in (round(loop, False) | spike(loop)).items():
		print(f"{case}\t{wall}\t{cpu}")
loop.close()
