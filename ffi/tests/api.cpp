// The api fixture's C++ test: the script fixtures/api/examples/transcript.rs runs
// natively, through the C++ tests/fixtures/transcript writes from it, transcript.hpp, which
// calls the functions in `hook` here that transcript.rs defines. tests/fixtures.rs compares
// the transcripts.
//
// With an argument, it instead checks the futures' semantics, who owns what, or what the
// transcript says only in Rust, or breaks a contract of the ABI, which must abort.

#include <algorithm>
#include <array>
#include <atomic>
#include <cassert>
#include <cerrno>
#include <chrono>
#include <cmath>
#include <condition_variable>
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <functional>
#include <initializer_list>
#include <iterator>
#include <memory>
#include <mutex>
#include <new>
#include <optional>
#if defined(__cpp_exceptions)
#include <stdexcept>
#endif
#include <string>
#include <string_view>
#include <thread>
#include <tuple>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>
#include <version>
#include <span>
#include <ranges>

#include "api.hpp"

// A constant only some of the header's targets have is declared only where it compiles for
// one: a 64-bit host has `WORD`.
static_assert(api::WORD == SIZE_MAX, "api::WORD is a 64-bit target's largest size_t");

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

#ifdef __linux__
#include <sys/prctl.h>
#endif

namespace {

// The functions transcript.rs defines, each C++'s own: what tests its idiom, such as its
// futures and readers, or prints a value no two bindings shape alike.
namespace hook {

// Print returned bytes or text.
void print(const char *before, api::view text, const char *after) {
	std::printf("%s%.*s%s", before, static_cast<int>(text.size()), reinterpret_cast<const char *>(text.data()), after);
}

const char *yes(bool b) {
	return b ? "true" : "false";
}

unsigned long long ull(std::uint64_t v) {
	return static_cast<unsigned long long>(v);
}

// An eraser whose methods differ only by a trailing underscore, which C++ escapes alike.
class Eraser final : public api::clash_Eraser {
public:
	std::uint8_t delete_(std::uint8_t new_, std::uint8_t new_2) const override {
		return static_cast<std::uint8_t>(new_ * 10 + new_2);
	}
	std::uint8_t delete_2() const override {
		return 3;
	}
};

// A count named with a trailing underscore in Rust, whose C names join no `__`.
class Count final : public api::clash_Count_ {
public:
	std::uint32_t next() const override {
		return 4;
	}
};

// The Log callback: keeps even levels.
class Print final : public api::Log {
public:
	bool log(std::uint8_t level, api::str_view line) const override {
		std::printf("log %u %.*s\n", level, static_cast<int>(line.size()), reinterpret_cast<const char *>(line.data()));
		return level % 2 == 0;
	}
	~Print() override {
		std::printf("freed\n");
	}
};

// The Undo callback: each method returns its own digit.
class Edits final : public api::Undo {
public:
	std::uint32_t delete_(std::uint32_t n) const override {
		return n - 1;
	}
	std::uint32_t free() const override {
		return 2;
	}
	std::uint8_t type() const override {
		return 3;
	}
};

// Lowercase hex of `bytes`, two digits each.
std::string hex(api::view bytes) {
	std::string out;
	char digits[3];
	for (std::uint8_t b : bytes) {
		std::snprintf(digits, sizeof digits, "%02x", b);
		out += digits;
	}
	return out;
}

// A path's bytes as Rust's `escape_ascii` prints them.
std::string escaped(api::view path) {
	std::string out;
	for (std::uint8_t b : path) {
		switch (b) {
		case '\t':
			out += "\\t";
			break;
		case '\r':
			out += "\\r";
			break;
		case '\n':
			out += "\\n";
			break;
		case '\\':
		case '\'':
		case '"':
			out += '\\';
			out += static_cast<char>(b);
			break;
		default:
			if (b >= 0x20 && b < 0x7f) {
				out += static_cast<char>(b);
			} else {
				char escape[5];
				std::snprintf(escape, sizeof escape, "\\x%02x", b);
				out += escape;
			}
		}
	}
	return out;
}

std::string path_hex(api::view path) {
	return hex(path);
}

// A duration as its seconds and nine digits of nanoseconds.
std::string seconds(api::duration d) {
	char out[40];
	std::snprintf(out, sizeof out, "%llu.%09u", ull(d.secs()), d.nanos());
	return out;
}

// A duration in whole milliseconds.
std::uint64_t millis(api::duration d) {
	return d.secs() * 1000 + d.nanos() / 1000000;
}

std::uint32_t code(api::scalar c) {
	return static_cast<std::uint32_t>(c.get());
}

std::vector<api::tls_Codec> reversed(std::vector<api::tls_Codec> list) {
	std::reverse(list.begin(), list.end());
	return list;
}

std::vector<std::uint64_t> f64_bits(const std::vector<double> &floats) {
	std::vector<std::uint64_t> out;
	for (double f : floats) {
		std::uint64_t bits;
		std::memcpy(&bits, &f, sizeof bits);
		out.push_back(bits);
	}
	return out;
}

// An address's bytes in hex, so the length shows its family.
std::string ip_hex(const api::ip_addr &ip) {
	return ip.v6 ? hex(api::view(ip.ip.v6.octets, sizeof ip.ip.v6.octets)) : hex(api::view(ip.ip.v4.octets, sizeof ip.ip.v4.octets));
}

std::string ip_hex(const api::ipv4_addr &v4) {
	api::ip_addr ip{};
	ip.ip.v4 = v4;
	return ip_hex(ip);
}

std::string ip_hex(const api::ipv6_addr &v6) {
	api::ip_addr ip{};
	ip.v6 = true;
	ip.ip.v6 = v6;
	return ip_hex(ip);
}

// A socket address as its IP's bytes in hex, its port, flow label, and scope, each IPv6's
// alone, apart by colons.
std::string socket_hex(const api::socket_addr &addr) {
	if (addr.v6) {
		const api::socket_addr_v6 &v6 = addr.addr.v6;
		return hex(api::view(v6.ip.octets, sizeof v6.ip.octets)) + ":" + std::to_string(v6.port) + ":" +
		       std::to_string(v6.flowinfo) + ":" + std::to_string(v6.scope_id);
	}
	return hex(api::view(addr.addr.v4.ip.octets, sizeof addr.addr.v4.ip.octets)) + ":" + std::to_string(addr.addr.v4.port);
}

std::string socket_hex(const api::socket_addr_v4 &v4) {
	api::socket_addr addr{};
	addr.addr.v4 = v4;
	return socket_hex(addr);
}

std::string socket_hex(const api::socket_addr_v6 &v6) {
	api::socket_addr addr{};
	addr.v6 = true;
	addr.addr.v6 = v6;
	return socket_hex(addr);
}

// Print a list as Rust's `{:?}` does, each item as `show` spells it.
template <typename T, typename F>
void print_list(const std::vector<T> &list, F show) {
	std::printf("[");
	for (size_t i = 0; i < list.size(); i++) {
		std::printf(i ? ", %s" : "%s", show(list[i]).c_str());
	}
	std::printf("]");
}

// Print each of `n`'s lists, its floats as their bits, as transcript.rs does.
void numbers(std::string_view what, const api::Numbers &n) {
	auto line = [&](const char *name, const auto &list, auto show) {
		std::printf("%.*s %s ", static_cast<int>(what.size()), what.data(), name);
		print_list(list, show);
		std::printf("\n");
	};
	auto num = [](auto v) { return std::to_string(v); };
	line("u16", n.u16s, num);
	line("u32", n.u32s, num);
	line("u64", n.u64s, num);
	line("i8", n.i8s, [](int8_t v) { return std::to_string(int(v)); });
	line("i16", n.i16s, num);
	line("i32", n.i32s, num);
	line("i64", n.i64s, num);
	line("f32", n.f32s, [](float v) {
		std::uint32_t bits;
		std::memcpy(&bits, &v, sizeof bits);
		return std::to_string(bits);
	});
	line("f64", n.f64s, [](double v) {
		std::uint64_t bits;
		std::memcpy(&bits, &v, sizeof bits);
		return std::to_string(bits);
	});
	if (n.some) {
		std::printf("%.*s some Some(", static_cast<int>(what.size()), what.data());
		print_list(*n.some, num);
		std::printf(")\n");
	} else {
		std::printf("%.*s some None\n", static_cast<int>(what.size()), what.data());
	}
}

// A path no Rust string spells: on Unix, bytes that are not UTF-8; on Windows, a lone
// surrogate, which is WTF-8's `ed a0 80`.
api::path unspelled() {
#ifdef _WIN32
	return api::path("\xed\xa0\x80");
#else
	return api::stray();
#endif
}

// A channel's futures, polled by hand.
void channel() {
	static int wakes = 0;
	api::Channel channel = api::Channel::new_();
	api::waker waker([]() { wakes++; });
	{
		api::Channel_recv_future recv = channel.recv();
		std::printf("recv pending %s\n", yes(!recv.poll(waker).has_value()));
		channel.send("hi");
		std::printf("woken %d\n", wakes);
		if (auto payload = recv.poll(waker)) {
			print("recv ", *payload, "\n");
		}
	}
	channel.send("");
	{
		api::Channel_recv_nonempty_future nonempty = channel.recv_nonempty();
		if (auto r = nonempty.poll(waker)) {
			if (*r) {
				std::printf("nonempty %zu\n", r->value().size());
			} else {
				print("nonempty err ", api::Error_to_string(r->error()), "\n");
			}
		} else {
			std::printf("nonempty pending\n");
		}
	}
	{
		auto fill4 = api::Batch::new_();
		auto fill2 = api::pair();
		auto filled4 = api::fill_4(fill4, 9).poll(waker);
		auto filled2 = api::fill_2(fill2, 1).poll(waker);
		if (filled4 && filled2) {
			std::printf("fill");
			for (auto v : *filled4) {
				std::printf(" %u", unsigned(v));
			}
			for (auto v : *filled2) {
				std::printf(" %u", unsigned(v));
			}
			std::printf("\n");
		}
	}

	// The send happens at the call: the future is dropped unpolled.
	(void)channel.send_later("eager");
	{
		api::Channel_recv_future recv = channel.recv();
		if (auto payload = recv.poll(waker)) {
			print("recv ", *payload, "\n");
		}
	}
	// The send happens at the call, and the future borrows the channel and the tag.
	{
		api::values::str tag("tag");
		api::Channel_tagged_future tagged = channel.tagged(tag.as_ref());
		if (auto text = tagged.poll(waker)) {
			print("tagged ", *text, "\n");
		}
	}
	// So does a future borrowing an optional slice, which the export owns while it is pending.
	{
		api::Channel_itemized_future itemized = channel.itemized(std::vector<std::uint32_t>{1, 2, 3});
		if (auto count = itemized.poll(waker)) {
			std::printf("itemized %zu\n", *count);
		}
	}
	// Another crate's future borrowing its bytes, which the export owns while it is pending.
	{
		api::values::slice_u8 bytes("abc");
		api::byte_len_future measuring = api::byte_len(bytes.as_ref());
		if (auto len = measuring.poll(waker)) {
			std::printf("byte_len %zu\n", *len);
		}
	}
	channel.send("sized");
	{
		api::Channel_recv_sized_future sized = channel.recv_sized();
		if (auto r = sized.poll(waker)) {
			print("sized ", std::get<0>(*r), " ");
			std::printf("%zu\n", std::get<1>(*r));
		}
	}
	// The waker moves into Rust, which keeps it until the send wakes it.
	channel.notify(waker);
	channel.send("rung");
	std::printf("woken %d\n", wakes);
	// A poll with no async twin is a future.
	{
		api::Channel_poll_take_future take = channel.poll_take();
		if (auto payload = take.poll(waker)) {
			print("take ", *payload, "\n");
		}
	}
	channel.send("measured");
	{
		api::Channel_poll_measure_future measure = channel.poll_measure(2);
		if (auto r = measure.poll(waker)) {
			std::printf("measure %zu\n", r->value());
		}
	}
	// A context is made of the waker, which Rust keeps until the send wakes it.
	channel.listen(waker);
	channel.send("heard");
	std::printf("woken %d\n", wakes);
	// A returned waker wakes the waiter's task, through Rust, until its last copy drops.
	api::Waiter waiter = api::Waiter::new_(waker);
	waiter.waker().wake();
	waiter.context().wake();
	std::printf("woken %d\n", wakes);
}

// A kept closure: called again at the instant it asks for, then once its waiter wakes.
void drive() {
	api::Moment began = *api::Moment::new_(0, 1000);
	int calls = 0;
	auto drive = api::drive(began, [&](const api::Moment &now, const api::Waiter &waiter) {
		using result = api::result<std::optional<api::Moment>, api::str>;
		calls++;
		if (calls == 1) {
			return result::ok(now.after(5));
		}
		if (calls == 2) {
			std::printf("drive %llu\n", ull(now.millis() - began.millis()));
			waiter.waker().wake();
			return result::ok(std::nullopt);
		}
		return result::err(*api::str::try_from("stopped after " + std::to_string(calls)));
	});
	api::waker waker([] {});
	std::optional<api::str> stopped;
	while (!(stopped = drive.poll(waker))) {
	}
	print("drive ", *stopped, "\n");
}

// A reader of bytes in memory, which Rust reads and seeks.
struct memory {
	std::string bytes;
	std::size_t at = 0;

