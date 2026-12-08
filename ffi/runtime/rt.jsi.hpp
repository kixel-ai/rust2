// The runtime every React Native binding's JSI module shares: values crossing between
// JavaScript and the C ABI, handles, bytes, futures as promises, and what JavaScript
// implements for Rust. rust2-ffi copies it into each module, inside the export's namespace,
// after the module names the export's C items: `c_buf` for `<prefix>_buf`, and so on.
//
// JavaScript runs on one thread, the runtime's, which every jsi value is touched on, on its
// own stack: a call Rust makes into JavaScript from another thread queues a task there and
// waits for its result, which that thread runs as it serves a call into Rust or, posted
// through the `CallInvoker` React Native gives the module, from its event loop.

namespace r {

namespace jsi = facebook::jsi;

// Run a job on the JavaScript thread, later.
using post_t = ::std::function<void(::std::function<void(jsi::Runtime &)>)>;

[[noreturn]] inline void fail(const ::std::string &what) noexcept {
#if defined(__ANDROID__)
	__android_log_write(ANDROID_LOG_FATAL, "rust2", what.c_str());
#endif
	::std::fputs(what.c_str(), stderr);
	::std::fputc('\n', stderr);
	::std::abort();
}

// What `rt.ts` gave the module, which are values of its runtime: released as that runtime
// is destroyed, while its heap still is, since a jsi value freed after would touch freed
// memory.
struct values {
	jsi::Object kit, arrays;
	jsi::Function pending, bytes, uint8, range, type, error, typed_tag, int_, char_, u64_halves, i64_halves,
	    u128_words, i128_words, f32_bits, f64_bits, bytes_copy, opaque_made, opaque_bytes, is_cancelled, cancel_call, cancelled,
	    unit_error, failed, ready, items_map, items_set, map, set;
	jsi::Value none, handle, waker;

	values(jsi::Runtime &rt, jsi::Object k)
	    : kit(::std::move(k)), arrays(kit.getPropertyAsObject(rt, "typedArrays")), pending(fn(rt, "pending")), bytes(fn(rt, "bytes")), uint8(fn(rt, "Uint8Array")),
	      range(fn(rt, "RangeError")), type(fn(rt, "TypeError")), error(fn(rt, "Error")), typed_tag(fn(rt, "typedTag")),
	      int_(fn(rt, "int")), char_(fn(rt, "char")), u64_halves(fn(rt, "u64Halves")), i64_halves(fn(rt, "i64Halves")),
	      u128_words(fn(rt, "u128Words")), i128_words(fn(rt, "i128Words")), f32_bits(fn(rt, "f32Bits")), f64_bits(fn(rt, "f64Bits")),
	      bytes_copy(fn(rt, "bytesCopy")), opaque_made(fn(rt, "opaqueMade")), opaque_bytes(fn(rt, "opaqueBytes")),
	      is_cancelled(fn(rt, "isCancelled")), cancel_call(fn(rt, "cancelCall")), cancelled(fn(rt, "cancelled")),
	      unit_error(fn(rt, "unitError")), failed(fn(rt, "failed")), ready(fn(rt, "ready")),
	      items_map(fn(rt, "itemsMap")), items_set(fn(rt, "itemsSet")), map(fn(rt, "map")), set(fn(rt, "set")),
	      none(kit.getProperty(rt, "None")), handle(kit.getProperty(rt, "Handle")),
	      waker(kit.getProperty(rt, "Waker")) {}

	jsi::Function fn(jsi::Runtime &rt, const char *name) {
		return kit.getPropertyAsFunction(rt, name);
	}
};

struct task;

// The runtime the module is installed in. A reload installs the module into a new one, and
// the old one's teardown marks it gone, so what Rust still holds of it checks `alive`, and
// leaks its jsi values rather than touch a runtime that is gone.
struct world {
	jsi::Runtime *rt;
	::std::thread::id js;
	post_t post;
	::std::atomic<bool> alive{true};
	::std::unique_ptr<values> v;
	// How many values of JavaScript Rust holds that it may call into from another thread and
	// wait on: closures, implementations, readers, and promises, but not wakers, whose wake
	// posts: counted as Rust takes one, and uncounted as it lets go, before the posted delete.
	::std::atomic<::std::size_t> relays{0};
	::std::mutex m;
	// The calls into JavaScript other threads wait on, and whether a run of them is posted to
	// the event loop and not yet started.
	::std::deque<task *> tasks;
	bool told = false;
	// How many tasks are queued, which the JavaScript thread reads as it spins, and whether it
	// waits on `serve` for one or for its worker's call to return.
	::std::atomic<::std::size_t> queued{0};
	::std::atomic<bool> parked{false};
	::std::condition_variable serve;
	// What a thread waits on for its task.
	::std::condition_variable ran;

	world(jsi::Runtime &rt, post_t post, jsi::Object kit)
	    : rt(&rt), js(::std::this_thread::get_id()), post(::std::move(post)),
	      v(::std::make_unique<values>(rt, ::std::move(kit))) {}

	bool here() const {
		return ::std::this_thread::get_id() == js;
	}
};

struct lent;

// A call into JavaScript another thread waits on: the JavaScript thread runs `job` as
// `thread`, the waiter's `rt::thread()` id, so what it borrows in Rust counts as the waiter's,
// which waits meanwhile.
struct task {
	world *w;
	::std::function<void(jsi::Runtime &)> *job;
	::std::size_t thread;
	// Whether the waiter is a home, which runs what other threads ask of its values as it
	// waits, so a call into Rust `job` makes runs on a worker, leaving the home to serve.
	bool home;
	// Queued, ran, or abandoned unrun as its runtime went.
	enum : int { queued, ran, gone };
	::std::atomic<int> state{queued};
	// A call into Rust `job` makes, lent back to a waiter that is no home to run on its own
	// thread, as a Rust callback's call would: what the waiter made there, though not `Send`,
	// is its own.
	::std::atomic<lent *> lend{nullptr};
	// What ends a home's wait for it: `c_thread_wait`'s.
	c_waker wake{};

	// Whether its waiter has something to do: run a call lent it, or return.
	bool ready() const {
		return lend.load(::std::memory_order_acquire) != nullptr ||
		       state.load(::std::memory_order_acquire) != queued;
	}
};

// Under `w.m`, run `then` on `t`, then wake its waiter, touching nothing of `t` after, as the
// waiter may then return.
template <class F>
inline void poke(task *t, F &&then) {
	world &w = *t->w;
	c_waker wake;
	{
		::std::lock_guard<::std::mutex> lock(w.m);
		wake = ::std::exchange(t->wake, c_waker{});
		then();
		w.ran.notify_all();
	}
	if (wake.wake != nullptr) {
		wake.wake(wake.data);
	}
	if (wake.drop != nullptr) {
		wake.drop(wake.data);
	}
}

// Settle `t` as `state`.
inline void settle(task *t, int state) {
	poke(t, [&] { t->state.store(state, ::std::memory_order_release); });
}

// What a runtime holds of the module until it is destroyed, which then marks its world gone
// and releases its values while it still can.
struct teardown {
	::std::shared_ptr<world> w;
	explicit teardown(::std::shared_ptr<world> w) : w(::std::move(w)) {}
	teardown(const teardown &) = delete;
	teardown &operator=(const teardown &) = delete;
	~teardown() {
		::std::deque<task *> left;
		{
			::std::lock_guard<::std::mutex> lock(w->m);
			w->alive.store(false, ::std::memory_order_release);
			left.swap(w->tasks);
			w->queued.store(0, ::std::memory_order_relaxed);
		}
		// A thread waiting on a call into JavaScript never gets it now.
		for (task *t : left) {
			settle(t, task::gone);
		}
		w->v.reset();
	}
};

// The key a runtime holds its `teardown` under: this module's own, by an address no other
// module's copy of this runtime shares.
inline jsi::UUID key() {
	static const char self = 0;
	auto at = static_cast<::std::uint64_t>(reinterpret_cast<::std::uintptr_t>(&self));
	return jsi::UUID(0x72757374, 0x0032, 0x4a53, 0x4900, at & 0xffffffffffffULL);
}

// The world of `rt`, which may be one of several runtimes alive at once: this thread's last,
// unless it was another's, or is gone and its address reused.
inline const ::std::shared_ptr<world> &of(jsi::Runtime &rt) {
	thread_local ::std::shared_ptr<world> last;
	if (last == nullptr || last->rt != &rt || !last->alive.load(::std::memory_order_acquire)) {
		auto t = ::std::static_pointer_cast<teardown>(rt.getRuntimeData(key()));
		if (t == nullptr) {
			fail("the JSI module is not installed in this runtime");
		}
		last = t->w;
	}
	return last;
}

inline values &W(jsi::Runtime &rt) {
	return *of(rt)->v;
}

// The world whose JavaScript this thread runs now, outside any call into Rust, or null: a
// drop Rust makes meanwhile, as the garbage collector's sweep may, posts what it calls of
// JavaScript.
inline thread_local world *running = nullptr;

// Who runs what. Each jsi value is touched on the JavaScript thread alone, on its own stack,
// whose limit JSC's and Hermes's checks expect. A call into Rust runs there too while Rust
// holds nothing of JavaScript that it may call from another thread, so nothing it waits on
// can wait on JavaScript. Otherwise it runs on a worker, acting as the JavaScript thread for
// the handles it borrows, while that thread acts as a stand-in and runs each call into
// JavaScript another thread queues, as a lent closure may be called on another thread until
// its call returns: as the waiter, which waits meanwhile. A call into Rust such a task makes
// runs on the waiter, as a Rust callback's would, while the JavaScript thread serves again,
// unless the waiter is a home, which serves what the call asks of its values as it waits,
// so the call runs on a worker.

// What `ready` returns once it holds within 20 µs of spinning, else what it returned last:
// a handoff between spinning threads costs a tenth of one through a park, as rust2-std's
// Node bridge measures, so a run of calls keeps both threads awake, while an idle one parks.
template <class P>
auto spin(P &&ready) -> decltype(ready()) {
	auto start = ::std::chrono::steady_clock::now();
	for (::std::uint32_t i = 1;; i++) {
		if (auto v = ready()) {
			return v;
		}
		// The clock costs a few dozen spins, so it is read once in 64.
		if (i % 64 == 0 && ::std::chrono::steady_clock::now() - start >= ::std::chrono::microseconds(20)) {
			return decltype(ready()){};
		}
#if defined(__x86_64__) || defined(__i386__)
		__builtin_ia32_pause();
#elif defined(__aarch64__) || defined(__arm__)
		__asm__ __volatile__("yield");
#endif
	}
}

// A call into Rust lent to a worker or a task's waiter, which runs it acting as `acting`, the
// JavaScript thread's id, then sets `done`.
struct lent {
	void (*call)(void *);
	void *data;
	::std::size_t acting;
	// Held by what runs it until it told the JavaScript thread, which may destroy the world
	// once the call returns.
	::std::shared_ptr<world> w;
	// What `<prefix>_status_holder` named on the thread that ran it, once it returned.
	const char *holder = nullptr;
	::std::atomic<bool> done{false};
};

// Run `l` on this thread, then tell the JavaScript thread, touching nothing of `l` after.
inline void perform(lent *l) {
	// Even a task's waiter, which is the thread `acting` names already, acts as it, so it frees
	// a future that is not `Send` as the JavaScript thread would; passing back what this
	// returned restores it exactly.
	::std::size_t own = c_thread_act(l->acting);
	l->call(l->data);
	l->holder = c_status_holder();
	c_thread_act(own);
	::std::shared_ptr<world> w = ::std::move(l->w);
	// The last of `l`, which the JavaScript thread may leave once it sees this.
	l->done.store(true, ::std::memory_order_seq_cst);
	// Against its store of `parked` and load of `done`, so one sees the other's.
	if (w->parked.load(::std::memory_order_seq_cst)) {
		// Under the lock its wait holds until it waits, so this wakes it.
		::std::lock_guard<::std::mutex> lock(w->m);
		w->serve.notify_all();
	}
}

// A thread that runs a call into Rust while the JavaScript thread serves: idle ones wait in a
// pool every JavaScript thread shares, as a spawn per call costs about three times a handoff.
struct worker {
	::std::atomic<lent *> call{nullptr};
	// Whether it waits on `ready`, under `m`: else it spins, and nothing need wake it.
	::std::atomic<bool> parked{false};
	::std::mutex m;
	::std::condition_variable ready;

