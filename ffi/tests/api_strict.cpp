// What Clang 23 refuses under `-Wconsumed -Wdangling -Wlifetime-safety -Werror`: each case,
// built alone as `-DCASE=n`, breaks a contract `tests/api.cpp` otherwise reaches only at
// run time, or not at all. With no case it builds clean.
#include <cstddef>
#include <iterator>
#include <optional>
#include <string>
#include <string_view>
#include <tuple>
#include <utility>
#include <vector>

#include "api.hpp"

#ifndef CASE
#define CASE 0
#endif

void broken() {
#if CASE == 1
	// A call on an object moved out of by a method.
	api::Counter c = api::Counter::new_("c", 0);
	api::Label label = std::move(c).into_label(std::nullopt);
	c.get();
#elif CASE == 2
	// A call on an object moved from.
	api::Counter c = api::Counter::new_("c", 0);
	api::Counter d = std::move(c);
	c.get();
#elif CASE == 3
	// A shared object moved from, then moved out of.
	api::Gauge g = api::Gauge::new_(0);
	api::Gauge h = std::move(g);
	std::move(g).into_level();
#elif CASE == 4
	// A shared object moved out of twice.
	api::Gauge g = api::Gauge::new_(0);
	std::move(g).into_level();
	std::move(g).into_level();
#elif CASE == 5
	// A lent object's value moved out: the borrow yields only an lvalue.
	api::Registry registry = api::Registry::new_(api::Counter::new_("c", 0));
	registry.edit([](api::borrow<api::Counter> counter) {
		api::Label label = std::move(counter)->into_label(std::nullopt);
		return false;
	});
#elif CASE == 6
	// A lent object kept past its call: the borrow neither moves nor converts.
	static std::optional<api::Counter> kept;
	api::Registry registry = api::Registry::new_(api::Counter::new_("c", 0));
	registry.edit([](api::borrow<api::Counter> counter) {
		kept.emplace(std::move(counter));
		return false;
	});
#elif CASE == 7
	// A view of a temporary buffer, and its text: both dangle at the semicolon.
	api::view name = api::Counter::new_("c", 0).name().clone();
	std::string_view text = api::Counter::new_("c", 0).name().clone().str();
	(void)name;
	(void)text;
#elif CASE == 8
	// Text a range yields as temporaries, as a C++20 transform may: each dies before the call.
	struct texts {
		struct iterator {
			using iterator_category = std::input_iterator_tag;
			using value_type = std::string;
			using difference_type = std::ptrdiff_t;
			using pointer = void;
			using reference = std::string;
			int i;
			std::string operator*() const {
				return std::string(32, 'x');
			}
			iterator &operator++() {
				++i;
				return *this;
			}
			bool operator==(const iterator &other) const {
				return i == other.i;
			}
			bool operator!=(const iterator &other) const {
				return i != other.i;
			}
		};
		iterator begin() const {
			return {0};
		}
		iterator end() const {
			return {1};
		}
	};
	api::counters(texts{});
#elif CASE == 9
	// Handles lent rather than moved in: the call would empty the caller's vector unasked.
	std::vector<std::tuple<api::str, api::Counter>> counters;
	api::Board::new_(counters);
#elif CASE == 10
	// A task dropped at once, which cancels its future before the callback runs.
	auto inline_ = [](auto job) { job(); };
	api::yielded(7).then(inline_, [](std::uint32_t) {});
#elif CASE == 11
	// A failure dropped unseen.
	api::Counter c = api::Counter::new_("c", 0);
	c.add(1);
#elif CASE == 14
	// A monadic result still carries a failure that must be read.
	api::odd(2).transform([](unsigned) {});
#elif CASE == 13
	// A loan from a temporary owner cannot be used after the semicolon.
	auto loan = api::Counter::new_("c", 0).name();
	(void)loan.clone();
#elif CASE == 12
	// A view of a buffer kept past the buffer, across statements.
	api::view name;
	{
		api::str bytes = api::Counter::new_("c", 0).name().clone();
		name = bytes;
	}
	(void)name.size();
#elif CASE == 15
	// A constant no Rust type holds, refused where it is written: text that is not UTF-8.
	api::str_view text = "\xff";
	(void)text;
#elif CASE == 16
	// An argument's text that is not UTF-8.
	api::same_string("\xff");
#elif CASE == 17
	// Permanent text that is not UTF-8.
	api::static_str text = "\xff";
	(void)text;
#elif CASE == 18
	// A zero `NonZero`.
	api::non_zero<std::uint16_t> hop = 0;
	(void)hop;
#elif CASE == 19
	// A `NonZero` past its integer.
	api::non_zero<std::uint16_t> hop = 65536;
	(void)hop;
#elif CASE == 20
	// A surrogate for a char.
	api::scalar c = 0xd800;
	(void)c;
#elif CASE == 21
	// A duration of a second or more in nanoseconds.
	api::duration d(0, 1000000000);
	(void)d;
#elif CASE == 22
	// Unchecked text for a parameter, which `str_view::try_from` checks once.
	api::same_string(std::string("x"));
#endif
}