	api::result<std::size_t, api::str> read(std::uint8_t *buf, std::size_t len) {
		std::size_t n = std::min(len, bytes.size() - at);
		std::memcpy(buf, bytes.data() + at, n);
		at += n;
		return api::result<std::size_t, api::str>::ok(n);
	}
	api::result<std::uint64_t, api::str> seek(std::int64_t offset, std::ios_base::seekdir dir) {
		std::int64_t base = dir == std::ios_base::beg ? 0 : static_cast<std::int64_t>(dir == std::ios_base::cur ? at : bytes.size());
		if (base + offset < 0) {
			return api::result<std::uint64_t, api::str>::err("before the start");
		}
		at = static_cast<std::size_t>(base + offset);
		return api::result<std::uint64_t, api::str>::ok(at);
	}
};

// A reader whose reads fail, as the transcript's: each seek lands at 0.
struct broken_reader {
	api::result<std::size_t, api::str> read(std::uint8_t *, std::size_t) {
		return api::result<std::size_t, api::str>::err("broken");
	}
	api::result<std::uint64_t, api::str> seek(std::int64_t, std::ios_base::seekdir) {
		return api::result<std::uint64_t, api::str>::ok(0);
	}
};

// A reader whose reads fail, which seeks anywhere from its start, as Rust's `Cursor` does.
struct far_reader : broken_reader {
	api::result<std::uint64_t, api::str> seek_start(std::uint64_t offset) {
		return api::result<std::uint64_t, api::str>::ok(offset);
	}
};

// Print what `tail` read of `file`.
template <class R>
void tail(R &file) {
	auto read = api::tail(file, 5);
	if (read) {
		print("tail ", std::get<0>(*read), "");
		std::printf(" %llu\n", ull(std::get<1>(*read)));
	} else {
		print("tail error ", read.error().to_string(), "\n");
	}
}

// Readers over bytes, whose reads fail, and that seek past `INT64_MAX`.
void readers() {
	memory hello{"hello world"};
	tail(hello);
	broken_reader broken;
	tail(broken);
	// A seek from the start reaches the reader whole, past `INT64_MAX`, as `Cursor` takes one.
	far_reader far;
	auto sought = api::seek_to(far, UINT64_MAX);
	if (sought) {
		std::printf("sought %llu\n", ull(*sought));
	} else {
		print("sought error ", sought.error().to_string(), "\n");
	}
}

// Streams, each `next` awaited in turn, as C++ has no asynchronous iteration of its own.
void streams() {
	{
		api::Countdown countdown = api::Countdown::new_(3);
		std::printf("countdown");
		const char *sep = " ";
		while (auto count = countdown.next().get()) {
			std::printf("%s%u", sep, unsigned(*count));
		}
		std::printf("\n");
	}
	api::Countdown countdown = api::Countdown::new_(5);
	while (auto count = countdown.next().get()) {
		if (*count == 4) {
			break;
		}
	}
	std::printf("countdown after break %u\n", unsigned(*countdown.next().get()));
	api::Channel channel = api::Channel::new_();
	api::Feed feed = channel.feed();
	for (const char *first : {"a", "c"}) {
		channel.send(first);
		for (;;) {
			auto next = feed.next().get();
			if (!next) {
				print("feed error ", api::Error_to_string(next.error()), "\n");
				break;
			}
			if (!next.value()) {
				std::printf("feed end\n");
				break;
			}
			const api::buf &payload = *next.value();
			print("feed ", payload, "\n");
			channel.send(payload.str() == "a" ? "b" : payload.str() == "b" ? "!" : "");
		}
	}
}

// Futures of a value that is not `Send`, polled on this thread until each is ready.
void local_later(const api::Local &local) {
	api::waker waker([]() {});
	const api::Local *froms[] = {&local, nullptr};
	for (const api::Local *from : froms) {
		api::local_or_new_later_future later = api::local_or_new_later(from);
		auto made = later.poll(waker);
		while (!made) {
			made = later.poll(waker);
		}
		std::printf("local later%s %u\n", from ? "" : " fresh", static_cast<unsigned>(made->bump()));
	}
}

} // namespace hook

} // namespace

#include "transcript.hpp"