	void lend(lent *l) {
		// Against `next`'s store of `parked` and load of `call`, so one sees the other's.
		call.store(l, ::std::memory_order_seq_cst);
		if (parked.load(::std::memory_order_seq_cst)) {
			::std::lock_guard<::std::mutex> lock(m);
			ready.notify_one();
		}
	}

	// The next call lent, spinning for it a while before parking.
	lent *next() {
		auto take = [&] { return call.exchange(nullptr, ::std::memory_order_seq_cst); };
		if (lent *l = spin(take)) {
			return l;
		}
		::std::unique_lock<::std::mutex> lock(m);
		parked.store(true, ::std::memory_order_seq_cst);
		for (;;) {
			if (lent *l = take()) {
				parked.store(false, ::std::memory_order_relaxed);
				return l;
			}
			ready.wait(lock);
		}
	}

	[[noreturn]] void serve() {
		for (;;) {
			perform(next());
		}
	}
};

// The idle workers, leaked, as a worker outlives every static's destruction.
inline ::std::mutex &pool_lock() {
	static auto *m = new ::std::mutex;
	return *m;
}

inline ::std::vector<worker *> &pool() {
	static auto *p = new ::std::vector<worker *>;
	return *p;
}

inline worker *hire() {
	{
		::std::lock_guard<::std::mutex> lock(pool_lock());
		if (!pool().empty()) {
			worker *k = pool().back();
			pool().pop_back();
			return k;
		}
	}
	auto *k = new worker;
	// A thread of Rust's, with the stack a call into Rust may need as on any of its threads: a
	// platform's default for another thread is as little as 512 KiB, as on iOS.
	if (!c_thread_spawn([](void *p) noexcept { static_cast<worker *>(p)->serve(); }, k)) {
		fail("a call into Rust: its worker's thread could not be spawned");
	}
	return k;
}

inline void retire(worker *k) {
	::std::lock_guard<::std::mutex> lock(pool_lock());
	pool().push_back(k);
}

// The task the JavaScript thread runs now, whose waiter runs each call into Rust it makes.
inline thread_local task *current = nullptr;

// Run `t` on the JavaScript thread as its waiter.
inline void run(world &w, task *t) {
	::std::size_t was = c_thread_act(t->thread);
	world *before = ::std::exchange(running, &w);
	task *outer = ::std::exchange(current, t);
	try {
		(*t->job)(*w.rt);
	} catch (const ::std::exception &e) {
		fail(::std::string("a call into JavaScript another thread waited on threw ") + e.what());
	}
	current = outer;
	running = before;
	c_thread_act(was);
	settle(t, task::ran);
}

// The task first in the queue, if any.
inline task *pop(world &w) {
	::std::lock_guard<::std::mutex> lock(w.m);
	if (w.tasks.empty()) {
		return nullptr;
	}
	task *t = w.tasks.front();
	w.tasks.pop_front();
	w.queued.store(w.tasks.size(), ::std::memory_order_relaxed);
	return t;
}

// The event loop's run of the tasks queued by now, but none queued meanwhile, so a steady
// producer can't hold the thread.
inline void run_queued(world &w) {
	::std::size_t n;
	{
		::std::lock_guard<::std::mutex> lock(w.m);
		w.told = false;
		n = w.tasks.size();
	}
	for (; n > 0; n--) {
		task *t = pop(w);
		if (t == nullptr) {
			break;
		}
		run(w, t);
	}
}

// Queue `t` for the JavaScript thread, telling its event loop unless told: false, with
// nothing queued, once the runtime is gone.
inline bool push(const ::std::shared_ptr<world> &w, task *t) {
	bool tell;
	{
		::std::lock_guard<::std::mutex> lock(w->m);
		if (!w->alive.load(::std::memory_order_relaxed)) {
			return false;
		}
		w->tasks.push_back(t);
		w->queued.store(w->tasks.size(), ::std::memory_order_seq_cst);
		tell = !::std::exchange(w->told, true);
		if (w->parked.load(::std::memory_order_seq_cst)) {
			w->serve.notify_all();
		}
	}
	if (tell) {
		w->post([w](jsi::Runtime &) { run_queued(*w); });
	}
	return true;
}

// The holder of the borrow the last call into Rust this thread made met, if another thread
// ran it: the status it wrote reaches this thread, so the holder named there must too, as
// rust2-std's `Carry` brings it back for Node and Dart.
struct carry {
	bool off = false;
	const char *holder = nullptr;
};
inline thread_local carry carried;

// Run `call` acting as this thread, the JavaScript thread, which meanwhile acts as a stand-in
// and runs each task queued until `call` returns, leaving the rest to the event loop they
// told: on the waiter of the task this thread runs, if any and not a home, else on a worker.
inline void served(world &w, void (*call)(void *), void *data) {
	// The stand-in's id: the address of this, which no live thread's id shares, and even.
	alignas(2) ::std::uint16_t stand = 0;
	lent l{call, data, 0, of(*w.rt)};
	task *waited = current != nullptr && current->w == &w && !current->home ? current : nullptr;
	worker *k = waited == nullptr ? hire() : nullptr;
	::std::size_t was = c_thread_act(reinterpret_cast<::std::uintptr_t>(&stand));
	l.acting = was & ~::std::size_t{1};
	if (k != nullptr) {
		k->lend(&l);
	} else {
		poke(waited, [&] { waited->lend.store(&l, ::std::memory_order_release); });
	}
	auto ready = [&] {
		return l.done.load(::std::memory_order_seq_cst) || w.queued.load(::std::memory_order_seq_cst) != 0;
	};
	for (;;) {
		if (!spin(ready)) {
			::std::unique_lock<::std::mutex> lock(w.m);
			w.parked.store(true, ::std::memory_order_seq_cst);
			w.serve.wait(lock, ready);
			w.parked.store(false, ::std::memory_order_relaxed);
		}
		if (l.done.load(::std::memory_order_acquire)) {
			break;
		}
		if (task *t = pop(w)) {
			run(w, t);
		}
	}
	carried = {true, l.holder};
	c_thread_act(was);
	if (k != nullptr) {
		retire(k);
	}
}

// Run `f`, a call into Rust, returning what it returns: on the JavaScript thread while Rust
// holds nothing of JavaScript it may call from another thread and no task runs, else as
// `served` does.
template <class F>
decltype(auto) rust(jsi::Runtime &rt, F &&f) {
	world &w = *of(rt);
	struct back {
		world *was;
		~back() {
			running = was;
		}
	} restore{::std::exchange(running, nullptr)};
	using R = decltype(f());
	if (w.relays.load(::std::memory_order_relaxed) == 0 && (current == nullptr || current->w != &w)) {
		carried.off = false;
		return f();
	}
	if constexpr (::std::is_void_v<R>) {
		auto call = [&] { f(); };
		served(w, [](void *p) { (*static_cast<decltype(call) *>(p))(); }, &call);
	} else {
		::std::optional<R> out;
		auto call = [&] { out.emplace(f()); };
		served(w, [](void *p) { (*static_cast<decltype(call) *>(p))(); }, &call);
		return R(::std::move(*out));
	}
}

// Run `drop`, a drop of Rust's that the collector made, on a posted job: Hermes finalizes on
// a thread of its own, and an engine that finalizes in a collection runs it inside
// JavaScript, which a drop calling into JavaScript must not reenter. Once the runtime is
// gone it is leaked, as nothing of JavaScript is left to run it with.
inline void collected(const ::std::shared_ptr<world> &w, ::std::function<void()> drop) {
	if (w->alive.load(::std::memory_order_acquire)) {
		w->post([drop = ::std::move(drop)](jsi::Runtime &rt) { rust(rt, drop); });
	}
}

// Errors.

[[noreturn]] inline void raise(jsi::Runtime &rt, jsi::Function &ctor, const ::std::string &what) {
	throw jsi::JSError(rt, ctor.callAsConstructor(rt, jsi::String::createFromUtf8(rt, what)));
}

[[noreturn]] inline void range(jsi::Runtime &rt, const ::std::string &what) {
	raise(rt, W(rt).range, what);
}

[[noreturn]] inline void type(jsi::Runtime &rt, const ::std::string &what) {
	raise(rt, W(rt).type, what);
}

[[noreturn]] inline void error(jsi::Runtime &rt, const ::std::string &what) {
	raise(rt, W(rt).error, what);
}

// Throw unless the call `what` wrote no status: a run-time check failed.
inline void status(jsi::Runtime &rt, ::std::int32_t s, const char *what) {
	static const char *const statuses[] = {
	    "a handle's value was moved out",
	    "a handle is borrowed exclusively",
	    "a handle is already borrowed",
	    "a handle is borrowed on another thread",
	    "a handle a call lent is borrowed exclusively or moved out",
	    "a handle lent from another is invalid, as the other was borrowed exclusively, moved out, or freed since: get it from the other again",
	    "a value that is not Send is used on another thread than the one that made it",
	};
	if (s == 0) {
		return;
	}
	const char *text = s >= 1 && s <= 7 ? statuses[s - 1] : "an unknown status";
	error(rt, ::std::string(what) + ": " + text + c_held(carried.off ? carried.holder : c_status_holder()));
}

// Throw that the library's target lacks `what`, unless it is one of `on`'s.
inline void lacks(jsi::Runtime &rt, ::std::uint64_t on, const char *what) {
	if ((on >> c_target() & 1) == 0) {
		error(rt, ::std::string(what) + ": the library's target lacks it");
	}
}

// The `k`th argument, or `undefined` past those passed.
inline const jsi::Value &arg(const jsi::Value *a, ::std::size_t n, ::std::size_t k) {
	static const jsi::Value undefined;
	return k < n ? a[k] : undefined;
}

// What `v` is, for an error: its `String`.
inline ::std::string shown(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isString()) {
		return v.getString(rt).utf8(rt);
	}
	if (v.isObject()) {
		return "an object";
	}
	return v.toString(rt).utf8(rt);
}

// `v` as an object, or a TypeError naming `what` it should be.
inline jsi::Object obj(jsi::Runtime &rt, const jsi::Value &v, const char *what) {
	if (!v.isObject()) {
		type(rt, shown(rt, v) + " is no " + what);
	}
	return v.getObject(rt);
}

inline jsi::Value get(jsi::Runtime &rt, const jsi::Object &o, const char *name) {
	return o.getProperty(rt, name);
}

// Numbers. A value the fast path refuses goes to `rt.ts`'s own check, so each error reads
// as the web binding's does.

inline bool integral(double d) {
	return ::std::isfinite(d) && ::std::trunc(d) == d;
}

template <class T>
T int_(jsi::Runtime &rt, const jsi::Value &v, double min, double max, const char *what) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= min && d <= max) {
			return static_cast<T>(d);
		}
	}
	W(rt).int_.call(rt, jsi::Value(rt, v), min, max, what);
	fail("std.int passed what the JSI module refused");
}

template <class T>
T nonzero(jsi::Runtime &rt, T v) {
	if (v == 0) {
		range(rt, "a NonZero is zero");
	}
	return v;
}

