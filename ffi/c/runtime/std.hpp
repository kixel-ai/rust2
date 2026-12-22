// rust2-std's C++ runtime: handles, bytes, results, wakers, futures, and readers over the C
// ABI, the same for every rust2 export, in the namespace `rs`, since C++ reserves `std`. An
// export's header includes it as "rust2/std.hpp" and brings `rs` into its own namespace, so
// two exports in one program share its types. It names no export's C function: a buffer
// frees and shares through its owner's vtable, and a future's operations, which name its
// export's functions, carry what it needs of its library's threads. It throws nothing of
// its own, only rethrowing what a C++ input future raised, and reads no type information,
// so it builds with exceptions and RTTI off.

// Ends in _, so no export's <PREFIX>_HPP guard is it, even rust2_std's.
#ifndef RUST2_STD_HPP_
#define RUST2_STD_HPP_

#include "std.h"

#if (defined(_MSVC_LANG) && _MSVC_LANG <= 202002L) || (!defined(_MSVC_LANG) && __cplusplus <= 202002L)
#error "rust2 requires C++23 or later"
#endif

#include <span>
#include <ranges>
#include <algorithm>
#include <array>
#include <atomic>
#include <condition_variable>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <expected>
#include <functional>
#include <initializer_list>
#include <ios>
#include <memory>
#include <mutex>
#include <new>
#include <optional>
#include <string_view>
#include <thread>
#include <tuple>
#include <type_traits>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <variant>
#include <vector>
#include <coroutine>
#include <compare>

// Clang's checks of ownership, which a caller enables with `-Wconsumed -Wdangling`, and
// from Clang 23 `-Wlifetime-safety`: an object is used after a move, or a view outlives
// the bytes it reads, within a statement or across them. Other compilers see nothing. A
// method callable "unknown" takes a reference parameter's object, whose state Clang does
// not track. An owner holds what a pointer views.
#if defined(__clang__)
#define RUST2_FFI_OWNER(T) [[gsl::Owner(T)]]
#define RUST2_FFI_POINTER(T) [[gsl::Pointer(T)]]
#define RUST2_FFI_CONSUMABLE [[clang::consumable(unconsumed)]]
#define RUST2_FFI_CALLABLE [[clang::callable_when("unconsumed", "unknown")]]
#define RUST2_FFI_CONSUMES [[clang::callable_when("unconsumed", "unknown"), clang::set_typestate(consumed)]]
#define RUST2_FFI_UNCONSUMED [[clang::return_typestate(unconsumed)]]
#define RUST2_FFI_MOVED_FROM [[clang::return_typestate(consumed)]]
#else
#define RUST2_FFI_OWNER(T)
#define RUST2_FFI_POINTER(T)
#define RUST2_FFI_CONSUMABLE
#define RUST2_FFI_CALLABLE
#define RUST2_FFI_CONSUMES
#define RUST2_FFI_UNCONSUMED
#define RUST2_FFI_MOVED_FROM
#endif

#if __has_cpp_attribute(clang::lifetimebound)
#define RUST2_FFI_LIFETIMEBOUND [[clang::lifetimebound]]
#elif __has_cpp_attribute(msvc::lifetimebound)
#define RUST2_FFI_LIFETIMEBOUND [[msvc::lifetimebound]]
#else
#define RUST2_FFI_LIFETIMEBOUND
#endif

// A checked type's constructor from a constant, which the compiler runs, refusing an invalid
// one. MSVC refuses valid ones too (C7595): before 14.51 any inside a braced list or an
// aggregate (https://developercommunity.visualstudio.com/t/10188419), and in 14.52 one that
// makes a `std::optional`, as GCC 13 does, lacking P2564. So there the constructor runs as any
// other does, and an invalid value aborts as it is made.
#if !defined(__clang__) && (defined(_MSC_VER) || (defined(__GNUC__) && __GNUC__ < 14))
#define RUST2_FFI_CONSTEVAL constexpr
#define RUST2_FFI_RUNTIME_LITERALS
#else
#define RUST2_FFI_CONSTEVAL consteval
#endif

namespace rs {

namespace detail {
struct access;
[[noreturn]] inline void fail(const char *what) noexcept;

// A string literal's element. A `char` array is a buffer, whose text may end before it does.
template <class C>
concept literal = ::std::is_same_v<C, const char>;

template <class T>
struct ref_proxy;

template <class T>
struct ref_mut_proxy;

// Only the original conversion owns the Rust allocation. Its derived loans never free it.
template <class R, void (*Free)(R)>
class value {
	R raw_;
	bool live() const noexcept {
		if constexpr (::std::is_same_v<R, ::std_buf>) return raw_.owner != nullptr;
		else return raw_.raw.ptr != nullptr;
	}
public:
	explicit value(R raw) noexcept : raw_(raw) {}
	value(value &&other) noexcept : raw_(::std::exchange(other.raw_, R{})) {}
	value &operator=(value &&other) noexcept {
		if (this != &other) {
			value old(::std::move(*this));
			raw_ = ::std::exchange(other.raw_, R{});
		}
		return *this;
	}
	~value() {
		if (live()) Free(raw_);
	}
	R get() const noexcept {
		if (!live()) fail("use of moved value");
		return raw_;
	}
};
} // namespace detail

template <class T>
class ref;

// A mutable Rust loan moves between handles. Calls borrow it in place.
template <class T>
class ref_mut {
	friend struct detail::access;
	friend class ref<T>;
	::std_ref raw_;
	explicit ref_mut(::std_ref raw) noexcept : raw_(raw) {}
	::std_ref get() const noexcept {
		if (!raw_.ptr) detail::fail("use of moved ref_mut");
		return raw_;
	}

public:
	ref_mut(T &owner RUST2_FFI_LIFETIMEBOUND) requires requires { owner.lend_mut_(); }
	    : raw_(owner.lend_mut_()) {}
	ref_mut(T &&) = delete;
	ref_mut(const ref_mut &) = delete;
	ref_mut &operator=(const ref_mut &) = delete;
	ref_mut(ref_mut &&other) noexcept : raw_(::std::exchange(other.raw_, ::std_ref{})) {}
	ref_mut &operator=(ref_mut &&other) noexcept {
		raw_ = ::std::exchange(other.raw_, ::std_ref{});
		return *this;
	}

	detail::ref_mut_proxy<T> operator->() const noexcept {
		return detail::ref_mut_proxy<T>{get()};
	}
};

// A shared Rust loan, invalidated by mutation or destruction of any lender.
template <class T>
class ref {
	friend struct detail::access;
	::std_ref raw_;
	explicit ref(::std_ref raw) noexcept : raw_(raw) {}

public:
	ref(const T &owner RUST2_FFI_LIFETIMEBOUND) requires requires { owner.lend_ref_(); }
	    : raw_(owner.lend_ref_()) {}
	ref(const T &&) = delete;
	ref(const ref_mut<T> &parent) requires requires { T::reborrow_(parent.get()); } : raw_(T::reborrow_(parent.get())) {}

	detail::ref_proxy<T> operator->() const noexcept {
		return detail::ref_proxy<T>{raw_};
	}

	auto clone() const requires requires { T::clone_ref_(raw_); } {
		return T::clone_ref_(raw_);
	}
};

// A call selects a view or a checked loan independently for each shared input.
template <class T, class V>
class argument {
	using stored = ::std::conditional_t<::std::is_reference_v<V>,
	    ::std::reference_wrapper<::std::remove_reference_t<V>>, V>;
	::std::variant<stored, ref<T>> data_;
	friend struct detail::access;
public:
	argument(ref<T> r) : data_(r) {}
	argument(const ref_mut<T> &r) requires ::std::is_convertible_v<ref_mut<T>, ref<T>> : data_(ref<T>(r)) {}
	argument(V v RUST2_FFI_LIFETIMEBOUND) : data_(::std::in_place_index<0>, ::std::forward<V>(v)) {}
	// Text's literal, which this constructor, no template of any type, checks as it compiles.
	template <detail::literal C, ::std::size_t N> requires requires(const V &v) { v.str(); } && (!::std::is_convertible_v<const char *, V>)
	RUST2_FFI_CONSTEVAL argument(C (&literal)[N]) : data_(::std::in_place_index<0>, V(literal)) {}
	template <class... A> requires (!::std::is_reference_v<V> && ::std::is_constructible_v<V, A...>)
	argument(A &&...a) : data_(::std::in_place_index<0>, ::std::forward<A>(a)...) {}
	template <class E> requires (!::std::is_reference_v<V> && ::std::is_constructible_v<V, ::std::initializer_list<E>>)
	argument(::std::initializer_list<E> list RUST2_FFI_LIFETIMEBOUND) : data_(::std::in_place_index<0>, list) {}
};

// std.h's plain values, which C++ takes as they are.
using u128 = ::std_u128;
using ipv4_addr = ::std_ipv4_addr;
using ipv6_addr = ::std_ipv6_addr;
using ip_addr = ::std_ip_addr;
using socket_addr_v4 = ::std_socket_addr_v4;
using socket_addr_v6 = ::std_socket_addr_v6;
using socket_addr = ::std_socket_addr;

// An `i128`: `hi * 2^64 + lo`, its high 64 bits signed and its low 64 not, which C passes
// as the two's-complement bits of a `u128`.
struct i128 {
	::std::uint64_t lo;
	::std::int64_t hi;
};

// `()` as a value: the error of a `Result<T, ()>`, which holds nothing.
struct unit {};

namespace detail {

using c_buf = ::std_buf;
using c_waker = ::std_waker;
using c_foreign_future = ::std_foreign_future;
using c_foreign_reader = ::std_foreign_reader;

[[noreturn]] inline void fail(const char *what) noexcept;

// The vtable of an owned buffer's owner, whichever library made it, which must have this ABI.
inline const ::std_vtable &vtable(c_buf buf) noexcept {
	const ::std_vtable *vtable = *static_cast<const ::std_vtable *const *>(buf.owner);
	if (vtable->abi != STD_ABI) {
		fail("rust2/std.hpp: a buffer's library has another std ABI");
	}
	return *vtable;
}

// Free an owned buffer through its owner.
inline void c_buf_free(c_buf buf) noexcept {
	vtable(buf).free(buf.owner);
}

// A second owner of an owned buffer's bytes, shared without a copy.
inline c_buf c_buf_clone(c_buf buf) noexcept {
	c_buf clone = buf;
	clone.owner = vtable(buf).share(buf.owner);
	return clone;
}

// Bytes C++ copied for Rust, which frees, shares, and views them through this runtime's
// vtable from any thread: one allocation, the bytes right after this. Every owner views the
// same bytes, so each is this same pointer, counted.
struct copied {
	// First, as std.h requires of every owner.
	const ::std_vtable *vtable;
	::std::atomic<::std::size_t> refs;
	::std::size_t len;