namespace {

// Each check that must hold, beyond the transcript.
int check(bool ok, const char *what) {
	if (!ok) {
		std::fprintf(stderr, "failed: %s\n", what);
		std::exit(1);
	}
	return 0;
}

// What the transcript's script says only in Rust: C++'s own copies, hashes, ranges, and
// operators, each checked by an assertion.
int checks() {
	{
		using R = api::result<std::uint32_t, std::uint32_t>;
		using Expected = std::expected<std::uint32_t, std::uint32_t>;
		static_assert(!std::is_convertible_v<R, Expected> && !std::is_convertible_v<Expected, R>);
		// Each value category and constness of a result is its payload's.
		using N = std::uint32_t;
		static_assert(std::is_same_v<decltype(std::declval<R &>().value()), N &> &&
		              std::is_same_v<decltype(std::declval<const R &>().value()), const N &> &&
		              std::is_same_v<decltype(std::declval<R>().value()), N &&> &&
		              std::is_same_v<decltype(std::declval<const R>().value()), const N &&>);
		static_assert(std::is_same_v<decltype(*std::declval<R &>()), N &> &&
		              std::is_same_v<decltype(*std::declval<const R &>()), const N &> &&
		              std::is_same_v<decltype(*std::declval<R>()), N &&> &&
		              std::is_same_v<decltype(*std::declval<const R>()), const N &&>);
		static_assert(std::is_same_v<decltype(std::declval<R &>().error()), N &> &&
		              std::is_same_v<decltype(std::declval<const R &>().error()), const N &> &&
		              std::is_same_v<decltype(std::declval<R>().error()), N &&> &&
		              std::is_same_v<decltype(std::declval<const R>().error()), const N &&>);
		static_assert(std::is_same_v<decltype(std::declval<R &>().operator->()), N *> &&
		              std::is_same_v<decltype(std::declval<const R &>().operator->()), const N *> &&
		              std::is_same_v<decltype(std::declval<R>().operator->()), N *> &&
		              std::is_same_v<decltype(std::declval<const R>().operator->()), const N *>);
		// A callback takes the payload in the result's own category.
		{
			const auto takes = []<class Want>(std::type_identity<Want>, auto &&self) {
				using Self = decltype(self);
				const auto ok = [](auto &&v) {
					static_assert(std::is_same_v<decltype(v), Want>);
					return R::ok(v);
				};
				const auto map = [](auto &&v) {
					static_assert(std::is_same_v<decltype(v), Want>);
					return v;
				};
				check(*std::forward<Self>(self).and_then(ok) == 3 && *std::forward<Self>(self).transform(map) == 3 &&
				          *std::forward<Self>(self).or_else(ok) == 3 && *std::forward<Self>(self).transform_error(map) == 3,
				      "a chained success keeps its value");
			};
			auto three = R::ok(3);
			takes(std::type_identity<N &>{}, three);
			takes(std::type_identity<const N &>{}, std::as_const(three));
			takes(std::type_identity<N &&>{}, std::move(three));
			takes(std::type_identity<const N &&>{}, std::move(std::as_const(three)));
		}
		for (auto n : {3u, 4u}) {
			const auto original = api::odd(n);
			auto expected = original.to_expected();
			check(expected.has_value() == (n == 3), "expected preserves Rust's result tag");
			unsigned calls = 0;
			auto mapped = R(expected)
			                  .and_then([&](unsigned v) { ++calls; return api::odd(v + 2); })
			                  .transform([](unsigned v) { return v * 2; })
			                  .transform_error([](unsigned e) { return std::make_unique<unsigned>(e); })
			                  .or_else([&](auto e) { ++calls; return R::ok(*e); });
			check(calls == 1 && *mapped == (n == 3 ? 10u : 4u), "only the active branch runs");
		}
		using Flag = api::result<bool, unsigned>;
		auto flag = Flag::ok(false);
		check(flag.to_expected() == false && std::as_const(flag).to_expected() == false &&
		          std::move(flag).to_expected() == false, "false is a successful payload");
		check(Flag::err(7).to_expected() == std::unexpected(7u), "failure is not a boolean payload");
		auto owned = api::odd(3).transform([](unsigned n) { return std::make_unique<unsigned>(n); });
		auto round_trip = rs::result(std::move(owned).to_expected());
		check(**round_trip == 3, "a move-only value crosses both ways");
		using Unit = api::result<void, unsigned>;
		using Void = std::expected<void, unsigned>;
		auto unit = api::odd(3).transform([](unsigned) {});
		auto next = Unit(unit.to_expected()).and_then([] { return api::odd(5); });
		check(*next == 5, "void success invokes a nullary continuation");
		auto err = Unit(Void(std::unexpect, 7)).transform([] { return 0; });
		check(err.error() == 7, "void failure propagates");
	}

	// Each checked type holds every value Rust's does and refuses the rest once, where it is
	// made, at run time through `try_from` as at compile time through a constant.
	{
		static_assert(!std::is_convertible_v<std::string, api::str_input> && !std::is_convertible_v<api::view, api::str_input> &&
		              !std::is_convertible_v<api::buf, api::str_input> && !std::is_convertible_v<std::string, api::path_input> &&
		              !std::is_convertible_v<api::path, api::str_input>);
		// A literal converts, but not a `char` buffer, whose text may end before it does.
		constexpr auto literals = []<class... T>(std::type_identity<T>...) {
			return ((std::is_convertible_v<const char (&)[8], T> && !std::is_convertible_v<char (&)[8], T>) && ...);
		};
		static_assert(literals(std::type_identity<api::str>{}, std::type_identity<api::str_view>{}, std::type_identity<api::str_input>{},
		                       std::type_identity<api::path>{}, std::type_identity<api::path_view>{}, std::type_identity<api::path_input>{},
		                       std::type_identity<rs::static_str>{}, std::type_identity<rs::argument<api::values::str, api::str_view>>{}));
		for (std::string_view bad : {"\xff", "a\xc3", "\xc0\x80", "\xe0\x9f\xbf", "\xed\xa0\x80", "\xf0\x8f\xbf\xbf", "\xf4\x90\x80\x80",
		                             "\xf8\x88\x80\x80\x80", "eight by\xe2\x82", "eight byt\x80"}) {
			check(!api::str::try_from(bad) && !api::str_view::try_from(bad) && !rs::static_str::try_from(bad),
			      "text that is not UTF-8 converts to none");
			api::buf bytes{api::view(bad)};
			check(!api::str::try_from(std::move(bytes)) && bytes.str() == bad, "a refused buffer stays whole");
		}
		for (std::string_view good : {std::string_view(""), std::string_view("a\0b", 3), std::string_view("\xc2\x80\xdf\xbf"),
		                              std::string_view("\xe0\xa0\x80\xed\x9f\xbf\xee\x80\x80\xef\xbf\xbf"),
		                              std::string_view("\xf0\x90\x80\x80\xf4\x8f\xbf\xbf"), std::string_view("sixteen bytes on\xc3\xa9")}) {
			check(api::str::try_from(good)->str() == good && api::str_view::try_from(good)->str() == good, "UTF-8 converts whole");
		}
		// Rust's own buffer converts, crosses, and returns without a copy.
		api::str name = api::Name::owned("kept").as_str().clone();
		const std::uint8_t *at = name.data();
		auto again = api::str::try_from(std::move(name).into_bytes());
		check(again && again->data() == at, "Rust's bytes convert to text in place");
		api::Channel channel = api::Channel::new_();
		channel.send(std::move(*again));
		check(channel.recv().get().str() == "kept", "text moved into Rust is Rust's");
		static constexpr api::str literal = "literal";
		api::str copy = literal;
		check(copy.data() == literal.data() && std::move(copy).into_bytes().str() == "literal", "a literal is held in place");
#if defined(_MSC_VER) && !defined(__clang__)
		// `std::optional`'s own constructor passes a constant on, which MSVC 14.52 refuses of a
		// `consteval` one, as GCC 13 does.
		constexpr auto given = [](std::optional<api::str_input> text) { return text.has_value(); };
		std::optional<api::str> wrapped = "wrapped";
		std::optional<api::non_zero<std::uint8_t>> one = 1;
		check(given("lent") && wrapped->str() == "wrapped" && one->get() == 1, "a constant makes an optional");
		// Its constructor is not `consteval`, so it takes an array that is no literal.
		const char local[] = "local";
		api::str owned = local;
		check(owned.str() == "local" && static_cast<const void *>(owned.data()) != local, "text made at run time owns its bytes");
#endif

#ifdef _WIN32
		check(api::path::try_from("\xed\xa0\x80") && api::path::try_from("\xed\xb0\x80\xed\xa0\x80") && api::path::try_from("\xed\xa0\x80x\xed\xb0\x80"),
		      "a Windows path holds a surrogate alone");
		check(!api::path::try_from("\xed\xa0\x80\xed\xb0\x80") && !api::path::try_from("\xff") && !api::path_view::try_from("\xed\xa0"),
		      "a Windows path is WTF-8");
#else
		check(api::path::try_from("\xff") && api::path_view::try_from("\xed\xa0"), "a path is any bytes on Unix");
#endif
		check(api::path(api::str("text")).str() == "text" && api::path_view(literal).data() == literal.data(), "text is a path");

		auto byte = api::non_zero<std::uint8_t>::try_from(255);
		check(byte && byte->get() == 255 && !api::non_zero<std::uint8_t>::try_from(256) && !api::non_zero<std::uint8_t>::try_from(0) &&
		          !api::non_zero<std::uint8_t>::try_from(-1),
		      "a NonZero is in range and never zero");
		check(api::non_zero<std::int64_t>::try_from(INT64_MIN)->get() == INT64_MIN && !api::non_zero<std::int64_t>::try_from(UINT64_MAX),
		      "a signed NonZero holds its least value");
		check(!api::non_zero<api::u128>::try_from({0, 0}) && api::non_zero<api::u128>::try_from({0, 1})->get().hi == 1 &&
		          api::non_zero<api::i128>::try_from({0, INT64_MIN})->get().hi == INT64_MIN,
		      "a 128-bit NonZero reads both halves");

		check(api::scalar::try_from(0xd7ff) && api::scalar::try_from(0xe000) && api::scalar::try_from(0x10ffff)->get() == 0x10ffff,
		      "a char is each scalar value");
		check(!api::scalar::try_from(0xd800) && !api::scalar::try_from(0xdfff) && !api::scalar::try_from(0x110000) &&
		          !api::scalar::try_from(-1) && !api::scalar::try_from(std::uint64_t{1} << 32),
		      "a char is no surrogate and in range");

		auto longest = api::duration::try_from(UINT64_MAX, 999999999);
		check(longest && longest->secs() == UINT64_MAX && longest->nanos() == 999999999 && !api::duration::try_from(0, 1000000000) &&
		          !api::duration::try_from(-1, 0) && !api::duration::try_from(0, (std::uint64_t{1} << 32) + 1),
		      "a duration's nanoseconds are below a second");
	}

	{
		std::vector<std::uint8_t> source{1, 2};
		rs::static_bytes snapshot(source);
		source[0] = 9;
		auto der = api::Der::from_slice(snapshot);
		check(der.bytes().data()[0] == 1, "static_bytes snapshots its input");
	}

	// Names of the macros `<cassert>`, `<cerrno>`, and `<cstddef>` define, and a field and a
	// parameter of `errno`'s name, which each take a trailing `_` rather than expand.
	{
		api::macros_Streams streams{1, 2, 3, 4};
		check(api::errno_() == 7 && api::assert_(true) && api::offsetof_(3) == 3 && streams.errno_ == 4 &&
				  api::macros_streamed(streams, 5) == 15,
			"names of C library macros");
	}
	// Fields named as an `operator==`'s argument might be.
	{
		api::Shadowed one{{1}, 2, 3};
		api::Shadowed two{{1}, 2, 4};
		check(one == one && !(one == two) && one != two, "a record with fields named other, a, and b compares");
	}
	// Types named as an `operator==`'s arguments might be.
	{
		api::a one{1};
		api::a two{2};
		api::b unit = api::b_One{};
		api::b two_b = api::b_Two{2};
		auto handle = api::c::new_(1);
		check(one == one && !(one == two) && unit != two_b && handle == api::c::new_(1) && !(handle == api::c::new_(2)),
			"types named a, b, and c compare");
	}
	// Names a system header defines as macros, escaped.
	check(api::EOF_ == -1 && api::WEXITSTATUS_(0x300) == 3, "names of system macros escape");
	check(api::clash_Errno::NULL_().errno_ == 0 && api::clash_Errno{5}.errno_ == 5, "members named as system macros escape");
	// Methods C++ escapes alike: Rust's `delete_` keeps its name and `delete` moves past it.
	{
		api::clash_Escaped escaped{3};
		check(escaped.delete_2() == 3 && escaped.delete_(1, 2) == 213, "methods C++ escapes alike stay apart");
	}
	// A name C++ reserves, which holds `__`, drops its leading `_`s and each run's others, as
	// its C name does: `__all__` and `__all___` unreserve alike and step apart, and
	// `_deprecated` steps past `deprecated`.
	check(api::all_2(1) == 3 && api::all_(1) == 4 && api::deprecated_(1) == 2 && api::deprecated(1) == 1,
		"a name C++ reserves escapes unreserved");
	// Names that differ only by trailing underscores, each reaching its own Rust: Rust's
	// `new_` keeps its name and `new`, which C++ escapes alike, moves past it.
	{
		api::clash_Underscored underscored{1, 2, 3, 4};
		api::clash_Change set{api::clash_Change_Set{5, 6}};
		check(api::clash_underscored(underscored, api::clash_Op::delete_2, set) == 2561234, "names apart by trailing underscores cross");
		auto [next, change] = api::clash_underscored_next(underscored, set);
		const auto *swapped = std::get_if<api::clash_Change_Set>(&change);
		check(next == api::clash_Underscored{2, 3, 4, 5} && swapped && swapped->new_ == 6 && swapped->new_2 == 5,
			"names apart by trailing underscores cross back");
		check(api::clash_erased(std::make_unique<hook::Eraser>()) == 123, "a callback's methods apart by a trailing underscore");
		check(api::clash_erase_() == 2 && api::clash_erase() == 1, "functions apart by a trailing underscore");
	}
	// Items whose Rust names end in `_`, so every C name joined to them keeps one `_`.
	{
		auto notch = api::clash_Notch_::new_(3);
		auto copy = notch;
		check(notch.count() == 3 && copy == notch && copy.hash() == notch.hash() && api::clash_Notch_::default_() < notch,
			"a class named with a trailing underscore");
		check(notch.to_string().str() == "notch 3" && notch.debug().str() == "Notch_ { count: 3 }",
			"a class named with a trailing underscore prints");
		check(api::clash_notches(2).size() == 2, "a list of a class named with a trailing underscore");
		check(api::clash_shifted(1, api::clash_Shift_Up{2}) == 3 && api::clash_shifted(1, api::clash_Shift_Down{}) == 0,
			"an enum named with a trailing underscore");
		check(api::clash_Shift_debug(api::clash_Shift_Up{2}).str() == "Up(2)", "an enum named with a trailing underscore prints");
		check(api::clash_shifted(5, api::clash_Shift_Tag{2}) == 3 && api::clash_Shift_debug(api::clash_Shift_Tag{2}).str() == "Tag(2)",
			"a variant named as the tag");
		check(api::clash_counted(std::make_unique<hook::Count>()) == 5, "a callback named with a trailing underscore");
	}
	// A name takes a copy of the caller's buffer, which is its own again after.
	{
		api::Name name = api::Name::owned("a");
		std::string text = "c";
		name.rename(*api::str_view::try_from(text));
		text[0] = 'x';
		check(name.as_str().clone().str() == "c", "a renamed name holds its own copy");
	}
	// `std::hash` hashes a key as Rust's `Hash` does: equal keys alike, and these two apart.
	{
		api::Key a = api::Key::new_("a");
		api::Key b = api::Key::new_("b");
		check(a.hash() == a.hash_of(), "Key::hash is Rust's own hash");
		std::hash<api::Key> hasher;
		check(hasher(a) == hasher(api::Key::new_("a")) && hasher(a) != hasher(b), "std::hash hashes keys as Rust does");
	}
	// `Copy` objects with no C++ copy, beside bytes: a returned vector moves back in, stored or
	// not, each ticket moved and each name viewed in place.
	{
		std::vector<std::tuple<api::str_view, api::Ticket>> lent;
		lent.emplace_back(api::str_view("a"), api::Ticket::new_(1));
		auto returned = api::tickets(lent);
		auto again = api::tickets(api::tickets(std::move(returned)));
		check(again.size() == 1 && std::get<0>(again[0]).str() == "a" && std::get<1>(again[0]).number() == 1,
			"returned tickets pass back");
	}
	// A range whose end is a sentinel of another type than its begin.
	{
		std::vector<api::str> letters{"p", "q", "r"};
		auto taken = api::counters(letters | std::views::take_while([](const api::str &n) { return n != "r"; }));
		check(taken.size() == 2 && taken[1].name().clone().str() == "q", "a sentinel range passes");
	}
	// A kept closure, called on another thread after the call that took it returned.
	check(api::Spawned::new_([] { return 7; }).join() == 7, "a kept closure runs on another thread");
	// A returned `Vec<&Token>` holds clones, which the vector drops.
	{
		api::Token twice = api::Token::new_(9);
		std::uint32_t before = api::dropped();
		{
			auto tokens = twice.twice();
			check(tokens.size() == 2 && tokens[1].id_get() == 9, "a vector of lent tokens holds clones");
		}
		check(api::dropped() == before + 2, "the vector drops its clones");
	}
	std::printf("checks ok\n");
	return 0;
}

// A queue of jobs that a test runs when it chooses: the executor futures run on.
struct queue {
	std::mutex mutex;
	std::deque<std::function<void()>> jobs;