inline ::std::uint32_t char_(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= 0 && d <= 0x10ffff && (d < 0xd800 || d > 0xdfff)) {
			return static_cast<::std::uint32_t>(d);
		}
	}
	W(rt).char_.call(rt, jsi::Value(rt, v));
	fail("std.char passed what the JSI module refused");
}

constexpr double safe = 9007199254740991.0;

// What a helper of `rt.ts` returned as a 32-bit word, from `lo` up: checked, since whatever
// JavaScript calls `install` gives the kit, and JSI checks no value's type but in a debug build.
inline double word(jsi::Runtime &rt, const jsi::Value &v, double lo = 0) {
	if (!v.isNumber() || !integral(v.getNumber()) || v.getNumber() < lo || v.getNumber() > lo + 4294967295.0) {
		type(rt, "the binding's runtime returned " + shown(rt, v) + " for a 32-bit word");
	}
	return v.getNumber();
}

// The `n` words `helper` checks and returns of `v`, the first from `first` up.
template <::std::size_t n>
::std::array<double, n> words(jsi::Runtime &rt, jsi::Function &helper, const jsi::Value &v, double first = 0) {
	jsi::Value got = helper.call(rt, jsi::Value(rt, v));
	if (!got.isObject() || !got.getObject(rt).isArray(rt) || got.getObject(rt).getArray(rt).size(rt) != n) {
		type(rt, "the binding's runtime returned " + shown(rt, got) + " for " + ::std::to_string(n) + " words");
	}
	jsi::Array a = got.getObject(rt).getArray(rt);
	::std::array<double, n> out;
	for (::std::size_t i = 0; i < n; i++) {
		out[i] = word(rt, a.getValueAtIndex(rt, i), i == 0 ? first : 0);
	}
	return out;
}

inline ::std::uint64_t u64(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= 0 && d <= safe) {
			return static_cast<::std::uint64_t>(d);
		}
	}
	auto [hi, lo] = words<2>(rt, W(rt).u64_halves, v);
	return static_cast<::std::uint64_t>(hi) << 32 | static_cast<::std::uint64_t>(lo);
}

inline ::std::int64_t i64(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= -safe && d <= safe) {
			return static_cast<::std::int64_t>(d);
		}
	}
	auto [hi, lo] = words<2>(rt, W(rt).i64_halves, v, -2147483648.0);
	auto bits = static_cast<::std::uint64_t>(static_cast<::std::int64_t>(hi)) << 32 | static_cast<::std::uint64_t>(lo);
	return static_cast<::std::int64_t>(bits);
}

inline jsi::Value limbs(jsi::Runtime &rt, ::std::initializer_list<::std::pair<const char *, ::std::uint32_t>> words) {
	jsi::Object o(rt);
	for (auto &[name, word] : words) {
		o.setProperty(rt, name, static_cast<double>(word));
	}
	return o;
}

inline jsi::Value of_u64(jsi::Runtime &rt, ::std::uint64_t v) {
	if (v <= static_cast<::std::uint64_t>(safe)) {
		return static_cast<double>(v);
	}
	return limbs(rt, {{"hi", static_cast<::std::uint32_t>(v >> 32)}, {"lo", static_cast<::std::uint32_t>(v)}});
}

inline jsi::Value of_i64(jsi::Runtime &rt, ::std::int64_t v) {
	if (v >= -static_cast<::std::int64_t>(safe) && v <= static_cast<::std::int64_t>(safe)) {
		return static_cast<double>(v);
	}
	jsi::Object o(rt);
	o.setProperty(rt, "hi", static_cast<double>(static_cast<::std::int32_t>(v >> 32)));
	o.setProperty(rt, "lo", static_cast<double>(static_cast<::std::uint32_t>(v)));
	return o;
}

inline c_u128 u128(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= 0 && d <= safe) {
			return c_u128{static_cast<::std::uint64_t>(d), 0};
		}
	}
	auto a = words<4>(rt, W(rt).u128_words, v);
	::std::uint64_t w[4];
	for (::std::size_t i = 0; i < 4; i++) {
		w[i] = static_cast<::std::uint64_t>(a[i]);
	}
	return c_u128{w[1] << 32 | w[0], w[3] << 32 | w[2]};
}

inline jsi::Value of_u128(jsi::Runtime &rt, c_u128 v) {
	if (v.hi == 0 && v.lo <= static_cast<::std::uint64_t>(safe)) {
		return static_cast<double>(v.lo);
	}
	return limbs(rt, {{"hi", static_cast<::std::uint32_t>(v.hi >> 32)},
	                  {"w2", static_cast<::std::uint32_t>(v.hi)},
	                  {"w1", static_cast<::std::uint32_t>(v.lo >> 32)},
	                  {"lo", static_cast<::std::uint32_t>(v.lo)}});
}

// An `i128`, as the two's complement bits a `c_u128` holds.
inline c_u128 i128(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (integral(d) && d >= -safe && d <= safe) {
			auto x = static_cast<::std::int64_t>(d);
			return c_u128{static_cast<::std::uint64_t>(x), x < 0 ? ~::std::uint64_t{0} : 0};
		}
	}
	auto a = words<4>(rt, W(rt).i128_words, v);
	::std::uint64_t w[4];
	for (::std::size_t i = 0; i < 4; i++) {
		w[i] = static_cast<::std::uint64_t>(a[i]);
	}
	return c_u128{w[1] << 32 | w[0], w[3] << 32 | w[2]};
}

inline jsi::Value of_i128(jsi::Runtime &rt, c_u128 v) {
	auto low = static_cast<::std::int64_t>(v.lo);
	bool fits = (v.hi == 0 && low >= 0) || (v.hi == ~::std::uint64_t{0} && low < 0);
	if (fits && low >= -static_cast<::std::int64_t>(safe) && low <= static_cast<::std::int64_t>(safe)) {
		return static_cast<double>(low);
	}
	jsi::Object o(rt);
	o.setProperty(rt, "hi", static_cast<double>(static_cast<::std::int32_t>(v.hi >> 32)));
	o.setProperty(rt, "w2", static_cast<double>(static_cast<::std::uint32_t>(v.hi)));
	o.setProperty(rt, "w1", static_cast<double>(static_cast<::std::uint32_t>(v.lo >> 32)));
	o.setProperty(rt, "lo", static_cast<double>(static_cast<::std::uint32_t>(v.lo)));
	return o;
}

// A `NonZero<u128>`'s or `NonZero<i128>`'s bits, which throws if zero.
inline c_u128 nonzero(jsi::Runtime &rt, c_u128 v) {
	if (v.lo == 0 && v.hi == 0) {
		range(rt, "a NonZero is zero");
	}
	return v;
}

constexpr ::std::uint32_t f32_nan = 0x7fc00000;
constexpr ::std::uint64_t f64_nan = 0x7ff8000000000000;

inline float f32(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber()) {
		double d = v.getNumber();
		if (d == d && static_cast<double>(static_cast<float>(d)) == d) {
			return static_cast<float>(d);
		}
	}
	auto bits = static_cast<::std::uint32_t>(word(rt, W(rt).f32_bits.call(rt, jsi::Value(rt, v))));
	float f;
	::std::memcpy(&f, &bits, 4);
	return f;
}

inline jsi::Value of_f32(jsi::Runtime &rt, float f) {
	::std::uint32_t bits;
	::std::memcpy(&bits, &f, 4);
	if ((bits & 0x7fffffff) <= 0x7f800000) {
		return static_cast<double>(f);
	}
	if (bits == f32_nan) {
		return ::std::numeric_limits<double>::quiet_NaN();
	}
	return limbs(rt, {{"bits", bits}});
}

inline double f64(jsi::Runtime &rt, const jsi::Value &v) {
	if (v.isNumber() && v.getNumber() == v.getNumber()) {
		return v.getNumber();
	}
	auto [hi, lo] = words<2>(rt, W(rt).f64_bits, v);
	::std::uint64_t bits = static_cast<::std::uint64_t>(hi) << 32 | static_cast<::std::uint64_t>(lo);
	double d;
	::std::memcpy(&d, &bits, 8);
	return d;
}

inline jsi::Value of_f64(jsi::Runtime &rt, double d) {
	::std::uint64_t bits;
	::std::memcpy(&bits, &d, 8);
	if ((bits & 0x7fffffffffffffff) <= 0x7ff0000000000000) {
		return d;
	}
	if (bits == f64_nan) {
		return ::std::numeric_limits<double>::quiet_NaN();
	}
	return limbs(rt, {{"hi", static_cast<::std::uint32_t>(bits >> 32)}, {"lo", static_cast<::std::uint32_t>(bits)}});
}

inline bool bool_(jsi::Runtime &rt, const jsi::Value &v) {
	if (!v.isBool()) {
		type(rt, shown(rt, v) + " is no boolean");
	}
	return v.getBool();
}

// A `usize`, which past a 32-bit target's range throws.
inline ::std::size_t usize(jsi::Runtime &rt, const jsi::Value &v) {
	::std::uint64_t u = u64(rt, v);
	if (u > SIZE_MAX) {
		range(rt, ::std::to_string(u) + " is no usize");
	}
	return static_cast<::std::size_t>(u);
}

inline ::std::ptrdiff_t isize(jsi::Runtime &rt, const jsi::Value &v) {
	::std::int64_t i = i64(rt, v);
	if (i > PTRDIFF_MAX || i < PTRDIFF_MIN) {
		range(rt, ::std::to_string(i) + " is no isize");
	}
	return static_cast<::std::ptrdiff_t>(i);
}

// Rust's `Result`, as `std.Ok` and `std.Err` make it.
inline jsi::Value ok(jsi::Runtime &rt, jsi::Value v) {
	jsi::Object o(rt);
	o.setProperty(rt, "ok", true);
	o.setProperty(rt, "value", v);
	return o;
}

inline jsi::Value err(jsi::Runtime &rt, jsi::Value e) {
	jsi::Object o(rt);
	o.setProperty(rt, "ok", false);
	o.setProperty(rt, "error", e);
	return o;
}

// The error of a `Result` whose error is `()`: a new `std.UnitError`.
inline jsi::Value unit_error(jsi::Runtime &rt) {
	return W(rt).unit_error.call(rt);
}

// An array of `items`, as a tuple crosses.
template <class... V>
jsi::Value array(jsi::Runtime &rt, V &&...items) {
	jsi::Array out(rt, sizeof...(items));
	::std::size_t i = 0;
	(out.setValueAtIndex(rt, i++, ::std::forward<V>(items)), ...);
	return out;
}

// `v` as a function, or a TypeError.
inline jsi::Function function(jsi::Runtime &rt, const jsi::Value &v) {
	if (!v.isObject() || !v.getObject(rt).isFunction(rt)) {
		type(rt, shown(rt, v) + " is no function");
	}
	return v.getObject(rt).getFunction(rt);
}

// `v` as an array, or a TypeError.
inline jsi::Array arr(jsi::Runtime &rt, const jsi::Value &v) {
	if (!v.isObject() || !v.getObject(rt).isArray(rt)) {
		type(rt, shown(rt, v) + " is no array");
	}
	return v.getObject(rt).getArray(rt);
}

// A tagged object's tag, or a TypeError naming what it should be.
inline ::std::string tag_of(jsi::Runtime &rt, const jsi::Value &v, const char *what) {
	jsi::Value t = obj(rt, v, what).getProperty(rt, "tag");
	return t.isString() ? t.getString(rt).utf8(rt) : ::std::string();
}

// A string's text, or a TypeError naming what it should be.
inline ::std::string text(jsi::Runtime &rt, const jsi::Value &v) {
	return v.isString() ? v.getString(rt).utf8(rt) : ::std::string();
}

inline jsi::Value ascii(jsi::Runtime &rt, const char *s) {
	return jsi::String::createFromAscii(rt, s);
}

