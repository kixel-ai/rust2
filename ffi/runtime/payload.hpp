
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

// Whether a poll of `F` may throw: any but a binding's own future, which throws only an
// exception its own input raised.
template <class F>
struct poll_throws : ::std::bool_constant<!noexcept(::std::declval<F &>().poll(::std::declval<const waker &>()))> {};

template <class Op>
struct poll_throws<future<Op>> : op_throws<Op> {};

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

// The name of `T`, as the compiler spells it, the same in every module: what tells one
// payload's type from another's with RTTI off, where Rust may hand back a payload of
// another call.
template <class T>
const char *type_name() noexcept {
#if defined(_MSC_VER) && !defined(__clang__)
	return __FUNCSIG__;
#else
	return __PRETTY_FUNCTION__;
#endif
}

// What every payload C++ makes starts with: the name of the type it holds.
struct kept_base {
	const char *type;
};

// A payload of `T`: the output, or the exception that took its place. Its data is its
// `kept_base`.
template <class T>
struct kept : kept_base {
	::std::optional<T> value;
	::std::exception_ptr error;

	kept() noexcept : kept_base{type_name<T>()} {}

	static void release(void *data) noexcept {
		delete static_cast<kept *>(static_cast<kept_base *>(data));
	}
};

template <>
struct kept<void> : kept_base {
	::std::exception_ptr error;

	kept() noexcept : kept_base{type_name<void>()} {}

	static void release(void *data) noexcept {
		delete static_cast<kept *>(static_cast<kept_base *>(data));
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
			*out = c_payload{static_cast<kept_base *>(k.release()), &kept<T>::release};
			return true;
		}
		static bool poll(void *data, c_waker w, c_payload *out) noexcept {
			F &f = *static_cast<F *>(data);
#if defined(__cpp_exceptions)
			if constexpr (payload_throws<F>) {
				try {
					return ready(f, w, out);
				} catch (...) {
					auto *k = new kept<T>();
					k->error = ::std::current_exception();
					*out = c_payload{static_cast<kept_base *>(k), &kept<T>::release};
					return true;
				}
			}
#endif
			return ready(f, w, out);
		}
		static void free(void *data) noexcept {
			delete static_cast<F *>(data);
		}
	};
	return c_payload_future{&calls::poll, &calls::free, f};
}

// Releases a payload through its own `free`, in the module that made it.
struct released {
	c_payload payload;
	~released() {
		payload.free(payload.data);
	}
};

// The payload Rust handed back, which C++ owns again, passed to `k` as the output it holds:
// none for `void`. One holding an exception rethrows it instead. One of another type, as a
// Rust call may keep a payload and hand it back to a later call of another, aborts: it is
// told by its type's name, since each module has its own `release`.
template <class T, class K>
decltype(auto) unpack(c_payload payload, K k) {
	if (!payload.data || !payload.free) {
		fail("a payload Rust handed back is empty");
	}
	auto *base = static_cast<kept_base *>(payload.data);
	if (::std::strcmp(base->type, type_name<T>()) != 0) {
		fail("a payload Rust handed back is of another type");
	}
	released guard{payload};
	auto *held = static_cast<kept<T> *>(base);
#if defined(__cpp_exceptions)
	if (held->error) {
		::std::rethrow_exception(held->error);
	}
#endif
	if constexpr (::std::is_void_v<T>) {
		return k();
	} else {
		return k(::std::move(*held->value));
	}
}

} // namespace detail