	// Unsized, as the allocation holds the bytes too.
	static void operator delete(void *at) noexcept {
		::operator delete(at);
	}
};

inline void copied_free(void *owner) noexcept {
	auto *c = static_cast<copied *>(owner);
	if (c->refs.fetch_sub(1, ::std::memory_order_acq_rel) == 1) {
		delete c;
	}
}

inline void *copied_share(void *owner) noexcept {
	static_cast<copied *>(owner)->refs.fetch_add(1, ::std::memory_order_relaxed);
	return owner;
}

// The bytes' pointer is never null, which is None, even of an empty buffer.
inline c_buf copied_view(void *owner) noexcept {
	auto *c = static_cast<copied *>(owner);
	return c_buf{reinterpret_cast<const ::std::uint8_t *>(c + 1), c->len, owner};
}

inline constexpr ::std_vtable copied_vtable{STD_ABI, &copied_free, &copied_share, &copied_view};

// An owned copy of `view`'s bytes, which Rust takes and frees through its owner.
inline c_buf c_buf_copy(c_buf view) noexcept {
	void *at = ::operator new(sizeof(copied) + view.len);
	::new (at) copied{&copied_vtable, {1}, view.len};
	if (view.len != 0) {
		::std::memcpy(static_cast<::std::uint8_t *>(at) + sizeof(copied), view.ptr, view.len);
	}
	return copied_view(at);
}

[[noreturn]] inline void fail(const char *what) noexcept {
	::std::fputs(what, stderr);
	::std::fputc('\n', stderr);
	::std::abort();
}

struct access;

// The operators of a `partial_cmp`'s result: -1 less, 0 equal, 1 greater, or 2 when
// unordered, which none of them is.
inline bool less(::std::int8_t c) noexcept {
	return c == -1;
}

inline bool less_equal(::std::int8_t c) noexcept {
	return c == -1 || c == 0;
}

inline bool greater(::std::int8_t c) noexcept {
	return c == 1;
}

inline bool greater_equal(::std::int8_t c) noexcept {
	return c == 0 || c == 1;
}

// A `partial_cmp`'s result as C++20's ordering of it.
inline ::std::partial_ordering partial_ordering(::std::int8_t c) noexcept {
	switch (c) {
	case -1:
		return ::std::partial_ordering::less;
	case 0:
		return ::std::partial_ordering::equivalent;
	case 1:
		return ::std::partial_ordering::greater;
	default:
		return ::std::partial_ordering::unordered;
	}
}

// An `Ord`'s `cmp`: weak, since Rust's `Equal` promises agreement with `==` alone, not
// that equal values can stand in for each other.
inline ::std::weak_ordering weak_ordering(::std::int8_t c) noexcept {
	return c < 0 ? ::std::weak_ordering::less : c > 0 ? ::std::weak_ordering::greater : ::std::weak_ordering::equivalent;
}

// A `[u8; N]`'s C struct, of its bytes, and back.
template <class C, ::std::size_t N> C lower_array(const ::std::array<::std::uint8_t, N> &a) noexcept {
	static_assert(sizeof(C::items) == N, "an array's C struct holds its N bytes");
	C c;
	::std::memcpy(c.items, a.data(), N);
	return c;
}

template <::std::size_t N, class C> ::std::array<::std::uint8_t, N> lift_array(const C &c) noexcept {
	::std::array<::std::uint8_t, N> a;
	::std::memcpy(a.data(), c.items, N);
	return a;
}

// An `i128`'s bits, as C passes them, and back.
inline u128 lower_i128(i128 v) noexcept {
	return u128{v.lo, static_cast<::std::uint64_t>(v.hi)};
}

inline i128 lift_i128(u128 v) noexcept {
	return i128{v.lo, static_cast<::std::int64_t>(v.hi)};
}

// `items`, a range a call passes as a `[T; N]`, aborting for any other length, as C++
// throws nothing of its own.
template <::std::size_t N, class R>
R &sized(R &items) noexcept {
	if (items.size() != N) {
		fail("an array's length is not its type's");
	}
	return items;
}

// A count of references, held by C++ and, once given a waker, by Rust: freed with the last.
struct node {
	::std::atomic<::std::size_t> refs{1};

	node() = default;
	node(const node &) = delete;
	node &operator=(const node &) = delete;
	virtual ~node() = default;
	virtual void wake() noexcept = 0;

	void ref() noexcept {
		refs.fetch_add(1, ::std::memory_order_relaxed);
	}

	void unref() noexcept {
		if (refs.fetch_sub(1, ::std::memory_order_acq_rel) == 1) {
			delete this;
		}
	}
};

inline void wake_node(void *data) noexcept {
	static_cast<node *>(data)->wake();
}

inline void drop_node(void *data) noexcept {
	static_cast<node *>(data)->unref();
}

// `n` as a waker that borrows its reference, which Rust reuses when given it again.
inline c_waker lend(node *n) noexcept {
	return c_waker{&wake_node, &drop_node, n};
}

// `n` as a waker holding a new reference, which Rust drops.
inline c_waker give(node *n) noexcept {
	n->ref();
	return lend(n);
}

// A waker Rust returned, which wakes through Rust until its last owner drops it.
class returned {
	c_waker raw_;

public:
	explicit returned(c_waker raw) noexcept : raw_(raw) {}
	returned(returned &&other) noexcept : raw_(other.raw_) {
		other.raw_.drop = nullptr;
	}
	returned(const returned &) = delete;
	returned &operator=(const returned &) = delete;
	returned &operator=(returned &&) = delete;
	~returned() {
		if (raw_.drop != nullptr) {
			raw_.drop(raw_.data);
		}
	}

	void operator()() const noexcept {
		raw_.wake(raw_.data);
	}
};

// An owned reference to a node.
template <class T>
class ptr {
	T *node_;

public:
	// Adopts a reference already counted.
	explicit ptr(T *node) noexcept : node_(node) {}
	ptr(const ptr &other) noexcept : node_(other.node_) {
		node_->ref();
	}
	ptr(ptr &&other) noexcept : node_(::std::exchange(other.node_, nullptr)) {}
	ptr &operator=(const ptr &) = delete;
	ptr &operator=(ptr &&) = delete;
	~ptr() {
		if (node_ != nullptr) {
			node_->unref();
		}
	}
	T *get() const noexcept {
		return node_;
	}
	T *operator->() const noexcept {
		return node_;
	}
};

// A finished poll's value: none, then the output.
template <class T>
class slot {
	::std::optional<T> value_;

public:
	template <class... A>
	void emplace(A &&...args) {
		value_.emplace(::std::forward<A>(args)...);
	}
	explicit operator bool() const noexcept {
		return value_.has_value();
	}
	T take() {
		return ::std::move(*value_);
	}
	::std::optional<T> release() {
		return ::std::move(value_);
	}
};

template <>
class slot<void> {
	bool ready_ = false;

public:
	void emplace() noexcept {
		ready_ = true;
	}
	explicit operator bool() const noexcept {
		return ready_;
	}
	void take() noexcept {}
	bool release() noexcept {
		return ready_;
	}
};

// Frees a handle of the C type `R` with its `_free`.
template <class R, void (*Free)(R *)>
struct deleter {
	void operator()(R *raw) const noexcept {
		Free(raw);
	}
};

// The handle of an object one C++ object owns, which moves and never copies. A moved-from
// one holds null, which any call aborts on.
template <class R, void (*Free)(R *)>
class unique {
	::std::unique_ptr<R, deleter<R, Free>> ptr_;

public:
	explicit unique(R *raw) noexcept : ptr_(raw) {}

	R *get() const noexcept {
		return ptr_.get();
	}
	// The handle for a call that moves the value out.
	R *own() noexcept {
		return ptr_.get();
	}
	// `raw`, which Rust lends for a call and frees itself.
	static unique lend(R *raw) noexcept {
		return unique(raw);
	}
	// Let go of the lent `raw` unfreed, or say how C++ kept it.
	const char *give_back(R *raw) noexcept {
		return ptr_.release() == raw ? nullptr : "a lent object was moved out of";
	}
};

// The handle of an object whose copies share it, since its clone is a value no call
// tells apart from the original but by an `Arc`'s or `Rc`'s count, which counts one for
// every copy. The last copy frees it, on whichever thread drops it.
template <class R, void (*Free)(R *), R *(*Clone)(const R *), bool (*Borrowed)(const R *)>
class shared {
	::std::shared_ptr<R> ptr_;
	// Whether the handle shares an `Arc` Rust returned, which a call taking an `Arc` shares
	// in turn rather than moving the value out.
	bool arced_ = false;

	shared() noexcept = default;

	// Whether a move out of the handle would leave another copy, or a pending future
	// borrowing the value, without it.
	bool held_elsewhere() const {
		return ptr_.use_count() > 1 || (ptr_ != nullptr && Borrowed(ptr_.get()));
	}

public:
	explicit shared(R *raw) : ptr_(raw, deleter<R, Free>{}) {}

	// The handle of an `Arc` Rust returned.
	static shared of_arc(R *raw) {
		shared s(raw);
		s.arced_ = true;
		return s;
	}

	R *get() const noexcept {
		return ptr_.get();
	}
	// The handle for a call taking an `Arc`: this one if it shares an `Arc`, whose count
	// Rust takes, or if no other copy holds it, whose value Rust moves out, as it does a
	// unique handle's; else a clone, which `keep` holds until the call returns, so Rust
	// moves the clone's value out and leaves every copy whole.
	template <class Keep>
	R *arc(Keep &keep) const {
		if (arced_ || !held_elsewhere()) {
			return ptr_.get();
		}
		return keep.hold(shared(Clone(ptr_.get())).ptr_);
	}
	// The handle for a call that moves the value out, held by this copy alone: a clone's
	// while another copy shares it, as Rust would move a clone out and leave the copy be.
	// A pending future made from a copy holds no copy here, but borrows the value in Rust,
	// as though it held one. A moved-from copy is left for the call to refuse, naming it.
	R *own() {
		if (held_elsewhere()) {
			*this = shared(Clone(ptr_.get()));
		}
		return ptr_.get();
	}
	// `raw`, which Rust lends for a call and frees itself.
	static shared lend(R *raw) {
		shared s;
		s.ptr_ = ::std::shared_ptr<R>(raw, [](R *) noexcept {});
		return s;
	}
	// Let go of the lent `raw`, or say how C++ kept it: a copy left past the call would
	// outlive the loan.
	const char *give_back(R *raw) noexcept {
		if (ptr_.get() != raw) {
			return "a lent object was moved out of";
		}
		if (ptr_.use_count() != 1) {
			return "a lent object was copied past its call";
		}
		ptr_.reset();
		return nullptr;
	}
};

// The bytes of a view, never null, so a view of none is told apart from a missing one.
inline const ::std::uint8_t *bytes(const void *data, ::std::size_t len) noexcept {
	static const ::std::uint8_t empty = 0;
	if (data == nullptr && len != 0) {
		fail("a view of null bytes has a length");
	}
	return len == 0 ? &empty : static_cast<const ::std::uint8_t *>(data);
}

} // namespace detail

class buf;

// An object Rust lends a closure as `&mut`: its methods through `->`, but neither a move
// nor a copy of it, which would keep the loan past the call.
template <class T>
class borrow {
	T &object_;

public:
	explicit borrow(T &object) noexcept : object_(object) {}
	borrow(const borrow &) = delete;
	borrow &operator=(const borrow &) = delete;
	T *operator->() const noexcept {
		return &object_;
	}
};

// Bytes lent to a call: text or binary, read during the call and never kept. A contiguous
// range, so it converts to `std::span<const std::uint8_t>`, and back.
class RUST2_FFI_POINTER(::std::uint8_t) view {
	const ::std::uint8_t *data_;
	::std::size_t size_;

public:
	view() noexcept : data_(detail::bytes(nullptr, 0)), size_(0) {}
	view(const void *data, ::std::size_t size) noexcept : data_(detail::bytes(data, size)), size_(size) {}
	view(const char *text) noexcept : view(text, ::std::strlen(text)) {}
	// Any contiguous range of bytes, such as `std::string`, `std::string_view`, `std::vector<uint8_t>`, or `buf`.
	template <class R, class = ::std::enable_if_t<sizeof(*::std::declval<const R &>().data()) == 1 &&
	                                              !::std::is_pointer_v<::std::decay_t<R>>>,
	          class = decltype(::std::declval<const R &>().size())>
	view(const R &range RUST2_FFI_LIFETIMEBOUND) noexcept : view(range.data(), range.size()) {}