// Handles.

// What an object type's handles do: its name, and its free and, if Rust checks it, drop.
struct kind {
	const char *name;
	void (*free)(void *);
	void (*drop)(void *, ::std::int32_t *);
	// What a failed status of `drop` names the call: its dispose.
	const char *dropping;
};

// A handle to a Rust object, held by the JavaScript object it is the state of: it counts
// the calls holding it, and is freed once disposed and no call holds it, or once the
// garbage collector finds it unreachable if never disposed.
struct cell : jsi::NativeState {
	::std::shared_ptr<world> home;
	void *p;
	const kind *k;
	::std::uint32_t h = 1;
	bool closed = false;
	bool owned;
	bool freed = false;

	cell(::std::shared_ptr<world> home, void *p, const kind *k, bool owned)
	    : home(::std::move(home)), p(p), k(k), owned(owned) {}

	~cell() override {
		if (owned && !freed) {
			collected(home, [p = p, k = k] { k->free(p); });
		}
	}

	void release(jsi::Runtime &rt) {
		if (--h == 0 && owned && !freed) {
			freed = true;
			rust(rt, [&] { k->free(p); });
		}
	}
};

// A new handle of `k` to `p`: owned, or else lent for a call into JavaScript.
inline jsi::Value made(jsi::Runtime &rt, void *p, const kind &k, bool owned) {
	jsi::Object o = jsi::Object::create(rt, W(rt).handle);
	o.setNativeState(rt, ::std::make_shared<cell>(of(rt), p, &k, owned));
	return o;
}

// The state `T` of `v`, or a TypeError naming what it should be: JSI's `getNativeState`
// checks no type but in a debug build.
template <class T>
::std::shared_ptr<T> state_of(jsi::Runtime &rt, const jsi::Value &v, const char *what) {
	if (v.isObject()) {
		jsi::Object o = v.getObject(rt);
		if (o.hasNativeState<T>(rt)) {
			return o.getNativeState<T>(rt);
		}
	}
	type(rt, shown(rt, v) + " is no " + what);
}

inline ::std::shared_ptr<cell> cell_of(jsi::Runtime &rt, const jsi::Value &v, const kind &k) {
	auto c = state_of<cell>(rt, v, k.name);
	if (c->k != &k) {
		type(rt, shown(rt, v) + " is no " + k.name);
	}
	return c;
}

// Bytes a call returned, the state of a `std.Bytes`: Rust's buffer, lent in place.
struct bytes_cell : jsi::NativeState {
	::std::shared_ptr<world> home;
	c_buf buf;
	::std::uint32_t h = 1;
	bool closed = false;

	bytes_cell(::std::shared_ptr<world> home, c_buf buf) : home(::std::move(home)), buf(buf) {}

	~bytes_cell() override {
		if (buf.owner != nullptr) {
			collected(home, [buf = buf] { c_buf_free(buf); });
		}
	}

	void release() {
		if (--h == 0 && buf.owner != nullptr) {
			c_buf_free(buf);
			buf.owner = nullptr;
		}
	}
};

// A copy of bytes, as an `ArrayBuffer` owns.
struct copy final : jsi::MutableBuffer {
	::std::vector<::std::uint8_t> v;
	// Of `len` bytes at `ptr`, or zeros where it is null.
	explicit copy(const ::std::uint8_t *ptr, ::std::size_t len) : v(ptr == nullptr ? ::std::vector<::std::uint8_t>(len) : ::std::vector<::std::uint8_t>(ptr, ptr + len)) {}
	::std::size_t size() const override {
		return v.size();
	}
	::std::uint8_t *data() override {
		return v.data();
	}
};

inline jsi::ArrayBuffer copied(jsi::Runtime &rt, const ::std::uint8_t *ptr, ::std::size_t len) {
	return jsi::ArrayBuffer(rt, ::std::make_shared<copy>(ptr, len));
}

// A `Uint8Array` of a copy of `buf`'s bytes, which it frees where `own`.
inline jsi::Value u8s(jsi::Runtime &rt, c_buf buf, bool own) {
	jsi::ArrayBuffer ab = copied(rt, buf.ptr, buf.len);
	if (own) {
		c_buf_free(buf);
	}
	return W(rt).uint8.callAsConstructor(rt, ab);
}

// The typed array `ctor` names of a copy of `len` elements of `size` bytes at `ptr`.
inline jsi::Value typed(jsi::Runtime &rt, const char *ctor, const void *ptr, ::std::size_t len, ::std::size_t size) {
	jsi::ArrayBuffer ab = copied(rt, static_cast<const ::std::uint8_t *>(ptr), len * size);
	return W(rt).arrays.getPropertyAsFunction(rt, ctor).callAsConstructor(rt, ab);
}

// The most bytes Rust returned that a copy holds rather than a lend: Hermes copies 4 KiB in
// about what a lend costs, whose `at`, free, and native state each cost a host call or an
// allocation, while a lend of 16 KiB costs half a copy, as bench/ffi's README measures.
constexpr ::std::size_t copied_up_to = 4096;

// The bytes Rust returned: lent past `copied_up_to`, else copied and freed, as an
// `std.Bytes`. Lent, they are no `ArrayBuffer`, which JavaScript could keep past their free:
// the module reads them, through the state of the `std.Bytes`.
inline jsi::Value returned(jsi::Runtime &rt, c_buf buf) {
	if (buf.len <= copied_up_to || buf.owner == nullptr) {
		jsi::ArrayBuffer ab = copied(rt, buf.ptr, buf.len);
		if (buf.owner != nullptr) {
			c_buf_free(buf);
		}
		return W(rt).bytes.call(rt, ab, false, static_cast<double>(buf.len));
	}
	auto state = ::std::make_shared<bytes_cell>(of(rt), buf);
	jsi::Object b = obj(rt, W(rt).bytes.call(rt, jsi::Value::undefined(), true, static_cast<double>(buf.len)), "Bytes");
	b.setNativeState(rt, state);
	return b;
}

// A string of Rust's UTF-8, which it frees where `own`.
inline jsi::Value str(jsi::Runtime &rt, c_buf buf, bool own) {
	jsi::String s = jsi::String::createFromUtf8(rt, buf.ptr, buf.len);
	if (own) {
		c_buf_free(buf);
	}
	return s;
}

struct remote;

// What a call holds until it returns: copies of text, arrays it lowered, and the handles
// and bytes it holds.
struct frame {
	jsi::Runtime &rt;
	::std::deque<::std::string> text;
	::std::vector<::std::shared_ptr<void>> mem;
	::std::vector<::std::shared_ptr<cell>> held;
	::std::vector<::std::shared_ptr<bytes_cell>> bytes;
	::std::vector<::std::shared_ptr<cell>> lent;
	// How to take back each value the call gives Rust, run if a later argument throws
	// before Rust took them.
	::std::vector<::std::function<void()>> staged;

	explicit frame(jsi::Runtime &rt) : rt(rt) {}
	frame(const frame &) = delete;
	frame &operator=(const frame &) = delete;
	~frame() {
		for (auto u = staged.rbegin(); u != staged.rend(); ++u) {
			(*u)();
		}
		for (auto &c : held) {
			c->release(rt);
		}
		for (auto &b : bytes) {
			b->release();
		}
		// A handle lent for a call into JavaScript closes once it returns.
		for (auto &c : lent) {
			c->closed = true;
		}
	}

	// Storage for `n` values of `T`, held until the call returns.
	template <class T>
	T *alloc(::std::size_t n) {
		auto p = ::std::shared_ptr<T[]>(new T[n == 0 ? 1 : n]());
		mem.push_back(p);
		return p.get();
	}

	// The pointer of the handle `v` of `k`, held until the call returns.
	void *hold(const jsi::Value &v, const kind &k) {
		auto c = cell_of(rt, v, k);
		if (c->closed) {
			error(rt, ::std::string(k.name) + " is closed");
		}
		c->h++;
		held.push_back(c);
		return c->p;
	}

	void *hold_or(const jsi::Value &v, const kind &k) {
		return v.isUndefined() ? nullptr : hold(v, k);
	}

	// A handle Rust lends for a call into JavaScript, closed after it.
	jsi::Value lend(void *p, const kind &k) {
		jsi::Value v = made(rt, p, k, false);
		lent.push_back(v.getObject(rt).getNativeState<cell>(rt));
		return v;
	}

	// A view of `text`'s UTF-8, held until the call returns: a lone surrogate throws.
	c_buf utf8(const jsi::Value &v) {
		if (!v.isString()) {
			type(rt, shown(rt, v) + " is no string");
		}
		::std::u16string u = v.getString(rt).utf16(rt);
		::std::string &s = text.emplace_back();
		s.reserve(u.size() * 3);
		for (::std::size_t i = 0; i < u.size(); i++) {
			::std::uint32_t c = u[i];
			if (c >= 0xd800 && c <= 0xdbff && i + 1 < u.size() && u[i + 1] >= 0xdc00 && u[i + 1] <= 0xdfff) {
				c = 0x10000 + ((c - 0xd800) << 10) + (u[++i] - 0xdc00);
			} else if (c >= 0xd800 && c <= 0xdfff) {
				range(rt, "a string holds a lone surrogate, which no Rust string does");
			}
			if (c < 0x80) {
				s.push_back(static_cast<char>(c));
			} else if (c < 0x800) {
				s.push_back(static_cast<char>(0xc0 | c >> 6));
				s.push_back(static_cast<char>(0x80 | (c & 0x3f)));
			} else if (c < 0x10000) {
				s.push_back(static_cast<char>(0xe0 | c >> 12));
				s.push_back(static_cast<char>(0x80 | (c >> 6 & 0x3f)));
				s.push_back(static_cast<char>(0x80 | (c & 0x3f)));
			} else {
				s.push_back(static_cast<char>(0xf0 | c >> 18));
				s.push_back(static_cast<char>(0x80 | (c >> 12 & 0x3f)));
				s.push_back(static_cast<char>(0x80 | (c >> 6 & 0x3f)));
				s.push_back(static_cast<char>(0x80 | (c & 0x3f)));
			}
		}
		return c_buf{reinterpret_cast<const ::std::uint8_t *>(s.data()), s.size(), nullptr};
	}

	// A view of the bytes of a `Uint8Array`, or of a `std.Bytes` a call returned, held until
	// the call returns.
	c_buf view(const jsi::Value &v) {
		if (v.isObject()) {
			jsi::Object o = v.getObject(rt);
			if (o.hasNativeState<bytes_cell>(rt)) {
				auto b = o.getNativeState<bytes_cell>(rt);
				if (b->closed) {
					error(rt, "Bytes is closed");
				}
				b->h++;
				bytes.push_back(b);
				return c_buf{b->buf.ptr, b->buf.len, nullptr};
			}
			jsi::Value copy = W(rt).bytes_copy.call(rt, jsi::Value(rt, v));
			if (!copy.isUndefined()) {
				// A copy `std.Bytes` holds.
				return array(copy, "Uint8Array");
			}
			if (o.instanceOf(rt, W(rt).uint8)) {
				return array(v, "Uint8Array");
			}
		}
		type(rt, shown(rt, v) + " is no Uint8Array");
	}

	// What Rust takes by value of the bytes `view` made: of a `std.Bytes` of Rust's buffer,
	// a second owner of it, even once disposed meanwhile, which only frees the first; of
	// others, the view, which Rust copies.
	c_buf give(c_buf viewed) {
		for (auto &b : bytes) {
			if (viewed.ptr != nullptr && b->buf.ptr == viewed.ptr && b->buf.len == viewed.len) {
				c_buf owner = c_buf_clone(b->buf);
				staged.emplace_back([owner] { c_buf_free(owner); });
				return owner;
			}
		}
		return viewed;
	}

