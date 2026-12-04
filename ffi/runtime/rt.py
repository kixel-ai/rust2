# The runtime every generated Python module includes: the awaitable a future that pends
# is, the queue each event loop reads its wakes from, `Waker`, what runs an awaitable Rust
# polls, `Mut`, `ForeignReader`, `Duration`, and what each record shares. Its names start
# with `_` but `Waker`, `Mut`, `ForeignReader`, and `Duration`, so no exported name clashes
# with them.


class _Future(_n.Future, _typing.Generic[_T]):
	"""A Rust future its first poll left pending: awaiting it polls it on the running
	event loop until it finishes. Cancelling the awaiting task frees it, which cancels it in
	Rust and loses nothing, as does dropping it unawaited, and closing it while awaited
	makes the `await` raise `ValueError`. Like a coroutine, it is awaited once: a second
	`await` raises `RuntimeError`."""

	__slots__ = ()

	def __await__(self) -> _typing.Generator[_typing.Any, None, _T]:
		loop = _get_running_loop()
		w = _wakeup(loop)
		token = self.claim()
		try:
			while True:
				r = self.poll(w.queue)
				if r is not _PENDING:
					return _typing.cast(_T, r)
				parked = w.parked[token] = loop.create_future()
				yield from parked
		finally:
			w.parked.pop(token, None)
			self.close()


class _Wakeup:
	"""One event loop's wakes: Rust queues a token and writes a byte to a socket the loop
	reads, from any thread and without the GIL, and the loop resumes what each names. A wake
	during a call on the loop's own thread writes nothing: `_resume` dispatches it."""

	__slots__ = ("queue", "parked", "wakers", "pump", "__weakref__")

	def __init__(self, loop: _asyncio.AbstractEventLoop) -> None:
		self.queue = _n.Queue(loop)
		# The future each parked poll waits on, and each `Waker`'s callback, by token.
		self.parked: _dict[_int, _asyncio.Future[None]] = {}
		self.wakers: _dict[_int, _typing.Callable[[], _object]] = {}
		self.pump: _asyncio.Task[None] | None = None
		fd = self.queue.fileno()
		try:
			loop.add_reader(fd, self.dispatch, True)
		except _NotImplementedError:
			# A proactor loop, Windows' default, reads only through its own calls.
			sock = _socket.fromfd(fd, _socket.AF_INET if _sys.platform == "win32" else _socket.AF_UNIX, _socket.SOCK_STREAM)
			sock.setblocking(False)
			self.pump = loop.create_task(self._pump(loop, sock))

	async def _pump(self, loop: _asyncio.AbstractEventLoop, sock: _socket.socket) -> None:
		with sock:
			while True:
				await loop.sock_recv(sock, 64)
				self.dispatch(True)

	def dispatch(self, read: _bool) -> None:
		loop: _asyncio.AbstractEventLoop | None = None
		for token in self.queue.take(read):
			if token == 0:
				# Other threads freed values of this thread that are not Send.
				self.queue.drain()
				continue
			if token < 0:
				self.wakers.pop(-token, None)
				continue
			parked = self.parked.pop(token, None)
			if parked is not None and not parked.done():
				parked.set_result(None)
			wake = self.wakers.get(token)
			if wake is not None:
				if loop is None:
					loop = _get_running_loop()
				loop.call_soon(wake)


_wakeups: _weakref.WeakKeyDictionary[_asyncio.AbstractEventLoop, _Wakeup] = _weakref.WeakKeyDictionary()


def _resume() -> _n.Queue | None:
	"""Called once a call on the running loop's thread returns having woken some of its
	futures or wakers: schedule their dispatch as the loop's next callback, never inside
	the call, and return the queue it takes from."""
	loop = _get_running_loop()
	w = _wakeups.get(loop)
	if w is None:
		return None
	loop.call_soon(w.dispatch, False)
	return w.queue


def _drains() -> _n.Queue:
	"""The queue of the loop running here, which a free on another thread of a value this
	thread made that is not Send queues a drain on."""
	return _wakeup(_get_running_loop()).queue


def _wakeup(loop: _asyncio.AbstractEventLoop) -> _Wakeup:
	w = _wakeups.get(loop)
	if w is None:
		w = _wakeups[loop] = _Wakeup(loop)
	return w