	const ::std::uint8_t *data() const noexcept {
		return data_;
	}
	::std::size_t size() const noexcept {
		return size_;
	}
	bool empty() const noexcept {
		return size_ == 0;
	}
	const ::std::uint8_t *begin() const noexcept {
		return data_;
	}
	const ::std::uint8_t *end() const noexcept {
		return data_ + size_;
	}
	::std::string_view str() const noexcept {
		return ::std::string_view(reinterpret_cast<const char *>(data_), size_);
	}

	friend struct detail::access;
};

// An immutable snapshot, interned by content in each library that receives it.
class static_bytes {
	::std::vector<::std::uint8_t> bytes_;

public:
	explicit static_bytes(view bytes) : bytes_(bytes.begin(), bytes.end()) {}

	::std_static_bytes raw() const noexcept {
		return {bytes_.data(), bytes_.size(), nullptr};
	}
};

// Numbers lent to a call in place: a pointer and a count, or any contiguous range of `T`,
// such as a `std::vector<T>`, a `std::array<T, N>`, a C array, a braced list, or
// a `std::span<const T>`, which it converts back to.
#if defined(__GNUC__) && !defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Winit-list-lifetime"
#endif
template <class T>
class RUST2_FFI_POINTER(T) slice {
	const T *data_;
	::std::size_t size_;

public:
	slice() noexcept : data_(nullptr), size_(0) {}
	slice(const T *data, ::std::size_t size) noexcept : data_(data), size_(size) {}
	template <::std::size_t N>
	slice(const T (&array RUST2_FFI_LIFETIMEBOUND)[N]) noexcept : data_(array), size_(N) {}
	// A list's array lives until the call's full-expression ends, which GCC cannot see.
	slice(::std::initializer_list<T> list RUST2_FFI_LIFETIMEBOUND) noexcept : data_(list.begin()), size_(list.size()) {}
	template <class R,
	          class = ::std::enable_if_t<::std::is_same_v<
	              ::std::remove_cv_t<::std::remove_pointer_t<decltype(::std::declval<const R &>().data())>>, T>>,
	          class = decltype(::std::declval<const R &>().size())>
	slice(const R &range RUST2_FFI_LIFETIMEBOUND) noexcept : data_(range.data()), size_(range.size()) {}

	const T *data() const noexcept {
		return data_;
	}
	::std::size_t size() const noexcept {
		return size_;
	}
	bool empty() const noexcept {
		return size_ == 0;
	}
	const T *begin() const noexcept {
		return data_;
	}
	const T *end() const noexcept {
		return data_ + size_;
	}
};
#if defined(__GNUC__) && !defined(__clang__)
#pragma GCC diagnostic pop
#endif

// Owned bytes: returned by Rust without a copy, or copied from C++. They outlive the object
// they came from; a view or span of them lives only as long as they do. A copy of Rust's
// shares its bytes, and one moved into a call's `input` goes back to Rust without a copy.
class [[nodiscard]] RUST2_FFI_OWNER(::std::uint8_t) buf {
	// Held through its owner when `owner` is set, else C++'s, allocated with `new[]` unless empty.
	detail::c_buf raw_;

	explicit buf(detail::c_buf raw) noexcept : raw_(raw) {}

	constexpr void reset() noexcept {
		if (raw_.owner != nullptr) {
			detail::c_buf_free(raw_);
		} else if (raw_.len != 0) {
			delete[] raw_.ptr;
		}
		raw_ = detail::c_buf{nullptr, 0, nullptr};
	}

public:
	constexpr buf() noexcept : raw_{nullptr, 0, nullptr} {}
	// A copy of `bytes`.
	explicit buf(view bytes) : buf() {
		if (!bytes.empty()) {
			auto *copy = new ::std::uint8_t[bytes.size()];
			::std::memcpy(copy, bytes.data(), bytes.size());
			raw_ = detail::c_buf{copy, bytes.size(), nullptr};
		}
	}
	// A second owner of Rust's bytes, shared, or a copy of C++'s.
	buf(const buf &other) : buf() {
		if (other.raw_.owner != nullptr) {
			raw_ = detail::c_buf_clone(other.raw_);
		} else {
			*this = buf(view(other));
		}
	}
	buf(buf &&other) noexcept : raw_(::std::exchange(other.raw_, detail::c_buf{nullptr, 0, nullptr})) {}
	buf &operator=(const buf &other) {
		if (this != &other) {
			*this = buf(other);
		}
		return *this;
	}
	buf &operator=(buf &&other) noexcept {
		::std::swap(raw_, other.raw_);
		return *this;
	}
	constexpr ~buf() {
		reset();
	}

	const ::std::uint8_t *data() const noexcept RUST2_FFI_LIFETIMEBOUND {
		return detail::bytes(raw_.ptr, raw_.len);
	}
	::std::size_t size() const noexcept {
		return raw_.len;
	}
	bool empty() const noexcept {
		return raw_.len == 0;
	}
	const ::std::uint8_t *begin() const noexcept {
		return data();
	}
	const ::std::uint8_t *end() const noexcept {
		return data() + size();
	}
	::std::string_view str() const noexcept RUST2_FFI_LIFETIMEBOUND {
		return view(*this).str();
	}

	// Equal bytes, as Rust's `Eq` of a `String` or a `Vec<u8>` compares them, so a `HashMap`
	// keyed by either keeps its keys apart as Rust does.
	friend bool operator==(const buf &a, const buf &b) noexcept {
		return a.size() == b.size() && ::std::memcmp(a.data(), b.data(), a.size()) == 0;
	}
	friend bool operator!=(const buf &a, const buf &b) noexcept {
		return !(a == b);
	}

	friend struct detail::access;
};

namespace detail {

// Tells the constructors that check nothing that the value is Rust's own, or already checked.
struct checked {};

// Whether the `size` bytes at `text` are UTF-8, or if `surrogates`, WTF-8: UTF-8 but for a
// surrogate alone, never a high and a low together, which WTF-8 writes as the scalar they make.
constexpr bool well_formed(const char *text, ::std::size_t size, bool surrogates) noexcept {
	bool high = false;
	for (::std::size_t i = 0; i < size;) {
		// Eight bytes of ASCII at a time.
		if (!::std::is_constant_evaluated()) {
			::std::uint64_t word;
			// Never `size - i`, which GCC 13 warns may wrap, reading past a literal (-Warray-bounds).
			while (size >= sizeof word && i <= size - sizeof word) {
				::std::memcpy(&word, text + i, sizeof word);
				if ((word & 0x8080808080808080u) != 0) {
					break;
				}
				i += sizeof word;
				high = false;
			}
			if (i == size) {
				break;
			}
		}
		const auto lead = static_cast<unsigned char>(text[i++]);
		if (lead < 0x80) {
			high = false;
			continue;
		}
		int more = lead < 0xe0 ? 1 : lead < 0xf0 ? 2 : 3;
		if (lead < 0xc2 || lead > 0xf4 || size - i < static_cast<::std::size_t>(more)) {
			return false;
		}
		const auto next = static_cast<unsigned char>(text[i]);
		if ((lead == 0xe0 && next < 0xa0) || (lead == 0xf0 && next < 0x90) || (lead == 0xf4 && next >= 0x90)) {
			return false;
		}
		if (lead == 0xed && next >= 0xa0) {
			const bool low = next >= 0xb0;
			if (!surrogates || (low && high)) {
				return false;
			}
			high = !low;
		} else {
			high = false;
		}
		for (; more != 0; --more) {
			if ((static_cast<unsigned char>(text[i++]) & 0xc0) != 0x80) {
				return false;
			}
		}
	}
	return true;
}

// What a `str` holds.
struct utf8 {
	static constexpr const char *invalid = "a string is not UTF-8";
	static constexpr bool valid(const char *text, ::std::size_t size) noexcept {
		return well_formed(text, size, false);
	}
};

// What a `path` holds: WTF-8 on Windows, as Rust's paths there are, and any bytes elsewhere.
struct os {
	static constexpr const char *invalid = "a path is not WTF-8, as a Windows path is";
	static constexpr bool valid([[maybe_unused]] const char *text, [[maybe_unused]] ::std::size_t size) noexcept {
#ifdef _WIN32
		return well_formed(text, size, true);
#else
		return true;
#endif
	}
};

// Whether all text of `From` is text of `To`, another rule: all UTF-8 is a path.
template <class From, class To>
concept widens = ::std::is_same_v<From, utf8> && ::std::is_same_v<To, os>;

template <class Rule>
class text;

// Text `Rule` checked once, lent as a `view` is.
template <class Rule>
class RUST2_FFI_POINTER(char) text_view {
	const char *data_;
	::std::size_t size_;