	// A JavaScript value Rust keeps once the call is made.
	remote *keep(const jsi::Value &v);
	// The waker of the function `v`, which Rust drops once the call is made.
	c_waker waker(const jsi::Value &v);
	// The future of the promise `v`, which Rust frees once the call is made: of a payload if
	// `payload`, or of a value if `value`.
	c_foreign_future future(const jsi::Value &v, bool payload = false, bool value = false);

	// Rust took what the call gave it: the call is made.
	void passed() {
		staged.clear();
	}

	// A copy of the bytes a typed array `v`, of the constructor `ctor`, views, held until the
	// call returns. Its kind, buffer, offset, and length are the engine's own, which no property
	// or prototype a caller sets can change: a `Uint8Array`'s through JSI, and another
	// kind's from `%TypedArray%.prototype`'s own `Symbol.toStringTag` getter.
	c_buf array(const jsi::Value &v, const char *ctor) {
		// The engine's own check that it is a typed array, as the kit `install` took may be
		// another's than the binding's: another kind's name alone comes from the kit, which
		// read wrong reads the array's own bytes as other items.
		bool is = v.isObject() && v.getObject(rt).isTypedArray(rt);
		if (is && ::std::strcmp(ctor, "Uint8Array") == 0) {
			is = v.getObject(rt).isUint8Array(rt);
		} else if (is) {
			jsi::Value tag = W(rt).typed_tag.callWithThis(rt, v.getObject(rt));
			is = tag.isString() && tag.getString(rt).utf8(rt) == ctor;
		}
		if (!is) {
			type(rt, shown(rt, v) + " is no " + ctor);
		}
		jsi::TypedArray ta = v.getObject(rt).getTypedArray(rt);
		jsi::ArrayBuffer ab = ta.buffer(rt);
		::std::size_t offset = ta.byteOffset(rt), len = ta.byteLength(rt), size = ab.size(rt);
		if (offset > size || len > size - offset) {
			range(rt, ::std::string(ctor) + " is outside its buffer");
		}
		// An empty array's buffer may have no data, and a null pointer is C's `None`: an
		// empty one points at bytes aligned for any item, as Rust's empty slice does.
		alignas(16) static const ::std::uint8_t empty[16] = {};
		if (len == 0) {
			return c_buf{empty, 0, nullptr};
		}
		// A copy, as the web's is: Rust holds the array as a slice no one writes while it
		// does, but JavaScript a closure the call runs, or a task another thread queues while the
		// call runs, may write the array meanwhile.
		struct alignas(16) block {
			::std::uint8_t b[16];
		};
		auto p = ::std::shared_ptr<block[]>(new block[(len + 15) / 16]);
		::std::memcpy(p.get(), ab.data(rt) + offset, len);
		mem.push_back(p);
		return c_buf{reinterpret_cast<const ::std::uint8_t *>(p.get()), len, nullptr};
	}

	// The `[u8; N]` of a `Uint8Array` of exactly `n` bytes, written to `out`.
	void fixed(const jsi::Value &v, ::std::uint8_t *out, ::std::size_t n) {
		c_buf b = view(v);
		if (b.len != n) {
			range(rt, "a Uint8Array of " + ::std::to_string(b.len) + " bytes is no [u8; " + ::std::to_string(n) + "]");
		}
		::std::memcpy(out, b.ptr, n);
	}
};

// Opaque values.

inline jsi::Value opaque(jsi::Runtime &rt, const void *p, ::std::size_t n) {
	return W(rt).opaque_made.call(rt, W(rt).uint8.callAsConstructor(rt, copied(rt, static_cast<const ::std::uint8_t *>(p), n)));
}

inline void opaque_put(frame &f, const jsi::Value &v, void *p, ::std::size_t n) {
	jsi::Value bytes = W(f.rt).opaque_bytes.call(f.rt, jsi::Value(f.rt, v));
	c_buf b = f.array(bytes, "Uint8Array");
	if (b.len != n) {
		range(f.rt, "a value Rust made is no other's");
	}
	::std::memcpy(p, b.ptr, n);
}

// Std's values.

inline jsi::Value octets(jsi::Runtime &rt, const ::std::uint8_t *p, ::std::size_t n) {
	jsi::Object o(rt);
	o.setProperty(rt, "octets", W(rt).uint8.callAsConstructor(rt, copied(rt, p, n)));
	return o;
}

inline jsi::Value tagged(jsi::Runtime &rt, const char *tag, jsi::Value v) {
	jsi::Object o(rt);
	o.setProperty(rt, "tag", jsi::String::createFromAscii(rt, tag));
	o.setProperty(rt, "_0", v);
	return o;
}

inline ::std::string tag(jsi::Runtime &rt, const jsi::Object &o) {
	jsi::Value t = o.getProperty(rt, "tag");
	return t.isString() ? t.getString(rt).utf8(rt) : ::std::string();
}

inline jsi::Value of_ipv4(jsi::Runtime &rt, const c_ipv4_addr &v) {
	return octets(rt, v.octets, 4);
}

inline jsi::Value of_ipv6(jsi::Runtime &rt, const c_ipv6_addr &v) {
	return octets(rt, v.octets, 16);
}

inline jsi::Value of_ip(jsi::Runtime &rt, const c_ip_addr &v) {
	return v.v6 ? tagged(rt, "V6", of_ipv6(rt, v.ip.v6)) : tagged(rt, "V4", of_ipv4(rt, v.ip.v4));
}

inline jsi::Value of_socket_v4(jsi::Runtime &rt, const c_socket_addr_v4 &v) {
	jsi::Object o(rt);
	o.setProperty(rt, "ip", of_ipv4(rt, v.ip));
	o.setProperty(rt, "port", static_cast<double>(v.port));
	return o;
}

inline jsi::Value of_socket_v6(jsi::Runtime &rt, const c_socket_addr_v6 &v) {
	jsi::Object o(rt);
	o.setProperty(rt, "ip", of_ipv6(rt, v.ip));
	o.setProperty(rt, "port", static_cast<double>(v.port));
	o.setProperty(rt, "flowinfo", static_cast<double>(v.flowinfo));
	o.setProperty(rt, "scopeId", static_cast<double>(v.scope_id));
	return o;
}

inline jsi::Value of_socket(jsi::Runtime &rt, const c_socket_addr &v) {
	return v.v6 ? tagged(rt, "V6", of_socket_v6(rt, v.addr.v6)) : tagged(rt, "V4", of_socket_v4(rt, v.addr.v4));
}

inline void ipv4(frame &f, const jsi::Value &v, c_ipv4_addr &out) {
	f.fixed(get(f.rt, obj(f.rt, v, "Ipv4Addr"), "octets"), out.octets, 4);
}

inline void ipv6(frame &f, const jsi::Value &v, c_ipv6_addr &out) {
	f.fixed(get(f.rt, obj(f.rt, v, "Ipv6Addr"), "octets"), out.octets, 16);
}

inline void ip(frame &f, const jsi::Value &v, c_ip_addr &out) {
	jsi::Object o = obj(f.rt, v, "IpAddr");
	::std::string t = tag(f.rt, o);
	out = c_ip_addr{};
	if (t == "V4") {
		ipv4(f, get(f.rt, o, "_0"), out.ip.v4);
	} else if (t == "V6") {
		out.v6 = true;
		ipv6(f, get(f.rt, o, "_0"), out.ip.v6);
	} else {
		range(f.rt, "an IpAddr is V4 or V6");
	}
}

inline void socket_v4(frame &f, const jsi::Value &v, c_socket_addr_v4 &out) {
	jsi::Object o = obj(f.rt, v, "SocketAddrV4");
	ipv4(f, get(f.rt, o, "ip"), out.ip);
	out.port = int_<::std::uint16_t>(f.rt, get(f.rt, o, "port"), 0, 0xffff, "u16");
}

inline void socket_v6(frame &f, const jsi::Value &v, c_socket_addr_v6 &out) {
	jsi::Object o = obj(f.rt, v, "SocketAddrV6");
	ipv6(f, get(f.rt, o, "ip"), out.ip);
	out.port = int_<::std::uint16_t>(f.rt, get(f.rt, o, "port"), 0, 0xffff, "u16");
	out.flowinfo = int_<::std::uint32_t>(f.rt, get(f.rt, o, "flowinfo"), 0, 0xffffffff, "u32");
	out.scope_id = int_<::std::uint32_t>(f.rt, get(f.rt, o, "scopeId"), 0, 0xffffffff, "u32");
}

inline void socket(frame &f, const jsi::Value &v, c_socket_addr &out) {
	jsi::Object o = obj(f.rt, v, "SocketAddr");
	::std::string t = tag(f.rt, o);
	out = c_socket_addr{};
	if (t == "V4") {
		socket_v4(f, get(f.rt, o, "_0"), out.addr.v4);
	} else if (t == "V6") {
		out.v6 = true;
		socket_v6(f, get(f.rt, o, "_0"), out.addr.v6);
	} else {
		range(f.rt, "a SocketAddr is V4 or V6");
	}
}

inline jsi::Value of_duration(jsi::Runtime &rt, const c_duration &v) {
	jsi::Object o(rt);
	o.setProperty(rt, "secs", of_u64(rt, v.secs));
	o.setProperty(rt, "nanos", static_cast<double>(v.nanos));
	return o;
}

inline void duration(frame &f, const jsi::Value &v, c_duration &out) {
	jsi::Object o = obj(f.rt, v, "Duration");
	out.secs = u64(f.rt, get(f.rt, o, "secs"));
	out.nanos = int_<::std::uint32_t>(f.rt, get(f.rt, o, "nanos"), 0, 999999999, "Duration's nanos");
}

inline jsi::Value of_path(jsi::Runtime &rt, c_buf buf, bool own) {
	jsi::Object o(rt);
	o.setProperty(rt, "bytes", u8s(rt, buf, own));
	return o;
}

inline c_buf path(frame &f, const jsi::Value &v) {
	return f.view(get(f.rt, obj(f.rt, v, "PathBuf"), "bytes"));
}

inline bool none(jsi::Runtime &rt, const jsi::Value &v) {
	return jsi::Value::strictEquals(rt, v, W(rt).none);
}

// The `Some` of a `std.Option`, an option inside another, holding `v`.
inline jsi::Value some(jsi::Runtime &rt, jsi::Value v) {
	jsi::Object o(rt);
	o.setProperty(rt, "value", v);
	return o;
}

// The `std.Option` of an option inside another, `v` as its own lift made it: its `None` is
// `std.None` where its `Some` holds `()`, else `undefined`.
inline jsi::Value wrapped(jsi::Runtime &rt, jsi::Value v, bool unit) {
	if (unit ? none(rt, v) : v.isUndefined()) {
		return jsi::Value(rt, W(rt).none);
	}
	return some(rt, ::std::move(v));
}

// The option inside another of its `std.Option` `v`, as [wrapped] takes it.
inline jsi::Value unwrapped(jsi::Runtime &rt, const jsi::Value &v, bool unit) {
	if (none(rt, v)) {
		return unit ? jsi::Value(rt, W(rt).none) : jsi::Value::undefined();
	}
	return get(rt, obj(rt, v, "Option"), "value");
}

// What JavaScript implements for Rust: values Rust holds, freed on the JavaScript thread.

// A JavaScript value Rust holds, freed on the JavaScript thread: in a runtime since gone,
// leaked. A relay, unless Rust only posts to it.
struct remote {
	::std::shared_ptr<world> w;
	jsi::Value v;
	bool relay;
	remote(jsi::Runtime &rt, const jsi::Value &v, bool relay = true) : w(of(rt)), v(rt, v), relay(relay) {
		w->relays.fetch_add(relay, ::std::memory_order_relaxed);
	}
	remote(const remote &) = delete;
	remote &operator=(const remote &) = delete;
	~remote() {
		let_go();
	}
	// Uncount it, as nothing calls it any more, once.
	void let_go() {
		if (::std::exchange(relay, false)) {
			w->relays.fetch_sub(1, ::std::memory_order_relaxed);
		}
	}
};