class Waker:
	"""Wakes a future's poller: Rust may wake it from any thread, any number of times, and
	each wake calls `wake` on the event loop it was made on, never inside Rust's wake. Wakes
	that land before the loop gets to them call it once."""

	__slots__ = ("_node",)

	_node: _n.Node | _n.Returned

	def __init__(self, wake: _typing.Callable[[], _object], loop: _asyncio.AbstractEventLoop | None = None) -> None:
		w = _wakeup(_get_running_loop() if loop is None else loop)
		self._node = _n.Node(w.queue)
		w.wakers[self._node.token()] = wake

	def wake(self) -> None:
		"""Wake it, from any thread, as Rust does: one Rust returned wakes through Rust."""
		self._node.wake()


class _Pollable:
	"""An awaitable Rust polls as a future, from any thread: its first poll starts it as a
	task on the event loop running where it was passed, and the task calls `ended` once it
	finishes, unless Rust closed it first. A future already done, polled on its own loop,
	calls `ended` within that poll instead, so it wins even at an expired deadline. Rust
	closes it once it drops it, which cancels the task or a supplied future, started or not,
	or closes a coroutine never started. A call that fails before Rust takes it discards it,
	which closes a coroutine but leaves a supplied future alone. A task cancelled otherwise
	reaches `ended` as any raise does, which a payload carries and any other aborts on."""

	__slots__ = ("_awaitable", "_loop", "_supplied", "_task", "_closed")

	def __init__(self, awaitable: _typing.Awaitable[_object]) -> None:
		self._loop = _get_running_loop()
		# Refused at the call, before Rust takes it, rather than stranding Rust once started.
		if not _inspect.isawaitable(awaitable):
			raise _TypeError(f"{_type(awaitable).__name__} is not awaitable")
		# A supplied future may already be running when Rust drops it without polling.
		self._supplied: _asyncio.Future[_object] | None = awaitable if _asyncio.isfuture(awaitable) else None
		if self._supplied is not None and self._supplied.get_loop() is not self._loop:
			raise _ValueError("a future of another event loop")
		self._awaitable = awaitable
		self._task: _asyncio.Future[_object] | None = None
		self._closed = False

	def start(self, ended: _typing.Callable[[_asyncio.Future[_object]], _object]) -> None:
		# A completed future on this loop wins even at an expired Rust deadline.
		# Only its own loop may inspect it. A coroutine still starts on a later turn.
		if self._supplied is not None:
			try:
				loop = _asyncio.get_running_loop()
			except _RuntimeError:
				loop = None
			if loop is self._loop and self._supplied.done():
				ended(self._supplied)
				return
		self._loop.call_soon_threadsafe(self._run, ended)

	def _run(self, ended: _typing.Callable[[_asyncio.Future[_object]], _object]) -> None:
		if self._closed:
			return
		try:
			self._task = _asyncio.ensure_future(self._awaitable, loop=self._loop)
		except _BaseException as e:
			# `ended` takes it as it takes a task that raised.
			failed = self._loop.create_future()
			failed.set_exception(e)
			ended(failed)
			return
		self._task.add_done_callback(lambda task: None if self._closed else ended(task))

	def close(self) -> None:
		if not self._loop.is_closed():
			self._loop.call_soon_threadsafe(self._cancel)
		else:
			self._cancel()

	def discard(self) -> None:
		"""Let go of an awaitable the call never took, which Rust never owned."""
		self._closed = True
		if _asyncio.iscoroutine(self._awaitable):
			self._awaitable.close()

	def _cancel(self) -> None:
		self._closed = True
		task = self._task if self._task is not None else self._supplied
		if task is not None:
			task.cancel()
		elif _asyncio.iscoroutine(self._awaitable):
			self._awaitable.close()


class Mut(_typing.Generic[_T]):
	"""A value a call takes `&mut`, which Rust writes back into `value` once it returns,
	errors included."""

	__slots__ = ("value",)

	def __init__(self, value: _T) -> None:
		self.value = value