	constexpr text_view(checked, const char *data, ::std::size_t size) noexcept : data_(data), size_(size) {}

public:
	constexpr text_view() noexcept : data_(""), size_(0) {}
	// A literal, whose every byte before its final null counts, checked as it compiles.
	template <literal C, ::std::size_t N>
	RUST2_FFI_CONSTEVAL text_view(C (&literal)[N]) : data_(literal), size_(N - 1) {
		if (literal[N - 1] != '\0') {
			fail("a literal ends in a null");
		}
		if (!Rule::valid(data_, size_)) {
			fail(Rule::invalid);
		}
	}
	text_view(const text<Rule> &owned RUST2_FFI_LIFETIMEBOUND) noexcept;
	template <class Other> requires widens<Other, Rule>
	constexpr text_view(text_view<Other> other) noexcept : data_(other.str().data()), size_(other.size()) {}
	template <class Other> requires widens<Other, Rule>
	text_view(const text<Other> &owned RUST2_FFI_LIFETIMEBOUND) noexcept : text_view(text_view<Other>(owned)) {}
	// `bytes` lent in place, or none unless they are valid.
	static ::std::optional<text_view> try_from(view bytes RUST2_FFI_LIFETIMEBOUND) noexcept {
		const ::std::string_view text = bytes.str();
		if (!Rule::valid(text.data(), text.size())) {
			return ::std::nullopt;
		}
		return text_view(checked{}, text.data(), text.size());
	}

	const ::std::uint8_t *data() const noexcept {
		return reinterpret_cast<const ::std::uint8_t *>(data_);
	}
	constexpr ::std::size_t size() const noexcept {
		return size_;
	}
	constexpr bool empty() const noexcept {
		return size_ == 0;
	}
	const ::std::uint8_t *begin() const noexcept {
		return data();
	}
	const ::std::uint8_t *end() const noexcept {
		return data() + size_;
	}
	constexpr ::std::string_view str() const noexcept {
		return ::std::string_view(data_, size_);
	}
	friend constexpr bool operator==(text_view a, text_view b) noexcept {
		return a.str() == b.str();
	}

	friend struct access;
	friend class text<Rule>;
};

// Text `Rule` checked once, owned as a `buf` is.
template <class Rule>
class [[nodiscard]] RUST2_FFI_OWNER(char) text {
	buf bytes_;
	// The literal it holds in place of `bytes_`, if not empty.
	text_view<Rule> literal_;

	text(checked, buf &&bytes) noexcept : bytes_(::std::move(bytes)) {}

public:
	constexpr text() noexcept = default;
	// A literal, held without a copy and checked as it compiles.
	template <literal C, ::std::size_t N>
	RUST2_FFI_CONSTEVAL text(C (&literal)[N]) : literal_(literal) {
#ifdef RUST2_FFI_RUNTIME_LITERALS
		// The array may be no literal, and die before this does.
		if (!::std::is_constant_evaluated()) {
			bytes_ = buf(view(literal_));
			literal_ = {};
		}
#endif
	}
	// A copy of `lent`.
	explicit text(text_view<Rule> lent) : bytes_(view(lent)) {}
	template <class Other> requires widens<Other, Rule>
	explicit text(text<Other> &&other) : bytes_(::std::move(other).into_bytes()) {}
	// A copy of `bytes`, or none unless they are valid.
	static ::std::optional<text> try_from(view bytes) {
		if (auto lent = text_view<Rule>::try_from(bytes)) {
			return text(*lent);
		}
		return ::std::nullopt;
	}
	// `bytes` without a copy, or none, leaving them be, unless they are valid.
	static ::std::optional<text> try_from(buf &&bytes) noexcept {
		if (!text_view<Rule>::try_from(view(bytes))) {
			return ::std::nullopt;
		}
		return text(checked{}, ::std::move(bytes));
	}

	const ::std::uint8_t *data() const noexcept RUST2_FFI_LIFETIMEBOUND {
		return literal_.empty() ? bytes_.data() : literal_.data();
	}
	::std::size_t size() const noexcept {
		return literal_.empty() ? bytes_.size() : literal_.size();
	}
	bool empty() const noexcept {
		return size() == 0;
	}
	const ::std::uint8_t *begin() const noexcept {
		return data();
	}
	const ::std::uint8_t *end() const noexcept {
		return data() + size();
	}
	::std::string_view str() const noexcept RUST2_FFI_LIFETIMEBOUND {
		return ::std::string_view(reinterpret_cast<const char *>(data()), size());
	}
	// Its bytes, copied only from a literal.
	buf into_bytes() && {
		return literal_.empty() ? ::std::move(bytes_) : buf(view(literal_));
	}
	friend bool operator==(const text &a, const text &b) noexcept {
		return a.str() == b.str();
	}

	friend struct access;
	friend class text_view<Rule>;
};

template <class Rule>
text_view<Rule>::text_view(const text<Rule> &owned) noexcept : data_(owned.str().data()), size_(owned.size()) {}

// What a call takes: a `View`, or anything that converts to one, read during the call, or an
// `Owned` moved in, which Rust takes without a copy if it made it, else reads and C++ frees
// after. Made for its call alone, so it is neither copied nor kept.
template <class Owned, class View>
class argument_of {
	View view_;
	// What was moved in, if `moved_`, freed after the call unless Rust took it.
	Owned held_;
	bool moved_ = false;

	template <class R>
	static constexpr bool lends = !::std::is_same_v<R, argument_of> && !::std::is_pointer_v<::std::decay_t<R>>;

public:
	argument_of(const char *text) noexcept requires ::std::is_same_v<View, view> : view_(text) {}
	template <literal C, ::std::size_t N> requires(!::std::is_same_v<View, view>)
	RUST2_FFI_CONSTEVAL argument_of(C (&literal)[N]) : view_(literal) {}
	template <class R> requires(lends<R>) && ::std::is_convertible_v<const R &, View>
	argument_of(const R &lent RUST2_FFI_LIFETIMEBOUND) noexcept : view_(lent) {}
	argument_of(Owned &&owned) noexcept : held_(::std::move(owned)), moved_(true) {}
	argument_of(argument_of &&other) noexcept = default;
	argument_of(const argument_of &) = delete;
	argument_of &operator=(const argument_of &) = delete;
	argument_of &operator=(argument_of &&) = delete;

	friend struct access;
};

// Any integer, but no `bool` or character.
template <class T>
concept integer = ::std::is_integral_v<T> && !::std::is_same_v<T, bool> && !::std::is_same_v<T, char> &&
                  !::std::is_same_v<T, wchar_t> && !::std::is_same_v<T, char8_t> && !::std::is_same_v<T, char16_t> &&
                  !::std::is_same_v<T, char32_t>;

} // namespace detail

// Rust's text: a string checked to be UTF-8 once, by `try_from`, or for a literal by the
// compiler, so no call checks it again. A `str` owns its bytes, as a `buf` does, and a
// `str_view` lends them, as a `view` does; `try_from` of a `str_view` copies nothing.
using str = detail::text<detail::utf8>;
using str_view = detail::text_view<detail::utf8>;

// A Rust path, checked like a `str`: any bytes, but on Windows only WTF-8, which is UTF-8 but
// for a surrogate alone. Every `str` converts to one unchecked.
using path = detail::text<detail::os>;
using path_view = detail::text_view<detail::os>;

// Bytes, text, or a path passed to a call: anything its view takes, read during the call, or
// its owner moved in, which Rust takes without a copy if it made it.
using input = detail::argument_of<buf, view>;
using str_input = detail::argument_of<str, str_view>;
using path_input = detail::argument_of<path, path_view>;

// Text interned like static_bytes.
class static_str {
	str text_;

public:
	template <detail::literal C, ::std::size_t N>
	RUST2_FFI_CONSTEVAL static_str(C (&literal)[N]) : text_(literal) {}
	explicit static_str(const str &text) : text_(text) {}
	explicit static_str(str &&text) noexcept : text_(::std::move(text)) {}
	// A copy of `text`, or none unless it is UTF-8.
	static ::std::optional<static_str> try_from(view text) {
		if (auto checked = str::try_from(text)) {
			return static_str(::std::move(*checked));
		}
		return ::std::nullopt;
	}

	::std_static_str raw() const noexcept {
		return {text_.data(), text_.size(), nullptr};
	}
};

// A Rust `NonZero`: a `T`, any integer or a `u128` or `i128`, that is never zero, checked once
// by `try_from`, or for a constant by the compiler.
template <class T>
class non_zero {
	T value_;

	constexpr non_zero(detail::checked, T value) noexcept : value_(value) {}
	static constexpr bool zero(T value) noexcept {
		if constexpr (::std::is_integral_v<T>) {
			return value == 0;
		} else {
			return value.lo == 0 && value.hi == 0;
		}
	}

public:
	RUST2_FFI_CONSTEVAL non_zero(T value) : value_(value) {
		if (zero(value)) {
			detail::fail("a NonZero is zero");
		}
	}
	// A constant of another integer type, such as a literal's `int`.
	template <detail::integer U> requires(detail::integer<T> && !::std::is_same_v<U, T>)
	RUST2_FFI_CONSTEVAL non_zero(U value) : value_(static_cast<T>(value)) {
		if (!::std::in_range<T>(value) || value == 0) {
			detail::fail("a NonZero is zero or out of range");
		}
	}
	// `value`, or none if it is zero.
	static constexpr ::std::optional<non_zero> try_from(T value) noexcept {
		if (zero(value)) {
			return ::std::nullopt;
		}
		return non_zero(detail::checked{}, value);
	}
	// `value`, or none if it is zero or out of `T`'s range.
	template <detail::integer U> requires(detail::integer<T> && !::std::is_same_v<U, T>)
	static constexpr ::std::optional<non_zero> try_from(U value) noexcept {
		if (!::std::in_range<T>(value)) {
			return ::std::nullopt;
		}
		return try_from(static_cast<T>(value));
	}

	constexpr T get() const noexcept {
		return value_;
	}
	friend constexpr bool operator==(non_zero a, non_zero b) noexcept {
		if constexpr (::std::is_integral_v<T>) {
			return a.value_ == b.value_;
		} else {
			return a.value_.lo == b.value_.lo && a.value_.hi == b.value_.hi;
		}
	}

	friend struct detail::access;
};

// A Rust `char`: a Unicode scalar value, no surrogate and none past U+10FFFF, checked once by
// `try_from`, or for a constant by the compiler. The default is U+0000.
class scalar {
	char32_t value_ = 0;

	constexpr scalar(detail::checked, char32_t value) noexcept : value_(value) {}
	template <class C>
	static constexpr bool valid(C value) noexcept {
		if constexpr (::std::is_signed_v<C>) {
			if (value < 0) {
				return false;
			}
		}
		const auto code = static_cast<::std::uint64_t>(value);
		return code < 0xd800 || (code > 0xdfff && code <= 0x10ffff);
	}

public:
	constexpr scalar() noexcept = default;
	template <::std::integral C>
	RUST2_FFI_CONSTEVAL scalar(C value) : value_(static_cast<char32_t>(value)) {
		if (!valid(value)) {
			detail::fail("a char32_t is not a Unicode scalar value");
		}
	}
	// `value`, or none unless it is a Unicode scalar value.
	template <::std::integral C>
	static constexpr ::std::optional<scalar> try_from(C value) noexcept {
		if (!valid(value)) {
			return ::std::nullopt;
		}
		return scalar(detail::checked{}, static_cast<char32_t>(value));
	}