	auto executor() {
		return [this](std::function<void()> job) {
			std::lock_guard<std::mutex> lock(mutex);
			jobs.push_back(std::move(job));
		};
	}

	// Run jobs until none are left.
	void drain() {
		for (;;) {
			std::function<void()> job;
			{
				std::lock_guard<std::mutex> lock(mutex);
				if (jobs.empty()) {
					return;
				}
				job = std::move(jobs.front());
				jobs.pop_front();
			}
			job();
		}
	}
};

// A future C++ implements, which Rust polls: ready on its `ready`th poll, keeping the
// waker of the last in what it shares with the test.
struct countdown {
	struct state {
		int ready;
		int polls = 0;
		std::optional<api::waker> waker;
		explicit state(int r) : ready(r) {}
	};
	std::shared_ptr<state> s;

	bool poll(const api::waker &w) {
		if (++s->polls >= s->ready) {
			s->waker.reset();
			return true;
		}
		s->waker = w;
		return false;
	}
};

int foreign_futures() {
	// Ready at once.
	{
		auto s = std::make_shared<countdown::state>(1);
		check(api::after(countdown{s}, 4).get() == 8 && s->polls == 1, "a future C++ implements is awaited");
		check(s.use_count() == 1, "Rust destroys a future C++ implements once done with it");
	}
	// Pending once: its wake reaches the waker Rust was polled with.
	{
		auto s = std::make_shared<countdown::state>(2);
		api::after_future after = api::after(countdown{s}, 5);
		int woken = 0;
		api::waker waker([&]() { woken++; });
		check(!after.poll(waker) && s->waker, "a future C++ implements pends");
		s->waker->wake();
		check(woken == 1, "its wake reaches Rust's poller");
		auto got = after.poll(waker);
		check(got && *got == 10 && s.use_count() == 1, "it finishes once polled again, and is destroyed");
	}
	// Never ready: Rust gives up on it, destroying it with the waker it kept.
	{
		auto s = std::make_shared<countdown::state>(1000);
		auto got = api::within(0, countdown{s}).get();
		check(!got && std::holds_alternative<api::Error_Overflow>(got.error()), "Rust gives up on a future C++ implements");
		check(s.use_count() == 1 && s->polls == 1, "and destroys it");
	}
	// A binding's future of void is one too.
	{
		api::Channel channel = api::Channel::new_();
		check(api::after(channel.send_later("passed"), 6).get() == 12, "a binding's future of void passes to Rust");
		check(channel.recv().get().str() == "passed", "the future Rust polled ran");
	}
	// Ready in time, by a second poll.
	{
		auto s = std::make_shared<countdown::state>(2);
		auto within = api::within(1, countdown{s});
		api::waker waker([]() {});
		check(!within.poll(waker), "a future C++ implements pends once");
		check(within.poll(waker) && s->polls == 2, "a future C++ implements finishes in time");
	}
	// A poll of a waiter, made of each poll's waker, of a future C++ implements, which the
	// future owns and lends it pinned: destroyed once it finishes.
	{
		auto s = std::make_shared<countdown::state>(2);
		api::Waiter_poll_future_future polled = api::Waiter::poll_future(countdown{s});
		int woken = 0;
		api::waker waker([&]() { woken++; });
		check(!polled.poll(waker) && s->waker, "a future a poll lends pends");
		s->waker->wake();
		check(woken == 1 && s.use_count() == 2, "its wake reaches Rust's poller, and the future keeps it");
		check(polled.poll(waker) && s->polls == 2 && s.use_count() == 1, "it finishes once polled again, and is destroyed");
	}
	// Dropped before it finishes, it destroys the future it owns.
	{
		auto s = std::make_shared<countdown::state>(1000);
		{
			api::Waiter_poll_future_future polled = api::Waiter::poll_future(countdown{s});
			api::waker waker([]() {});
			check(!polled.poll(waker), "a future a poll lends pends");
		}
		check(s.use_count() == 1, "a dropped future destroys the future it owns");
	}
	// A kept closure, destroyed once Rust drops it: after its thread ran it.
	{
		auto kept = std::make_shared<int>(7);
		api::Spawned spawned = api::Spawned::new_([kept] { return static_cast<std::uint32_t>(*kept); });
		check(std::move(spawned).join() == 7 && kept.use_count() == 1, "Rust destroys a closure it kept once done with it");
	}
	// A kept closure the future of the call holds, destroyed with it before it finishes.
	{
		auto kept = std::make_shared<int>(0);
		api::Moment start = *api::Moment::new_(0, 1000);
		{
			auto drive = api::drive(start, [kept](const api::Moment &, const api::Waiter &) {
				return api::result<std::optional<api::Moment>, api::str>::ok(std::nullopt);
			});
			check(kept.use_count() == 2, "Rust keeps its own copy of a closure");
			api::waker waker([]() {});
			check(!drive.poll(waker) && kept.use_count() == 2, "a future keeps the closure while it pends");
		}
		check(kept.use_count() == 1, "a dropped future destroys the closure it kept");
	}
	// A closure failing with an error a str_view takes, and a reader's seek failing.
	{
		api::Moment start = *api::Moment::new_(0, 1000);
		auto drive = api::drive(start, [](const api::Moment &, const api::Waiter &) {
			return api::result<std::optional<api::Moment>, api::str_view>::err("failed");
		});
		check(std::move(drive).get().str() == "failed", "a closure's error reaches Rust as its message");
		hook::memory empty{""};
		empty.at = 0;
		auto read = api::tail(empty, 5);
		check(read && std::get<0>(*read).empty() && std::get<1>(*read) == 0, "a reader of nothing reads nothing");
	}
	return 0;
}

int futures() {
	foreign_futures();
	api::Channel channel = api::Channel::new_();

	// Blocking: the send lands from another thread while it waits.
	{
		std::thread sender([&]() { channel.send("blocked"); });
		api::buf payload = channel.recv().get();
		sender.join();
		check(payload.str() == "blocked", "get returns the payload sent");
	}

	// On an executor: polled there, and called back there once ready.
	queue q;
	{
		std::string got;
		api::task task = channel.recv().then(q.executor(), [&](api::buf payload) { got = payload.str(); });
		q.drain();
		check(got.empty(), "then waits for a send");
		channel.send("then");
		check(got.empty(), "then never polls inside the wake");
		q.drain();
		check(got == "then", "then calls back with the payload");
	}

	// A wake that lands while the future polls, before it returns pending, is kept: the
	// future polls again rather than waiting for a wake that already happened.
	{
		std::uint32_t got = 0;
		api::task task = api::yielded(7).then(q.executor(), [&](std::uint32_t value) { got = value; });
		q.drain();
		check(got == 7, "a wake during the poll polls again");
	}

	// A future whose error is an object: pending, then the handle its poll wrote, whose kind
	// reads where it was caught and which Rust then takes back by value.
	{
		api::waker waker([]() {});
		api::found_later_future found = api::found_later(4);
		check(!found.poll(waker), "a fallible future pends");
		auto ok = found.poll(waker);
		while (!ok) {
			ok = found.poll(waker);
		}
		check(*ok && ok->value() == 8, "a fallible future returns Ok");
		api::found_later_future missing = api::found_later(0);
		check(!missing.poll(waker), "a future failing with an object pends");
		auto failed = missing.poll(waker);
		while (!failed) {
			failed = missing.poll(waker);
		}
		check(!*failed, "a future fails with an object");
		api::IoError error = std::move(failed->error());
		check(error.kind() == api::attempt_io(0, "", false).error().kind() && error.kind().debug().str() == "NotFound",
			"a future's object error reads its kind");
		check(api::failure_kind(std::move(error)).str() == "NotFound", "a future's object error goes back to Rust");
	}

	// A value that is not Send stays on the thread that made it, whose executor polls its
	// futures; destroyed on another thread, it drops on its own, posted to the executor of
	// its thread's latest task, or else at its next call.
	{
		api::Local local = api::Local::new_();
		api::Local shared = local.share();
		local.bump();
		check(shared.bump() == 2, "a shared local counts together");
		std::uint32_t got = 0;
		api::task later = local.later().then(q.executor(), [&](std::uint32_t value) { got = value; });
		q.drain();
		check(got == 3, "a local's future runs on its thread");
		api::task doubled = api::local_later(5).then(q.executor(), [&](std::uint32_t value) { got = value; });
		q.drain();
		check(got == 10, "a future that is not Send runs on its thread");
		std::uint32_t before = api::locals_dropped();
		std::thread([&]() { api::Local gone = std::move(local); }).join();
		check(api::locals_dropped() == before, "a local destroyed elsewhere waits for its thread");
		q.drain();
		check(api::locals_dropped() == before + 1, "a local destroyed elsewhere drops on its idle executor");

		// An executor running the drain on another thread leaves it to the next call.
		queue away;
		auto kept = std::make_shared<int>(0);
		api::task there = api::yielded(7).then(away.executor(), [&got, kept](std::uint32_t value) { got = value; });
		api::Local other = shared.share();
		std::thread([&]() { api::Local gone = std::move(other); }).join();
		std::thread([&]() { away.drain(); }).join();
		check(got == 7 && api::locals_dropped() == before + 1, "a drain on another thread drops nothing of this one");
		check(shared.bump() == 4 && api::locals_dropped() == before + 2, "a local destroyed elsewhere drops on its thread");

		// Once the latest task is gone, its executor is never called again.
		there = api::task();
		check(kept.use_count() == 1, "a gone task's callback is freed, though its thread's wake outlives it");
		api::Local last = shared.share();
		std::thread([&]() { api::Local gone = std::move(last); }).join();
		check(away.jobs.empty(), "a drain is never posted to a gone task's executor");
		check(shared.bump() == 5 && api::locals_dropped() == before + 3, "a local destroyed elsewhere drops at its next call");

		// A drop queued before its thread's first task drains through that task's executor.
		std::thread([]() {
			queue mine;
			api::Local early = api::Local::new_();
			std::uint32_t was = api::locals_dropped();
			std::thread([&]() { api::Local gone = std::move(early); }).join();
			api::task first = api::yielded(1).then(mine.executor(), [](std::uint32_t) {});
			mine.drain();
			check(api::locals_dropped() == was + 1, "a drop queued before its thread's first task drains through it");
		}).join();
	}

	// Cancelled between its wake and its poll, a receive loses nothing: the payload stays
	// for the next.
	{
		bool called = false;
		{
			api::task task = channel.recv().then(q.executor(), [&](api::buf) { called = true; });
			q.drain();
			channel.send("kept");
		}
		q.drain();
		check(!called, "a cancelled task never calls back");
		auto next = channel.recv();
		auto payload = next.poll(api::waker([]() {}));
		check(payload && payload->str() == "kept", "a cancelled receive loses nothing");
	}

	// Cancelled from its own callback, it finishes.
	{
		api::task task;
		bool called = false;
		channel.send("self");
		task = channel.recv().then(q.executor(), [&](api::buf) {
			called = true;
			task = api::task();
		});
		q.drain();
		check(called, "a task cancelled in its callback finishes");
	}

	// Destroyed while a wake is posting it, a task returns only once that post is done, so
	// its executor can go with it. This executor blocks inside the wake's post until released:
	// a destroy that returns before then has left the executor in use. Seeing that the
	// destroy waits needs a bound, so it is given 100 ms, more than a destroy that does not
	// wait ever takes.
	{
		std::mutex mutex;
		std::condition_variable cv;
		std::deque<std::function<void()>> jobs;
		int posts = 0;
		bool entered = false;
		bool released = false;
		bool destroyed = false;
		auto exec = [&](std::function<void()> job) {
			std::unique_lock<std::mutex> lock(mutex);
			jobs.push_back(std::move(job));
			// The first post is the task's own first poll; the second, the send's wake.
			if (++posts == 2) {
				entered = true;
				cv.notify_all();
				cv.wait(lock, [&]() { return released; });
			}
		};
		api::task task = channel.recv().then(exec, [](api::buf) {});
		std::function<void()> first;
		{
			std::lock_guard<std::mutex> lock(mutex);
			first = std::move(jobs.front());
			jobs.pop_front();
		}
		first();
		std::thread sender([&]() { channel.send("raced"); });
		{
			std::unique_lock<std::mutex> lock(mutex);
			cv.wait(lock, [&]() { return entered; });
		}
		std::thread destroyer([&]() {
			task = api::task();
			std::lock_guard<std::mutex> lock(mutex);
			destroyed = true;
			cv.notify_all();
		});
		bool early = false;
		{
			std::unique_lock<std::mutex> lock(mutex);
			early = cv.wait_for(lock, std::chrono::milliseconds(100), [&]() { return destroyed; });
			released = true;
		}
		cv.notify_all();
		sender.join();
		destroyer.join();
		check(!early, "destroying a task waits for a post under way");
		jobs.clear();
		check(channel.recv().get().str() == "raced", "a task destroyed mid-post loses nothing");
	}

	// Awaited in a coroutine, resumed on the executor.
	{
		struct detached {
			struct promise_type {
				detached get_return_object() {
					return {std::coroutine_handle<promise_type>::from_promise(*this)};
				}
				std::suspend_never initial_suspend() noexcept {
					return {};
				}
				std::suspend_always final_suspend() noexcept {
					return {};
				}
				void return_void() {}
				void unhandled_exception() {
					std::abort();
				}
			};
			std::coroutine_handle<promise_type> handle;
		};
		struct received { std::string text; std::uint32_t number = 0; };
		received got;
		auto read = [&q](api::Channel &ch, received &output) -> detached {
			api::buf payload = co_await ch.recv().via(q.executor());
			output.text = payload.str();
			std::uint32_t value = co_await api::yielded(3).via(q.executor());
			output.number = value;
		};
		detached coroutine = read(channel, got);
		channel.send("awaited");
		q.drain();
		check(coroutine.handle.done() && got.text == "awaited" && got.number == 3, "co_await resumes with each output");
		coroutine.handle.destroy();

		// Destroyed while suspended, the coroutine cancels its receive, which loses nothing.
		received discarded;
		detached cancelled = read(channel, discarded);
		q.drain();
		channel.send("again");
		cancelled.handle.destroy();
		q.drain();
		check(discarded.text.empty() && discarded.number == 0, "a destroyed coroutine never resumes");
		auto payload = channel.recv().get();
		check(payload.str() == "again", "a destroyed coroutine's receive loses nothing");
	}
	std::printf("futures ok\n");
	return 0;
}

// Who owns each handle and bytes, beyond the transcript, each checked by an assertion.
// A payload Rust returned goes back to Rust in place: moved in, shared by a copy kept
// meanwhile, and written back through `&mut`. Its bytes stay where Rust put them, and
// drop once, with their last owner.
void forwarding() {
	std::uint32_t before = api::dropped();
	api::Channel channel = api::Channel::new_();
	api::buf payload = api::token_bytes(3, 64);
	const std::uint8_t *at = payload.data();
	channel.send(std::move(payload));
	payload = channel.recv().get();
	check(payload.data() == at && payload.size() == 64, "a payload moved into Rust stays in place");
	api::buf kept = payload;
	check(kept.data() == at, "a copy of Rust's bytes shares them");
	channel.send(kept);
	check(channel.recv().get().data() != at, "bytes lent to a call are copied");
	channel.send(std::move(kept));
	api::buf shared = channel.recv().get();
	check(shared.data() == at && payload.data() == at, "a copy moved into Rust stays in place");
	api::Packet packet = api::next_packet(api::Packet{1, std::move(shared)});
	check(packet.payload.size() == 64 && api::dropped() == before, "a record carries the payload on");
	payload = api::buf();
	packet = api::Packet{};
	check(api::dropped() == before + 1, "the payload drops once, with its last owner");
	api::buf digits = api::token_bytes('0', 2);
	api::put_number(7, digits);
	check(digits.str() == "007," && api::dropped() == before + 2, "Rust takes its bytes passed for &mut");
}

int lifetimes() {
	// Copies of a type whose clone no call tells apart share one handle: a write through
	// one shows in the other, as it does between clones of an `Arc`.
	{
		std::uint32_t before = api::dropped();
		api::Gauge a = api::Gauge::new_(1);
		api::Gauge b = a;
		b.set(2);
		check(a.level() == 2, "copies of a shared type see each other's writes");
		// Moving out of one copy moves out a clone, as Rust moves out of a clone, and
		// leaves the other copy whole.
		check(std::move(b).into_level() == 2, "a shared copy moves out its value");
		check(a.level() == 2 && api::dropped() == before, "moving out of a shared copy leaves the others");
		{
			api::Gauge c = a;
			(void)c;
		}
		check(api::dropped() == before, "a released copy frees nothing while another holds it");
		// The last copy moves out the value itself.
		check(std::move(a).into_level() == 2 && api::dropped() == before + 1, "the last copy moves out the value");
	}

	// A pending future borrows the value as though it held a copy: once the copy that made
	// it goes, moving out of the last copy moves out a clone, as Rust moves out of a clone
	// while a future borrows another.
	{
		std::uint32_t before = api::dropped();
		api::Gauge a = api::Gauge::new_(4);
		// On the heap, where GCC 16 sees no use of an uninitialized `optional`.
		auto made = std::make_unique<api::Gauge>(a);
		api::Gauge_later_future later = made->later();
		api::waker waker([]() {});
		check(!later.poll(waker), "a future pends");
		made.reset();
		check(std::move(a).into_level() == 4 && api::dropped() == before, "the last copy moves out a clone while a future borrows it");
		check(std::move(later).get() == 4 && api::dropped() == before + 1, "a future reads the value it borrows, and frees it once it finishes");
	}

	// Copies of a type whose clone is a value of its own, such as a lock behind a `Box`,
	// keep apart: copying is `clone()`, which crosses into Rust, and a write through one
	// clone never shows in the other.
	{
		api::Latch a = api::Latch::default_();
		api::Latch b = a.clone();
		check(b.set(1) && !a.get(), "a clone's write stays its own");
		check(a.set(2) && a.get() == 2u && b.get() == 1u, "each clone holds its own value");
	}

	// A copy released on one thread while a call runs on another: the call's copy keeps
	// the handle, and the last copy frees it, once, on whichever thread drops it.
	{
		std::uint32_t before = api::dropped();
		std::optional<api::Gauge> mine(api::Gauge::new_(7));
		std::mutex mutex;
		std::condition_variable cv;
		bool started = false;
		bool released = false;
		bool read = true;
		std::thread caller([&, theirs = *mine]() {
			{
				std::lock_guard<std::mutex> lock(mutex);
				started = true;
			}
			cv.notify_all();
			for (;;) {
				bool last;
				{
					std::lock_guard<std::mutex> lock(mutex);
					last = released;
				}
				read = read && theirs.level() == 7;
				if (last) {
					return;
				}
			}
		});
		{
			std::unique_lock<std::mutex> lock(mutex);
			cv.wait(lock, [&]() { return started; });
		}
		mine.reset();
		{
			std::lock_guard<std::mutex> lock(mutex);
			released = true;
		}
		caller.join();
		check(read, "a call races a copy's release unharmed");
		check(api::dropped() == before + 1, "the last copy frees the value once");
	}

	// A copy of a lent object lasts only its call, as the lent object does.
	{
		api::Gauge gauge = api::Gauge::new_(3);
		check(api::watch(gauge, [](const api::Gauge &lent) {
			api::Gauge copy = lent;
			return copy.level();
		}) == 3, "a copy of a lent object reads it during the call");
	}

	// A call taking an `Arc` of a shared type moves a clone of a handle another copy holds
	// into its `Arc`, leaving every copy whole, and shares the `Arc` a handle Rust returned
	// holds, in each of its copies.
	{
		api::Gauge a = api::Gauge::new_(1);
		api::Gauge b = a;
		check(!api::is_shared_gauge(a, 2), "a gauge of its own is no shared one");
		check(a.level() == 2 && b.level() == 2, "a call taking an Arc leaves each shared copy whole");
		api::Gauge shared = api::shared_gauge();
		api::Gauge copy = shared;
		check(api::is_shared_gauge(shared, 3) && api::is_shared_gauge(copy, 4) && shared.level() == 4,
		      "each copy of a returned Arc's handle shares the Arc");
	}

	// A `HashMap` keyed by a `String` is a `std::unordered_map`, whose keys compare and hash
	// by their bytes, as Rust's do.
	{
		std::unordered_map<api::str, std::uint32_t> counts = api::word_counts("a b a");
		check(counts.size() == 2 && counts.at("a") == 2 && counts.at("b") == 1,
		      "a HashMap returns as an unordered_map");
		counts["c"] = 5;
		check(api::count_of(counts, "c") == 5 && api::count_of(counts, "a") == 2, "an unordered_map passes as a HashMap");
	}

	{
		static_assert(!std::is_copy_constructible_v<api::values::Label>);
		static_assert(!std::is_convertible_v<api::Label, rs::ref<api::values::Label>>);
		static_assert(!std::is_invocable_v<decltype(api::first_word), api::str_view>);
		static_assert(!std::is_invocable_v<decltype(api::bytes_view), rs::ref<api::values::vec_u8>>);
		api::values::slice_u8 hay("abc"), needle("b");
		check(api::find(hay.as_ref(), "b") == api::find("abc", needle.as_ref()), "independent view and loan arms");
		check(api::find(hay.as_ref(), needle.as_ref()) == api::find("abc", "b"), "two loans");
		std::vector<std::uint32_t> numbers{2, 3};
		api::values::slice_u32 list(numbers);
		numbers.clear();
		check(api::sum_u32(list.as_ref()) == 5, "a converted slice owns its storage");
		api::values::Label label(api::Label{"one two", {}, {}});
		auto name = api::label_name(label.as_ref());
		auto moved = std::move(label);
		check(api::first_word(api::text_of(name)).clone().str() == "one", "forward a loan after moving its owner");
		check(moved.clone().name.str() == "one two", "explicit record clone");
		api::Point point{1, 2};
		api::values::Point owner(point);
		auto loan = owner.as_mut();
		api::nudge(loan, 2);
		auto next = std::move(loan);
		api::nudge(next, 3);
		loan = std::move(next);
		rs::ref<api::values::Point> shared = loan;
		check(shared.clone().x == 6, "move assignment transfers a mutable loan");
		check(point.x == 1 && owner.clone().x == 6, "mutation stays in the checked value");
	}
	{
		api::values::Score a(api::Score::of(2)), b(api::Score::of(3));
		const auto loan = a.as_mut();
		auto before = loan->absorb(b.as_mut());
		check(std::get<0>(before) == 2 && std::get<1>(before) == 3 && a.clone().count() == 5 && b.clone().count() == 0,
		      "a mutable value proxy and parameter update their own storage");
		auto first = api::Book::new_("one", 1);
		auto second = api::Book::new_("two", 2);
		auto [book, maybe, pages] = api::catalog(first, second, false).value();
		check(book->pages() == pages && maybe && (*maybe)->pages() == 2, "tuple slots keep independent loans");
		check(api::catalog(first, second, true).error()->title().clone().str() == "two", "a checked error loan");
	}
	{
		auto scratch = api::Scratch::new_("ab cd");
		rs::ref_mut<api::values::slice_u8> bytes = scratch.bytes_mut();
		static_assert(!std::is_convertible_v<decltype(scratch.bytes_mut()), rs::ref_mut<api::values::str>>);
		check(api::head(bytes, 2).clone().str() == "ab", "a mutable byte loan lends a shared one");
		rs::ref_mut<api::values::str> text = scratch.text_mut();
		check(api::first_word(text).clone().str() == "ab", "a mutable text loan lends a shared one");
		auto [some_bytes, some_text] = scratch.parts_mut();
		check(rs::ref<api::values::slice_u8>(*some_bytes).clone().str() == "ab cd" &&
		          rs::ref<api::values::str>(*some_text).clone().str() == "ab cd",
		      "mutable byte and text loans of one call live together");
		auto blank = api::Scratch::new_("");
		auto [no_bytes, no_text] = blank.parts_mut();
		check(!no_bytes && !no_text, "an absent mutable loan is nullopt");
	}
	// Returned bytes own Rust's buffer, so they outlive the object they came from; a view
	// or span of them lasts only as long as they do.
	{
		api::buf payload;
		{
			api::Message message = api::Message::new_(std::nullopt, "kept");
			payload = message.payload_get().clone();
		}
		check(payload.str() == "kept", "bytes outlive the object they came from");
		std::uint32_t before = api::dropped();
		{
			api::buf bytes = api::token_bytes(9, 3);
			check(api::dropped() == before && bytes.size() == 3 && bytes.data()[2] == 9, "bytes hold their owner");
			// A view is a contiguous range: a span of it, and a view of a span.
			std::span<const std::uint8_t> span = api::view(bytes);
			check(span.size() == 3 && span[0] == 9, "a view converts to a span");
			check(api::len(span) == 3, "a span converts to a view");
		}
		check(api::dropped() == before + 1, "bytes free their owner");
	}

	// Numbers lent in place, from wherever the caller holds them, with no copy on C++'s side.
	{
		const std::uint32_t array[] = {1, 2, 3};
		std::vector<std::uint32_t> vector(array, array + 3);
		std::array<std::uint32_t, 3> std_array = {1, 2, 3};
		const std::uint32_t *samples = vector.data();
		check(api::sum_u32(array) == 6, "a C array is a slice");
		check(api::sum_u32(vector) == 6 && api::sum_u32(std_array) == 6, "a contiguous range is a slice");
		check(api::sum_u32({samples, 2}) == 3, "a pointer and a count are a slice");
		check(api::sum_u32({}) == 0 && api::sum_u32({nullptr, 0}) == 0, "an empty slice is one");
		const std::int32_t owned[] = {1, 2};
		check(api::sum_lists(owned, std::nullopt, std::vector<std::int32_t>{4}) == 7 &&
		          api::sum_lists({}, api::slice<std::int32_t>(owned), std::nullopt) == 3,
		      "a slice stands in for an owned Vec and in an option");
		std::span<const std::uint32_t> span = vector;
		check(api::sum_u32(span) == 6, "a span is a slice");
		std::span<const std::uint32_t> back = api::slice<std::uint32_t>(vector);
		check(back.size() == 3 && back[2] == 3, "a slice converts to a span");
	}

	forwarding();

	std::printf("lifetimes ok\n");
	return 0;
}

// Each breaks a contract, which must abort with a message naming the function. Those
// `tests/api_strict.cpp` refuses at compile time reach the object through a reference or
// pointer, whose state Clang does not track.
int broken(const char *which) {
#ifdef __linux__
	// Non-dumpable, the expected abort writes no core and never starts the host's crash
	// handler.
	if (prctl(PR_SET_DUMPABLE, 0, 0, 0, 0) != 0) {
		std::perror("prctl");
		return 1;
	}
#endif
	if (std::strcmp(which, "moved") == 0) {
		api::Counter c = api::Counter::new_("c", 0);
		api::Counter &same = c;
		api::Label label = std::move(c).into_label(std::nullopt);
		same.get();
	} else if (std::strcmp(which, "moved from") == 0) {
		api::Counter c = api::Counter::new_("c", 0);
		api::Counter &same = c;
		api::Counter d = std::move(c);
		same.get();
	} else if (std::strcmp(which, "moved mutable proxy") == 0) {
		auto owner = api::Counter::new_("c", 42);
		rs::ref_mut<api::Counter> loan = owner;
		auto next = std::move(loan);
		check(next->get() == 42, "the destination can use the loan");
		loan->rename("stale");
	} else if (std::strcmp(which, "moved mutable argument") == 0) {
		api::values::Point a(api::Point{1, 2}), b(api::Point{3, 4});
		auto loan = a.as_mut();
		auto next = b.as_mut();
		next = std::move(loan);
		api::nudge(next, 1);
		check(a.clone().x == 2 && b.clone().x == 3, "move assignment replaces the destination loan");
		api::nudge(loan, 1);
	} else if (std::strcmp(which, "moved mutable reborrow") == 0) {
		auto owner = api::Counter::new_("c", 42);
		rs::ref_mut<api::Counter> loan = owner;
		auto next = std::move(loan);
		check(next->get() == 42, "the destination can use the loan");
		(void)rs::ref<api::Counter>(loan);
	} else if (std::strcmp(which, "shared moved from") == 0) {
		api::Gauge g = api::Gauge::new_(0);
		api::Gauge &same = g;
		api::Gauge h = std::move(g);
		std::move(same).into_level();
	} else if (std::strcmp(which, "shared moved out") == 0) {
		api::Gauge g = api::Gauge::new_(0);
		api::Gauge &same = g;
		std::move(g).into_level();
		std::move(same).into_level();
	} else if (std::strcmp(which, "lent copied") == 0) {
		static std::optional<api::Gauge> kept;
		auto gauge = api::Gauge::new_(0);
		api::watch(gauge, [](const api::Gauge &lent) {
			kept.emplace(lent);
			return lent.level();
		});
	} else if (std::strcmp(which, "value") == 0) {
		api::Counter c = api::Counter::new_("c", 0);
		c.sub(1).value();
	} else if (std::strcmp(which, "deref") == 0) {
		(void)*api::odd(2);
	} else if (std::strcmp(which, "error") == 0) {
		(void)api::odd(1).error();
	} else if (std::strcmp(which, "finished") == 0) {
		api::Channel channel = api::Channel::new_();
		channel.send("x");
		api::Channel_recv_future recv = channel.recv();
		api::waker waker([]() {});
		recv.poll(waker);
		recv.poll(waker);
	} else if (std::strcmp(which, "payload moved from") == 0) {
		struct ready {
			std::optional<std::uint32_t> poll(const api::waker &) noexcept {
				return 1;
			}
		};
		api::awaited_future<std::uint32_t> f = api::awaited(ready{});
		api::awaited_future<std::uint32_t> &same = f;
		api::awaited_future<std::uint32_t> g = std::move(f);
		api::waker waker([]() {});
		(void)same.poll(waker);
	} else if (std::strcmp(which, "null view") == 0) {
		api::len(api::view(nullptr, 1));
	} else if (std::strcmp(which, "lent ledger") == 0) {
		// A ledger used while a draft holds its exclusive borrow.
		api::Ledger ledger = api::Ledger::new_();
		api::Draft draft = ledger.edit().value();
		ledger.published();
	} else if (std::strcmp(which, "value destroyed") == 0) {
		std::optional<rs::ref<api::values::str>> saved;
		{
			api::values::str words("one two");
			saved.emplace(api::first_word(words.as_ref()));
		}
		(void)saved->clone();
	} else if (std::strcmp(which, "bytes mutated") == 0) {
		auto scratch = api::Scratch::new_("ab");
		auto bytes = scratch.bytes_mut();
		(void)scratch.text_mut();
		(void)rs::ref<api::values::slice_u8>(bytes);
	} else if (std::strcmp(which, "value mutated") == 0) {
		api::values::Point owner(api::Point{1, 2});
		auto parent = owner.as_mut();
		rs::ref<api::values::Point> saved = parent;
		check(saved.clone().x == 1, "shared reborrow of a value");
		api::nudge(parent, 2);
		(void)saved.clone();
	} else if (std::strcmp(which, "owner destroyed") == 0) {
		std::optional<rs::ref<api::Counter>> saved;
		{
			auto owner = api::Counter::new_("c", 42);
			saved.emplace(owner);
			check(saved->clone().get() == 42, "stored borrow reads its live owner");
		}
		(void)saved->clone();
	} else if (std::strcmp(which, "parent mutated") == 0) {
		auto owner = api::Counter::new_("c", 42);
		rs::ref_mut<api::Counter> parent = owner;
		rs::ref<api::Counter> saved = parent;
		check(saved->get() == 42, "a shared reborrow reads its parent through a proxy");
		parent->rename("renamed");
		(void)saved.clone();
	} else if (std::strcmp(which, "outlived") == 0) {
		api::Meters meters = api::Meters::new_();
		auto first = meters.first();
		meters.clear();
		first->count();
	} else if (std::strcmp(which, "lent moved") == 0) {
		api::Registry registry = api::Registry::new_(api::Counter::new_("c", 0));
		registry.edit([](api::borrow<api::Counter> counter) {
			api::Label label = std::move(*counter.operator->()).into_label(std::nullopt);
			return false;
		});
	} else if (std::strcmp(which, "overread") == 0) {
		struct overread {
			api::result<std::size_t, api::str> read(std::uint8_t *, std::size_t len) {
				return api::result<std::size_t, api::str>::ok(len + 1);
			}
			api::result<std::uint64_t, api::str> seek(std::int64_t, std::ios_base::seekdir) {
				return api::result<std::uint64_t, api::str>::ok(0);
			}
		} file;
		(void)api::tail(file, 1);
	} else if (std::strcmp(which, "lent kept") == 0) {
		static std::optional<api::Counter> kept;
		api::Registry registry = api::Registry::new_(api::Counter::new_("c", 0));
		registry.edit([](api::borrow<api::Counter> counter) {
			kept.emplace(std::move(*counter.operator->()));
			return false;
		});
	}
	return 0;
}

// A method of dep-fixture's `Area` at the api fixture's `Point`, which the crate header of
// `Point`'s crate defines, though `Area`'s class declares it.
int rehomed() {
	api::Area area = api::Area::new_({2, 3});
	std::printf("scaled by %llu\n", static_cast<unsigned long long>(area.scaled_Point({-3, 4}) / area.pixels()));
	return 0;
}

// A future C++ implements, ready with its output on its `ready`th poll, which wakes its
// poller at once while it pends and says when it is destroyed, as
// `fixtures/api/examples/payloads.rs`'s `Countdown` does.
template <class T>
struct counted {
	const char *name;
	int ready;
	int polls = 0;
	T output;