class ForeignReader(_typing.Protocol):
	"""A reader Rust reads and seeks during the call it is lent to, from any thread, one
	call at a time, as a binary file is, such as `open(path, "rb")` or `io.BytesIO`.
	`readinto` fills a `memoryview` of Rust's own buffer, released once it returns, and
	returns how many bytes it wrote, `0` only at the end; `seek` takes `os.SEEK_SET`,
	`SEEK_CUR`, or `SEEK_END` and returns the position from the start. An `OSError` either
	raises fails Rust's read or seek with its message; any other exception aborts."""

	def readinto(self, buffer: _memoryview, /) -> _int | None: ...

	def seek(self, offset: _int, whence: _int = 0, /) -> _int: ...


class Duration(_typing.NamedTuple):
	"""Rust's `Duration`, as it holds one: whole seconds below 2**64, and the nanoseconds past
	them, below a billion, which Rust checks a call's are. A `datetime.timedelta` holds only
	whole microseconds, and none past 999,999,999 days, so each conversion checks it loses
	nothing."""

	secs: _int
	nanos: _int = 0

	@_staticmethod
	def from_timedelta(delta: _datetime.timedelta) -> Duration:
		"""`delta`, raising `ValueError` if it is negative, which no Rust `Duration` is."""
		if delta < _datetime.timedelta(0):
			raise _ValueError(f"{delta!r} is negative, which no Rust Duration is")
		return Duration(delta.days * 86_400 + delta.seconds, delta.microseconds * 1_000)

	def to_timedelta(self) -> _datetime.timedelta:
		"""This as a `datetime.timedelta`, raising `ValueError` if it has a part of a
		microsecond, and `OverflowError` if it is past `timedelta.max`."""
		micros = self.nanos // 1_000
		if self.nanos % 1_000:
			raise _ValueError(f"{self!r} has a part of a microsecond, which no timedelta holds")
		return _datetime.timedelta(seconds=self.secs, microseconds=micros)


class _Const:
	"""A constant a class names, made anew each time it is read, as Rust makes it."""

	__slots__ = ("get",)

	def __init__(self, get: _typing.Callable[[], _object]) -> None:
		self.get = get

	def __get__(self, obj: _object, cls: _object = None) -> _object:
		return self.get()


class _Dataclass:
	"""A record class's `__dataclass_fields__` or `__dataclass_params__`, which `dataclasses`
	makes on the first read of either, so `dataclasses` takes a record, or a subclass of
	one, as the dataclass it was, while no record pays for `dataclasses` at import."""

	__slots__ = ("name",)

	def __init__(self, name: _str) -> None:
		self.name = name

	def __get__(self, obj: _object, cls: _type[_Record]) -> _object:
		import dataclasses

		# The record that declares the fields, which a subclass of it inherits. It is the first
		# this module made, as a subclass made elsewhere may set its own `__match_args__`.
		owner: _typing.Any = _Record
		for c in cls.__mro__:
			if c.__module__ == _Record.__module__ and "__match_args__" in c.__dict__:
				owner = c
				break
		hints = owner.__annotations__
		shape: _typing.Any = _type(owner.__name__, (), {"__annotations__": {name: hints[name] for name in owner.__match_args__}})
		shape = dataclasses.dataclass(shape, slots=True, weakref_slot=True)
		made = {name: _getattr(shape, name) for name in ("__dataclass_fields__", "__dataclass_params__")}
		# `_Record`'s own stay, as each record reads them.
		if owner is not _Record:
			for name, value in made.items():
				_type.__setattr__(owner, name, value)
		return made[self.name]


class _Record:
	"""What each record shares besides the `__init__` and `__eq__` it writes out as a
	dataclass would: a dataclass's `repr`, `__dataclass_fields__`, `__dataclass_params__`,
	and `__replace__`."""

	__slots__ = ()

	__match_args__: _typing.ClassVar[_tuple[_str, ...]] = ()
	if _typing.TYPE_CHECKING:
		__dataclass_fields__: _typing.ClassVar[_dict[_str, _dataclasses.Field[_typing.Any]]]
	else:
		__dataclass_fields__ = _Dataclass("__dataclass_fields__")
		__dataclass_params__ = _Dataclass("__dataclass_params__")

	def __repr__(self) -> _str:
		fields = ", ".join(f"{name}={_getattr(self, name)!r}" for name in self.__match_args__)
		return f"{_type(self).__qualname__}({fields})"

	def __replace__(self, /, **changes: _object) -> _typing.Self:
		import dataclasses

		return dataclasses.replace(self, **changes)