	constexpr char32_t get() const noexcept {
		return value_;
	}
	friend constexpr bool operator==(scalar a, scalar b) noexcept = default;
	friend constexpr auto operator<=>(scalar a, scalar b) noexcept = default;

	friend struct detail::access;
};

// A Rust `Duration`: whole seconds, and the nanoseconds past them, below a second, checked
// once by `try_from`, or for constants by the compiler. The default is zero.
class duration {
	::std::uint64_t secs_ = 0;
	::std::uint32_t nanos_ = 0;

	constexpr duration(detail::checked, ::std::uint64_t secs, ::std::uint32_t nanos) noexcept
	    : secs_(secs), nanos_(nanos) {}
	template <class S, class N>
	static constexpr bool valid(S secs, N nanos) noexcept {
		return ::std::in_range<::std::uint64_t>(secs) && ::std::cmp_greater_equal(nanos, 0) &&
		       ::std::cmp_less(nanos, 1000000000);
	}

public:
	constexpr duration() noexcept = default;
	template <detail::integer S, detail::integer N>
	RUST2_FFI_CONSTEVAL duration(S secs, N nanos)
	    : secs_(static_cast<::std::uint64_t>(secs)), nanos_(static_cast<::std::uint32_t>(nanos)) {
		if (!valid(secs, nanos)) {
			detail::fail("a duration's seconds are negative, or its nanoseconds are not below a second");
		}
	}
	// `secs` seconds and `nanos` nanoseconds, or none if `secs` is negative or `nanos` is not
	// below a second.
	template <detail::integer S, detail::integer N>
	static constexpr ::std::optional<duration> try_from(S secs, N nanos) noexcept {
		if (!valid(secs, nanos)) {
			return ::std::nullopt;
		}
		return duration(detail::checked{}, static_cast<::std::uint64_t>(secs), static_cast<::std::uint32_t>(nanos));
	}

	constexpr ::std::uint64_t secs() const noexcept {
		return secs_;
	}
	constexpr ::std::uint32_t nanos() const noexcept {
		return nanos_;
	}
	friend constexpr bool operator==(duration a, duration b) noexcept = default;
	friend constexpr auto operator<=>(duration a, duration b) noexcept = default;

	friend struct detail::access;
};

namespace detail {
// Whether each item of the range `R` lives as long as `R` does, so a `T` made of it may view
// its bytes: a reference into `R`, or a `T` itself, but no other temporary, such as the
// `std::string` a C++20 transform may yield, which dies before the call reads it.
template <class R, class T, class Item = decltype(*::std::begin(::std::declval<R &>()))>
inline constexpr bool lasting = ::std::is_reference_v<Item> || ::std::is_same_v<::std::decay_t<Item>, T>;
} // namespace detail

// Items lent to a call whose items hold bytes, such as `view`s: a `std::vector<T>` in place,
// or any other range whose items convert to `T`, such as the `std::vector<buf>` a call
// returned or a `std::vector<std::string>`, converted item by item.
template <class T>
class RUST2_FFI_POINTER(T) items {
	::std::vector<T> converted_;
	const T *data_;
	::std::size_t size_;

public:
	items(const ::std::vector<T> &vector RUST2_FFI_LIFETIMEBOUND) noexcept : data_(vector.data()), size_(vector.size()) {}
	// Copied, since a list's array may not outlive the call's first full-expression.
	items(::std::initializer_list<T> list) : converted_(list), data_(converted_.data()), size_(converted_.size()) {}
	template <class R,
	          class = ::std::enable_if_t<!::std::is_same_v<::std::decay_t<R>, ::std::vector<T>> &&
	                                     !::std::is_same_v<::std::decay_t<R>, items> && detail::lasting<const R, T> &&
	                                     ::std::is_convertible_v<decltype(*::std::begin(::std::declval<const R &>())), T>>>
	items(const R &range RUST2_FFI_LIFETIMEBOUND) {
		// A loop, since a C++20 range's end may be a sentinel of another type than its begin.
		for (auto &&item : range) {
			converted_.emplace_back(item);
		}
		data_ = converted_.data();
		size_ = converted_.size();
	}
	// A vector moved in, each item moved: a returned `std::vector<std::tuple<buf, H>>` whose
	// `H` is a `Copy` object with no C++ copy. Only an owning vector, since a moved view's
	// items belong to the caller.
	template <class U, class = ::std::enable_if_t<!::std::is_same_v<U, T> && ::std::is_convertible_v<U &&, T>>>
	items(::std::vector<U> &&vector RUST2_FFI_LIFETIMEBOUND) {
		converted_.reserve(vector.size());
		for (auto &item : vector) {
			converted_.emplace_back(::std::move(item));
		}
		data_ = converted_.data();
		size_ = converted_.size();
	}
	// A copy would point into the original's converted items.
	items(const items &) = delete;
	items &operator=(const items &) = delete;
	// A moved vector keeps its array, so the pointer stays valid.
	items(items &&other) noexcept = default;

	const T *begin() const noexcept {
		return data_;
	}
	const T *end() const noexcept {
		return data_ + size_;
	}
	::std::size_t size() const noexcept {
		return size_;
	}
	bool empty() const noexcept {
		return size_ == 0;
	}
};

// Items moved into a call whose items hold both bytes, as `view`s, and handles it takes: a
// `std::vector<T>` as it is, or any other range moved in whose items convert to `T`, such as
// the `std::vector<std::tuple<buf, H>>` a call returned, each handle moved out of it. Its
// views point into the range's bytes, which live until the call's full-expression ends.
template <class T>
class taken {
	::std::vector<T> items_;

public:
	taken() noexcept = default;
	taken(::std::vector<T> &&vector) noexcept : items_(::std::move(vector)) {}
	// A range moved in, never one lent: its handles move out.
	template <class R, class = ::std::enable_if_t<!::std::is_reference_v<R> && !::std::is_same_v<R, ::std::vector<T>> &&
	                                              !::std::is_same_v<R, taken> && detail::lasting<R, T> &&
	                                              ::std::is_convertible_v<decltype(::std::move(*::std::begin(::std::declval<R &>()))), T>>>
	taken(R &&range RUST2_FFI_LIFETIMEBOUND) {
		for (auto &&item : range) {
			items_.emplace_back(::std::move(item));
		}
	}

	T *begin() noexcept {
		return items_.data();
	}
	T *end() noexcept {
		return items_.data() + items_.size();
	}
	::std::size_t size() const noexcept {
		return items_.size();
	}
	bool empty() const noexcept {
		return items_.empty();
	}
};

// What a fallible call returns: its value, or the error that stopped it.
template <class T, class E>
class [[nodiscard]] result {
	::std::expected<T, E> value_;

	// Adapt a result-returning continuation to expected's monadic operations.
	template <class F>
	static auto continuation(F &&f) {
		return [&f](auto &&...args) {
			return ::std::invoke(::std::forward<F>(f), ::std::forward<decltype(args)>(args)...).to_expected();
		};
	}

	// Check before dereferencing even with exceptions disabled.
	void check_value() const {
		if (!has_value()) {
			detail::fail("value() of a result that holds an error");
		}
	}
	void check_error() const {
		if (has_value()) {
			detail::fail("error() of a result that holds a value");
		}
	}

public:
	result() requires ::std::is_void_v<T> = default;
	explicit result(::std::expected<T, E> value) : value_(::std::move(value)) {}
	::std::expected<T, E> to_expected() const & {
		return value_;
	}
	::std::expected<T, E> to_expected() && {
		return ::std::move(value_);
	}

	template <class U = T>
	static result ok(::std::type_identity_t<U> value) requires ::std::is_same_v<U, T> {
		return result(::std::expected<T, E>(::std::in_place, ::std::move(value)));
	}
	static result ok() requires ::std::is_void_v<T> {
		return result();
	}
	static result err(E error) {
		return result(::std::unexpected(::std::move(error)));
	}

	bool has_value() const noexcept {
		return value_.has_value();
	}
	explicit operator bool() const noexcept {
		return has_value();
	}
	// Ref-qualified overloads, since GCC 13 lacks explicit object parameters.
	decltype(auto) value() & {
		check_value();
		return *value_;
	}
	decltype(auto) value() const & {
		check_value();
		return *value_;
	}
	decltype(auto) value() && {
		check_value();
		return *::std::move(value_);
	}
	decltype(auto) value() const && {
		check_value();
		return *::std::move(value_);
	}
	decltype(auto) operator*() & {
		return value();
	}
	decltype(auto) operator*() const & {
		return value();
	}
	decltype(auto) operator*() && {
		return ::std::move(*this).value();
	}
	decltype(auto) operator*() const && {
		return ::std::move(*this).value();
	}
	auto operator->() requires (!::std::is_void_v<T>) {
		return ::std::addressof(value());
	}
	auto operator->() const requires (!::std::is_void_v<T>) {
		return ::std::addressof(value());
	}
	decltype(auto) error() & {
		check_error();
		return value_.error();
	}
	decltype(auto) error() const & {
		check_error();
		return value_.error();
	}
	decltype(auto) error() && {
		check_error();
		return ::std::move(value_).error();
	}
	decltype(auto) error() const && {
		check_error();
		return ::std::move(value_).error();
	}

