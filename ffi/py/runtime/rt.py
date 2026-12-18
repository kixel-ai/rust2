# The runtime every generated Python module includes, which binds its own extension's types:
# the awaitable a future that pends is, the queue each event loop reads its wakes from, the
# node of a `Waker`, and what runs an awaitable Rust polls. Its names start with `_`, so no
# exported name clashes with them. What is the same in every export, `rust2_std`, it imports.


def _loan(value: _T) -> Loan[_T]:
	return Loan(value, _n.close_loan)


def _unwrap_ref(value: _T | Ref[_T] | RefMut[_T]) -> _T:
	"""Read the owned value represented by a checked borrow wrapper."""
	if _isinstance(value, (Ref, RefMut)):
		return _typing.cast(Ref[_T], value).value
	return value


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
			# Mypy narrows on an if statement using the unaliased sys.platform.
			import sys

			if sys.platform == "win32":
				family = _socket.AF_INET
			else:
				family = _socket.AF_UNIX
			sock = _socket.fromfd(fd, family, _socket.SOCK_STREAM)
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


def _node(wake: _typing.Callable[[], _object], loop: _asyncio.AbstractEventLoop | None) -> _n.Node:
	"""A `Waker`'s node, on the queue of `loop`, or the running one, whose wakes call `wake`."""
	w = _wakeup(_get_running_loop() if loop is None else loop)
	node = _n.Node(w.queue)
	w.wakers[node.token()] = wake
	return node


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