// Run `job` on the JavaScript thread later, unless its runtime is gone.
inline void post(const ::std::shared_ptr<world> &w, ::std::function<void(jsi::Runtime &)> job) {
	if (w->alive.load(::std::memory_order_acquire)) {
		w->post(::std::move(job));
	}
}

// Free `r` on its thread, later, as a drop may run inside the garbage collector's sweep;
// in a runtime since gone, leaked.
inline void release(remote *r) {
	r->let_go();
	auto w = r->w;
	post(w, [r](jsi::Runtime &) { delete r; });
}

// Run `job` for Rust on the JavaScript thread: at once on it, or else from another thread as
// a task, which this thread waits on, running meanwhile each call into Rust the job makes,
// and each call queued for it if it is a home, as the JavaScript may call back into a value
// the home holds through another thread. Nothing, where the runtime is gone before the job
// runs.
template <class T>
::std::optional<T> try_js(::std::shared_ptr<world> w, ::std::function<T(jsi::Runtime &)> &job) {
	if (!w->alive.load(::std::memory_order_acquire)) {
		return ::std::nullopt;
	}
	if (running == w.get() || w->here()) {
		// The JavaScript thread, running JavaScript or a call into Rust on its own stack.
		struct back {
			world *was;
			~back() {
				running = was;
			}
		} restore{::std::exchange(running, w.get())};
		return job(*w->rt);
	}
	::std::optional<T> out;
	::std::function<void(jsi::Runtime &)> run = [&](jsi::Runtime &rt) { out.emplace(job(rt)); };
	// Whether this thread is a home, which `c_thread_wait` says at once of a wait already done.
	bool home = c_thread_wait(
	    [](void *, c_waker wake) {
		    if (wake.drop != nullptr) {
			    wake.drop(wake.data);
		    }
	    },
	    [](void *) { return true; }, nullptr);
	task t{w.get(), &run, c_thread_act(0) & ~::std::size_t{1}, home};
	if (!push(w, &t)) {
		return ::std::nullopt;
	}
	auto ready = [](void *p) { return static_cast<task *>(p)->ready(); };
	// A home's waker, kept unless the waiter has something to do already.
	auto waiting = [](void *p, c_waker wake) {
		auto *t = static_cast<task *>(p);
		{
			::std::lock_guard<::std::mutex> lock(t->w->m);
			if (!t->ready()) {
				t->wake = wake;
				return;
			}
		}
		if (wake.drop != nullptr) {
			wake.drop(wake.data);
		}
	};
	for (;;) {
		if (!c_thread_wait(waiting, ready, &t) && !spin([&] { return t.ready(); })) {
			::std::unique_lock<::std::mutex> lock(w->m);
			w->ran.wait(lock, [&] { return t.ready(); });
		}
		lent *l = t.lend.exchange(nullptr, ::std::memory_order_acquire);
		if (l == nullptr) {
			break;
		}
		perform(l);
	}
	if (t.state.load(::std::memory_order_acquire) == task::gone) {
		return ::std::nullopt;
	}
	return out;
}

// `try_js`, which a call needs the result of: a runtime gone aborts.
template <class T>
T on_js(const ::std::shared_ptr<world> &w, const char *what, ::std::function<T(jsi::Runtime &)> job) {
	::std::optional<T> v = try_js<T>(w, job);
	if (!v.has_value()) {
		fail(::std::string(what) + ": its JavaScript runtime was gone");
	}
	return ::std::move(*v);
}

// `try_js` for a drop, which leaks what it would release once the runtime is gone, as a
// drop has nothing to return.
inline void drop_on_js(const ::std::shared_ptr<world> &w, ::std::function<void(jsi::Runtime &)> job) {
	::std::function<bool(jsi::Runtime &)> run = [&](jsi::Runtime &rt) {
		job(rt);
		return true;
	};
	try_js<bool>(w, run);
}

// What a call into JavaScript `what` does for Rust: what it throws aborts, as Rust has
// nowhere to unwind to.
template <class T>
T out(const ::std::shared_ptr<world> &w, const char *what, ::std::function<T(jsi::Runtime &)> job) {
	return on_js<T>(w, what, [&](jsi::Runtime &rt) -> T {
		try {
			return job(rt);
		} catch (const jsi::JSError &e) {
			fail(::std::string(what) + ": a call into JavaScript threw " + e.getStack());
		} catch (const ::std::exception &e) {
			fail(::std::string(what) + ": a call into JavaScript threw " + e.what());
		}
	});
}

// A count of references, held by the module and, once given a waker, by Rust.
struct node {
	::std::atomic<::std::size_t> refs{1};
	virtual ~node() = default;
	virtual void wake() = 0;
	void ref() {
		refs.fetch_add(1, ::std::memory_order_relaxed);
	}
	void unref() {
		if (refs.fetch_sub(1, ::std::memory_order_acq_rel) == 1) {
			delete this;
		}
	}
};

inline void wake_node(void *data) {
	static_cast<node *>(data)->wake();
}

inline void drop_node(void *data) {
	static_cast<node *>(data)->unref();
}

// `n` as a waker that borrows its reference, which Rust reuses when given it again.
inline c_waker lend(node *n) {
	return c_waker{&wake_node, &drop_node, n};
}

// `n` as a waker holding a new reference, which Rust drops.
inline c_waker give(node *n) {
	n->ref();
	return lend(n);
}

// A new reference to `n` for a posted job, released once the job is destroyed, whether it
// ran or `post` discarded it with its runtime gone.
inline ::std::shared_ptr<node> held(node *n) {
	n->ref();
	return ::std::shared_ptr<node>(n, [](node *n) { n->unref(); });
}

// A function JavaScript gave as a waker: each wake calls it on a microtask of its thread.
struct js_waker final : node {
	remote *f;
	explicit js_waker(remote *f) : f(f) {}
	~js_waker() override {
		release(f);
	}
	void wake() override {
		remote *f = this->f;
		post(f->w, [self = held(this), f](jsi::Runtime &rt) {
			try {
				f->v.getObject(rt).asFunction(rt).call(rt);
			} catch (const jsi::JSError &e) {
				fail(::std::string("a waker: a call into JavaScript threw ") + e.getStack());
			}
		});
	}
};

inline c_waker waker_of(jsi::Runtime &rt, const jsi::Value &v) {
	if (!v.isObject() || !v.getObject(rt).isFunction(rt)) {
		type(rt, shown(rt, v) + " is no function");
	}
	return lend(new js_waker(new remote(rt, v, false)));
}

// A waker Rust returned, the state of a `std.Waker`: disposed, and dropped in Rust once no
// wake of it runs, as JavaScript a wake calls may dispose it.
struct waker_cell : jsi::NativeState {
	::std::shared_ptr<world> home;
	c_waker w;
	bool closed = false;
	bool dropped = false;
	::std::uint32_t waking = 0;
	waker_cell(::std::shared_ptr<world> home, c_waker w) : home(::std::move(home)), w(w) {}
	~waker_cell() override {
		if (!dropped && w.drop != nullptr) {
			collected(home, [w = w] { w.drop(w.data); });
		}
	}
	void wake(jsi::Runtime &rt) {
		if (closed) {
			error(rt, "Waker is closed");
		}
		waking++;
		rust(rt, [&] { w.wake(w.data); });
		waking--;
		settle(rt);
	}
	void dispose(jsi::Runtime &rt) {
		closed = true;
		settle(rt);
	}
	// Drop Rust's waker once disposed and no wake runs.
	void settle(jsi::Runtime &rt) {
		if (closed && waking == 0 && !dropped) {
			dropped = true;
			if (w.drop != nullptr) {
				rust(rt, [&] { w.drop(w.data); });
			}
		}
	}
};

inline jsi::Value of_waker(jsi::Runtime &rt, c_waker w) {
	jsi::Object o = jsi::Object::create(rt, W(rt).waker);
	o.setNativeState(rt, ::std::make_shared<waker_cell>(of(rt), w));
	return o;
}

// A promise JavaScript gave Rust as a future: settled once, which wakes the waker of Rust's
// last poll, and polled from any thread. One of a payload keeps what its promise settled to,
// which Rust hands back as its payload; one of a value keeps what its promise resolved to,
// which Rust's ready poll sets in its slot.
struct foreign {
	::std::mutex m;
	bool done = false;
	bool subscribed = false;
	c_waker w{};
	// The promise, and its `then` as the conversion read it.
	remote *promise, *then;
	bool payload, value;
	// What a payload's promise settled to, and whether it rejected with it, or what a value's
	// resolved to.
	remote *settled = nullptr;
	bool rejected = false;
	foreign(remote *promise, remote *then, bool payload, bool value)
	    : promise(promise), then(then), payload(payload), value(value) {}

	// Settled, a payload's to `value`, which Rust dropping it first releases.
	void settle(jsi::Runtime &rt, remote *value = nullptr, bool failed = false) {
		c_waker w{};
		{
			::std::lock_guard<::std::mutex> lock(m);
			if (done) {
				if (value != nullptr) {
					release(value);
				}
				return;
			}
			done = true;
			settled = value;
			rejected = failed;
			w = ::std::exchange(this->w, c_waker{});
		}
		rust(rt, [&] {
			if (w.wake != nullptr) {
				w.wake(w.data);
			}
			if (w.drop != nullptr) {
				w.drop(w.data);
			}
		});
	}

	// Whether it settled, or Rust dropped it.
	bool over() {
		::std::lock_guard<::std::mutex> lock(m);
		return done;
	}
};

// Subscribe to the promise of `self` on its JavaScript thread: the first poll's job, or the
// acceptance of a payload's promise, whose rejection is its outcome and so never unhandled.
inline void subscribe(jsi::Runtime &rt, const ::std::shared_ptr<foreign> &self) {
	// Settled, or cancelled if the promise is a call into Rust, whose `Cancelled` it
	// stands for; any other rejection aborts.
	auto then = jsi::Function::createFromHostFunction(
	    rt, jsi::PropNameID::forAscii(rt, "settled"), 1,
	    [self](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		    if (self->payload || self->value) {
			    self->settle(rt, new remote(rt, n > 0 ? jsi::Value(rt, a[0]) : jsi::Value::undefined()));
		    } else {
			    self->settle(rt);
		    }
		    return jsi::Value::undefined();
	    });
	auto caught = jsi::Function::createFromHostFunction(
	    rt, jsi::PropNameID::forAscii(rt, "rejected"), 1,
	    [self](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		    // A payload's rejection, its original reason, is what Rust hands back.
		    if (self->payload) {
			    self->settle(rt, new remote(rt, n > 0 ? jsi::Value(rt, a[0]) : jsi::Value::undefined()), true);
			    return jsi::Value::undefined();
		    }
		    // Once Rust dropped it, nothing waits for what it settles to.
		    if (self->over() || (n > 0 && bool_(rt, W(rt).is_cancelled.call(rt, jsi::Value(rt, a[0]))))) {
			    self->settle(rt);
			    return jsi::Value::undefined();
		    }
		    fail("a future given to Rust: it rejected with " + (n > 0 ? shown(rt, a[0]) : ::std::string("nothing")));
	    });
	jsi::Object p = self->promise->v.getObject(rt);
	self->then->v.getObject(rt).asFunction(rt).callWithThis(rt, p, then, caught);
}