	template <class F>
	auto and_then(F &&f) & {
		return ::rs::result(value_.and_then(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto and_then(F &&f) const & {
		return ::rs::result(value_.and_then(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto and_then(F &&f) && {
		return ::rs::result(::std::move(value_).and_then(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto and_then(F &&f) const && {
		return ::rs::result(::std::move(value_).and_then(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto transform(F &&f) & {
		return ::rs::result(value_.transform(::std::forward<F>(f)));
	}
	template <class F>
	auto transform(F &&f) const & {
		return ::rs::result(value_.transform(::std::forward<F>(f)));
	}
	template <class F>
	auto transform(F &&f) && {
		return ::rs::result(::std::move(value_).transform(::std::forward<F>(f)));
	}
	template <class F>
	auto transform(F &&f) const && {
		return ::rs::result(::std::move(value_).transform(::std::forward<F>(f)));
	}
	template <class F>
	auto or_else(F &&f) & {
		return ::rs::result(value_.or_else(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto or_else(F &&f) const & {
		return ::rs::result(value_.or_else(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto or_else(F &&f) && {
		return ::rs::result(::std::move(value_).or_else(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto or_else(F &&f) const && {
		return ::rs::result(::std::move(value_).or_else(continuation(::std::forward<F>(f))));
	}
	template <class F>
	auto transform_error(F &&f) & {
		return ::rs::result(value_.transform_error(::std::forward<F>(f)));
	}
	template <class F>
	auto transform_error(F &&f) const & {
		return ::rs::result(value_.transform_error(::std::forward<F>(f)));
	}
	template <class F>
	auto transform_error(F &&f) && {
		return ::rs::result(::std::move(value_).transform_error(::std::forward<F>(f)));
	}
	template <class F>
	auto transform_error(F &&f) const && {
		return ::rs::result(::std::move(value_).transform_error(::std::forward<F>(f)));
	}
};

// An `Option` inside another, whose outer level is a `std::optional`: a type of its own, so
// the levels never merge, as two nested `std::optional`s' conversions may. A `std::optional`
// converts to one, so one passed where an `Option<Option<T>>` is taken is its `Some`.
template <class T>
class option : public ::std::optional<T> {
public:
	using ::std::optional<T>::optional;
	option() noexcept = default;
	option(const ::std::optional<T> &value) : ::std::optional<T>(value) {}
	option(::std::optional<T> &&value) : ::std::optional<T>(::std::move(value)) {}
};

// Wakes a future's poller: a shared callable, which Rust may call from any thread, any
// number of times, until it lets go.
class waker {
	detail::node *node_;

	template <class F>
	struct callable final : detail::node {
		F f_;
		explicit callable(F f) : f_(::std::move(f)) {}
		void wake() noexcept override {
			f_();
		}
	};

public:
	template <class F, class = ::std::enable_if_t<!::std::is_same_v<::std::decay_t<F>, waker>>>
	explicit waker(F f) : node_(new callable<F>(::std::move(f))) {}
	waker(const waker &other) noexcept : node_(other.node_) {
		node_->ref();
	}
	waker &operator=(const waker &other) noexcept {
		other.node_->ref();
		node_->unref();
		node_ = other.node_;
		return *this;
	}
	~waker() {
		node_->unref();
	}

	void wake() const noexcept {
		node_->wake();
	}

	friend struct detail::access;
};

namespace detail {

// `f`, any future of nothing, such as a binding's `future` of `void`, allocated by the
// caller, as the future Rust polls: from any thread, with a waker of its own each time,
// until its `poll` returns true, and destroyed once Rust drops it, finished or not.
// Allocation is the caller's, so a caller that may throw first can hold `f` until the call.
template <class F>
c_foreign_future foreign_future(F *f) noexcept {
	static_assert(::std::is_same_v<decltype(f->poll(::std::declval<const waker &>())), bool>,
	              "a future Rust polls has `bool poll(const waker &)`, as a future of void does");
	struct calls {
		static bool poll(void *data, c_waker w) noexcept {
			return static_cast<F *>(data)->poll(waker(returned(w)));
		}
		static void free(void *data) noexcept {
			delete static_cast<F *>(data);
		}
	};
	return c_foreign_future{&calls::poll, &calls::free, f};
}

// The slot a future of a value's C `poll` is lent, by the type of that `poll`.
template <class P>
struct slot_of;

template <class S>
struct slot_of<bool (*)(void *, c_waker, S *)> {
	using type = S;
};

// `f`, a future C++ implements of a value, allocated by the caller, as the C future `Future`
// Rust polls, as `foreign_future` does: its `poll` returns a `std::optional` of the value once
// ready. `O`, which the binding declares for the output, sets it in the slot the poll is
// lent through `O::set`, which takes it as a parameter taken by value does; for a `Result`,
// the optional's `result` sets its error through `O::fail` instead, and for a `Result` of
// `()`, its `O::set` takes the slot alone. A throw aborts.
template <class Future, bool Result, bool Unit, class O, class F>
Future value_future(F *f) noexcept {
	using slot = typename slot_of<decltype(Future::poll)>::type;
	struct calls {
		static bool poll(void *data, c_waker w, slot *s) noexcept {
			auto polled = static_cast<F *>(data)->poll(waker(returned(w)));
			if (!polled) {
				return false;
			}
			if constexpr (!Result) {
				O::set(s, ::std::move(*polled));
			} else if (!polled->has_value()) {
				O::fail(s, ::std::move(*polled).error());
			} else if constexpr (Unit) {
				O::set(s);
			} else {
				O::set(s, ::std::move(*polled).value());
			}
			return true;
		}
		static void free(void *data) noexcept {
			delete static_cast<F *>(data);
		}
	};
	return Future{&calls::poll, &calls::free, f};
}

} // namespace detail

// What a future poll returns: the output when ready, or nothing yet.
template <class T>
using poll_t = ::std::conditional_t<::std::is_void_v<T>, bool, ::std::optional<T>>;

class task;

namespace detail {

// A future driven on an executor, which a `task` cancels.
struct task_node : node {
	virtual void cancel() noexcept = 0;
	// Post a drain of what other threads freed of this thread's values that are not
	// `Send` to the executor.
	virtual void drain() noexcept = 0;
};

// What a free elsewhere of a value of its thread that is not `Send` wakes: the thread's
// latest task, which posts a drain to its executor, until the task is gone. Rust holds it
// rather than the task, so a gone task's callback and executor are freed with it.
class drainer final : public node {
	::std::mutex mutex_;
	task_node *task_;

public:
	explicit drainer(task_node *task) noexcept : task_(task) {}

	void wake() noexcept override {
		::std::lock_guard<::std::mutex> lock(mutex_);
		if (task_ != nullptr) {
			task_->drain();
		}
	}

	// Called as the task goes, after which it is never woken again.
	void detach() noexcept {
		::std::lock_guard<::std::mutex> lock(mutex_);
		task_ = nullptr;
	}
};

template <class Op, class Exec, class F, class E>
class driver;

template <class Op, class Exec, class F, class E>
void spawn(task &slot, typename Op::raw *raw, Exec exec, F f, E on_error);

// Whether polling the future `Op` polls may throw: a foreign input's exception that Rust
// handed back, which only a poll of a function generic over its input's output rethrows.
template <class Op, class = void>
struct op_throws : ::std::false_type {};

template <class Op>
struct op_throws<Op, ::std::void_t<decltype(Op::throws)>> : ::std::bool_constant<Op::throws> {};

// What `then(exec, on_value)` passes for its error callback, which no exception reaches.
struct no_error {
	template <class P>
	void operator()(P &&) const noexcept {}
};

} // namespace detail

// A future running on an executor until it calls back with the output. Destroying it
// cancels the future: once that returns, the callback has finished or never runs, and the
// executor is never called again, so it may go too. A task dropped before its executor
// starts the job never runs; one dropped at once may still lose that race to an executor
// on another thread.
class [[nodiscard]] task {
	detail::task_node *node_ = nullptr;

	void reset() noexcept {
		if (node_ != nullptr) {
			::std::exchange(node_, nullptr)->cancel();
		}
	}

public:
	task() noexcept = default;
	task(task &&other) noexcept : node_(::std::exchange(other.node_, nullptr)) {}
	task &operator=(task &&other) noexcept {
		if (this != &other) {
			reset();
			node_ = ::std::exchange(other.node_, nullptr);
		}
		return *this;
	}
	~task() {
		reset();
	}

	template <class Op, class Exec, class F, class E>
	friend void detail::spawn(task &, typename Op::raw *, Exec, F, E);
};

// A Rust future, polled from C++: move-only, so one poller holds it at a time. Destroying
// it before it finishes cancels it, which loses nothing, since a value leaves Rust only in
// the poll that finishes it.
template <class Op>
class [[nodiscard]] future {
	typename Op::raw *raw_;
	// The waker Rust holds from the last poll, which it reuses when given it again.
	detail::node *last_ = nullptr;

	explicit future(typename Op::raw *raw) noexcept : raw_(raw) {}

	void poll_into(const waker &w, detail::slot<typename Op::output> &out);

	friend struct detail::access;

public:
	using output = typename Op::output;

	future(future &&other) noexcept
	    : raw_(::std::exchange(other.raw_, nullptr)), last_(::std::exchange(other.last_, nullptr)) {}
	future &operator=(future &&other) noexcept {
		::std::swap(raw_, other.raw_);
		::std::swap(last_, other.last_);
		return *this;
	}
	~future() {
		Op::free(raw_);
	}

	// Poll once: the output when ready, else nothing, and `w` is woken when it is worth
	// polling again. Polling after it is ready aborts. Ready with an exception its input
	// raised, it rethrows that.
	poll_t<output> poll(const waker &w) {
		detail::slot<output> out;
		poll_into(w, out);
		return out.release();
	}

	// Block the calling thread until the output is ready.
	output get() &&;

	// Poll on `exec` until ready, then call `f` there with the output. `exec` is any
	// callable that takes a `void()` callable and runs it once, later, on any thread: never
	// within the call, which may come from inside Rust. Once the returned task is
	// destroyed, `exec` is never called again. A future whose input may throw takes the
	// form with an error callback instead.
	template <class Exec, class F>
	task then(Exec exec, F f) &&;

	// As `then(exec, f)`, but ready with an exception its input raised, it calls `on_error`
	// with that exception's `std::exception_ptr` on `exec` instead of `f`. A Rust error, such
	// as a timeout's, still reaches `f` in the output's `result`.
	template <class Exec, class F, class E>
	task then(Exec exec, F f, E on_error) &&;

	// `co_await` it, polled and resumed on `exec`, as `then` takes it.
	// Destroying the suspended coroutine cancels the future, and once that returns, `exec`
	// is never called again. Declared at every standard, so the class is one definition
	// across translation units built at different ones.
	template <class Exec>
	auto via(Exec exec) &&;
};

namespace detail {

// What generated classes keep private, for the generated code.
struct access {
	template <class C, class T, class V, class F>
	static C tagged(const argument<T, V> &a, F lower) {
		C c{};
		if (auto r = ::std::get_if<1>(&a.data_)) {
			if constexpr (::std::is_same_v<decltype(c.loan), ::std_str_ref>) {
				c.loan = ::std_str_ref{::std_bytes_ref{r->raw_}};
			} else {
				c.loan = decltype(c.loan){r->raw_};
			}
		} else {
			c.is_view = true;
			c.view = lower(::std::get<0>(a.data_));
		}
		return c;
	}

	template <class T>
	static ::std_ref loan(const ref_mut<T> &r) noexcept {
		return r.get();
	}
	template <class T>
	static ::std_ref loan(const ref<T> &r) noexcept {
		return r.raw_;
	}

	static c_buf raw(const view &v) noexcept {
		return c_buf{v.data_, v.size_, nullptr};
	}
	static ::std_duration raw(const duration &d) noexcept {
		return ::std_duration{d.secs_, d.nanos_};
	}
	// What a call passes Rust, which takes Rust's bytes from then on.
	template <class Owned, class View>
	static c_buf take(argument_of<Owned, View> &in) noexcept {
		return in.moved_ ? take(in.held_) : raw(view(in.view_));
	}
	template <class Rule>
	static c_buf take(text<Rule> &t) noexcept {
		return t.literal_.empty() ? take(t.bytes_) : raw(view(t.literal_));
	}
	// A value passed for `&mut`, which takes what Rust writes back: Rust's bytes move to
	// Rust, and C++'s it reads.
	static c_buf take(buf &b) noexcept {
		if (b.raw_.owner == nullptr) {
			return raw(view(b));
		}
		return ::std::exchange(b.raw_, c_buf{nullptr, 0, nullptr});
	}
	// Rust's bytes, as a `buf` or as the text or path Rust made them.
	template <class T = buf>
	static T adopt(c_buf raw) noexcept {
		if constexpr (::std::is_same_v<T, buf>) {
			return buf(raw);
		} else {
			return T(checked{}, buf(raw));
		}
	}
	template <class T = buf>
	static ::std::optional<T> adopt_option(c_buf raw) noexcept {
		if (raw.ptr == nullptr) {
			return ::std::nullopt;
		}
		return adopt<T>(raw);
	}
	// Bytes Rust lends, as a `view` or as the text or path Rust made them.
	template <class V>
	static V view_of(c_buf raw) noexcept {
		if constexpr (::std::is_same_v<V, view>) {
			return view(raw.ptr, raw.len);
		} else {
			return V(checked{}, reinterpret_cast<const char *>(raw.ptr), raw.len);
		}
	}
	// The checked value `T` of what Rust made, which needs no check.
	template <class T, class... A>
	static T made(A... raw) noexcept {
		return T(checked{}, raw...);
	}
	static node *raw(const waker &w) noexcept {
		return w.node_;
	}
	template <class T>
	static auto raw(const T &object) noexcept {
		return object.raw_.get();
	}
	// The handle of an object a call moves the value out of.
	template <class T>
	static auto own(T &object) {
		return object.raw_.own();
	}
	// The handle of an object whose copies share it, lent to a call taking an `Arc`, any
	// clone it needs kept in the call's arena `a`.
	template <class T, class A>
	static auto arc(const T &object, A &a) {
		return object.raw_.arc(a);
	}
	// A `Copy` value's C struct, which only Rust reads.
	template <class T>
	static auto bits(const T &value) noexcept {
		return value.c_;
	}
	// The `Copy` value of the C struct `c` Rust made.
	template <class T, class C>
	static T make(const C &c) noexcept {
		return T(c);
	}
	// `raw` owned by a `T`.
	template <class T, class R>
	static T wrap(R *raw) {
		return T(decltype(T::raw_)(raw));
	}
	// A checked borrow returned by a C `_ref` twin.
	template <class T>
	static ::rs::ref<T> borrow(::std_ref raw) noexcept {
		return ::rs::ref<T>(raw);
	}
	template <class T>
	static ::rs::ref_mut<T> borrow_mut(::std_ref raw) noexcept {
		return ::rs::ref_mut<T>(raw);
	}
	// The handle `raw` of an `Arc` Rust returned, owned by a `T` whose copies share it.
	template <class T, class R>
	static T wrap_arc(R *raw) {
		return T(decltype(T::raw_)::of_arc(raw));
	}
	// `raw`, which Rust lends for a call, as a `T` that never frees it.
	template <class T, class R>
	static T lend(R *raw) {
		return T(decltype(T::raw_)::lend(raw));
	}
	template <class T, class R>
	static const char *give_back(T &object, R *raw) noexcept {
		return object.raw_.give_back(raw);
	}
};

inline c_buf none() noexcept {
	return c_buf{nullptr, 0, nullptr};
}

// A copy of `lent`, anything a `V` takes, which Rust then owns: what a closure or a reader
// C++ implements returns Rust.
template <class V>
c_buf copy_bytes(::std::type_identity_t<V> lent) noexcept {
	return c_buf_copy(access::raw(view(lent)));
}

// `r`, any reader, lent for one call, which Rust reads from any thread, one call at a time:
// `read(uint8_t *, size_t)` returns a `result` of how many bytes it read, at most the size
// it was given and none only at its end, and `seek(int64_t, std::ios_base::seekdir)` one of
// the position from the start, as `seekg` takes them; a seek from the start past `INT64_MAX`,
// as Rust's `SeekFrom::Start` takes a `uint64_t`, calls `seek_start(uint64_t)` instead, and
// fails in a reader without one. Either fails with an error a `str_view` takes, such as
// a `str`, which Rust raises as an `io::Error` of it. Its errors cross as messages,
// as an `istream`'s, which keeps only a failed bit, could not.
template <class R, class = void>
struct has_seek_start : ::std::false_type {};

template <class R>
struct has_seek_start<R, ::std::void_t<decltype(::std::declval<R &>().seek_start(::std::uint64_t{}))>>
	: ::std::true_type {};

template <class R>
c_foreign_reader foreign_reader(R &r) noexcept {
	struct calls {
		static bool read(void *data, ::std::uint8_t *buf, ::std::size_t len, ::std::size_t *n, c_buf *err) noexcept {
			auto read = static_cast<R *>(data)->read(buf, len);
			if (!read) {
				*err = copy_bytes<str_view>(read.error());
				return false;
			}
			*n = *read;
			return true;
		}
		static bool seek(void *data, int whence, ::std::int64_t offset, ::std::uint64_t *position, c_buf *err) noexcept {
			::std::ios_base::seekdir dir = whence == SEEK_SET   ? ::std::ios_base::beg
			                               : whence == SEEK_CUR ? ::std::ios_base::cur
			                                                    : ::std::ios_base::end;
			// From the start, the offset's bits are unsigned, past what an int64_t holds.
			if (whence == SEEK_SET && offset < 0) {
				if constexpr (has_seek_start<R>::value) {
					auto start = static_cast<R *>(data)->seek_start(static_cast<::std::uint64_t>(offset));
					if (!start) {
						*err = copy_bytes<str_view>(start.error());
						return false;
					}
					*position = *start;
					return true;
				} else {
					*err = copy_bytes<str_view>("a seek past INT64_MAX of a reader with no seek_start");
					return false;
				}
			}
			auto seek = static_cast<R *>(data)->seek(offset, dir);
			if (!seek) {
				*err = copy_bytes<str_view>(seek.error());
				return false;
			}
			*position = *seek;
			return true;
		}
	};
	return c_foreign_reader{&calls::read, &calls::seek, ::std::addressof(r)};
}

// What a call's lowered values point into, kept until it returns: the arrays of its lists,
// each one allocation behind a link, and the handles it shares.
class arena {
	struct alignas(::std::max_align_t) chunk {
		chunk *next;
	};
	chunk *chunks_ = nullptr;
	::std::vector<::std::shared_ptr<void>> held_;

public:
	arena() = default;
	arena(const arena &) = delete;
	arena &operator=(const arena &) = delete;
	~arena() {
		while (chunks_ != nullptr) {
			::operator delete(::std::exchange(chunks_, chunks_->next));
		}
	}

	// `items` as the C array `C`, each lowered by `lower`: never null, so an empty one is
	// told apart from a missing one. Each item is mutable where `items` is, so a handle
	// moved in can be owned alone.
	// The array is no `std::vector`, whose `bool` form holds no array, and `items` may be
	// one, whose items are proxies rather than references.
	template <class C, class R, class F>
	C list(R &items, F lower) {
		using E = ::std::remove_const_t<::std::remove_pointer_t<decltype(C{}.ptr)>>;
		static const E empty{};
		::std::size_t len = items.size();
		if (len == 0) {
			return C{&empty, 0, nullptr};
		}
		static_assert(::std::is_trivially_copyable_v<E> && alignof(E) <= alignof(chunk), "a list's items are C values");
		// Linked before an item is lowered, so it is freed should one throw.
		chunks_ = ::new (::operator new(sizeof(chunk) + len * sizeof(E))) chunk{chunks_};
		auto *array = reinterpret_cast<E *>(chunks_ + 1);
		::std::size_t i = 0;
		for (auto &&item : items) {
			::new (array + i++) E(lower(item));
		}
		return C{array, len, nullptr};
	}

	// `handle`, freed once the call returns.
	template <class R>
	R *hold(::std::shared_ptr<R> handle) {
		R *raw = handle.get();
		held_.push_back(::std::move(handle));
		return raw;
	}
};

// The numbers of `items`, a `slice` or a `std::vector`, as the C array `C`, in place: never
// null, so an empty one is told apart from a missing one.
template <class C, class R>
C block(const R &items) {
	static const ::std::remove_cv_t<::std::remove_pointer_t<decltype(items.data())>> empty{};
	return C{items.empty() ? &empty : items.data(), items.size(), nullptr};
}

// The C array of numbers `c` Rust returned, copied whole, then freed.
template <class T, class C, class Free>
::std::vector<T> lift_block(C c, Free free) {
	::std::vector<T> out(c.ptr, c.ptr + c.len);
	free(c);
	return out;
}

// The C array `c` Rust returned, as `T`s each lifted by `lift`, which takes what its
// element holds; `free` then frees the array alone.
template <class T, class C, class F, class Free>
::std::vector<T> lift_list(C c, F lift, Free free) {
	::std::vector<T> out;
	out.reserve(c.len);
	for (::std::size_t i = 0; i < c.len; i++) {
		out.push_back(lift(c.ptr[i]));
	}
	c.len = 0;
	free(c);
	return out;
}

// Refuse the C array `c` of a `[T; N]` holding any other count, which Rust never returns.
template <::std::size_t N, class C>
void whole(const C &c) noexcept {
	if (c.len != N) {
		fail("an array's length is not its type's");
	}
}

// The `N` numbers Rust returned as `c`, copied whole, then freed.
template <class T, ::std::size_t N, class C, class Free>
::std::array<T, N> fixed_block(C c, Free free) {
	whole<N>(c);
	::std::array<T, N> out;
	::std::copy_n(c.ptr, N, out.data());
	free(c);
	return out;
}

template <class T, class C, class F, ::std::size_t... I>
::std::array<T, sizeof...(I)> fixed_items(const C &c, F &lift, ::std::index_sequence<I...>) {
	(void)c;
	(void)lift;
	return {{lift(c.ptr[I])...}};
}

// The `[T; N]` Rust returned as `c`, each item lifted in place by `lift`, as `lift_list`
// does, so no item needs a default; `free` then frees the C array alone.
template <class T, ::std::size_t N, class C, class F, class Free>
::std::array<T, N> fixed_list(C c, F lift, Free free) {
	whole<N>(c);
	auto out = fixed_items<T>(c, lift, ::std::make_index_sequence<N>{});
	c.len = 0;
	free(c);
	return out;
}

// The C array `c` of a `HashMap`'s pairs or a `HashSet`'s items Rust returned, as the map or
// set `M`, each lifted by `lift` into what `M` inserts; `free` then frees the array alone.
// Rust's keys are distinct, by an equality `M`'s keeps, so none merges.
template <class M, class C, class F, class Free>
M lift_hashed(C c, F lift, Free free) {
	M out;
	out.reserve(c.len);
	for (::std::size_t i = 0; i < c.len; i++) {
		out.insert(lift(c.ptr[i]));
	}
	c.len = 0;
	free(c);
	return out;
}

// An object Rust lends a closure for one call, as its class over the lent handle, which
// it gives back unfreed. Moving out of it, or keeping a copy past the call, would keep
// the borrow past the call, so it aborts.
template <class T, class R>
class lent {
	T object_;
	R *raw_;

	static ::std::remove_const_t<R> *mutable_(R *raw) noexcept {
		return const_cast<::std::remove_const_t<R> *>(raw);
	}

public:
	explicit lent(R *raw) : object_(access::lend<T>(mutable_(raw))), raw_(raw) {}
	lent(const lent &) = delete;
	lent &operator=(const lent &) = delete;
	~lent() {
		if (const char *kept = access::give_back(object_, mutable_(raw_))) {
			fail(kept);
		}
	}

	T &get() noexcept {
		return object_;
	}
};

template <class Op, class Exec, class F, class E>
class driver final : public task_node {
	enum : int { idle, queued, running, done };

	::std::mutex mutex_;
	// Held across each call to the executor, so `cancel` returns only once none is under
	// way, and none starts after.
	::std::mutex posting_;
	// What its thread's frees elsewhere wake while it is the thread's latest task, if any.
	drainer *drainer_ = nullptr;
	// Null once the future finished or was cancelled.
	typename Op::raw *raw_;
	Exec exec_;
	F f_;
	E e_;
	::std::atomic<int> state_{idle};
	// Whether a wake landed while it polled, so it polls again.
	::std::atomic<bool> woken_{false};
	// The thread running its poll and callback, if any.
	::std::atomic<::std::thread::id> on_{};
	// Whether Rust holds a reference from the first poll, which it reuses.
	bool given_ = false;

	void post() {
		::std::lock_guard<::std::mutex> lock(posting_);
		// Cancelled since the wake that queued it, so the executor may be gone.
		if (state_.load(::std::memory_order_acquire) == done) {
			return;
		}
		ref();
		exec_([self = ptr<driver>(this)]() { self->run(); });
	}

	void run() {
		::std::unique_lock<::std::mutex> lock(mutex_);
		if (raw_ == nullptr) {
			return;
		}
		on_.store(::std::this_thread::get_id(), ::std::memory_order_relaxed);
		state_.store(running, ::std::memory_order_release);
		woken_.store(false, ::std::memory_order_release);
		slot<typename Op::output> out;
		c_waker w = given_ ? lend(this) : give(this);
		given_ = true;
		if (!poll(w, out)) {
			on_.store(::std::thread::id(), ::std::memory_order_relaxed);
			return;
		}
		if (out) {
			state_.store(done, ::std::memory_order_release);
			Op::free(::std::exchange(raw_, nullptr));
			if constexpr (::std::is_void_v<typename Op::output>) {
				f_();
			} else {
				f_(out.take());
			}
		} else {
			int expect = running;
			// A wake during the poll lands in `woken_`: poll again, after what else is queued.
			state_.compare_exchange_strong(expect, idle, ::std::memory_order_acq_rel);
			if (woken_.exchange(false, ::std::memory_order_acq_rel)) {
				wake();
			}
		}
		on_.store(::std::thread::id(), ::std::memory_order_relaxed);
	}

	// Poll once into `out`, or, ready with an exception its input raised, finish with it
	// through the error callback and return false.
	bool poll(c_waker w, slot<typename Op::output> &out) {
#if defined(__cpp_exceptions)
		if constexpr (op_throws<Op>::value) {
			try {
				Op::poll(raw_, w, out);
			} catch (...) {
				state_.store(done, ::std::memory_order_release);
				Op::free(::std::exchange(raw_, nullptr));
				e_(::std::current_exception());
				return false;
			}
			return true;
		}
#endif
		Op::poll(raw_, w, out);
		return true;
	}

public:
	driver(typename Op::raw *raw, Exec exec, F f, E e)
	    : raw_(raw), exec_(::std::move(exec)), f_(::std::move(f)), e_(::std::move(e)) {}

	void wake() noexcept override {
		int s = state_.load(::std::memory_order_acquire);
		for (;;) {
			switch (s) {
			case idle:
				if (state_.compare_exchange_weak(s, queued, ::std::memory_order_acq_rel)) {
					post();
					return;
				}
				break;
			case running:
				woken_.store(true, ::std::memory_order_release);
				// It may have just gone idle, missing the flag.
				if (state_.compare_exchange_strong(s, running, ::std::memory_order_acq_rel)) {
					return;
				}
				break;
			default:
				return;
			}
		}
	}

	void cancel() noexcept override {
		// First, so no drain is under way or starts once this returns.
		if (drainer_ != nullptr) {
			drainer_->detach();
			::std::exchange(drainer_, nullptr)->unref();
		}
		// From its own callback, the future is already gone.
		if (on_.load(::std::memory_order_relaxed) != ::std::this_thread::get_id()) {
			::std::lock_guard<::std::mutex> lock(mutex_);
			state_.store(done, ::std::memory_order_release);
			Op::free(::std::exchange(raw_, nullptr));
		}
		// Wait out a post under way, which may have passed its check before `done`: after
		// this, the executor is never called again.
		{
			::std::lock_guard<::std::mutex> lock(posting_);
		}
		unref();
	}

	void drain() noexcept override {
		::std::lock_guard<::std::mutex> lock(posting_);
		// It drains the thread it runs on, which is this one's only if the executor runs it
		// here; a job elsewhere leaves the drops to this thread's next call.
		exec_([]() { Op::thread_drain(); });
	}

	// Be its thread's latest task, which its frees elsewhere wake.
	void drains() {
		drainer_ = new drainer(this);
		Op::thread_wake(give(drainer_));
	}
};

template <class Op, class Exec, class F, class E>
void spawn(task &slot, typename Op::raw *raw, Exec exec, F f, E on_error) {
	auto *d = new driver<Op, Exec, F, E>(raw, ::std::move(exec), ::std::move(f), ::std::move(on_error));
	slot = task();
	slot.node_ = d;
	// The latest executor of this thread drains what other threads free of its values
	// that are not `Send`, though it calls nothing into Rust, until its task is gone.
	if constexpr (Op::drains) {
		d->drains();
	}
	d->wake();
}

} // namespace detail

template <class Op>
void future<Op>::poll_into(const waker &w, detail::slot<output> &out) {
	detail::node *n = detail::access::raw(w);
	detail::c_waker raw = n == last_ ? detail::lend(n) : detail::give(n);
	last_ = n;
	Op::poll(raw_, raw, out);
}

template <class Op>
typename future<Op>::output future<Op>::get() && {
	// First with no waker, as only a future that pends needs one. Rust drops what it held.
	last_ = nullptr;
	{
		detail::slot<output> out;
		Op::poll(raw_, detail::c_waker{nullptr, nullptr, nullptr}, out);
		if (out) {
			return out.take();
		}
	}
	struct parker final : detail::node {
		::std::mutex mutex;
		::std::condition_variable cv;
		bool woken = false;

		void wake() noexcept override {
			{
				::std::lock_guard<::std::mutex> lock(mutex);
				woken = true;
			}
			// Still here, as Rust holds the reference it wakes through.
			cv.notify_one();
		}
	};
	detail::ptr<parker> p(new parker);
	for (bool given = false;; given = true) {
		detail::slot<output> out;
		// Any wake from here on is kept for the wait below.
		Op::poll(raw_, given ? detail::lend(p.get()) : detail::give(p.get()), out);
		if (out) {
			return out.take();
		}
		::std::unique_lock<::std::mutex> lock(p->mutex);
		p->cv.wait(lock, [&]() { return p->woken; });
		p->woken = false;
	}
}

template <class Op>
template <class Exec, class F>
task future<Op>::then(Exec exec, F f) && {
	static_assert(!detail::op_throws<Op>::value,
	              "a future whose input may throw takes then(exec, on_value, on_error), which delivers the exception");
	task t;
	detail::spawn<Op>(t, ::std::exchange(raw_, nullptr), ::std::move(exec), ::std::move(f), detail::no_error{});
	return t;
}

template <class Op>
template <class Exec, class F, class E>
task future<Op>::then(Exec exec, F f, E on_error) && {
	task t;
	detail::spawn<Op>(t, ::std::exchange(raw_, nullptr), ::std::move(exec), ::std::move(f), ::std::move(on_error));
	return t;
}

namespace detail {

template <class Op, class Exec>
class awaiter {
	typename Op::raw *raw_;
	Exec exec_;
	slot<typename Op::output> out_;
	// An exception its input raised, which `await_resume` rethrows.
	::std::exception_ptr error_;
	task task_;

public:
	awaiter(typename Op::raw *raw, Exec exec) : raw_(raw), exec_(::std::move(exec)) {}
	awaiter(const awaiter &) = delete;
	awaiter &operator=(const awaiter &) = delete;
	~awaiter() {
		Op::free(raw_);
	}

	bool await_ready() const noexcept {
		return false;
	}

	void await_suspend(::std::coroutine_handle<> h) {
		// The task is in place before the first poll, which may resume the coroutine and
		// destroy this from the executor's thread.
		spawn<Op>(
		    task_, ::std::exchange(raw_, nullptr), ::std::move(exec_),
		    [this, h](auto &&...value) {
			    out_.emplace(::std::forward<decltype(value)>(value)...);
			    h.resume();
		    },
		    [this, h](::std::exception_ptr error) {
			    error_ = ::std::move(error);
			    h.resume();
		    });
	}

	typename Op::output await_resume() {
#if defined(__cpp_exceptions)
		if (error_) {
			::std::rethrow_exception(error_);
		}
#endif
		return out_.take();
	}
};

} // namespace detail

template <class Op>
template <class Exec>
auto future<Op>::via(Exec exec) && {
	return detail::awaiter<Op, Exec>(::std::exchange(raw_, nullptr), ::std::move(exec));
}

} // namespace rs

namespace std {
// A `buf`'s hash, of its bytes, agreeing with its `==`.
template <>
struct hash<::rs::buf> {
	size_t operator()(const ::rs::buf &b) const noexcept {
		return hash<string_view>{}(b.str());
	}
};

// A `str`'s or a `path`'s, as a `buf`'s.
template <class Rule>
struct hash<::rs::detail::text<Rule>> {
	size_t operator()(const ::rs::detail::text<Rule> &t) const noexcept {
		return hash<string_view>{}(t.str());
	}
};

template <>
struct hash<::rs::scalar> {
	size_t operator()(::rs::scalar c) const noexcept {
		return hash<char32_t>{}(c.get());
	}
};
} // namespace std

#endif // RUST2_STD_HPP_