	counted(const char *n, int r, T o) : name(n), ready(r), output(std::move(o)) {}
	counted(counted &&other) noexcept
	    : name(std::exchange(other.name, nullptr)), ready(other.ready), polls(other.polls),
	      output(std::move(other.output)) {}
	counted &operator=(counted &&) = delete;
	~counted() {
		if (name) {
			std::printf("drop %s\n", name);
		}
	}

	std::optional<T> poll(const api::waker &w) {
		if (++polls < ready) {
			w.wake();
			return std::nullopt;
		}
		return std::move(output);
	}
};

// As `counted`, of nothing.
struct counted_unit {
	const char *name;
	int ready;
	int polls = 0;

	counted_unit(const char *n, int r) : name(n), ready(r) {}
	counted_unit(counted_unit &&other) noexcept
	    : name(std::exchange(other.name, nullptr)), ready(other.ready), polls(other.polls) {}
	counted_unit &operator=(counted_unit &&) = delete;
	~counted_unit() {
		if (name) {
			std::printf("drop %s\n", name);
		}
	}

	bool poll(const api::waker &w) {
		if (++polls < ready) {
			w.wake();
			return false;
		}
		return true;
	}
};

#if defined(__cpp_exceptions)
// As `counted`, but its last poll throws `message` instead.
struct counted_throw {
	const char *name;
	int ready;
	int polls = 0;

