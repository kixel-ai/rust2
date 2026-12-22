use super::*;

#[test]
fn access_details_and_definitions() {
	let source = r###"
#pragma once
namespace api {
/// A shape.
enum class Shape : int {
	circle = 1,
	square = 4,
};
inline constexpr ::std::uint64_t LIMIT = API_LIMIT;
using Choice = ::std::variant<Choice_Empty, Choice_Picked>;
class Marker {
	::api::detail::unique raw_;
	explicit Marker(decltype(raw_) raw) noexcept : raw_(::std::move(raw)) {}
	friend struct ::api::detail::access;
	friend bool operator!=(const Marker &a, const Marker &b) { return !(a == b); }
	template <class F> friend bool operator<=(const Marker &a, F b) { return true; }
	template <class F> friend void ::api::detail::spawn(Marker &, F);

public:
	Marker(T &v) requires requires { v.lend(); } : raw_(v.lend()) {}
	friend bool operator<(const Marker &a, const Marker &b);
	Marker(Marker &&other) noexcept = default;
	Marker &operator=(Marker &&other) noexcept = default;
	static ::api::Marker new_(const char *s = "{;}");
	template <class F, class = ::std::enable_if_t<true>>
	void each(F f) const { f(1); }
};
namespace detail {
struct access {};
} // namespace detail
inline ::api::Marker Marker::new_(const char *s) {
	return {};
}
inline bool operator==(const Marker &a, const Marker &b) { return true; }
inline ::std::weak_ordering operator<=>(const Marker &a, const Marker &b) { return a.n <=> b.n; }
} // namespace api
"###;
	assert_eq!(
		outline(source).unwrap(),
		r###"#pragma once
namespace api {
	enum class Shape : int {
		circle = 1,
		square = 4,
	};
	inline constexpr ::std::uint64_t LIMIT = API_LIMIT;
	using Choice = ::std::variant<Choice_Empty, Choice_Picked>;
	class Marker {
		friend bool operator!=(const Marker &a, const Marker &b);
		template <class F> friend bool operator<=(const Marker &a, F b);
		Marker(T &v) requires requires { v.lend(); };
		friend bool operator<(const Marker &a, const Marker &b);
		Marker(Marker &&other) noexcept = default;
		Marker &operator=(Marker &&other) noexcept = default;
		static ::api::Marker new_(const char *s = "{;}");
		template <class F, class = ::std::enable_if_t<true>> void each(F f) const;
	};
	inline bool operator==(const Marker &a, const Marker &b);
	inline ::std::weak_ordering operator<=>(const Marker &a, const Marker &b);
}
"###
	);
}

#[test]
fn attributed_type() {
	let source = r###"
template <class T>
class [[nodiscard]] API_POINTER(T) span {
public:
	const T *data() const noexcept { return nullptr; }
};
"###;
	assert_eq!(
		outline(source).unwrap(),
		r###"template <class T> class [[nodiscard]] API_POINTER(T) span {
	const T *data() const noexcept;
};
"###
	);
}

#[test]
fn malformed() {
	for source in ["class A {", "namespace api {\nint f();", "int f(int a;"] {
		assert!(outline(source).is_err());
	}
}