inline bool foreign_poll(void *data, c_waker w) {
	auto *f = static_cast<::std::shared_ptr<foreign> *>(data);
	auto self = *f;
	c_waker old{};
	bool first = false;
	{
		::std::lock_guard<::std::mutex> lock(self->m);
		if (self->done) {
			old = w;
		} else {
			old = ::std::exchange(self->w, w);
			first = !::std::exchange(self->subscribed, true);
		}
	}
	if (old.drop != nullptr) {
		old.drop(old.data);
	}
	if (first) {
		post(self->promise->w, [self](jsi::Runtime &rt) {
			// Dropped by Rust since, and cancelled: nothing waits for it.
			if (self->over()) {
				return;
			}
			subscribe(rt, self);
		});
	}
	{
		::std::lock_guard<::std::mutex> lock(self->m);
		return self->done;
	}
}

inline void foreign_free(void *data) {
	auto *f = static_cast<::std::shared_ptr<foreign> *>(data);
	auto self = *f;
	delete f;
	c_waker w{};
	remote *settled = nullptr;
	{
		::std::lock_guard<::std::mutex> lock(self->m);
		self->done = true;
		w = ::std::exchange(self->w, c_waker{});
		settled = ::std::exchange(self->settled, nullptr);
	}
	if (w.drop != nullptr) {
		w.drop(w.data);
	}
	if (settled != nullptr) {
		release(settled);
	}
	remote *p = self->promise, *t = self->then;
	// A call into Rust given back is cancelled once Rust drops it, at the drop, as the web's
	// is: cancelled later, its own poll, already posted, could take what it waited for.
	auto cancel = [p, t](jsi::Runtime &rt) {
		try {
			W(rt).cancel_call.call(rt, jsi::Value(rt, p->v));
		} catch (const jsi::JSError &e) {
			fail(::std::string("a future's drop: a call into JavaScript threw ") + e.getStack());
		}
		// Later, after a subscription its first poll posted, which reads them.
		release(p);
		release(t);
	};
	// Unless this thread runs JavaScript now, as a collection's drop does.
	if (running != nullptr) {
		post(p->w, cancel);
	} else {
		drop_on_js(p->w, cancel);
	}
}

// Poll a future of a value as `foreign_poll` does: once it is ready, `set` sets what its
// promise resolved to in the slot of Rust's poll, on the JavaScript thread while this one
// waits. One cancelled, which has no value, aborts, as a rejection does.
inline bool value_poll(void *data, c_waker w, ::std::function<void(jsi::Runtime &, const jsi::Value &)> set) {
	if (!foreign_poll(data, w)) {
		return false;
	}
	auto self = *static_cast<::std::shared_ptr<foreign> *>(data);
	remote *settled;
	{
		::std::lock_guard<::std::mutex> lock(self->m);
		settled = ::std::exchange(self->settled, nullptr);
	}
	if (settled == nullptr) {
		fail("a future of a value given to Rust: it was cancelled, so it has no value");
	}
	// A world of its own, which `out` reads after the job deletes `settled`.
	auto world = settled->w;
	out<bool>(world, "a future's poll", [&](jsi::Runtime &rt) -> bool {
		set(rt, settled->v);
		delete settled;
		return true;
	});
	return true;
}

inline void future_discard(c_foreign_future future);

// A thenable whose `then` is a function, checked here rather than at Rust's first poll,
// which runs later on a posted job: of a payload if `payload`, or of a value if `value`.
inline c_foreign_future future_of(jsi::Runtime &rt, const jsi::Value &v, bool payload = false, bool value = false) {
	jsi::Value then = v.isObject() ? v.getObject(rt).getProperty(rt, "then") : jsi::Value::undefined();
	if (!then.isObject() || !then.getObject(rt).isFunction(rt)) {
		type(rt, shown(rt, v) + " is no Promise");
	}
	auto *f = new ::std::shared_ptr<foreign>(
	    ::std::make_shared<foreign>(new remote(rt, v), new remote(rt, then), payload, value));
	// A payload's promise is subscribed now, as the web's is, so a rejection before Rust's
	// first poll, or after Rust gave up on it, is its outcome rather than unhandled.
	c_foreign_future out{&foreign_poll, &foreign_free, f};
	if (payload) {
		(*f)->subscribed = true;
		try {
			subscribe(rt, *f);
		} catch (...) {
			// A thenable whose `then` threw: freed here, as the call that would stage it fails.
			future_discard(out);
			throw;
		}
	}
	return out;
}

// Free `future` on the JavaScript thread before Rust took it, as a call whose later
// argument threw never made it: nothing polled it, so nothing was cancelled.
inline void future_discard(c_foreign_future future) {
	auto *f = static_cast<::std::shared_ptr<foreign> *>(future.data);
	// A payload's promise was subscribed at once: what it settles to later is released.
	remote *settled = nullptr;
	{
		::std::lock_guard<::std::mutex> lock((*f)->m);
		(*f)->done = true;
		settled = ::std::exchange((*f)->settled, nullptr);
	}
	if (settled != nullptr) {
		release(settled);
	}
	delete (*f)->promise;
	delete (*f)->then;
	delete f;
}

// What the promise of a payload future of this runtime settled to, from the payload Rust
// handed back of `data` and `tag`, released here: a throw of its rejection. Any other
// payload aborts, before its data is read.
inline jsi::Value payload_take(jsi::Runtime &rt, void *data, const void *tag) {
	if (tag != reinterpret_cast<const void *>(&foreign_poll) || data == nullptr) {
		fail("a payload Rust handed back: no future of this runtime produced it");
	}
	auto self = *static_cast<::std::shared_ptr<foreign> *>(data);
	jsi::Value value = jsi::Value::undefined();
	bool rejected;
	{
		::std::lock_guard<::std::mutex> lock(self->m);
		// The tag is the module's, shared by every runtime it installs into, so the settled
		// value's own runtime tells one of another or a torn-down runtime apart.
		if (!self->payload || self->settled == nullptr || self->settled->w != of(rt)) {
			fail("a payload Rust handed back: no future of this runtime produced it");
		}
		value = jsi::Value(rt, self->settled->v);
		rejected = self->rejected;
	}
	foreign_free(data);
	if (rejected) {
		throw jsi::JSError(rt, ::std::move(value));
	}
	return value;
}

inline remote *frame::keep(const jsi::Value &v) {
	auto *r = new remote(rt, v);
	staged.emplace_back([r] { delete r; });
	return r;
}

inline c_waker frame::waker(const jsi::Value &v) {
	c_waker w = waker_of(rt, v);
	staged.emplace_back([w] { w.drop(w.data); });
	return w;
}

inline c_foreign_future frame::future(const jsi::Value &v, bool payload, bool value) {
	c_foreign_future fut = future_of(rt, v, payload, value);
	staged.emplace_back([fut] { future_discard(fut); });
	return fut;
}

// A reader JavaScript lends Rust for a call, read from any thread.
inline bool reader_error(const jsi::JSError &e, c_buf *err) {
	::std::string m = e.getMessage();
	*err = c_buf_copy(c_buf{reinterpret_cast<const ::std::uint8_t *>(m.data()), m.size(), nullptr});
	return false;
}

inline bool reader_read(void *data, ::std::uint8_t *buf, ::std::size_t len, ::std::size_t *n, c_buf *err) {
	auto *r = static_cast<remote *>(data);
	return out<bool>(r->w, "a reader's read", [&](jsi::Runtime &rt) -> bool {
		// The chunk's bytes are this buffer's, which the call reads back itself: none of the
		// chunk's properties, which `read` may redefine, nor its `ArrayBuffer`, which `read` may
		// detach, says where they are.
		auto into = ::std::make_shared<copy>(nullptr, len);
		jsi::Object chunk = obj(rt, W(rt).uint8.callAsConstructor(rt, jsi::ArrayBuffer(rt, into)), "Uint8Array");
		jsi::Value got;
		try {
			jsi::Object reader = r->v.getObject(rt);
			got = reader.getPropertyAsFunction(rt, "read").callWithThis(rt, reader, chunk);
		} catch (const jsi::JSError &e) {
			return reader_error(e, err);
		}
		double g = got.isNumber() ? got.getNumber() : -1;
		if (integral(g) && g > 0 && g <= static_cast<double>(len)) {
			::std::memcpy(buf, into->data(), static_cast<::std::size_t>(g));
		}
		// Past `len`, which Rust refuses, where it is no count.
		*n = integral(g) && g >= 0 && g <= static_cast<double>(len) ? static_cast<::std::size_t>(g) : SIZE_MAX;
		return true;
	});
}

inline bool reader_seek(void *data, int whence, ::std::int64_t offset, ::std::uint64_t *position, c_buf *err) {
	auto *r = static_cast<remote *>(data);
	return out<bool>(r->w, "a reader's seek", [&](jsi::Runtime &rt) -> bool {
		const char *from = whence == 0 ? "Start" : whence == 1 ? "Current" : "End";
		jsi::Value at = whence == 0 ? of_u64(rt, static_cast<::std::uint64_t>(offset)) : of_i64(rt, offset);
		jsi::Value got;
		try {
			jsi::Object reader = r->v.getObject(rt);
			got = reader.getPropertyAsFunction(rt, "seek").callWithThis(rt, reader, at, jsi::String::createFromAscii(rt, from));
		} catch (const jsi::JSError &e) {
			return reader_error(e, err);
		}
		*position = u64(rt, got);
		return true;
	});
}

inline c_foreign_reader reader_of(frame &f, const jsi::Value &v) {
	obj(f.rt, v, "Reader");
	auto *r = new remote(f.rt, v);
	f.mem.push_back(::std::shared_ptr<remote>(r));
	return c_foreign_reader{&reader_read, &reader_seek, r};
}

// An implementation of a trait JavaScript gave Rust, closed with `close` once Rust drops it,
// later on the JavaScript thread.
inline void trait_free(void *data) {
	auto *r = static_cast<remote *>(data);
	auto close = [r](jsi::Runtime &rt) {
		try {
			jsi::Object o = r->v.getObject(rt);
			jsi::Value close = o.getProperty(rt, "close");
			if (close.isObject()) {
				close.getObject(rt).asFunction(rt).callWithThis(rt, o);
			}
		} catch (const jsi::JSError &e) {
			fail(::std::string("a drop: a call into JavaScript threw ") + e.getStack());
		}
		delete r;
	};
	// At the drop, as Rust's own runs, unless this thread runs JavaScript now.
	if (running != nullptr) {
		post(r->w, close);
	} else {
		drop_on_js(r->w, close);
	}
}

// A closure JavaScript gave Rust to keep, freed once Rust drops it.
inline void closure_free(void *data) {
	release(static_cast<remote *>(data));
}

// The implementation `data` holds, a trait's or a closure's.
inline jsi::Object found(jsi::Runtime &rt, void *data) {
	return static_cast<remote *>(data)->v.getObject(rt);
}

// Futures: a call into Rust's async API polls its future once as it is made, and again on
// the JavaScript thread each time Rust wakes it, never inside the wake.
struct pending final : node {
	::std::shared_ptr<world> w;
	void *f;
	void (*free_)(void *);
	// Polls the future with a waker, settling the promise once it is ready: whether it was.
	::std::function<bool(jsi::Runtime &, void *, c_waker, jsi::Function &, jsi::Function &)> poll_;
	::std::optional<jsi::Function> resolve, reject;
	::std::atomic<bool> queued{false};
	bool given = false;
	bool polling = false;
	bool cancelled = false;