	counted_throw(const char *n, int r) : name(n), ready(r) {}
	counted_throw(counted_throw &&other) noexcept
	    : name(std::exchange(other.name, nullptr)), ready(other.ready), polls(other.polls) {}
	counted_throw &operator=(counted_throw &&) = delete;
	~counted_throw() {
		if (name) {
			std::printf("drop %s\n", name);
		}
	}

	std::optional<std::uint32_t> poll(const api::waker &w) {
		if (++polls < ready) {
			w.wake();
			return std::nullopt;
		}
		throw std::runtime_error("boom");
	}
};
#endif

// Each function taking a future of a concrete output, over futures C++ implements of that
// output, as `fixtures/api/examples/outputs.rs` prints them natively.
int outputs() {
	std::printf("widened %llu\n", static_cast<unsigned long long>(api::widened(counted<std::uint32_t>(nullptr, 2, 21)).get()));
	hook::print("quoted ", api::quoted(counted<api::str>(nullptr, 1, "moved")).get(), "\n");
	api::Label home{"home", api::Point{1, -2}, api::duration{1, 500000000}};
	hook::print("located ", api::located(counted<api::Label>(nullptr, 2, home)).get(), "\n");
	hook::print("located ", api::located(counted<api::Label>(nullptr, 1, api::Label{})).get(), "\n");
	hook::print("adopted ", api::adopted(counted<api::Counter>(nullptr, 2, api::Counter::new_("kept", 41))).get(), "\n");
	using placement = api::result<api::Point, api::Error>;
	hook::print("placed ", api::placed(counted<placement>(nullptr, 2, placement::ok({3, 4}))).get(), "\n");
	hook::print("placed ", api::placed(counted<placement>(nullptr, 1, placement::err(api::Error_Underflow{5}))).get(), "\n");
	using check = api::result<void, api::Error>;
	for (auto [ready, outcome] : {std::pair{2, check::ok()}, std::pair{1, check::err(api::Error_Overflow{})}}) {
		auto verified = api::verified(counted<check>(nullptr, ready, outcome)).get();
		if (verified) {
			std::printf("verified ok %u\n", static_cast<unsigned>(*verified));
		} else {
			hook::print("verified error ", api::Error_to_string(verified.error()), "\n");
		}
	}
	using bytes = std::vector<std::uint8_t>;
	hook::print("framed ", api::framed(counted<bytes>(nullptr, 2, {1, 2, 3})).get(), "\n");
	hook::print("chunked ", api::chunked(counted<bytes>(nullptr, 1, {255, 0})).get(), "\n");
	hook::print("spanned ", api::spanned(counted<api::range_u32>(nullptr, 2, api::range_u32{3, 7})).get(), "\n");
	hook::print("gauged ", api::gauged(counted<api::Needle_f32>(nullptr, 2, api::Needle_f32{3.25f})).get(), "\n");
	std::printf("packet %zu\n", api::call_packet([] { return api::Packet{1, api::buf("ab")}; }));
	using batch = api::result<std::optional<api::PacketBatch>, api::str>;
	auto some = api::call_batch([](std::uint32_t seq) {
		return batch::ok(api::PacketBatch{{seq, api::buf("ab")}, {"a", "bc"}, {1, 2, 3}});
	});
	auto none = api::call_batch([](std::uint32_t) { return batch::ok(std::nullopt); });
	auto failed = api::call_batch([](std::uint32_t) { return batch::err("oops"); });
	std::printf("batch %zu %zu %zu\n", some, none, failed);
	return 0;
}

// What `within` makes of a future C++ implements, run by `then` on a queue: each line as
// `fixtures/api/examples/payloads.rs` prints it natively.
int payloads() {
	queue q;
	auto timeout = [](const api::Error &error) {
		check(std::holds_alternative<api::Error_Overflow>(error), "within fails only by its deadline");
		return "timeout";
	};
	{
		api::task task = api::within(3, counted<std::uint32_t>("value", 2, 7))
		                     .then(q.executor(), [&](api::result<std::uint32_t, api::Error> got) {
			                     if (got) {
				                     std::printf("value ok %u\n", static_cast<unsigned>(*got));
			                     } else {
				                     std::printf("value %s\n", timeout(got.error()));
			                     }
		                     }, [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
	{
		api::task task = api::within(2, counted<std::uint32_t>("late", 1000, 1))
		                     .then(q.executor(), [&](api::result<std::uint32_t, api::Error> got) {
			                     if (got) {
				                     std::printf("late ok %u\n", static_cast<unsigned>(*got));
			                     } else {
				                     std::printf("late %s\n", timeout(got.error()));
			                     }
		                     }, [](std::exception_ptr) { check(false, "a deadline raises nothing"); });
		q.drain();
	}
	{
		api::task task = api::within(1, counted<std::string>("text", 2, "moved"))
		                     .then(q.executor(), [&](api::result<std::string, api::Error> got) {
			                     if (got) {
				                     std::printf("text ok %s\n", got->c_str());
			                     } else {
				                     std::printf("text %s\n", timeout(got.error()));
			                     }
		                     }, [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
	{
		api::task task = api::within(0, counted_unit("unit", 1))
		                     .then(q.executor(), [&](api::result<void, api::Error> got) {
			                     if (got) {
				                     std::printf("unit ok\n");
			                     } else {
				                     std::printf("unit %s\n", timeout(got.error()));
			                     }
		                     }, [](std::exception_ptr) { check(false, "nothing raises nothing"); });
		q.drain();
	}
	// An infallible future whose output is its input's, of a value and of nothing.
	{
		api::task task = api::awaited(counted<std::uint32_t>("awaited", 2, 9))
		                     .then(q.executor(), [](std::uint32_t got) { std::printf("awaited ok %u\n", static_cast<unsigned>(got)); },
		                           [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
	{
		api::task task = api::awaited(counted_unit("awaited unit", 2))
		                     .then(q.executor(), []() { std::printf("awaited unit ok\n"); },
		                           [](std::exception_ptr) { check(false, "nothing raises nothing"); });
		q.drain();
	}
	// A binding's own future as the input, whose output conversion may throw, so it takes
	// the error callback.
	{
		api::task task = api::awaited(api::awaited(counted<std::uint32_t>("nested", 2, 4)))
		                     .then(q.executor(), [](std::uint32_t got) { std::printf("nested ok %u\n", static_cast<unsigned>(got)); },
		                           [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
	// An input whose own future a bound restates.
	{
		api::task task = api::awaited_send(counted<std::uint32_t>("sent", 2, 6))
		                     .then(q.executor(), [](std::uint32_t got) { std::printf("sent ok %u\n", static_cast<unsigned>(got)); },
		                           [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
	// Two inputs of outputs of their own, the first's dropped in Rust.
	{
		api::task task = api::both(counted<std::string>("first", 2, "dropped"), counted<std::uint32_t>("second", 1, 5))
		                     .then(q.executor(), [](std::uint32_t got) { std::printf("both ok %u\n", static_cast<unsigned>(got)); },
		                           [](std::exception_ptr) { check(false, "a value raises nothing"); });
		q.drain();
	}
#if defined(__cpp_exceptions)
	// An input that throws: its exception reaches the error callback, never the value's,
	// whose `result` holds only Rust's own errors.
	{
		api::task task = api::within(3, counted_throw("failed", 2))
		                     .then(q.executor(), [&](api::result<std::uint32_t, api::Error> got) {
			                     if (got) {
				                     std::printf("failed ok %u\n", static_cast<unsigned>(*got));
			                     } else {
				                     std::printf("failed %s\n", timeout(got.error()));
			                     }
		                     }, [](std::exception_ptr error) {
			                     try {
				                     std::rethrow_exception(error);
			                     } catch (const std::runtime_error &e) {
				                     std::printf("failed error %s\n", e.what());
			                     }
		                     });
		q.drain();
	}
	// The same exception rethrows from `get`.
	{
		bool caught = false;
		try {
			(void)api::within(3, counted_throw("got", 1)).get();
		} catch (const std::runtime_error &e) {
			std::printf("got error %s\n", e.what());
			caught = true;
		}
		check(caught, "get rethrows the exception an input raised");
	}
#endif
	return 0;
}

// ThreadSanitizer's runtime defines every replaceable allocation function, so a program built
// under it cannot replace them; that build leaves out `eager`, whose failures the replacement makes.
// GCC names it by a macro, and clang by a feature.
#if defined(__SANITIZE_THREAD__)
#define THREAD_SANITIZER
#elif defined(__has_feature)
#if __has_feature(thread_sanitizer)
#define THREAD_SANITIZER
#endif
#endif
#if defined(__cpp_exceptions) && !defined(THREAD_SANITIZER)
#define FAILS_ALLOCATIONS
#endif

#ifdef FAILS_ALLOCATIONS
// How many allocations from now the one that fails is, none at 0.
std::atomic<int> fail_in{0};

// A call of a function that is not `async`, each of whose allocations fails in turn: each
// failure throws before Rust starts the call, and the call made once none fails starts once.
int eager() {
	for (int n = 1;; n++) {
		std::uint32_t before = api::starts();
		counted<std::uint32_t> input(nullptr, 1, 3);
		fail_in.store(n);
		try {
			auto started = api::started(std::move(input));
			fail_in.store(0);
			check(api::starts() == before + 1, "a call starts once");
			check(std::move(started).get() == 3, "a started call finishes");
			return 0;
		} catch (const std::bad_alloc &) {
			fail_in.store(0);
			check(api::starts() == before, "a failed allocation leaves the call unstarted");
		}
	}
}
#endif

} // namespace

#ifdef FAILS_ALLOCATIONS
void *operator new(std::size_t size) {
	int left = fail_in.load();
	if (left > 0 && fail_in.fetch_sub(1) == 1) {
		throw std::bad_alloc();
	}
	if (void *p = std::malloc(size ? size : 1)) {
		return p;
	}
	throw std::bad_alloc();
}

void operator delete(void *p) noexcept {
	std::free(p);
}

void operator delete(void *p, std::size_t) noexcept {
	std::free(p);
}
#endif

static_assert(std::is_convertible_v<const api::Counter &, rs::ref<api::Counter>>);
static_assert(std::is_convertible_v<api::Counter &, rs::ref_mut<api::Counter>>);
static_assert(!std::is_copy_constructible_v<rs::ref_mut<api::Counter>>);
static_assert(!std::is_copy_assignable_v<rs::ref_mut<api::Counter>>);
static_assert(std::is_nothrow_move_constructible_v<rs::ref_mut<api::Counter>>);
static_assert(std::is_nothrow_move_assignable_v<rs::ref_mut<api::Counter>>);
static_assert(!std::is_convertible_v<api::Counter &&, rs::ref<api::Counter>>);
static_assert(!std::is_convertible_v<api::Counter &&, rs::ref_mut<api::Counter>>);

int main(int argc, char **argv) {
#ifdef _WIN32
	// The transcript's lines end as Rust's do, which text mode would turn into CRLF.
	_setmode(_fileno(stdout), _O_BINARY);
#endif
	if (argc > 1 && std::strcmp(argv[1], "futures") == 0) {
		return futures();
	}
	if (argc > 1 && std::strcmp(argv[1], "payloads") == 0) {
		return payloads();
	}
	if (argc > 1 && std::strcmp(argv[1], "outputs") == 0) {
		return outputs();
	}
#ifdef FAILS_ALLOCATIONS
	if (argc > 1 && std::strcmp(argv[1], "eager") == 0) {
		return eager();
	}
#endif
	if (argc > 1 && std::strcmp(argv[1], "lifetimes") == 0) {
		return lifetimes();
	}
	if (argc > 1 && std::strcmp(argv[1], "rehomed") == 0) {
		return rehomed();
	}
	if (argc > 1 && std::strcmp(argv[1], "checks") == 0) {
		return checks();
	}
	if (argc > 1) {
		return broken(argv[1]);
	}
	transcript::script();
	return 0;
}
