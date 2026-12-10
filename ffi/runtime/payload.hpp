
// What a function generic over its input future's output passes through Rust: the input's
// output, or the exception it raised, boxed as a payload Rust only holds and hands back.
// rust2-ffi adds it to the runtime of an export with such a function.

namespace detail {

using c_payload = ::RUST2_FFI_PREFIX_payload;
using c_payload_future = ::RUST2_FFI_PREFIX_payload_future;

// The output of a future C++ implements, which `poll` returns: `void` for `bool`, `T` for
// `std::optional<T>`, as `poll_t` spells them.
template <class P>
struct ready_output;

template <>
struct ready_output<bool> {
	using type = void;
};

template <class T>
struct ready_output<::std::optional<T>> {
	using type = T;
};

template <class F>
using polled_t = decltype(::std::declval<F &>().poll(::std::declval<const waker &>()));

// What the future `F` C++ implements produces.
template <class F>
using payload_t = typename ready_output<polled_t<F>>::type;

// Whether a poll of `F` may throw, as a binding's own future's may in converting its output.
template <class F>
struct poll_throws : ::std::bool_constant<!noexcept(::std::declval<F &>().poll(::std::declval<const waker &>()))> {};

// Whether `T` moves without throwing, as `void` does.
template <class T>
inline constexpr bool moves_nothrow = ::std::is_void_v<T> || ::std::is_nothrow_move_constructible_v<T>;

// Whether a poll of `F`, or the move of its output into the payload, may throw, whose
// exception then reaches its payload.
template <class F>
inline constexpr bool payload_throws =
#if defined(__cpp_exceptions)
    poll_throws<F>::value || !moves_nothrow<payload_t<F>>;
#else
    false;
#endif

// A payload of `T`: the output, or the exception that took its place.
template <class T>
struct kept {
	// What tells a payload of `T` from any other before its data is read, where Rust may
	// hand back a payload of another call or producer: its address, unique to `T`, a type
	// of internal linkage too, and writable so no linker folds two into one. Each shared
	// library may have its own, so a call keeps the one of the library that made it.
	static inline char tag = 0;

	::std::optional<T> value;
	::std::exception_ptr error;

	static void release(void *data) noexcept {
		delete static_cast<kept *>(data);
	}
};

template <>
struct kept<void> {
	static inline char tag = 0;

	::std::exception_ptr error;

	static void release(void *data) noexcept {
		delete static_cast<kept *>(data);
	}
};

// `f`, any future C++ implements, allocated by the caller, as the future of a payload Rust
// polls: from any thread, with a waker of its own each time, until its poll is ready, and
// destroyed once Rust drops it, finished or not. Its output, or the exception a poll threw,
// becomes the payload, which Rust releases if it never hands it back.
template <class F>
c_payload_future payload_future(F *f) noexcept {
	using T = payload_t<F>;
	struct calls {
		static bool ready(F &f, c_waker w, c_payload *out) {
			auto polled = f.poll(waker(returned(w)));
			if (!polled) {
				return false;
			}
			::std::unique_ptr<kept<T>> k(new kept<T>());
			if constexpr (!::std::is_void_v<T>) {
				k->value.emplace(::std::move(*polled));
			}
			*out = c_payload{k.release(), &kept<T>::release, &kept<T>::tag};
			return true;
		}
		static bool poll(void *data, c_waker w, c_payload *out) noexcept {
			F &f = *static_cast<F *>(data);
			// The plain poll in an `else`, which MSVC's /W4 would otherwise find unreachable
			// after a `try` whose every path returns (C4702).
#if defined(__cpp_exceptions)
			if constexpr (payload_throws<F>) {
				try {
					return ready(f, w, out);
				} catch (...) {
					auto *k = new kept<T>();
					k->error = ::std::current_exception();
					*out = c_payload{k, &kept<T>::release, &kept<T>::tag};
					return true;
				}
			} else
#endif
			{
				return ready(f, w, out);
			}
		}
		static void free(void *data) noexcept {
			delete static_cast<F *>(data);
		}
	};
	return c_payload_future{&calls::poll, &calls::free, f};
}

// A Rust future of a payload, with the tag of the payloads the module that made the call
// produced, which its own is checked against wherever the future is polled. `release`
// frees it in that module.
template <class Raw>
struct tagged {
	Raw *f;
	const void *tag;
	void (*release)(tagged *) noexcept;

	static void destroy(tagged *t) noexcept {
		delete t;
	}
};

// A `tagged` allocated before the Rust call it holds, so no allocation fails once Rust has
// started the call, freed unless `install` hands it over.
template <class Raw>
class tagging {
	tagged<Raw> *t_;

public:
	explicit tagging(tagged<Raw> *t) noexcept : t_(t) {}
	tagging(const tagging &) = delete;
	tagging &operator=(const tagging &) = delete;
	~tagging() {
		if (t_) {
			t_->release(t_);
		}
	}

	// `f`, the Rust future of the call, tagged.
	tagged<Raw> *install(Raw *f) noexcept {
		t_->f = f;
		return ::std::exchange(t_, nullptr);
	}
};

// The tagging of a call whose inputs produce `T`, with this module's tag of `T`.
template <class T, class Raw>
tagging<Raw> tag_call() {
	return tagging<Raw>(new tagged<Raw>{nullptr, &kept<T>::tag, &tagged<Raw>::destroy});
}

// Releases a payload through its own `free`, in the module that made it.
struct released {
	c_payload payload;
	~released() {
		payload.free(payload.data);
	}
};

// The payload Rust handed back, which C++ owns again, passed to `k` as the output it holds:
// none for `void`. One holding an exception rethrows it instead. One whose tag is not
// `expected`, the call's, as a Rust call may keep a payload of another type or producer
// and hand it back to a later call, aborts, told by its tag alone.
template <class T, class K>
decltype(auto) unpack(c_payload payload, const void *expected, K k) {
	if (payload.tag != expected) {
		::rs::detail::fail("a payload Rust handed back is of another type or producer");
	}
	released guard{payload};
	auto *held = static_cast<kept<T> *>(payload.data);
	// A module built with exceptions may have made the payload of a call this one, built
	// without, polls.
	if (held->error) {
#if defined(__cpp_exceptions)
		::std::rethrow_exception(held->error);
#else
		::rs::detail::fail("an input future raised an exception, which a build without exceptions cannot rethrow");
#endif
	}
	if constexpr (::std::is_void_v<T>) {
		return k();
	} else {
		return k(::std::move(*held->value));
	}
}

} // namespace detail