	pending(jsi::Runtime &rt, void *f, void (*free)(void *)) : w(of(rt)), f(f), free_(free) {}
	// Once nothing can poll it: its promise collected, and Rust's waker dropped, which may be
	// on any thread, even once its runtime is gone. On the JavaScript thread, as the collector
	// drops it, its future is freed on a posted job. A promise never settled leaves its
	// functions to free on the JavaScript thread, which `post` leaks once the runtime is gone.
	~pending() override {
		if (f != nullptr && w->here()) {
			collected(w, [free = free_, f = f] { free(f); });
		} else if (f != nullptr) {
			free_(f);
		}
		if (resolve.has_value()) {
			auto *fs = new ::std::pair<jsi::Function, jsi::Function>(::std::move(*resolve), ::std::move(*reject));
			post(w, [fs](jsi::Runtime &) { delete fs; });
		}
	}

	void wake() override {
		if (queued.exchange(true, ::std::memory_order_acq_rel)) {
			return;
		}
		post(w, [this, self = held(this)](jsi::Runtime &rt) {
			queued.store(false, ::std::memory_order_release);
			if (f != nullptr && !polling) {
				step(rt);
			}
		});
	}

	void step(jsi::Runtime &rt) {
		polling = true;
		c_waker waker = given ? lend(this) : give(this);
		given = true;
		bool done;
		try {
			done = poll_(rt, f, waker, *resolve, *reject);
		} catch (const jsi::JSError &e) {
			polling = false;
			finish(rt);
			reject->call(rt, e.value());
			settled();
			return;
		}
		polling = false;
		if (done) {
			finish(rt);
			settled();
		} else if (cancelled) {
			cancel(rt);
		}
	}

	// Its promise's functions go once it settled, which hold its promise, whose `cancel`
	// holds this.
	void settled() {
		resolve.reset();
		reject.reset();
	}

	// `f` is detached before the free, so a `cancel` from a task the JavaScript thread runs
	// while it serves the free finds it gone.
	void finish(jsi::Runtime &rt) {
		if (void *g = ::std::exchange(f, nullptr)) {
			rust(rt, [&] { free_(g); });
		}
	}

	void cancel(jsi::Runtime &rt) {
		finish(rt);
		reject->call(rt, W(rt).cancelled.call(rt));
		settled();
	}
};

// The `Call` of a future that pended at its start, `f`, which `poll` polls and `free`
// frees: its promise, whose `cancel` cancels it in Rust.
inline jsi::Value pend(jsi::Runtime &rt, void *f, void (*free)(void *),
                       ::std::function<bool(jsi::Runtime &, void *, c_waker, jsi::Function &, jsi::Function &)> poll) {
	auto *p = new pending(rt, f, free);
	p->poll_ = ::std::move(poll);
	// The promise's `cancel` holds a reference, for a call however late.
	p->ref();
	::std::shared_ptr<pending> held(p, [](pending *p) { p->unref(); });
	auto cancel = jsi::Function::createFromHostFunction(
	    rt, jsi::PropNameID::forAscii(rt, "cancel"), 0,
	    [held](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *, ::std::size_t) {
		    pending *p = held.get();
		    if (p->f != nullptr && !p->cancelled) {
			    p->cancelled = true;
			    if (!p->polling) {
				    p->cancel(rt);
			    }
		    }
		    return jsi::Value::undefined();
	    });
	jsi::Array made = arr(rt, W(rt).pending.call(rt, cancel));
	p->resolve.emplace(function(rt, made.getValueAtIndex(rt, 1)));
	p->reject.emplace(function(rt, made.getValueAtIndex(rt, 2)));
	jsi::Value promise = made.getValueAtIndex(rt, 0);
	// Rust holds a reference once polled; the module's own goes now.
	p->wake();
	p->unref();
	return promise;
}

// The `Call` of a future ready at its start.
inline jsi::Value ready(jsi::Runtime &rt, jsi::Value v) {
	return W(rt).ready.call(rt, v);
}

// The `Call` of a future ready at its start that rejects with `e`, as a payload's read threw.
inline jsi::Value failed(jsi::Runtime &rt, jsi::Value e) {
	return W(rt).failed.call(rt, e);
}

// A value that is not `Send`, freed on another thread, drops on its own: the JavaScript
// thread drains what other threads freed of its values on a job Rust's wake posts, on that
// thread itself, whose queue it drains, never a worker.
struct drainer final : node {
	::std::shared_ptr<world> w;
	explicit drainer(::std::shared_ptr<world> w) : w(::std::move(w)) {}
	void wake() override {
		// Outside JavaScript, as a call into Rust is, so a drop it drains closes what JavaScript
		// gave Rust at the drop, rather than on a later job.
		post(w, [](jsi::Runtime &) {
			world *was = ::std::exchange(running, nullptr);
			c_thread_drain();
			running = was;
		});
	}
};

// Refuse an install in `rt` after its first: once only, so what Rust holds of the world stays
// the runtime's, and no kit but the first, the binding's own, which `load` installs before any
// call, reaches the module.
inline void once(jsi::Runtime &rt) {
	if (rt.getRuntimeData(key()) != nullptr) {
		throw jsi::JSError(rt, "the JSI module is installed in this runtime already");
	}
}

// Install the runtime into `rt`, whose `kit` is what `rt.ts` gives it. `rt` holds its world
// until it is destroyed.
inline void install(jsi::Runtime &rt, post_t post, jsi::Object kit) {
	once(rt);
	auto w = ::std::make_shared<world>(rt, ::std::move(post), ::std::move(kit));
	rt.setRuntimeData(key(), ::std::make_shared<teardown>(w));
	running = w.get();
	// The JavaScript thread acts as itself, as its workers act as it, so a future that is not
	// `Send` it frees waits for its home to drop it, freeing what the future borrowed.
	c_thread_act(c_thread_act(0) & ~::std::size_t{1});
	if (c_drains) {
		auto *d = new drainer(w);
		c_thread_wake(lend(d));
	}
}

// The functions of `rt.ts`'s handles, bytes, and wakers.
inline void natives(jsi::Runtime &rt, jsi::Object &n) {
	auto fn = [&](const char *name, unsigned argc, jsi::HostFunctionType f) {
		n.setProperty(rt, name, jsi::Function::createFromHostFunction(rt, jsi::PropNameID::forAscii(rt, name), argc, ::std::move(f)));
	};
	fn("$dispose", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		auto c = state_of<cell>(rt, arg(a, n, 0), "handle");
		if (c->closed) {
			return jsi::Value::undefined();
		}
		if (c->owned && c->k->drop != nullptr) {
			// Closed and held while Rust drops it, so JavaScript its `Drop` calls finds it
			// closed, rather than drop it again and free what the drop still runs in.
			c->closed = true;
			c->h++;
			::std::int32_t s = 0;
			rust(rt, [&] { c->k->drop(c->p, &s); });
			c->h--;
			if (s != 0) {
				c->closed = false;
				status(rt, s, c->k->dropping);
			}
		} else if (c->h != 1) {
			error(rt, ::std::string(c->k->name) + ": a handle is already borrowed");
		}
		c->closed = true;
		c->release(rt);
		return jsi::Value::undefined();
	});
	fn("$bytesFree", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		auto b = state_of<bytes_cell>(rt, arg(a, n, 0), "Bytes of Rust's buffer");
		if (!b->closed) {
			b->closed = true;
			b->release();
		}
		return jsi::Value::undefined();
	});
	// The byte at `i`, checked open and in bounds: `at`'s, whose index it converted.
	fn("$bytesAt", 2, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		auto b = state_of<bytes_cell>(rt, arg(a, n, 0), "Bytes of Rust's buffer");
		if (b->closed) {
			error(rt, "Bytes is closed");
		}
		const jsi::Value &v = arg(a, n, 1);
		double d = v.isNumber() ? v.getNumber() : -1;
		if (!(d >= 0 && d < static_cast<double>(b->buf.len) && d == ::std::floor(d))) {
			type(rt, shown(rt, v) + " is no index of the bytes");
		}
		return jsi::Value(static_cast<double>(b->buf.ptr[static_cast<::std::size_t>(d)]));
	});
	// A copy of the bytes from `from` up to `to`, checked open and read at once, so no
	// JavaScript runs between: `slice`'s, whose bounds it clamped.
	fn("$bytesSlice", 3, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		auto b = state_of<bytes_cell>(rt, arg(a, n, 0), "Bytes of Rust's buffer");
		if (b->closed) {
			error(rt, "Bytes is closed");
		}
		auto bound = [&](const jsi::Value &v) {
			double d = v.isNumber() ? v.getNumber() : -1;
			if (!(d >= 0 && d <= static_cast<double>(b->buf.len) && d == ::std::floor(d))) {
				type(rt, shown(rt, v) + " is no bound of the bytes");
			}
			return static_cast<::std::size_t>(d);
		};
		::std::size_t from = bound(arg(a, n, 1));
		::std::size_t to = bound(arg(a, n, 2));
		if (to < from) {
			type(rt, "a slice ends before it starts");
		}
		return W(rt).uint8.callAsConstructor(rt, copied(rt, b->buf.ptr + from, to - from));
	});
	fn("$wake", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		state_of<waker_cell>(rt, arg(a, n, 0), "Waker")->wake(rt);
		return jsi::Value::undefined();
	});
	fn("$wakerDrop", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		state_of<waker_cell>(rt, arg(a, n, 0), "Waker")->dispose(rt);
		return jsi::Value::undefined();
	});
	fn("$encode", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		frame f(rt);
		c_buf b = f.utf8(arg(a, n, 0));
		return W(rt).uint8.callAsConstructor(rt, copied(rt, b.ptr, b.len));
	});
	fn("$decode", 1, [](jsi::Runtime &rt, const jsi::Value &, const jsi::Value *a, ::std::size_t n) {
		frame f(rt);
		c_buf b = f.array(arg(a, n, 0), "Uint8Array");
		// What is not UTF-8 is replaced, as Rust's `from_utf8_lossy` does.
		::std::string s;
		for (::std::size_t i = 0; i < b.len;) {
			::std::uint8_t c = b.ptr[i];
			// A lead that starts only overlong or out-of-range sequences, 0xc0, 0xc1, and from
			// 0xf5, is invalid alone, never consuming what follows.
			::std::size_t len = c < 0x80 ? 1 : c < 0xc2 ? 0 : c < 0xe0 ? 2 : c < 0xf0 ? 3 : c < 0xf5 ? 4 : 0;
			bool valid = len != 0 && i + len <= b.len;
			::std::uint32_t cp = len == 1 ? c : len == 2 ? c & 0x1f : len == 3 ? c & 0x0f : c & 0x07;
			for (::std::size_t k = 1; valid && k < len; k++) {
				valid = (b.ptr[i + k] & 0xc0) == 0x80;
				cp = cp << 6 | (b.ptr[i + k] & 0x3f);
			}
			valid = valid && !(len == 2 && cp < 0x80) && !(len == 3 && (cp < 0x800 || (cp >= 0xd800 && cp <= 0xdfff))) &&
			        !(len == 4 && (cp < 0x10000 || cp > 0x10ffff));
			if (valid) {
				s.append(reinterpret_cast<const char *>(b.ptr + i), len);
				i += len;
			} else {
				s.append("\xef\xbf\xbd");
				// Past the longest prefix of a valid sequence, as the WHATWG decoder does.
				::std::size_t k = 1;
				while (len > 1 && k < len && i + k < b.len && (b.ptr[i + k] & 0xc0) == 0x80) {
					::std::uint8_t lo = 0x80, hi = 0xbf;
					if (k == 1 && c == 0xe0) lo = 0xa0;
					if (k == 1 && c == 0xed) hi = 0x9f;
					if (k == 1 && c == 0xf0) lo = 0x90;
					if (k == 1 && c == 0xf4) hi = 0x8f;
					if (b.ptr[i + k] < lo || b.ptr[i + k] > hi) break;
					k++;
				}
				i += k;
			}
		}
		return jsi::String::createFromUtf8(rt, reinterpret_cast<const ::std::uint8_t *>(s.data()), s.size());
	});
}

} // namespace r
