// api.hpp
#ifndef API_HPP_CRATE7
#define API_HPP_CRATE7
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
#include "core.hpp"
#include "dep.hpp"
#include "serdejson.hpp"
#include "std.hpp"
#include "tls.hpp"
#include "tracingcore.hpp"
#include "url.hpp"
namespace api {
	enum class Shape {
		circle = 1,
		square = 4,
	};
	enum class Status_2 {
		moved = 0,
		kept = 1,
	};
	enum class Family {
		native = 0,
		wasm = 1,
	};
	enum class VecClashTone {
		error = 0,
	};
	enum class Tier {
		low = 0,
		high = 1,
		compare_to = 2,
		partial_compare_to = 3,
	};
	enum class TagAlias {
		first = 7,
		second = 1,
	};
	enum class clash_Level {
		default_ = 0,
		debug = 1,
	};
	enum class clash_Op {
		delete_ = 0,
		delete_2 = 1,
	};
	inline constexpr ::std::uint64_t LIMIT = API_LIMIT;
	inline constexpr ::std::int64_t FAR = API_FAR;
	#if UINTPTR_MAX == 0xFFFFFFFFu
	inline constexpr ::std::uint32_t WASM_PAGE = API_WASM_PAGE;
	#endif
	inline constexpr ::std::int32_t EOF_ = API_EOF;
	inline constexpr ::std::uint64_t URL = API_URL;
	[[deprecated("pass a step to `Dial::turn`, whose `}` or `{` alone stays in the note")]] inline constexpr ::std::uint64_t STEP = API_STEP;
	#if UINTPTR_MAX == 0xFFFFFFFFFFFFFFFFu
	inline constexpr ::std::size_t WORD = API_WORD;
	#endif
	class RUST2_FFI_CONSUMABLE Board {
		RUST2_FFI_UNCONSUMED Board(Board &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Board &operator=(Board &&other) noexcept = default;
		static ::api::Board new_(::api::taken<::std::tuple<::api::str_view, ::api::Counter>> counters);
		RUST2_FFI_CONSUMES ::std::vector<::std::tuple<::api::str, ::api::Counter>> into_counters() &&;
		RUST2_FFI_CALLABLE ::std::vector<::std::tuple<::api::str, ::api::Counter>> ranked() const;
		RUST2_FFI_CALLABLE ::api::Counter best() const;
	};
	class RUST2_FFI_CONSUMABLE Tab {
		RUST2_FFI_UNCONSUMED Tab(Tab &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Tab &operator=(Tab &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::Ledger ledger_get() const;
		RUST2_FFI_CALLABLE ::api::str label_get() const;
	};
	class RUST2_FFI_CONSUMABLE Receipt {
		RUST2_FFI_UNCONSUMED Receipt(Receipt &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Receipt &operator=(Receipt &&other) noexcept = default;
		RUST2_FFI_CALLABLE Receipt clone() const;
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
	};
	class RUST2_FFI_CONSUMABLE Draft {
		RUST2_FFI_UNCONSUMED Draft(Draft &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Draft &operator=(Draft &&other) noexcept = default;
		RUST2_FFI_CALLABLE bool edited() const;
		RUST2_FFI_CALLABLE ::api::str describe() const;
		RUST2_FFI_CONSUMES ::std::uint32_t commit() &&;
		RUST2_FFI_CALLABLE ::api::str title_get() const;
		RUST2_FFI_CALLABLE void title_set(::api::str_input value);
		RUST2_FFI_CALLABLE ::std::uint32_t lines() const;
		RUST2_FFI_CALLABLE void write(::rs::argument<::api::values::str, ::rs::str_view> line);
	};
	class RUST2_FFI_CONSUMABLE Filed_Receipt {
		RUST2_FFI_UNCONSUMED Filed_Receipt(Filed_Receipt &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Filed_Receipt &operator=(Filed_Receipt &&other) noexcept = default;
		RUST2_FFI_CALLABLE Filed_Receipt clone() const;
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
	};
	class RUST2_FFI_CONSUMABLE Pad_u16 {
		RUST2_FFI_UNCONSUMED Pad_u16(Pad_u16 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Pad_u16 &operator=(Pad_u16 &&other) noexcept = default;
		static ::api::Pad_u16 wide();
		RUST2_FFI_CALLABLE ::std::uint16_t tag() const;
		RUST2_FFI_CALLABLE ::std::uint16_t title() const;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::string> title_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::uint32_t lines() const;
		RUST2_FFI_CALLABLE ::api::str describe() const;
	};
	class RUST2_FFI_CONSUMABLE Pad_u8 {
		RUST2_FFI_UNCONSUMED Pad_u8(Pad_u8 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Pad_u8 &operator=(Pad_u8 &&other) noexcept = default;
		static ::api::Pad_u8 small();
		RUST2_FFI_CALLABLE ::api::str describe() const;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::string> title_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::uint32_t lines() const;
	};
	class RUST2_FFI_CONSUMABLE Layered {
		RUST2_FFI_UNCONSUMED Layered(Layered &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Layered &operator=(Layered &&other) noexcept = default;
		static ::api::Layered new_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::string> title_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::uint32_t lines() const;
	};
	class RUST2_FFI_CONSUMABLE Marker {
		RUST2_FFI_UNCONSUMED Marker(Marker &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Marker &operator=(Marker &&other) noexcept = default;
		static ::api::Marker new_(::rs::argument<::api::values::str, ::rs::str_view> label, ::std::int32_t x, ::std::int32_t y);
		RUST2_FFI_CALLABLE ::api::str label() const;
		RUST2_FFI_CALLABLE ::std::int32_t x() const;
		static ::std::int32_t y();
		RUST2_FFI_CALLABLE ::std::int32_t x_get() const;
		RUST2_FFI_CALLABLE void x_set(::std::int32_t value);
		RUST2_FFI_CALLABLE ::std::int32_t y_get() const;
		RUST2_FFI_CALLABLE void y_set(::std::int32_t value);
		RUST2_FFI_CALLABLE ::api::Point offset(::std::int32_t dx, ::std::int32_t dy) const;
	};
	class RUST2_FFI_CONSUMABLE Batch {
		RUST2_FFI_UNCONSUMED Batch(Batch &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Batch &operator=(Batch &&other) noexcept = default;
		static ::api::Batch new_();
		RUST2_FFI_CALLABLE bool push(::std::uint32_t v);
		RUST2_FFI_CALLABLE ::std::size_t capacity() const;
	};
	class RUST2_FFI_CONSUMABLE Batch_2 {
		RUST2_FFI_UNCONSUMED Batch_2(Batch_2 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Batch_2 &operator=(Batch_2 &&other) noexcept = default;
		static ::api::Batch_2 new_();
		RUST2_FFI_CALLABLE bool push(::std::uint32_t v);
		RUST2_FFI_CALLABLE ::std::size_t capacity() const;
	};
	class RUST2_FFI_CONSUMABLE Waiter {
		RUST2_FFI_UNCONSUMED Waiter(Waiter &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Waiter &operator=(Waiter &&other) noexcept = default;
		static ::api::Waiter new_(const ::api::waker &waker_);
		RUST2_FFI_CALLABLE ::api::waker waker() const;
		RUST2_FFI_CALLABLE ::api::waker context() const;
		template <class F0> static ::api::Waiter_poll_future_future poll_future(F0 future_);
	};
	class RUST2_FFI_CONSUMABLE Feed {
		RUST2_FFI_UNCONSUMED Feed(Feed &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Feed &operator=(Feed &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::Feed_next_future next();
	};
	class RUST2_FFI_CONSUMABLE Countdown {
		RUST2_FFI_UNCONSUMED Countdown(Countdown &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Countdown &operator=(Countdown &&other) noexcept = default;
		static ::api::Countdown new_(::std::uint32_t from);
		static ::api::Countdown told(::std::uint32_t from, ::std::unique_ptr<::api::Log> log);
		RUST2_FFI_CALLABLE ::api::Countdown_next_future next();
	};
	class RUST2_FFI_CONSUMABLE Retired {
		RUST2_FFI_UNCONSUMED Retired(Retired &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Retired &operator=(Retired &&other) noexcept = default;
		static ::api::Retired new_(::std::uint32_t from);
		[[deprecated("count with `Countdown`")]] RUST2_FFI_CALLABLE ::api::Retired_next_future next();
	};
	class RUST2_FFI_CONSUMABLE Folio {
		RUST2_FFI_UNCONSUMED Folio(Folio &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Folio &operator=(Folio &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::uint16_t page_get() const;
		RUST2_FFI_CALLABLE void page_set(::std::uint16_t value);
		RUST2_FFI_CALLABLE ::api::str title_get() const;
		RUST2_FFI_CALLABLE void title_set(::api::str_input value);
		RUST2_FFI_CALLABLE ::std::optional<::api::str> note_get() const;
		RUST2_FFI_CALLABLE void note_set(::std::optional<::api::str_input> value);
		RUST2_FFI_CALLABLE ::rs::ref<::api::Hasp> hasp_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void hasp_set(::api::Hasp value);
		RUST2_FFI_CALLABLE ::rs::ref<::api::Hasp> dock_get() const;
		static ::api::Folio new_(::std::uint16_t page, ::rs::argument<::api::values::str, ::rs::str_view> title);
		RUST2_FFI_CALLABLE ::std::uint8_t seed() const;
	};
	class RUST2_FFI_CONSUMABLE Moor {
		RUST2_FFI_UNCONSUMED Moor(Moor &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Moor &operator=(Moor &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Hasp> hasp_get() const RUST2_FFI_LIFETIMEBOUND;
		static ::api::Moor new_(bool set);
		RUST2_FFI_CALLABLE void reset();
	};
	class RUST2_FFI_CONSUMABLE Logger {
		RUST2_FFI_UNCONSUMED Logger(Logger &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Logger &operator=(Logger &&other) noexcept = default;
		static ::api::Logger new_(::std::unique_ptr<::api::Log> sink);
		RUST2_FFI_CALLABLE bool write(::rs::argument<::api::values::str, ::rs::str_view> line) const;
		RUST2_FFI_CALLABLE bool write_from_thread(::rs::argument<::api::values::str, ::rs::str_view> line) const;
	};
	class RUST2_FFI_CONSUMABLE Journal {
		RUST2_FFI_UNCONSUMED Journal(Journal &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Journal &operator=(Journal &&other) noexcept = default;
		static ::api::Journal new_(::std::unique_ptr<::api::Log> sink);
		RUST2_FFI_CALLABLE void redirect(::std::unique_ptr<::api::Log> sink);
		RUST2_FFI_CALLABLE bool write(::rs::argument<::api::values::str, ::rs::str_view> line) const;
	};
	class RUST2_FFI_CONSUMABLE Epilogue {
		RUST2_FFI_UNCONSUMED Epilogue(Epilogue &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Epilogue &operator=(Epilogue &&other) noexcept = default;
		static ::api::Epilogue new_(::std::unique_ptr<::api::Log> sink, ::std::uint32_t id);
		RUST2_FFI_CALLABLE void redirect(::std::unique_ptr<::api::Log> sink);
	};
	class RUST2_FFI_CONSUMABLE Wrapped {
		RUST2_FFI_UNCONSUMED Wrapped(Wrapped &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Wrapped &operator=(Wrapped &&other) noexcept = default;
		static ::api::Wrapped new_(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t n_get() const;
		RUST2_FFI_CALLABLE void n_set(::std::uint64_t value);
		RUST2_FFI_CALLABLE bool on_get() const;
		RUST2_FFI_CALLABLE void on_set(bool value);
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
		RUST2_FFI_CALLABLE void recount(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t steps() const;
		RUST2_FFI_CALLABLE ::std::uint32_t locals() const;
		RUST2_FFI_CALLABLE ::std::uint32_t visit() const;
		RUST2_FFI_CALLABLE ::api::Plain again() const;
		RUST2_FFI_CALLABLE ::std::optional<::api::Plain> again_if_on() const;
		RUST2_FFI_CALLABLE ::api::PlainFields fields() const;
		RUST2_FFI_CALLABLE ::api::PlainState state() const;
		RUST2_FFI_CALLABLE ::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	class RUST2_FFI_CONSUMABLE Relabeled {
		RUST2_FFI_UNCONSUMED Relabeled(Relabeled &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Relabeled &operator=(Relabeled &&other) noexcept = default;
		static ::api::Relabeled new_(::api::str_input label);
		RUST2_FFI_CALLABLE ::rs::ref<::api::Labeled> labeled() const RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Buffer {
		RUST2_FFI_UNCONSUMED Buffer(Buffer &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Buffer &operator=(Buffer &&other) noexcept = default;
		static ::api::Buffer new_(::std::uint32_t len);
		RUST2_FFI_CALLABLE void blank();
		RUST2_FFI_CALLABLE bool zeroed() const;
	};
	class RUST2_FFI_CONSUMABLE LocalWaiter {
		RUST2_FFI_UNCONSUMED LocalWaiter(LocalWaiter &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		LocalWaiter &operator=(LocalWaiter &&other) noexcept = default;
		static ::api::LocalWaiter new_(const ::api::waker &waker_);
		static ::api::LocalWaiter_poll_ready_future poll_ready(::std::uint32_t n);
	};
	class RUST2_FFI_CONSUMABLE Retry {
		RUST2_FFI_UNCONSUMED Retry(Retry &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Retry &operator=(Retry &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::optional<::std::uint32_t> limit_get() const;
		RUST2_FFI_CALLABLE void limit_set(const ::std::optional<::std::uint32_t> &value);
		RUST2_FFI_CALLABLE ::std::optional<::std::uint32_t> delay_get() const;
		RUST2_FFI_CALLABLE void delay_set(const ::std::optional<::std::uint32_t> &value);
		static ::api::Retry new_(const ::std::optional<::std::uint32_t> &limit);
		RUST2_FFI_CALLABLE ::std::uint32_t limit() const;
		RUST2_FFI_CALLABLE ::std::uint32_t delay() const;
		RUST2_FFI_CALLABLE void set_limit(::std::uint32_t limit);
	};
	class RUST2_FFI_CONSUMABLE Digest {
		RUST2_FFI_UNCONSUMED Digest(Digest &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Digest &operator=(Digest &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::array<::std::uint8_t, 4> sum_get() const;
		RUST2_FFI_CALLABLE void sum_set(const ::std::array<::std::uint8_t, 4> &value);
		static ::api::Digest new_();
		RUST2_FFI_CALLABLE ::std::array<::std::uint8_t, 4> flipped(const ::std::array<::std::uint8_t, 4> &mask) const;
	};
	class RUST2_FFI_CONSUMABLE Cursor {
		RUST2_FFI_UNCONSUMED Cursor(Cursor &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Cursor &operator=(Cursor &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::uint64_t at() const;
	};
	class RUST2_FFI_CONSUMABLE Outer_Inner_u8 {
		RUST2_FFI_UNCONSUMED Outer_Inner_u8(Outer_Inner_u8 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Outer_Inner_u8 &operator=(Outer_Inner_u8 &&other) noexcept = default;
		static ::api::Outer_Inner_u8 new_(::std::uint8_t value);
		RUST2_FFI_CALLABLE ::std::uint8_t get() const;
	};
	class RUST2_FFI_CONSUMABLE Slot_u32 {
		RUST2_FFI_UNCONSUMED Slot_u32(Slot_u32 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Slot_u32 &operator=(Slot_u32 &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::uint32_t value_get() const;
		RUST2_FFI_CALLABLE void value_set(::std::uint32_t value);
		static ::api::Slot_u32 new_(::std::uint32_t value);
	};
	class RUST2_FFI_CONSUMABLE Slot_u8 {
		RUST2_FFI_UNCONSUMED Slot_u8(Slot_u8 &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Slot_u8 &operator=(Slot_u8 &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::uint8_t value_get() const;
		RUST2_FFI_CALLABLE void value_set(::std::uint8_t value);
		static ::api::Slot_u8 new_(::std::uint8_t value);
		RUST2_FFI_CALLABLE ::std::uint16_t value() const;
	};
	class RUST2_FFI_CONSUMABLE Resolving {
		RUST2_FFI_UNCONSUMED Resolving(Resolving &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Resolving &operator=(Resolving &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::tls_Resolver _0_get() const;
		RUST2_FFI_CALLABLE void _0_set(::api::tls_Resolver value);
		static ::api::Resolving new_(::rs::argument<::api::values::str, ::rs::str_view> name);
	};
	class RUST2_FFI_CONSUMABLE Codecs {
		RUST2_FFI_UNCONSUMED Codecs(Codecs &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Codecs &operator=(Codecs &&other) noexcept = default;
		static Codecs default_();
		RUST2_FFI_CALLABLE ::std::vector<::api::tls_Codec> list_get() const;
		RUST2_FFI_CALLABLE void list_set(::std::vector<::api::tls_Codec> value);
		static ::api::Codecs new_();
		RUST2_FFI_CALLABLE ::std::uint32_t ids();
	};
	class RUST2_FFI_CONSUMABLE Der {
		RUST2_FFI_UNCONSUMED Der(Der &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Der &operator=(Der &&other) noexcept = default;
		static ::api::Der from_slice(const ::rs::static_bytes &bytes);
		RUST2_FFI_CALLABLE bool shares(::rs::ref<::api::Der> other) const;
		RUST2_FFI_CALLABLE ::api::buf bytes() const;
	};
	class RUST2_FFI_CONSUMABLE Verbosity {
		RUST2_FFI_UNCONSUMED Verbosity(Verbosity &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Verbosity &operator=(Verbosity &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::Level level_get() const;
		RUST2_FFI_CALLABLE void level_set(::api::Level value);
		static ::api::Verbosity new_(::api::Level level);
		RUST2_FFI_CALLABLE ::std::optional<::api::Level> filter() const;
	};
	class RUST2_FFI_CONSUMABLE Site {
		RUST2_FFI_UNCONSUMED Site(Site &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Site &operator=(Site &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Url> home_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void home_set(::api::Url value);
		static ::api::Site new_(::api::Url home);
	};
	class RUST2_FFI_CONSUMABLE Trail {
		RUST2_FFI_UNCONSUMED Trail(Trail &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Trail &operator=(Trail &&other) noexcept = default;
		static ::api::Trail new_(::rs::argument<::api::values::slice_Point, const ::std::vector<::api::Point> &> points, ::rs::argument<::api::values::slice_string, ::api::items<::api::str_view>> names);
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::slice_Point> points() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::slice_Label> labels() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::vector<::api::Point> iter() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::str> names() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::Point> beyond(::std::int32_t x) const;
		RUST2_FFI_CALLABLE ::api::buf bytes() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::Label> drain();
	};
	class RUST2_FFI_CONSUMABLE Worker {
		RUST2_FFI_UNCONSUMED Worker(Worker &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Worker &operator=(Worker &&other) noexcept = default;
		static ::api::Worker new_(::std::uint32_t id);
		RUST2_FFI_CALLABLE ::std::uint32_t id() const;
	};
	class RUST2_FFI_CONSUMABLE Handle {
		RUST2_FFI_UNCONSUMED Handle(Handle &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Handle &operator=(Handle &&other) noexcept = default;
		static ::api::Handle new_(::std::uint32_t count);
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
		static ::api::Handle_later_future later(::std::uint32_t count);
	};
	class RUST2_FFI_CONSUMABLE Holder {
		RUST2_FFI_UNCONSUMED Holder(Holder &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Holder &operator=(Holder &&other) noexcept = default;
		static ::api::Holder new_(::std::uint64_t level);
		[[deprecated("use `Dial`, whose 'level' is \"the same\" at $0\nand past it")]] RUST2_FFI_CALLABLE ::std::uint64_t level_get() const;
		[[deprecated("use `Dial`, whose 'level' is \"the same\" at $0\nand past it")]] RUST2_FFI_CALLABLE ::std::uint64_t doubled() const;
	};
	class RUST2_FFI_CONSUMABLE Tag {
		RUST2_FFI_UNCONSUMED Tag(Tag &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Tag &operator=(Tag &&other) noexcept = default;
		static Tag default_();
		static ::api::Tag new_();
		template <class F0> RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> tagged(const ::rs::ref_mut<::api::values::u32> &n, F0 &&f) RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Shelf {
		RUST2_FFI_UNCONSUMED Shelf(Shelf &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Shelf &operator=(Shelf &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> genre_get() const;
		static ::api::Shelf new_(::rs::argument<::api::values::str, ::rs::str_view> label);
		RUST2_FFI_CALLABLE void add(::api::Book book);
		RUST2_FFI_CALLABLE ::rs::ref<::api::Book> book(::std::uint32_t at) const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref_mut<::api::Book> book_mut(::std::uint32_t at) RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> label() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref<::api::Book>> find(::rs::argument<::api::values::str, ::rs::str_view> title) const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref<::api::values::str>> first_title() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> tuck(::api::Leaf first, ::api::Leaf second) const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Book> titled(::rs::ref<::api::values::str> title) const RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Scratch {
		RUST2_FFI_UNCONSUMED Scratch(Scratch &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Scratch &operator=(Scratch &&other) noexcept = default;
		static ::api::Scratch new_(::rs::argument<::api::values::str, ::rs::str_view> text);
		RUST2_FFI_CALLABLE ::rs::ref_mut<::api::values::slice_u8> bytes_mut() RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref_mut<::api::values::str> text_mut() RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::tuple<::std::optional<::rs::ref_mut<::api::values::slice_u8>>, ::std::optional<::rs::ref_mut<::api::values::str>>> parts_mut() RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref_mut<::api::values::slice_u8> bytes_past(::rs::ref<::api::values::str> mark) RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref_mut<::api::values::str>> text_past(::rs::ref<::api::values::str> mark) RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Leaf {
		RUST2_FFI_UNCONSUMED Leaf(Leaf &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Leaf &operator=(Leaf &&other) noexcept = default;
		static ::api::Leaf new_(::rs::argument<::api::values::str, ::rs::str_view> name);
	};
	class RUST2_FFI_CONSUMABLE Satchel {
		RUST2_FFI_UNCONSUMED Satchel(Satchel &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Satchel &operator=(Satchel &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::Book book_get() const;
		RUST2_FFI_CALLABLE void book_set(::api::Book value);
		static ::api::Satchel new_(::api::Book book);
		RUST2_FFI_CALLABLE ::std::uint8_t seed() const;
	};
	class RUST2_FFI_CONSUMABLE KeyIndex {
		RUST2_FFI_UNCONSUMED KeyIndex(KeyIndex &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		KeyIndex &operator=(KeyIndex &&other) noexcept = default;
		static ::api::KeyIndex new_(::std::vector<::api::Key> keys);
		RUST2_FFI_CALLABLE bool contains(::rs::ref<::api::Key> key) const;
	};
	class RUST2_FFI_CONSUMABLE Lexicon {
		RUST2_FFI_UNCONSUMED Lexicon(Lexicon &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Lexicon &operator=(Lexicon &&other) noexcept = default;
		static Lexicon default_();
		static ::api::Lexicon new_();
		RUST2_FFI_CALLABLE ::std::vector<::api::str> words() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::str> cows() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::str> lent() const;
		RUST2_FFI_CALLABLE ::std::optional<::api::result<::api::str, ::api::str>> either(::std::uint32_t n) const;
		RUST2_FFI_CALLABLE ::std::optional<::api::str> last() const;
		RUST2_FFI_CALLABLE ::api::str boxed() const;
		RUST2_FFI_CALLABLE ::std::vector<::api::buf> bytes() const;
		RUST2_FFI_CALLABLE ::std::vector<::std::tuple<::api::str, ::api::str>> pairs() const;
	};
	class RUST2_FFI_CONSUMABLE Counter {
		RUST2_FFI_UNCONSUMED Counter(Counter &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Counter &operator=(Counter &&other) noexcept = default;
		RUST2_FFI_CALLABLE Counter clone() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static Counter default_();
		static ::api::Counter new_(::rs::argument<::api::values::str, ::rs::str_view> name, ::std::uint64_t start);
		RUST2_FFI_CALLABLE ::std::uint64_t get() const;
		RUST2_FFI_CALLABLE ::std::uint64_t offset(::std::uint64_t handle, ::std::uint64_t h) const;
		RUST2_FFI_CONSUMES ::std::uint64_t into_sum(::std::uint64_t close) &&;
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> name() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::api::result<::std::uint64_t, ::api::Error> add(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::api::result<::std::uint64_t, ::api::Error> sub(::std::uint64_t n);
		RUST2_FFI_CALLABLE bool edited() const;
		RUST2_FFI_CALLABLE ::std::uint64_t plus(const ::api::Counter *other) const;
		RUST2_FFI_CALLABLE ::std::uint64_t clamped(const ::api::Counter *low, const ::api::Counter *high) const;
		RUST2_FFI_CALLABLE ::api::Counter_plus_later_future plus_later(const ::api::Counter *other) const;
		RUST2_FFI_CALLABLE bool add_to(::api::Counter *other) const;
		RUST2_FFI_CONSUMES ::api::Label into_label(const ::std::optional<::api::Point> &at) &&;
		RUST2_FFI_CALLABLE void rename(::api::str_input name);
		RUST2_FFI_CONSUMES ::std::tuple<::api::Counter, ::api::Counter> split(::std::uint64_t at) &&;
		RUST2_FFI_CONSUMES ::std::tuple<::api::Counter, ::std::array<::std::uint32_t, 2>> halves() &&;
		RUST2_FFI_CONSUMES ::std::tuple<::api::Counter, ::std::vector<::std::uint32_t>> halves_listed() &&;
		RUST2_FFI_CALLABLE bool is(::rs::argument<::api::values::str, ::rs::str_view> name) const;
		static ::api::Counter seeded_Point(::rs::argument<::api::values::str, ::rs::str_view> name, const ::api::Point &from);
		static ::api::Counter seeded_Counter(::rs::argument<::api::values::str, ::rs::str_view> name, ::rs::ref<::api::Counter> from);
		static ::api::Counter seeded_Size(::rs::argument<::api::values::str, ::rs::str_view> name, const ::api::Size &from);
		static ::api::Counter seeded_Wrap_u32(::rs::argument<::api::values::str, ::rs::str_view> name, const ::api::Wrap_u32 &from);
		static ::api::Counter seeded_polar_Point(::rs::argument<::api::values::str, ::rs::str_view> name, const ::api::polar_Point &from);
	};
	class RUST2_FFI_CONSUMABLE Meter {
		RUST2_FFI_UNCONSUMED Meter(Meter &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Meter &operator=(Meter &&other) noexcept = default;
		static Meter default_();
		RUST2_FFI_CALLABLE ::std::uint64_t add(::std::uint64_t n) const;
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
		RUST2_FFI_CALLABLE ::api::Meter_sum_later_future sum_later(::rs::ref<::api::Meter> other) const;
		RUST2_FFI_CALLABLE void reset();
	};
	class RUST2_FFI_CONSUMABLE Meters {
		RUST2_FFI_UNCONSUMED Meters(Meters &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Meters &operator=(Meters &&other) noexcept = default;
		static Meters default_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::Meter> last_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void last_set(::api::Meter value);
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref<::api::Meter>> spare_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void spare_set(::std::optional<::api::Meter> value);
		static ::api::Meters new_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::Meter> first() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void clear();
	};
	class RUST2_FFI_CONSUMABLE Registry {
		RUST2_FFI_UNCONSUMED Registry(Registry &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Registry &operator=(Registry &&other) noexcept = default;
		static Registry default_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::Counter> first_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void first_set(::api::Counter value);
		static ::api::Registry new_(::api::Counter first);
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref<::api::Counter>> last() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void push(::api::Counter counter);
		template <class F0> RUST2_FFI_CALLABLE bool edit(F0 &&edit);
	};
	class RUST2_FFI_CONSUMABLE Ledger {
		RUST2_FFI_UNCONSUMED Ledger(Ledger &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Ledger &operator=(Ledger &&other) noexcept = default;
		static Ledger default_();
		static ::api::Ledger new_();
		RUST2_FFI_CALLABLE ::api::result<::api::Draft, ::api::Error> edit();
		RUST2_FFI_CALLABLE ::std::uint32_t published() const;
		RUST2_FFI_CALLABLE ::api::str title() const;
		RUST2_FFI_CALLABLE void seal();
		RUST2_FFI_CALLABLE ::api::Receipt receipt();
		RUST2_FFI_CALLABLE ::api::Receipt noted();
		RUST2_FFI_CALLABLE ::api::Filed_Receipt file_Receipt(::api::Receipt item);
		RUST2_FFI_CALLABLE ::api::Tab tab();
		RUST2_FFI_CALLABLE ::api::Slip slip();
	};
	class RUST2_FFI_CONSUMABLE Slip {
		RUST2_FFI_UNCONSUMED Slip(Slip &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Slip &operator=(Slip &&other) noexcept = default;
		RUST2_FFI_CALLABLE Slip clone() const;
		RUST2_FFI_CALLABLE ::api::Receipt receipt_get() const;
		RUST2_FFI_CALLABLE void receipt_set(::api::Receipt value);
		RUST2_FFI_CALLABLE ::api::Receipt global_get() const;
		RUST2_FFI_CALLABLE void global_set(::api::Receipt value);
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
	};
	class RUST2_FFI_CONSUMABLE Sheet {
		RUST2_FFI_UNCONSUMED Sheet(Sheet &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Sheet &operator=(Sheet &&other) noexcept = default;
		RUST2_FFI_CALLABLE Sheet clone() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static Sheet default_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::string> title_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void title_set(::api::str_input value);
		static ::api::Sheet new_();
		RUST2_FFI_CALLABLE ::std::uint32_t lines() const;
		RUST2_FFI_CALLABLE void write(::rs::argument<::api::values::str, ::rs::str_view> line);
		RUST2_FFI_CALLABLE ::api::str describe() const;
	};
	class RUST2_FFI_CONSUMABLE Name {
		RUST2_FFI_UNCONSUMED Name(Name &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Name &operator=(Name &&other) noexcept = default;
		RUST2_FFI_CALLABLE Name clone() const;
		friend bool operator==(const Name &a_2, const Name &b_);
		friend bool operator!=(const Name &a_2, const Name &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Name owned(::api::str_input text);
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> as_str() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::api::Name join(::rs::ref<::api::Name> other) const;
		static ::api::Name borrowed(const ::rs::static_str &text);
		RUST2_FFI_CALLABLE bool shares(::rs::ref<::api::Name> other) const;
		RUST2_FFI_CALLABLE void rename(::api::str_input text);
	};
	class RUST2_FFI_CONSUMABLE Channel {
		RUST2_FFI_UNCONSUMED Channel(Channel &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Channel &operator=(Channel &&other) noexcept = default;
		RUST2_FFI_CALLABLE Channel clone() const;
		static Channel default_();
		static ::api::Channel new_();
		RUST2_FFI_CALLABLE void clear();
		RUST2_FFI_CALLABLE void send(::api::input payload) const;
		RUST2_FFI_CALLABLE ::api::Channel_recv_future recv() const;
		RUST2_FFI_CALLABLE void notify(const ::api::waker &waker_) const;
		RUST2_FFI_CALLABLE ::api::Channel_send_later_future send_later(::api::input payload) const;
		RUST2_FFI_CALLABLE ::api::Channel_tagged_future tagged(::rs::ref<::api::values::str> tag) const;
		RUST2_FFI_CALLABLE ::api::Channel_itemized_future itemized(::std::optional<::api::slice<::std::uint32_t>> items_) const;
		RUST2_FFI_CALLABLE ::api::Channel_poll_take_future poll_take() const;
		RUST2_FFI_CALLABLE ::api::Channel_poll_measure_future poll_measure(::std::size_t extra);
		RUST2_FFI_CALLABLE void listen(const ::api::waker &cx) const;
		RUST2_FFI_CALLABLE ::api::Channel_recv_sized_future recv_sized() const;
		RUST2_FFI_CALLABLE ::api::Channel_recv_nonempty_future recv_nonempty() const;
		RUST2_FFI_CALLABLE ::api::Feed feed() const;
		RUST2_FFI_CALLABLE void send_from_thread(::api::input payload) const;
	};
	class RUST2_FFI_CONSUMABLE Gap {
		RUST2_FFI_UNCONSUMED Gap(Gap &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Gap &operator=(Gap &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Gap(const Gap &other) = default;
		Gap &operator=(const Gap &other) = default;
		friend bool operator==(const Gap &a_2, const Gap &b_);
		friend bool operator!=(const Gap &a_2, const Gap &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Gap new_(::std::uint64_t wide, ::std::uint8_t narrow);
		RUST2_FFI_CALLABLE ::std::uint64_t sum() const;
	};
	class RUST2_FFI_CONSUMABLE Berth {
		RUST2_FFI_UNCONSUMED Berth(Berth &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Berth &operator=(Berth &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Berth(const Berth &other) = default;
		Berth &operator=(const Berth &other) = default;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Berth new_(const ::std::optional<::std::uint32_t> &at);
		RUST2_FFI_CALLABLE ::std::optional<::std::uint32_t> at() const;
	};
	class RUST2_FFI_CONSUMABLE Mark {
		RUST2_FFI_UNCONSUMED Mark(Mark &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Mark &operator=(Mark &&other) noexcept = default;
		RUST2_FFI_CALLABLE Mark clone() const;
		friend bool operator==(const Mark &a_2, const Mark &b_);
		friend bool operator!=(const Mark &a_2, const Mark &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Mark of(::std::uint64_t count);
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
		RUST2_FFI_CALLABLE void add(::std::uint64_t by);
	};
	class RUST2_FFI_CONSUMABLE Hasp {
		RUST2_FFI_UNCONSUMED Hasp(Hasp &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Hasp &operator=(Hasp &&other) noexcept = default;
		static Hasp default_();
		RUST2_FFI_CALLABLE bool set() const;
	};
	class RUST2_FFI_CONSUMABLE Message {
		RUST2_FFI_UNCONSUMED Message(Message &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Message &operator=(Message &&other) noexcept = default;
		RUST2_FFI_CALLABLE Message clone() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::optional<::api::Stamp> stamp_get() const;
		RUST2_FFI_CALLABLE void stamp_set(const ::std::optional<::api::Stamp> &value);
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::slice_u8> payload_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void payload_set(::api::input value);
		static ::api::Message new_(const ::std::optional<::api::Stamp> &stamp, ::api::input payload);
		RUST2_FFI_CALLABLE bool sent() const;
	};
	class RUST2_FFI_CONSUMABLE Node {
		RUST2_FFI_UNCONSUMED Node(Node &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Node &operator=(Node &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::uint64_t value_get() const;
		RUST2_FFI_CALLABLE void value_set(::std::uint64_t value);
		RUST2_FFI_CALLABLE ::std::optional<::rs::ref<::api::Node>> next_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void next_set(::std::optional<::api::Node> value);
		static ::api::Node new_(::std::uint64_t value, ::std::optional<::api::Node> next);
		RUST2_FFI_CALLABLE void push(::std::uint64_t value);
		RUST2_FFI_CALLABLE ::std::uint64_t sum() const;
	};
	class RUST2_FFI_CONSUMABLE Tally {
		RUST2_FFI_UNCONSUMED Tally(Tally &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Tally &operator=(Tally &&other) noexcept = default;
		friend bool operator==(const Tally &a_2, const Tally &b_);
		friend bool operator!=(const Tally &a_2, const Tally &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static Tally default_();
		static ::api::Tally new_();
		RUST2_FFI_CALLABLE ::std::uint32_t bump() const;
		RUST2_FFI_CALLABLE ::api::Tally_bump_later_future bump_later() const;
		RUST2_FFI_CALLABLE ::std::uint32_t hold_dropping(::std::unique_ptr<::api::Log> log, ::rs::ref<::api::Barrier> barrier) const;
	};
	class RUST2_FFI_CONSUMABLE Tallies {
		RUST2_FFI_UNCONSUMED Tallies(Tallies &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Tallies &operator=(Tallies &&other) noexcept = default;
		static Tallies default_();
		static ::api::Tallies new_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::Tally> first() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Meters> meters() const RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Local {
		RUST2_FFI_UNCONSUMED Local(Local &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Local &operator=(Local &&other) noexcept = default;
		RUST2_FFI_CALLABLE Local clone() const;
		friend bool operator==(const Local &a_2, const Local &b_);
		friend bool operator!=(const Local &a_2, const Local &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		static Local default_();
		RUST2_FFI_CALLABLE ::rs::ref<::api::Local> view() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref_mut<::api::Local> view_mut() RUST2_FFI_LIFETIMEBOUND;
		static ::api::Local new_();
		RUST2_FFI_CALLABLE ::std::uint32_t bump() const;
		RUST2_FFI_CALLABLE ::api::Local share() const;
		RUST2_FFI_CALLABLE ::api::Local_later_future later() const;
		template <class F0> RUST2_FFI_CALLABLE ::std::uint32_t visit(F0 &&f) const;
		RUST2_FFI_CALLABLE ::api::Local_poll_count_future poll_count() const;
		RUST2_FFI_CALLABLE ::std::uint64_t thread_number() const;
		RUST2_FFI_CALLABLE bool on_own_thread() const;
	};
	class RUST2_FFI_CONSUMABLE Badge {
		RUST2_FFI_UNCONSUMED Badge(Badge &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Badge &operator=(Badge &&other) noexcept = default;
		RUST2_FFI_CALLABLE Badge clone() const;
		friend bool operator==(const Badge &a_2, const Badge &b_);
		friend bool operator!=(const Badge &a_2, const Badge &b_);
		static Badge default_();
		RUST2_FFI_CALLABLE bool on_own_thread() const;
	};
	class RUST2_FFI_CONSUMABLE Fudged {
		RUST2_FFI_UNCONSUMED Fudged(Fudged &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Fudged &operator=(Fudged &&other) noexcept = default;
		RUST2_FFI_CALLABLE Fudged clone() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Fudged new_(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t n() const;
	};
	class RUST2_FFI_CONSUMABLE Plain {
		RUST2_FFI_UNCONSUMED Plain(Plain &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Plain &operator=(Plain &&other) noexcept = default;
		friend bool operator==(const Plain &a_2, const Plain &b_);
		friend bool operator!=(const Plain &a_2, const Plain &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::uint64_t n_get() const;
		RUST2_FFI_CALLABLE void n_set(::std::uint64_t value);
		RUST2_FFI_CALLABLE bool on_get() const;
		RUST2_FFI_CALLABLE void on_set(bool value);
		static ::api::Plain new_(::std::uint64_t n, bool on);
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
		RUST2_FFI_CALLABLE void recount(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t steps() const;
		RUST2_FFI_CALLABLE ::std::uint32_t locals() const;
		RUST2_FFI_CALLABLE ::std::uint32_t visit() const;
		RUST2_FFI_CALLABLE ::api::Plain again() const;
		RUST2_FFI_CALLABLE ::std::optional<::api::Plain> again_if_on() const;
		RUST2_FFI_CALLABLE ::api::PlainFields fields() const;
		RUST2_FFI_CALLABLE ::api::PlainState state() const;
		RUST2_FFI_CALLABLE ::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	class RUST2_FFI_CONSUMABLE PlainState {
		RUST2_FFI_UNCONSUMED PlainState(PlainState &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		PlainState &operator=(PlainState &&other) noexcept = default;
		friend bool operator==(const PlainState &a_2, const PlainState &b_);
		friend bool operator!=(const PlainState &a_2, const PlainState &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
	};
	class RUST2_FFI_CONSUMABLE Labeled {
		RUST2_FFI_UNCONSUMED Labeled(Labeled &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Labeled &operator=(Labeled &&other) noexcept = default;
		friend bool operator==(const Labeled &a_2, const Labeled &b_);
		friend bool operator!=(const Labeled &a_2, const Labeled &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Labeled new_(::api::str_input label);
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> label() const RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Gauge {
		RUST2_FFI_UNCONSUMED Gauge(Gauge &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Gauge &operator=(Gauge &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Gauge(const Gauge &other) = default;
		Gauge &operator=(const Gauge &other) = default;
		static ::api::Gauge new_(::std::uint64_t level);
		RUST2_FFI_CALLABLE void set(::std::uint64_t level) const;
		RUST2_FFI_CALLABLE ::std::uint64_t level() const;
		RUST2_FFI_CONSUMES ::std::uint64_t into_level() &&;
		RUST2_FFI_CALLABLE ::api::Gauge_later_future later() const;
		RUST2_FFI_CALLABLE ::api::Gauge_reaches_future reaches(::std::uint64_t this_) const;
	};
	class RUST2_FFI_CONSUMABLE Latch {
		RUST2_FFI_UNCONSUMED Latch(Latch &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Latch &operator=(Latch &&other) noexcept = default;
		RUST2_FFI_CALLABLE Latch clone() const;
		static Latch default_();
		RUST2_FFI_CALLABLE bool set(::std::uint32_t value) const;
		RUST2_FFI_CALLABLE ::std::optional<::std::uint32_t> get() const;
	};
	class RUST2_FFI_CONSUMABLE Token {
		RUST2_FFI_UNCONSUMED Token(Token &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Token &operator=(Token &&other) noexcept = default;
		RUST2_FFI_CALLABLE Token clone() const;
		RUST2_FFI_CALLABLE ::std::uint32_t id_get() const;
		RUST2_FFI_CALLABLE void id_set(::std::uint32_t value);
		static ::api::Token new_(::std::uint32_t id);
		RUST2_FFI_CALLABLE ::std::vector<::api::Token> twice() const;
	};
	class RUST2_FFI_CONSUMABLE Stack {
		RUST2_FFI_UNCONSUMED Stack(Stack &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Stack &operator=(Stack &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static Stack default_();
		static ::api::Stack new_();
		RUST2_FFI_CALLABLE void push(::api::Counter item);
		RUST2_FFI_CALLABLE ::std::optional<::api::Counter> pop();
		RUST2_FFI_CALLABLE ::std::size_t depth() const;
		RUST2_FFI_CALLABLE ::std::uint64_t depth_past_Point(const ::api::Point &from) const;
		RUST2_FFI_CALLABLE ::std::uint64_t depth_past_Counter(::rs::ref<::api::Counter> from) const;
		RUST2_FFI_CALLABLE ::std::uint64_t depth_past_Size(const ::api::Size &from) const;
		RUST2_FFI_CALLABLE ::std::uint64_t depth_past_Wrap_u32(const ::api::Wrap_u32 &from) const;
		RUST2_FFI_CALLABLE ::std::uint64_t depth_past_polar_Point(const ::api::polar_Point &from) const;
	};
	class RUST2_FFI_CONSUMABLE Refusal {
		RUST2_FFI_UNCONSUMED Refusal(Refusal &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Refusal &operator=(Refusal &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str to_string() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
	};
	class RUST2_FFI_CONSUMABLE Fault {
		RUST2_FFI_UNCONSUMED Fault(Fault &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Fault &operator=(Fault &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str to_string() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
	};
	class RUST2_FFI_CONSUMABLE c {
		RUST2_FFI_UNCONSUMED c(c &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		c &operator=(c &&other) noexcept = default;
		friend bool operator==(const c &a_2, const c &b_);
		friend bool operator!=(const c &a_2, const c &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::c new_(::std::uint8_t value);
	};
	class RUST2_FFI_CONSUMABLE Quantity {
		RUST2_FFI_UNCONSUMED Quantity(Quantity &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Quantity &operator=(Quantity &&other) noexcept = default;
		friend bool operator==(const Quantity &a_2, const Quantity &b_);
		friend bool operator!=(const Quantity &a_2, const Quantity &b_);
		friend bool operator<(const Quantity &a_2, const Quantity &b_);
		friend bool operator<=(const Quantity &a_2, const Quantity &b_);
		friend bool operator>(const Quantity &a_2, const Quantity &b_);
		friend bool operator>=(const Quantity &a_2, const Quantity &b_);
		friend ::std::partial_ordering operator<=>(const Quantity &a_2, const Quantity &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Quantity new_(::std::int64_t value, ::api::scalar unit_);
	};
	class RUST2_FFI_CONSUMABLE Pass {
		RUST2_FFI_UNCONSUMED Pass(Pass &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Pass &operator=(Pass &&other) noexcept = default;
		friend bool operator==(const Pass &a_2, const Pass &b_);
		friend bool operator!=(const Pass &a_2, const Pass &b_);
		friend bool operator<(const Pass &a_2, const Pass &b_);
		friend bool operator<=(const Pass &a_2, const Pass &b_);
		friend bool operator>(const Pass &a_2, const Pass &b_);
		friend bool operator>=(const Pass &a_2, const Pass &b_);
		friend ::std::weak_ordering operator<=>(const Pass &a_2, const Pass &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Pass new_(::std::uint32_t number);
		RUST2_FFI_CONSUMES ::std::uint32_t redeem() &&;
	};
	class RUST2_FFI_CONSUMABLE Key {
		RUST2_FFI_UNCONSUMED Key(Key &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Key &operator=(Key &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Key(const Key &other) = default;
		Key &operator=(const Key &other) = default;
		friend bool operator==(const Key &a_2, const Key &b_);
		friend bool operator!=(const Key &a_2, const Key &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Key new_(::rs::argument<::api::values::str, ::rs::str_view> name);
		RUST2_FFI_CALLABLE ::std::uint64_t hash_of() const;
	};
	class RUST2_FFI_CONSUMABLE Pinboard {
		RUST2_FFI_UNCONSUMED Pinboard(Pinboard &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Pinboard &operator=(Pinboard &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static Pinboard default_();
		static ::api::Pinboard new_();
		RUST2_FFI_CALLABLE void post(::rs::argument<::api::values::str, ::rs::str_view> text) const;
		RUST2_FFI_CALLABLE ::api::str posts() const;
		RUST2_FFI_CALLABLE ::api::str take_posts() const;
		RUST2_FFI_CALLABLE void clear();
	};
	class RUST2_FFI_CONSUMABLE Book {
		RUST2_FFI_UNCONSUMED Book(Book &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Book &operator=(Book &&other) noexcept = default;
		RUST2_FFI_CALLABLE Book clone() const;
		friend bool operator==(const Book &a_2, const Book &b_);
		friend bool operator!=(const Book &a_2, const Book &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Book new_(::rs::argument<::api::values::str, ::rs::str_view> title, ::std::uint32_t pages);
		RUST2_FFI_CALLABLE ::rs::ref<::api::values::str> title() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::std::uint32_t pages() const;
		RUST2_FFI_CALLABLE void retitle(::rs::argument<::api::values::str, ::rs::str_view> title);
		RUST2_FFI_CALLABLE bool same(::rs::ref<::api::Book> other) const;
	};
	class RUST2_FFI_CONSUMABLE UniqueKey {
		RUST2_FFI_UNCONSUMED UniqueKey(UniqueKey &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		UniqueKey &operator=(UniqueKey &&other) noexcept = default;
		friend bool operator==(const UniqueKey &a_2, const UniqueKey &b_);
		friend bool operator!=(const UniqueKey &a_2, const UniqueKey &b_);
		friend bool operator<(const UniqueKey &a_2, const UniqueKey &b_);
		friend bool operator<=(const UniqueKey &a_2, const UniqueKey &b_);
		friend bool operator>(const UniqueKey &a_2, const UniqueKey &b_);
		friend bool operator>=(const UniqueKey &a_2, const UniqueKey &b_);
		friend ::std::weak_ordering operator<=>(const UniqueKey &a_2, const UniqueKey &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		static ::api::UniqueKey new_(::api::str_input name);
		RUST2_FFI_CALLABLE ::api::str name() const;
	};
	class RUST2_FFI_CONSUMABLE CopyKey {
		RUST2_FFI_UNCONSUMED CopyKey(CopyKey &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		CopyKey &operator=(CopyKey &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED CopyKey(const CopyKey &other) = default;
		CopyKey &operator=(const CopyKey &other) = default;
		friend bool operator==(const CopyKey &a_2, const CopyKey &b_);
		friend bool operator!=(const CopyKey &a_2, const CopyKey &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		static ::api::CopyKey new_(::std::uint32_t id);
	};
	class RUST2_FFI_CONSUMABLE KeyBag {
		RUST2_FFI_UNCONSUMED KeyBag(KeyBag &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		KeyBag &operator=(KeyBag &&other) noexcept = default;
		friend bool operator==(const KeyBag &a_2, const KeyBag &b_);
		friend bool operator!=(const KeyBag &a_2, const KeyBag &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Key> key_get() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE void key_set(::api::Key value);
		static ::api::KeyBag new_(::api::Key key);
	};
	class RUST2_FFI_CONSUMABLE clash_Seed {
		RUST2_FFI_UNCONSUMED clash_Seed(clash_Seed &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		clash_Seed &operator=(clash_Seed &&other) noexcept = default;
		static clash_Seed default_();
		static ::api::clash_Seed default_2();
		RUST2_FFI_CALLABLE ::std::uint32_t value() const;
		RUST2_FFI_CALLABLE bool bool_() const;
	};
	class RUST2_FFI_CONSUMABLE clash_Empty_string {
		RUST2_FFI_UNCONSUMED clash_Empty_string(clash_Empty_string &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		clash_Empty_string &operator=(clash_Empty_string &&other) noexcept = default;
		RUST2_FFI_CALLABLE bool is_empty() const;
	};
	class RUST2_FFI_CONSUMABLE clash_Store {
		RUST2_FFI_UNCONSUMED clash_Store(clash_Store &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		clash_Store &operator=(clash_Store &&other) noexcept = default;
		static ::api::clash_Store new_(::std::uint32_t count);
		RUST2_FFI_CALLABLE ::std::uint32_t free() const;
		RUST2_FFI_CALLABLE ::std::uint32_t close() const;
		RUST2_FFI_CALLABLE void wait() const;
		RUST2_FFI_CALLABLE void finalize() const;
		RUST2_FFI_CALLABLE ::std::uint32_t take(const ::api::Ticket &ticket) const;
		static ::std::uint32_t take_(const ::api::Ticket &ticket);
		static ::std::uint32_t count_();
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
		static ::api::clash_Store open_();
		RUST2_FFI_CALLABLE ::std::uint32_t open() const;
	};
	class RUST2_FFI_CONSUMABLE clash_Reader {
		RUST2_FFI_UNCONSUMED clash_Reader(clash_Reader &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		clash_Reader &operator=(clash_Reader &&other) noexcept = default;
		static ::api::clash_Reader new_(::api::input bytes);
		RUST2_FFI_CALLABLE ::api::result<::std::uint8_t, ::api::clash_Malformed> read_byte();
		RUST2_FFI_CALLABLE ::api::result<void, ::api::clash_Malformed> unread_byte();
		RUST2_FFI_CALLABLE void wait(::std::uint64_t ms) const;
	};
	class RUST2_FFI_CONSUMABLE clash_Notch_ {
		RUST2_FFI_UNCONSUMED clash_Notch_(clash_Notch_ &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		clash_Notch_ &operator=(clash_Notch_ &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED clash_Notch_(const clash_Notch_ &other) = default;
		clash_Notch_ &operator=(const clash_Notch_ &other) = default;
		friend bool operator==(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend bool operator!=(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend bool operator<(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend bool operator<=(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend bool operator>(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend bool operator>=(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		friend ::std::weak_ordering operator<=>(const clash_Notch_ &a_2, const clash_Notch_ &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str to_string() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static clash_Notch_ default_();
		static ::api::clash_Notch_ new_(::std::uint32_t count);
		RUST2_FFI_CALLABLE ::std::uint32_t count() const;
	};
	class RUST2_FFI_CONSUMABLE Spawned {
		RUST2_FFI_UNCONSUMED Spawned(Spawned &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Spawned &operator=(Spawned &&other) noexcept = default;
		template <class F0> static ::api::Spawned new_(F0 &&task_);
		RUST2_FFI_CONSUMES ::std::uint32_t join() &&;
	};
	class RUST2_FFI_CONSUMABLE LogThread {
		RUST2_FFI_UNCONSUMED LogThread(LogThread &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		LogThread &operator=(LogThread &&other) noexcept = default;
		static ::api::LogThread new_(::std::unique_ptr<::api::Log> log, ::api::str_input line);
		RUST2_FFI_CONSUMES bool join() &&;
	};
	class RUST2_FFI_CONSUMABLE LogKeeper {
		RUST2_FFI_UNCONSUMED LogKeeper(LogKeeper &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		LogKeeper &operator=(LogKeeper &&other) noexcept = default;
		static ::api::LogKeeper new_(::std::unique_ptr<::api::Log> log);
	};
	class RUST2_FFI_CONSUMABLE Pinned {
		RUST2_FFI_UNCONSUMED Pinned(Pinned &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Pinned &operator=(Pinned &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::std::uint64_t value_get() const;
		RUST2_FFI_CALLABLE void value_set(::std::uint64_t value);
		static ::api::Pinned new_(::std::uint64_t value);
		RUST2_FFI_CALLABLE ::rs::ref<::api::Tally> tally() const RUST2_FFI_LIFETIMEBOUND;
		RUST2_FFI_CALLABLE ::rs::ref<::api::Part> part() const RUST2_FFI_LIFETIMEBOUND;
	};
	class RUST2_FFI_CONSUMABLE Guarded {
		RUST2_FFI_UNCONSUMED Guarded(Guarded &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Guarded &operator=(Guarded &&other) noexcept = default;
		static ::api::Guarded new_(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t n_get() const;
		RUST2_FFI_CALLABLE bool on_get() const;
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
		RUST2_FFI_CALLABLE ::std::uint64_t steps() const;
		RUST2_FFI_CALLABLE ::std::uint32_t locals() const;
		RUST2_FFI_CALLABLE ::std::uint32_t visit() const;
		RUST2_FFI_CALLABLE ::api::Plain again() const;
		RUST2_FFI_CALLABLE ::std::optional<::api::Plain> again_if_on() const;
		RUST2_FFI_CALLABLE ::api::PlainFields fields() const;
		RUST2_FFI_CALLABLE ::api::PlainState state() const;
		RUST2_FFI_CALLABLE ::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	class RUST2_FFI_CONSUMABLE Barrier {
		RUST2_FFI_UNCONSUMED Barrier(Barrier &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Barrier &operator=(Barrier &&other) noexcept = default;
		static Barrier default_();
		static ::api::Barrier new_();
		RUST2_FFI_CALLABLE void open() const;
	};
	class RUST2_FFI_CONSUMABLE Hooked {
		RUST2_FFI_UNCONSUMED Hooked(Hooked &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Hooked &operator=(Hooked &&other) noexcept = default;
		friend bool operator==(const Hooked &a_2, const Hooked &b_);
		friend bool operator!=(const Hooked &a_2, const Hooked &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::uint64_t n_get() const;
		RUST2_FFI_CALLABLE void n_set(::std::uint64_t value);
		static ::api::Hooked new_(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t count() const;
	};
	class RUST2_FFI_CONSUMABLE Forged {
		RUST2_FFI_UNCONSUMED Forged(Forged &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Forged &operator=(Forged &&other) noexcept = default;
		friend bool operator==(const Forged &a_2, const Forged &b_);
		friend bool operator!=(const Forged &a_2, const Forged &b_);
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::uint64_t n_get() const;
		RUST2_FFI_CALLABLE void n_set(::std::uint64_t value);
		static ::api::Forged new_(::std::uint64_t n);
	};
	class RUST2_FFI_CONSUMABLE Part {
		RUST2_FFI_UNCONSUMED Part(Part &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Part &operator=(Part &&other) noexcept = default;
		friend bool operator==(const Part &a_2, const Part &b_);
		friend bool operator!=(const Part &a_2, const Part &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::std::uint64_t value_get() const;
		RUST2_FFI_CALLABLE void value_set(::std::uint64_t value);
	};
	class RUST2_FFI_CONSUMABLE Tolled {
		RUST2_FFI_UNCONSUMED Tolled(Tolled &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Tolled &operator=(Tolled &&other) noexcept = default;
		RUST2_FFI_CALLABLE Tolled clone() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Tolled new_(::std::uint64_t n);
		RUST2_FFI_CALLABLE ::std::uint64_t n() const;
		RUST2_FFI_CALLABLE ::std::array<::api::Tolled, 1> alone() const;
		static ::std::uint64_t rungs(::rs::ref<::api::values::set_Rung> rungs);
	};
	class Log {
		virtual ~Log() = default;
		virtual bool log(::std::uint8_t level, ::api::str_view line) const = 0;
	};
	class Sensor {
		virtual ~Sensor() = default;
		virtual ::std::uint32_t read() const = 0;
		virtual ::std::uint8_t interface() const = 0;
		virtual void close() const = 0;
	};
	class Scan {
		virtual ~Scan() = default;
		virtual ::std::uint64_t scan(::api::view payload, ::std::optional<::api::view> rest) const = 0;
	};
	class Beat {
		virtual ~Beat() = default;
		virtual ::std::uint32_t beat() const = 0;
	};
	class Turner {
		virtual ~Turner() = default;
		virtual ::std::uint64_t by() const = 0;
		[[deprecated("turn `Turner::by` instead")]] virtual ::std::uint64_t once() const = 0;
	};
	class Undo {
		virtual ~Undo() = default;
		virtual ::std::uint32_t delete_(::std::uint32_t n) const = 0;
		virtual ::std::uint32_t free() const = 0;
		virtual ::std::uint8_t type() const = 0;
	};
	class Stretch {
		virtual ~Stretch() = default;
		virtual ::std::size_t stretch() const = 0;
	};
	class clash_Source {
		virtual ~clash_Source() = default;
		virtual void wait() const = 0;
		virtual ::std::uint8_t read_byte() const = 0;
	};
	class clash_Eraser {
		virtual ~clash_Eraser() = default;
		virtual ::std::uint8_t delete_(::std::uint8_t new_, ::std::uint8_t new_2) const = 0;
		virtual ::std::uint8_t delete_2() const = 0;
	};
	class clash_Count_ {
		virtual ~clash_Count_() = default;
		virtual ::std::uint32_t next() const = 0;
	};
	struct Parcel {
		::api::Mark mark;
		::api::buf payload;
	};
	struct Needle_f32 {
		float level;
	};
	class Score {
		::api::str debug() const;
		static ::api::Score of(::std::uint64_t count);
		::std::uint64_t count() const;
		void add(const ::api::Score &other);
		::api::Score doubled() const;
		::std::uint64_t take();
		::std::uint64_t note(const ::api::Mark &mark);
		::std::tuple<::std::uint64_t, ::std::uint64_t> absorb(const ::rs::ref_mut<::api::values::Score> &other);
	};
	struct Weighted {
		::api::Score score;
		::std::uint32_t weight;
		::std::uint64_t total() const;
	};
	class Stamp {
		friend bool operator==(const Stamp &a_2, const Stamp &b_);
		friend bool operator!=(const Stamp &a_2, const Stamp &b_);
		friend bool operator<(const Stamp &a_2, const Stamp &b_);
		friend bool operator<=(const Stamp &a_2, const Stamp &b_);
		friend bool operator>(const Stamp &a_2, const Stamp &b_);
		friend bool operator>=(const Stamp &a_2, const Stamp &b_);
		friend ::std::weak_ordering operator<=>(const Stamp &a_2, const Stamp &b_);
		::api::str debug() const;
		static Stamp default_();
		static ::api::Stamp from_millis(::std::uint64_t millis);
		::std::uint64_t secs() const;
		::api::Stamp whole() const;
		bool later(const ::api::Stamp &other) const;
	};
	struct Stamped {
		::api::Stamp at;
		::std::uint32_t count;
		::std::uint64_t total() const;
	};
	struct CancellationError {
		::std::uint32_t code;
	};
	struct Packet {
		::std::uint32_t seq;
		::api::buf payload;
		void advance();
	};
	struct PacketBatch {
		::api::Packet packet;
		::std::vector<::api::str> parts;
		::std::array<::std::uint16_t, 3> tail;
	};
	struct Hasher {
		::std::uint8_t seed;
	};
	struct IdKey {
		::std::uint32_t id;
		double ignored;
		::api::path kotlin;
		::std::optional<::api::CopyKey> handle;
		friend bool operator==(const IdKey &a_2, const IdKey &b_);
		friend bool operator!=(const IdKey &a_2, const IdKey &b_);
	};
	struct Point {
		::std::int32_t x;
		::std::int32_t y;
		friend bool operator==(const Point &a_2, const Point &b_);
		friend bool operator!=(const Point &a_2, const Point &b_);
		::api::str debug() const;
		static Point default_();
		::api::Point offset(::std::int32_t dx, ::std::int32_t dy) const;
		static ::std::int32_t get_x();
	};
	struct Label {
		::api::str name;
		::std::optional<::api::Point> at;
		::std::optional<::api::duration> ttl;
		friend bool operator==(const Label &a_2, const Label &b_);
		friend bool operator!=(const Label &a_2, const Label &b_);
		::api::str debug() const;
		::api::result<::std::tuple<::api::str, ::std::optional<::api::str>>, ::api::str> words() const;
	};
	struct Note {
		::std::optional<::api::str> text;
		friend bool operator==(const Note &a_2, const Note &b_);
		friend bool operator!=(const Note &a_2, const Note &b_);
		::api::str debug() const;
		static Note default_();
	};
	struct Reading {
		bool ok;
		float level;
		double ratio;
		::api::scalar mark;
		::api::Shape shape;
		::api::Point at;
		::api::str note;
		::std::uint64_t count;
		::std::int8_t offset;
		::std::size_t len;
		::std::uint16_t tag;
		friend bool operator==(const Reading &a_2, const Reading &b_);
		friend bool operator!=(const Reading &a_2, const Reading &b_);
		::api::str debug() const;
		::std::optional<::api::Reading> next() const;
	};
	struct Packaged {
		::std::uint32_t api;
		friend bool operator==(const Packaged &a_2, const Packaged &b_);
		friend bool operator!=(const Packaged &a_2, const Packaged &b_);
		::api::str debug() const;
		::api::Point point() const;
		::api::Shape shape() const;
	};
	struct Atlas {
		::std::vector<::std::tuple<::api::str, ::api::Point>> points;
		::std::vector<::std::uint32_t> ids;
		friend bool operator==(const Atlas &a_2, const Atlas &b_);
		friend bool operator!=(const Atlas &a_2, const Atlas &b_);
		::api::str debug() const;
		::api::Atlas with(::rs::argument<::api::values::str, ::rs::str_view> name, const ::api::Point &at) const;
	};
	struct Span {
		::std::tuple<::std::uint32_t, ::std::uint32_t> bounds;
		::std::optional<::std::tuple<::api::str, ::api::Shape>> named;
		friend bool operator==(const Span &a_2, const Span &b_);
		friend bool operator!=(const Span &a_2, const Span &b_);
		::api::str debug() const;
	};
	struct Window {
		::api::range_u64 range;
		::api::bound_u64 end;
		friend bool operator==(const Window &a_2, const Window &b_);
		friend bool operator!=(const Window &a_2, const Window &b_);
		::api::str debug() const;
		bool contains(::std::uint64_t n) const;
	};
	class Ticket {
		friend bool operator==(const Ticket &a_2, const Ticket &b_);
		friend bool operator!=(const Ticket &a_2, const Ticket &b_);
		::api::str debug() const;
		static ::api::Ticket new_(::std::uint32_t number);
		::std::uint32_t number() const;
		void wait() const;
		static ::std::uint32_t clones();
	};
	struct Seat {
		::api::Mark mark;
		::std::uint32_t row;
		friend bool operator==(const Seat &a_2, const Seat &b_);
		friend bool operator!=(const Seat &a_2, const Seat &b_);
		::api::str debug() const;
		::std::uint64_t count() const;
	};
	class Moment {
		friend bool operator==(const Moment &a_2, const Moment &b_);
		friend bool operator!=(const Moment &a_2, const Moment &b_);
		::api::str debug() const;
		static ::std::optional<::api::Moment> new_(::std::uint64_t ticks, ::std::uint64_t rate);
		::std::uint64_t millis() const;
		::api::Moment after(::std::uint64_t ticks) const;
	};
	class LongArray {
		friend bool operator==(const LongArray &a_2, const LongArray &b_);
		friend bool operator!=(const LongArray &a_2, const LongArray &b_);
		::api::str debug() const;
		static ::api::LongArray new_(::std::uint64_t low, ::std::uint64_t high);
		::std::uint64_t c_2() const;
		template <class F0> void also(F0 &&f) const;
	};
	struct JvmField {
		::std::uint32_t n;
		friend bool operator==(const JvmField &a_2, const JvmField &b_);
		friend bool operator!=(const JvmField &a_2, const JvmField &b_);
		::api::str debug() const;
	};
	struct JvmStatic {
		::std::uint32_t n;
		friend bool operator==(const JvmStatic &a_2, const JvmStatic &b_);
		friend bool operator!=(const JvmStatic &a_2, const JvmStatic &b_);
		::api::str debug() const;
	};
	struct OptIn {
		::std::uint32_t n;
		friend bool operator==(const OptIn &a_2, const OptIn &b_);
		friend bool operator!=(const OptIn &a_2, const OptIn &b_);
		::api::str debug() const;
	};
	class Wide {
		friend bool operator==(const Wide &a_2, const Wide &b_);
		friend bool operator!=(const Wide &a_2, const Wide &b_);
		::api::str debug() const;
		static ::api::Wide new_(::std::uint64_t seed);
		::std::uint64_t sum() const;
	};
	struct Clocked {
		::api::Moment at;
		::std::uint32_t count;
		friend bool operator==(const Clocked &a_2, const Clocked &b_);
		friend bool operator!=(const Clocked &a_2, const Clocked &b_);
		::api::str debug() const;
	};
	class Rated {
		friend bool operator==(const Rated &a_2, const Rated &b_);
		friend bool operator!=(const Rated &a_2, const Rated &b_);
		::api::str debug() const;
		static ::api::Rated new_(::std::uint64_t count, ::std::uint64_t scale);
		::std::uint64_t scale() const;
	};
	class Hits {
		friend bool operator==(const Hits &a_2, const Hits &b_);
		friend bool operator!=(const Hits &a_2, const Hits &b_);
		::api::str debug() const;
		static Hits default_();
		::std::uint64_t hits_get() const;
		void hits_set(::std::uint64_t value);
		::std::uint64_t misses_get() const;
		void misses_set(::std::uint64_t value);
		static ::api::Hits of(::std::uint64_t hits, ::std::uint64_t misses);
		void add(const ::api::Hits &other);
		bool eq(const ::api::Hits &other);
	};
	class Regs {
		friend bool operator==(const Regs &a_2, const Regs &b_);
		friend bool operator!=(const Regs &a_2, const Regs &b_);
		::api::str debug() const;
		::std::uint16_t fcw_get() const;
		void fcw_set(::std::uint16_t value);
		::std::uint64_t wide_get() const;
		void wide_set(::std::uint64_t value);
		::api::Point at_get() const;
		void at_set(const ::api::Point &value);
		::std::uint8_t tag_get() const;
		void tag_set(::std::uint8_t value);
		static ::api::Regs new_(::std::uint16_t fcw, ::std::uint64_t wide, const ::api::Point &at);
		::std::uint8_t seed() const;
	};
	class Extent {
		friend bool operator==(const Extent &a_2, const Extent &b_);
		friend bool operator!=(const Extent &a_2, const Extent &b_);
		::api::str debug() const;
		::std::uint64_t start_get() const;
		void start_set(::std::uint64_t value);
		static ::api::Extent new_(::std::uint64_t start, ::std::uint64_t len);
		::std::uint64_t end() const;
		::std::uint64_t slide(::std::uint64_t by);
	};
	struct Badged {
		::api::Badge badge;
		friend bool operator==(const Badged &a_2, const Badged &b_);
		friend bool operator!=(const Badged &a_2, const Badged &b_);
		static Badged default_();
		bool on_own_thread() const;
	};
	struct MaybeBadged {
		::std::optional<::api::Badge> badge;
		static MaybeBadged default_();
	};
	class Loose {
		friend bool operator==(const Loose &a_2, const Loose &b_);
		friend bool operator!=(const Loose &a_2, const Loose &b_);
		::api::str debug() const;
		static ::api::Loose new_(::std::uint32_t n, ::std::uint32_t tag);
		::std::uint32_t tag() const;
	};
	struct PlainFields {
		::std::uint64_t n;
		bool on;
		friend bool operator==(const PlainFields &a_2, const PlainFields &b_);
		friend bool operator!=(const PlainFields &a_2, const PlainFields &b_);
		::api::str debug() const;
	};
	struct ByteItem_Empty {
	};
	struct ByteItem_Data {
		::api::buf _0;
	};
	struct ByteFields {
		::api::buf payload;
		::std::optional<::api::buf> extra;
		::std::vector<::api::buf> parts;
		::api::ByteItem item;
	};
	struct Pair_Size_u8 {
		::api::Size left;
		::std::uint8_t right;
		friend bool operator==(const Pair_Size_u8 &a_2, const Pair_Size_u8 &b_);
		friend bool operator!=(const Pair_Size_u8 &a_2, const Pair_Size_u8 &b_);
		::api::str debug() const;
		::api::Pair_u8_Size swap() const;
	};
	struct Pair_non_zero_u16 {
		::api::non_zero<::std::uint16_t> left;
		::api::non_zero<::std::uint16_t> right;
		friend bool operator==(const Pair_non_zero_u16 &a_2, const Pair_non_zero_u16 &b_);
		friend bool operator!=(const Pair_non_zero_u16 &a_2, const Pair_non_zero_u16 &b_);
		::api::str debug() const;
		::api::Pair_non_zero_u16 swap() const;
		bool even() const;
	};
	struct Pair_u32 {
		::std::uint32_t left;
		::std::uint32_t right;
		friend bool operator==(const Pair_u32 &a_2, const Pair_u32 &b_);
		friend bool operator!=(const Pair_u32 &a_2, const Pair_u32 &b_);
		::api::str debug() const;
		::api::Pair_u32 swap() const;
		bool even() const;
		::std::uint32_t sum() const;
		::api::Pair_u8_Size beside_Size(const ::api::Size &right_) const;
	};
	struct Pair_u8_Size {
		::std::uint8_t left;
		::api::Size right;
		friend bool operator==(const Pair_u8_Size &a_2, const Pair_u8_Size &b_);
		friend bool operator!=(const Pair_u8_Size &a_2, const Pair_u8_Size &b_);
		::api::str debug() const;
		::api::Pair_Size_u8 swap() const;
	};
	struct Right_u8 {
		::std::uint8_t value;
		friend bool operator==(const Right_u8 &a_2, const Right_u8 &b_);
		friend bool operator!=(const Right_u8 &a_2, const Right_u8 &b_);
		::api::str debug() const;
	};
	struct Left_Right_u8 {
		::api::Right_u8 value;
		friend bool operator==(const Left_Right_u8 &a_2, const Left_Right_u8 &b_);
		friend bool operator!=(const Left_Right_u8 &a_2, const Left_Right_u8 &b_);
		::api::str debug() const;
	};
	struct Left_u8 {
		::std::uint8_t value;
		friend bool operator==(const Left_u8 &a_2, const Left_u8 &b_);
		friend bool operator!=(const Left_u8 &a_2, const Left_u8 &b_);
		::api::str debug() const;
	};
	struct Right_Left_u8 {
		::api::Left_u8 value;
		friend bool operator==(const Right_Left_u8 &a_2, const Right_Left_u8 &b_);
		friend bool operator!=(const Right_Left_u8 &a_2, const Right_Left_u8 &b_);
		::api::str debug() const;
	};
	struct Inner_u8 {
		::std::uint8_t value;
		friend bool operator==(const Inner_u8 &a_2, const Inner_u8 &b_);
		friend bool operator!=(const Inner_u8 &a_2, const Inner_u8 &b_);
		::api::str debug() const;
	};
	struct Boxed_u16 {
		::std::uint16_t value;
		friend bool operator==(const Boxed_u16 &a_2, const Boxed_u16 &b_);
		friend bool operator!=(const Boxed_u16 &a_2, const Boxed_u16 &b_);
		::api::str debug() const;
	};
	struct Boxed_u8 {
		::std::uint8_t value;
		friend bool operator==(const Boxed_u8 &a_2, const Boxed_u8 &b_);
		friend bool operator!=(const Boxed_u8 &a_2, const Boxed_u8 &b_);
		::api::str debug() const;
	};
	struct LogCount {
		::std::uint32_t kept;
		friend bool operator==(const LogCount &a_2, const LogCount &b_);
		friend bool operator!=(const LogCount &a_2, const LogCount &b_);
		::api::str debug() const;
	};
	struct Wrap_u32 {
		::std::uint32_t value;
		friend bool operator==(const Wrap_u32 &a_2, const Wrap_u32 &b_);
		friend bool operator!=(const Wrap_u32 &a_2, const Wrap_u32 &b_);
		::api::str debug() const;
	};
	struct PolarTurn {
		::std::uint8_t whole;
		friend bool operator==(const PolarTurn &a_2, const PolarTurn &b_);
		friend bool operator!=(const PolarTurn &a_2, const PolarTurn &b_);
		::api::str debug() const;
	};
	struct Peer {
		::api::socket_addr addr;
		::std::vector<::api::str> names;
		friend bool operator==(const Peer &a_2, const Peer &b_);
		friend bool operator!=(const Peer &a_2, const Peer &b_);
		::api::str debug() const;
		::std::vector<::api::str> aliases() const;
		::api::Peer next(::rs::argument<::api::values::str, ::rs::str_view> name) const;
	};
	struct Shadowed {
		::std::vector<::std::int32_t> other;
		::std::uint8_t a;
		::std::uint8_t b;
		friend bool operator==(const Shadowed &a_2, const Shadowed &b_);
		friend bool operator!=(const Shadowed &a_2, const Shadowed &b_);
		::api::str debug() const;
	};
	struct Numbers {
		::std::vector<::std::uint16_t> u16s;
		::std::vector<::std::uint32_t> u32s;
		::std::vector<::std::uint64_t> u64s;
		::std::vector<::std::int8_t> i8s;
		::std::vector<::std::int16_t> i16s;
		::std::vector<::std::int32_t> i32s;
		::std::vector<::std::int64_t> i64s;
		::std::vector<float> f32s;
		::std::vector<double> f64s;
		::std::optional<::std::vector<::std::int32_t>> some;
		friend bool operator==(const Numbers &a_2, const Numbers &b_);
		friend bool operator!=(const Numbers &a_2, const Numbers &b_);
		::api::str debug() const;
		static ::api::Numbers edges();
		static ::api::Numbers zero(bool negative);
		::api::Numbers reversed() const;
	};
	struct Measure {
		double value;
		::api::Numbers numbers;
		friend bool operator==(const Measure &a_2, const Measure &b_);
		friend bool operator!=(const Measure &a_2, const Measure &b_);
		::api::str debug() const;
		static ::api::Measure new_(double value_, bool negative);
	};
	struct Limits_bytes {
		::api::buf low;
		::api::buf high;
		friend bool operator==(const Limits_bytes &a_2, const Limits_bytes &b_);
		friend bool operator!=(const Limits_bytes &a_2, const Limits_bytes &b_);
		::api::str debug() const;
	};
	struct Limits_duration {
		::api::duration low;
		::api::duration high;
		friend bool operator==(const Limits_duration &a_2, const Limits_duration &b_);
		friend bool operator!=(const Limits_duration &a_2, const Limits_duration &b_);
		::api::str debug() const;
	};
	struct Page {
		::std::uint32_t size;
		friend bool operator==(const Page &a_2, const Page &b_);
		friend bool operator!=(const Page &a_2, const Page &b_);
		::api::str debug() const;
		static Page default_();
	};
	struct Booth {
		::api::Mark mark;
		friend bool operator==(const Booth &a_2, const Booth &b_);
		friend bool operator!=(const Booth &a_2, const Booth &b_);
		::api::str debug() const;
	};
	struct Cancelled {
		::std::uint8_t step;
		friend bool operator==(const Cancelled &a_2, const Cancelled &b_);
		friend bool operator!=(const Cancelled &a_2, const Cancelled &b_);
		::api::str debug() const;
	};
	struct StartSeekable {
		::std::uint64_t at;
		friend bool operator==(const StartSeekable &a_2, const StartSeekable &b_);
		friend bool operator!=(const StartSeekable &a_2, const StartSeekable &b_);
		::api::str debug() const;
	};
	struct DoubleArray {
		::std::uint32_t len;
		friend bool operator==(const DoubleArray &a_2, const DoubleArray &b_);
		friend bool operator!=(const DoubleArray &a_2, const DoubleArray &b_);
		::api::str debug() const;
	};
	struct NonZeros {
		::api::non_zero<::std::uint8_t> u8;
		::api::non_zero<::std::uint16_t> u16;
		::api::non_zero<::std::uint32_t> u32;
		::api::non_zero<::std::uint64_t> u64;
		::api::non_zero<::std::size_t> usize;
		::api::non_zero<::std::int8_t> i8;
		::api::non_zero<::std::int16_t> i16;
		::api::non_zero<::std::int32_t> i32;
		::api::non_zero<::std::int64_t> i64;
		::api::non_zero<::std::ptrdiff_t> isize;
		::api::str debug() const;
	};
	struct a {
		::std::uint8_t b;
		friend bool operator==(const a &a_2, const a &b_);
		friend bool operator!=(const a &a_2, const a &b_);
		::api::str debug() const;
	};
	struct Qualifiers {
		double api;
		double kotlin;
		friend bool operator==(const Qualifiers &a_2, const Qualifiers &b_);
		friend bool operator!=(const Qualifiers &a_2, const Qualifiers &b_);
	};
	struct Version {
		::std::uint16_t major;
		::std::uint16_t minor;
		friend bool operator==(const Version &a_2, const Version &b_);
		friend bool operator!=(const Version &a_2, const Version &b_);
		friend bool operator<(const Version &a_2, const Version &b_);
		friend bool operator<=(const Version &a_2, const Version &b_);
		friend bool operator>(const Version &a_2, const Version &b_);
		friend bool operator>=(const Version &a_2, const Version &b_);
		friend ::std::weak_ordering operator<=>(const Version &a_2, const Version &b_);
		::api::str debug() const;
	};
	struct Spot {
		::std::uint32_t x;
		::std::uint32_t y;
		friend bool operator==(const Spot &a_2, const Spot &b_);
		friend bool operator!=(const Spot &a_2, const Spot &b_);
		::api::str debug() const;
		static ::api::result<::api::Spot, ::api::str> deserialize(::api::Json deserializer);
	};
	struct Deprecated {
		bool on;
		[[deprecated]] ::std::uint32_t lower;
		bool deprecated;
		friend bool operator==(const Deprecated &a_2, const Deprecated &b_);
		friend bool operator!=(const Deprecated &a_2, const Deprecated &b_);
		::api::str debug() const;
		static Deprecated default_();
	};
	struct Dial {
		::std::uint64_t level;
		[[deprecated("keep the `Dial` from before the turn")]] ::std::uint64_t before;
		friend bool operator==(const Dial &a_2, const Dial &b_);
		friend bool operator!=(const Dial &a_2, const Dial &b_);
		::api::str debug() const;
		static Dial default_();
		::api::result<::api::Dial, ::api::Error> turn(::std::uint64_t by) const;
		[[deprecated("turn it by `LIMIT` with `Dial::turn`")]] ::api::Dial max() const;
	};
	struct [[deprecated("use `Dial`, whose 'level' is \"the same\" at $0\nand past it")]] Knob {
		::std::uint64_t level;
		friend bool operator==(const Knob &a_2, const Knob &b_);
		friend bool operator!=(const Knob &a_2, const Knob &b_);
		::api::str debug() const;
		static Knob default_();
		::std::uint64_t doubled() const;
	};
	struct Walk {
		::std::uint32_t taken;
		::api::str last;
		friend bool operator==(const Walk &a_2, const Walk &b_);
		friend bool operator!=(const Walk &a_2, const Walk &b_);
		::api::str debug() const;
		static Walk default_();
		::std::uint32_t step(::std::uint32_t n, ::rs::argument<::api::values::str, ::rs::str_view> last_);
		::rs::ref<::api::values::str> feed(::rs::ref<::api::values::str> text);
	};
	struct Cell {
		::std::uint32_t row;
		::std::uint32_t col;
		friend bool operator==(const Cell &a_2, const Cell &b_);
		friend bool operator!=(const Cell &a_2, const Cell &b_);
		::api::str debug() const;
	};
	struct Marks_Blank {
	};
	struct Marks_Cells {
		::std::vector<::api::Cell> _0;
	};
	struct Grid {
		::std::unordered_map<::api::str, ::std::uint32_t> named;
		::std::vector<::std::tuple<::api::Cell, ::std::uint32_t>> cells;
		::std::vector<::api::Cell> marked;
		::std::unordered_map<::std::uint32_t, ::std::vector<::std::tuple<::std::uint32_t, ::std::uint32_t>>> links;
		::std::vector<::std::vector<::std::tuple<::api::Cell, ::std::uint32_t>>> layers;
		::std::vector<::std::tuple<::api::Cell, double>> weights;
		::std::optional<::std::vector<::api::Cell>> spare;
		::std::optional<::api::option<::std::vector<::api::Cell>>> layered;
		::api::result<::std::vector<::api::Cell>, ::api::str> outcome;
		::std::tuple<::std::uint32_t, ::std::vector<::api::Cell>> pair;
		::std::vector<::api::Cell> path;
		::api::Marks marks;
		friend bool operator==(const Grid &a_2, const Grid &b_);
		friend bool operator!=(const Grid &a_2, const Grid &b_);
		::api::str debug() const;
	};
	struct Tagged {
		::std::uint32_t id;
		::api::str label;
		friend bool operator==(const Tagged &a_2, const Tagged &b_);
		friend bool operator!=(const Tagged &a_2, const Tagged &b_);
		friend bool operator<(const Tagged &a_2, const Tagged &b_);
		friend bool operator<=(const Tagged &a_2, const Tagged &b_);
		friend bool operator>(const Tagged &a_2, const Tagged &b_);
		friend bool operator>=(const Tagged &a_2, const Tagged &b_);
		friend ::std::weak_ordering operator<=>(const Tagged &a_2, const Tagged &b_);
		::api::str debug() const;
	};
	struct TaggedOuter {
		::api::Tagged tag;
		::std::uint32_t count;
		friend bool operator==(const TaggedOuter &a_2, const TaggedOuter &b_);
		friend bool operator!=(const TaggedOuter &a_2, const TaggedOuter &b_);
	};
	struct PathEntry {
		::api::path path;
		::std::uint32_t count;
		friend bool operator==(const PathEntry &a_2, const PathEntry &b_);
		friend bool operator!=(const PathEntry &a_2, const PathEntry &b_);
	};
	struct KeyFields {
		::std::vector<::api::path> paths;
		::std::vector<::std::tuple<::api::path, ::std::uint32_t>> names;
		::std::array<::std::uint32_t, 2> point;
		::std::vector<::api::Tagged> tags;
		::api::socket_addr address;
		::api::buf bytes;
		::api::duration elapsed;
		friend bool operator==(const KeyFields &a_2, const KeyFields &b_);
		friend bool operator!=(const KeyFields &a_2, const KeyFields &b_);
	};
	struct KeyRef {
		::api::CopyKey key;
		friend bool operator==(const KeyRef &a_2, const KeyRef &b_);
		friend bool operator!=(const KeyRef &a_2, const KeyRef &b_);
	};
	class Word {
		static ::api::Word fixed();
	};
	struct polar_Point {
		::std::uint8_t turns;
		::std::uint32_t distance;
		friend bool operator==(const polar_Point &a_2, const polar_Point &b_);
		friend bool operator!=(const polar_Point &a_2, const polar_Point &b_);
		::api::str debug() const;
	};
	struct polar_Turn {
		::std::uint8_t part;
		friend bool operator==(const polar_Turn &a_2, const polar_Turn &b_);
		friend bool operator!=(const polar_Turn &a_2, const polar_Turn &b_);
		::api::str debug() const;
	};
	struct macros_Streams {
		::std::uint8_t stdin_;
		::std::uint8_t stdout_;
		::std::uint8_t stderr_;
		::std::uint8_t errno_;
		friend bool operator==(const macros_Streams &a_2, const macros_Streams &b_);
		friend bool operator!=(const macros_Streams &a_2, const macros_Streams &b_);
		::api::str debug() const;
	};
	struct clash_Tone {
		::std::uint16_t hz;
		friend bool operator==(const clash_Tone &a_2, const clash_Tone &b_);
		friend bool operator!=(const clash_Tone &a_2, const clash_Tone &b_);
		::api::str debug() const;
	};
	struct clash_TONE {
		::std::uint8_t db;
		friend bool operator==(const clash_TONE &a_2, const clash_TONE &b_);
		friend bool operator!=(const clash_TONE &a_2, const clash_TONE &b_);
		::api::str debug() const;
	};
	struct clash_Span {
		::std::uint32_t width;
		friend bool operator==(const clash_Span &a_2, const clash_Span &b_);
		friend bool operator!=(const clash_Span &a_2, const clash_Span &b_);
		::api::str to_string() const;
		::api::str debug() const;
		::std::uint32_t width_() const;
		::api::str to_string_() const;
	};
	struct clash_Any {
		::api::str type_url;
		friend bool operator==(const clash_Any &a_2, const clash_Any &b_);
		friend bool operator!=(const clash_Any &a_2, const clash_Any &b_);
		::api::str debug() const;
	};
	struct clash_Break {
		::std::uint8_t _0;
		friend bool operator==(const clash_Break &a_2, const clash_Break &b_);
		friend bool operator!=(const clash_Break &a_2, const clash_Break &b_);
		::api::str debug() const;
		static ::api::clash_Break Sp();
		static ::api::clash_Break SP();
	};
	struct clash_Malformed {
		::std::uint8_t at;
		friend bool operator==(const clash_Malformed &a_2, const clash_Malformed &b_);
		friend bool operator!=(const clash_Malformed &a_2, const clash_Malformed &b_);
		::api::str to_string() const;
		::api::str debug() const;
		bool is(::std::uint8_t at_) const;
	};
	struct clash_Described {
		::std::uint8_t description;
		::std::uint8_t debug_description;
		friend bool operator==(const clash_Described &a_2, const clash_Described &b_);
		friend bool operator!=(const clash_Described &a_2, const clash_Described &b_);
		::api::str to_string() const;
		::api::str debug() const;
	};
	struct clash_Errno {
		::std::int32_t errno_;
		friend bool operator==(const clash_Errno &a_2, const clash_Errno &b_);
		friend bool operator!=(const clash_Errno &a_2, const clash_Errno &b_);
		::api::str debug() const;
		static ::api::clash_Errno NULL_();
	};
	struct clash_Escaped {
		::std::uint8_t new_;
		friend bool operator==(const clash_Escaped &a_2, const clash_Escaped &b_);
		friend bool operator!=(const clash_Escaped &a_2, const clash_Escaped &b_);
		::api::str debug() const;
		::std::uint8_t delete_(::std::uint8_t new_2, ::std::uint8_t new_3) const;
		::std::uint8_t delete_2() const;
	};
	struct clash_Underscored {
		::std::uint8_t new_;
		::std::uint8_t new_2;
		::std::uint8_t debug_;
		::std::uint8_t default_2;
		friend bool operator==(const clash_Underscored &a_2, const clash_Underscored &b_);
		friend bool operator!=(const clash_Underscored &a_2, const clash_Underscored &b_);
		::api::str debug() const;
		static clash_Underscored default_();
	};
	struct Core {
		::std::uint32_t id;
	};
	struct Rung {
		::std::uint64_t n;
		friend bool operator==(const Rung &a_2, const Rung &b_);
		friend bool operator!=(const Rung &a_2, const Rung &b_);
		friend bool operator<(const Rung &a_2, const Rung &b_);
		friend bool operator<=(const Rung &a_2, const Rung &b_);
		friend bool operator>(const Rung &a_2, const Rung &b_);
		friend bool operator>=(const Rung &a_2, const Rung &b_);
		friend ::std::weak_ordering operator<=>(const Rung &a_2, const Rung &b_);
		::api::str debug() const;
	};
	struct Choice_Empty {
	};
	struct Choice_Picked {
		::api::Mark _0;
	};
	struct Array_U8x4 {
		::std::uint8_t _0;
	};
	struct Platform_Wasm {
		::std::uint32_t bits;
	};
	struct Platform_Native {
		::std::uint32_t _0;
	};
	struct Placement_Anywhere {
	};
	struct Placement_Pinned {
		::api::Core _0;
	};
	struct Event_Moved {
		::api::Point _0;
	};
	struct Event_Named {
		::api::str name;
	};
	struct Event_Done {
	};
	struct Clash_Point {
		::api::Point _0;
	};
	struct Clash_Shape {
		::api::Shape _0;
	};
	struct Clash_Event {
		::api::Event _0;
	};
	struct Clash_Double {
		double _0;
	};
	struct Clash_Float {
		float _0;
	};
	struct Clash_String {
		::api::str _0;
	};
	struct Clash_Int {
		::std::int32_t _0;
	};
	struct Clash_Boolean {
		bool _0;
	};
	struct Clash_Native {
		::std::uint32_t _0;
	};
	struct Clash_Bytes {
		::api::buf _0;
	};
	struct Clash_Any {
	};
	struct Clash_Unit {
	};
	struct Clash_Waker {
	};
	struct Clash_Mut {
	};
	struct Clash_Pair {
		::std::uint8_t _0;
		::std::uint8_t _1;
	};
	struct Clash_Stamp {
		::std::int64_t _0;
	};
	struct Clash_Moment {
		::api::Moment _0;
	};
	struct Stage_Init {
		::std::uint32_t _0;
	};
	struct Stage_Done {
	};
	struct Error_Underflow {
		::std::uint64_t by;
	};
	struct Error_Overflow {
	};
	struct Badging_Blank {
	};
	struct Badging_Badge {
		::api::Badge _0;
	};
	struct Labelled_Tagged {
		::std::uint32_t tag;
	};
	struct Labelled_Bare {
	};
	struct b_One {
	};
	struct b_Two {
		::std::uint8_t _0;
	};
	struct Builtin_Any {
		::std::vector<::std::int32_t> _0;
	};
	struct Builtin_Boolean {
		double _0;
	};
	struct Builtin_Int {
		double _0;
	};
	struct Builtin_Native {
		double _0;
	};
	struct Rank_Unranked {
	};
	struct Rank_Ranked {
		::std::uint8_t compare;
		::std::uint8_t partial_compare;
		::std::uint8_t compare_to;
		::std::uint8_t partial_compare_to;
	};
	struct Lamp_Off {
	};
	struct Lamp_On {
		::std::uint8_t level;
	};
	struct TagChoice_Left {
		::std::uint32_t _0;
	};
	struct TagChoice_Right {
		::std::uint32_t _0;
	};
	struct clash_Candidate_None {
	};
	struct clash_Candidate_Match {
		::std::uint8_t _0;
	};
	struct clash_Tag_Application {
		::std::uint32_t number;
	};
	struct clash_Tag_Private {
		::std::uint32_t number;
	};
	struct clash_Change_Set {
		::std::uint8_t new_;
		::std::uint8_t new_2;
	};
	struct clash_Change_Clear {
	};
	struct clash_Tank_TOutput {
		::std::uint8_t _0;
	};
	struct clash_Tank_Empty {
	};
	struct clash_Shift_Up {
		::std::uint8_t _0;
	};
	struct clash_Shift_Down {
	};
	struct clash_Shift_Tag {
		::std::uint8_t _0;
	};
	namespace values {
		class ByteFields {
			explicit ByteFields(const ::api::ByteFields &v);
			::rs::ref<ByteFields> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<ByteFields> as_ref() const && = delete;
			::rs::ref_mut<ByteFields> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::ByteFields clone() const;
		};
		class Clash {
			explicit Clash(const ::api::Clash &v);
			::rs::ref<Clash> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Clash> as_ref() const && = delete;
			::rs::ref_mut<Clash> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Clash clone() const;
		};
		class Event {
			explicit Event(const ::api::Event &v);
			::rs::ref<Event> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Event> as_ref() const && = delete;
			::rs::ref_mut<Event> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Event clone() const;
		};
		class Extent {
			explicit Extent(const ::api::Extent &v);
			::rs::ref<Extent> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Extent> as_ref() const && = delete;
			::rs::ref_mut<Extent> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Extent clone() const;
		};
		class Hits {
			explicit Hits(const ::api::Hits &v);
			::rs::ref<Hits> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Hits> as_ref() const && = delete;
			::rs::ref_mut<Hits> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Hits clone() const;
		};
		class Label {
			explicit Label(const ::api::Label &v);
			::rs::ref<Label> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Label> as_ref() const && = delete;
			::rs::ref_mut<Label> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Label clone() const;
		};
		class Lamp {
			explicit Lamp(const ::api::Lamp &v);
			::rs::ref<Lamp> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Lamp> as_ref() const && = delete;
			::rs::ref_mut<Lamp> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Lamp clone() const;
		};
		class Packet {
			explicit Packet(const ::api::Packet &v);
			::rs::ref<Packet> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Packet> as_ref() const && = delete;
			::rs::ref_mut<Packet> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Packet clone() const;
		};
		class Parcel {
			explicit Parcel(::api::Parcel &&v);
			::rs::ref<Parcel> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Parcel> as_ref() const && = delete;
			::rs::ref_mut<Parcel> as_mut() & RUST2_FFI_LIFETIMEBOUND;
		};
		class Peer {
			explicit Peer(const ::api::Peer &v);
			::rs::ref<Peer> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Peer> as_ref() const && = delete;
			::rs::ref_mut<Peer> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Peer clone() const;
		};
		class Point {
			explicit Point(const ::api::Point &v);
			::rs::ref<Point> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Point> as_ref() const && = delete;
			::rs::ref_mut<Point> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Point clone() const;
		};
		class Reading {
			explicit Reading(const ::api::Reading &v);
			::rs::ref<Reading> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Reading> as_ref() const && = delete;
			::rs::ref_mut<Reading> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Reading clone() const;
		};
		class Regs {
			explicit Regs(const ::api::Regs &v);
			::rs::ref<Regs> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Regs> as_ref() const && = delete;
			::rs::ref_mut<Regs> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Regs clone() const;
		};
		class Score {
			explicit Score(const ::api::Score &v);
			::rs::ref<Score> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Score> as_ref() const && = delete;
			::rs::ref_mut<Score> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Score clone() const;
		};
		class Seat {
			explicit Seat(::api::Seat &&v);
			::rs::ref<Seat> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Seat> as_ref() const && = delete;
			::rs::ref_mut<Seat> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Seat clone() const;
		};
		class Span {
			explicit Span(const ::api::Span &v);
			::rs::ref<Span> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Span> as_ref() const && = delete;
			::rs::ref_mut<Span> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Span clone() const;
		};
		class Stamped {
			explicit Stamped(const ::api::Stamped &v);
			::rs::ref<Stamped> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Stamped> as_ref() const && = delete;
			::rs::ref_mut<Stamped> as_mut() & RUST2_FFI_LIFETIMEBOUND;
		};
		class Walk {
			explicit Walk(const ::api::Walk &v);
			::rs::ref<Walk> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Walk> as_ref() const && = delete;
			::rs::ref_mut<Walk> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Walk clone() const;
		};
		class Weighted {
			explicit Weighted(const ::api::Weighted &v);
			::rs::ref<Weighted> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Weighted> as_ref() const && = delete;
			::rs::ref_mut<Weighted> as_mut() & RUST2_FFI_LIFETIMEBOUND;
		};
		class Window {
			explicit Window(const ::api::Window &v);
			::rs::ref<Window> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Window> as_ref() const && = delete;
			::rs::ref_mut<Window> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Window clone() const;
		};
		class Word {
			explicit Word(const ::api::Word &v);
			::rs::ref<Word> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<Word> as_ref() const && = delete;
			::rs::ref_mut<Word> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::api::Word clone() const;
		};
		class hash_set_PathEntry {
			explicit hash_set_PathEntry(const ::std::vector<::api::PathEntry> &v);
			::rs::ref<hash_set_PathEntry> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<hash_set_PathEntry> as_ref() const && = delete;
		};
		class option_Reading {
			explicit option_Reading(const ::std::optional<::api::Reading> &v);
			::rs::ref<option_Reading> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<option_Reading> as_ref() const && = delete;
			::rs::ref_mut<option_Reading> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::std::optional<::api::Reading> clone() const;
		};
		class set_Rung {
			explicit set_Rung(const ::std::vector<::api::Rung> &v);
			::rs::ref<set_Rung> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<set_Rung> as_ref() const && = delete;
			::std::vector<::api::Rung> clone() const;
		};
		class slice_ByteFields {
			explicit slice_ByteFields(const ::std::vector<::api::ByteFields> &v);
			::rs::ref<slice_ByteFields> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_ByteFields> as_ref() const && = delete;
			::std::vector<::api::ByteFields> clone() const;
		};
		class slice_Fudged {
			explicit slice_Fudged(::std::vector<::api::Fudged> &&v);
			::rs::ref<slice_Fudged> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_Fudged> as_ref() const && = delete;
			::std::vector<::api::Fudged> clone() const;
		};
		class slice_Label {
			explicit slice_Label(const ::std::vector<::api::Label> &v);
			::rs::ref<slice_Label> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_Label> as_ref() const && = delete;
			::std::vector<::api::Label> clone() const;
		};
		class slice_Point {
			explicit slice_Point(const ::std::vector<::api::Point> &v);
			::rs::ref<slice_Point> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_Point> as_ref() const && = delete;
			::std::vector<::api::Point> clone() const;
		};
		class slice_Seat {
			explicit slice_Seat(::std::vector<::api::Seat> &&v);
			::rs::ref<slice_Seat> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_Seat> as_ref() const && = delete;
			::std::vector<::api::Seat> clone() const;
		};
		class slice_Ticket {
			explicit slice_Ticket(const ::std::vector<::api::Ticket> &v);
			::rs::ref<slice_Ticket> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_Ticket> as_ref() const && = delete;
			::std::vector<::api::Ticket> clone() const;
		};
		class vec_Point {
			explicit vec_Point(const ::std::vector<::api::Point> &v);
			::rs::ref<vec_Point> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<vec_Point> as_ref() const && = delete;
			::std::vector<::api::Point> clone() const;
		};
	}
	inline bool operator==(const Stamp &a_2, const Stamp &b_);
	inline bool operator<(const Stamp &a_2, const Stamp &b_);
	inline bool operator<=(const Stamp &a_2, const Stamp &b_);
	inline bool operator>(const Stamp &a_2, const Stamp &b_);
	inline bool operator>=(const Stamp &a_2, const Stamp &b_);
	inline ::std::weak_ordering operator<=>(const Stamp &a_2, const Stamp &b_);
	inline bool operator==(const IdKey &a_2, const IdKey &b_);
	inline bool operator==(const Point &a_2, const Point &b_);
	inline bool operator==(const Label &a_2, const Label &b_);
	inline bool operator==(const Note &a_2, const Note &b_);
	inline bool operator==(const Reading &a_2, const Reading &b_);
	inline bool operator==(const Packaged &a_2, const Packaged &b_);
	inline bool operator==(const Atlas &a_2, const Atlas &b_);
	inline bool operator==(const Span &a_2, const Span &b_);
	inline bool operator==(const Window &a_2, const Window &b_);
	inline bool operator==(const Ticket &a_2, const Ticket &b_);
	inline bool operator==(const Seat &a_2, const Seat &b_);
	inline bool operator==(const Moment &a_2, const Moment &b_);
	inline bool operator==(const LongArray &a_2, const LongArray &b_);
	inline bool operator==(const JvmField &a_2, const JvmField &b_);
	inline bool operator==(const JvmStatic &a_2, const JvmStatic &b_);
	inline bool operator==(const OptIn &a_2, const OptIn &b_);
	inline bool operator==(const Wide &a_2, const Wide &b_);
	inline bool operator==(const Clocked &a_2, const Clocked &b_);
	inline bool operator==(const Rated &a_2, const Rated &b_);
	inline bool operator==(const Hits &a_2, const Hits &b_);
	inline bool operator==(const Regs &a_2, const Regs &b_);
	inline bool operator==(const Extent &a_2, const Extent &b_);
	inline bool operator==(const Badged &a_2, const Badged &b_);
	inline bool operator==(const Loose &a_2, const Loose &b_);
	inline bool operator==(const PlainFields &a_2, const PlainFields &b_);
	inline bool operator==(const Pair_Size_u8 &a_2, const Pair_Size_u8 &b_);
	inline bool operator==(const Pair_non_zero_u16 &a_2, const Pair_non_zero_u16 &b_);
	inline bool operator==(const Pair_u32 &a_2, const Pair_u32 &b_);
	inline bool operator==(const Pair_u8_Size &a_2, const Pair_u8_Size &b_);
	inline bool operator==(const Right_u8 &a_2, const Right_u8 &b_);
	inline bool operator==(const Left_Right_u8 &a_2, const Left_Right_u8 &b_);
	inline bool operator==(const Left_u8 &a_2, const Left_u8 &b_);
	inline bool operator==(const Right_Left_u8 &a_2, const Right_Left_u8 &b_);
	inline bool operator==(const Inner_u8 &a_2, const Inner_u8 &b_);
	inline bool operator==(const Boxed_u16 &a_2, const Boxed_u16 &b_);
	inline bool operator==(const Boxed_u8 &a_2, const Boxed_u8 &b_);
	inline bool operator==(const LogCount &a_2, const LogCount &b_);
	inline bool operator==(const Wrap_u32 &a_2, const Wrap_u32 &b_);
	inline bool operator==(const PolarTurn &a_2, const PolarTurn &b_);
	inline bool operator==(const Peer &a_2, const Peer &b_);
	inline bool operator==(const Shadowed &a_2, const Shadowed &b_);
	inline bool operator==(const Numbers &a_2, const Numbers &b_);
	inline bool operator==(const Measure &a_2, const Measure &b_);
	inline bool operator==(const Limits_bytes &a_2, const Limits_bytes &b_);
	inline bool operator==(const Limits_duration &a_2, const Limits_duration &b_);
	inline bool operator==(const Page &a_2, const Page &b_);
	inline bool operator==(const Booth &a_2, const Booth &b_);
	inline bool operator==(const Cancelled &a_2, const Cancelled &b_);
	inline bool operator==(const StartSeekable &a_2, const StartSeekable &b_);
	inline bool operator==(const DoubleArray &a_2, const DoubleArray &b_);
	inline bool operator==(const a &a_2, const a &b_);
	inline bool operator==(const Qualifiers &a_2, const Qualifiers &b_);
	inline bool operator==(const Version &a_2, const Version &b_);
	inline bool operator<(const Version &a_2, const Version &b_);
	inline bool operator<=(const Version &a_2, const Version &b_);
	inline bool operator>(const Version &a_2, const Version &b_);
	inline bool operator>=(const Version &a_2, const Version &b_);
	inline ::std::weak_ordering operator<=>(const Version &a_2, const Version &b_);
	inline bool operator==(const Spot &a_2, const Spot &b_);
	inline bool operator==(const Deprecated &a_2, const Deprecated &b_);
	inline bool operator==(const Dial &a_2, const Dial &b_);
	inline bool operator==(const Knob &a_2, const Knob &b_);
	inline bool operator==(const Walk &a_2, const Walk &b_);
	inline bool operator==(const Cell &a_2, const Cell &b_);
	inline bool operator==(const ::api::Marks &a_2, const ::api::Marks &b_);
	inline bool operator!=(const ::api::Marks &a_2, const ::api::Marks &b_);
	inline ::api::str Marks_debug(const ::api::Marks &self);
	inline bool operator==(const Grid &a_2, const Grid &b_);
	inline bool operator==(const Tagged &a_2, const Tagged &b_);
	inline bool operator<(const Tagged &a_2, const Tagged &b_);
	inline bool operator<=(const Tagged &a_2, const Tagged &b_);
	inline bool operator>(const Tagged &a_2, const Tagged &b_);
	inline bool operator>=(const Tagged &a_2, const Tagged &b_);
	inline ::std::weak_ordering operator<=>(const Tagged &a_2, const Tagged &b_);
	inline bool operator==(const TaggedOuter &a_2, const TaggedOuter &b_);
	inline bool operator==(const PathEntry &a_2, const PathEntry &b_);
	inline bool operator==(const KeyFields &a_2, const KeyFields &b_);
	inline bool operator==(const KeyRef &a_2, const KeyRef &b_);
	inline bool operator==(const polar_Point &a_2, const polar_Point &b_);
	inline bool operator==(const polar_Turn &a_2, const polar_Turn &b_);
	inline bool operator==(const macros_Streams &a_2, const macros_Streams &b_);
	inline bool operator==(const clash_Tone &a_2, const clash_Tone &b_);
	inline bool operator==(const clash_TONE &a_2, const clash_TONE &b_);
	inline bool operator==(const clash_Span &a_2, const clash_Span &b_);
	inline bool operator==(const clash_Any &a_2, const clash_Any &b_);
	inline bool operator==(const clash_Break &a_2, const clash_Break &b_);
	inline bool operator==(const clash_Malformed &a_2, const clash_Malformed &b_);
	inline bool operator==(const clash_Described &a_2, const clash_Described &b_);
	inline bool operator==(const clash_Errno &a_2, const clash_Errno &b_);
	inline bool operator==(const clash_Escaped &a_2, const clash_Escaped &b_);
	inline bool operator==(const clash_Underscored &a_2, const clash_Underscored &b_);
	inline bool operator==(const Rung &a_2, const Rung &b_);
	inline bool operator<(const Rung &a_2, const Rung &b_);
	inline bool operator<=(const Rung &a_2, const Rung &b_);
	inline bool operator>(const Rung &a_2, const Rung &b_);
	inline bool operator>=(const Rung &a_2, const Rung &b_);
	inline ::std::weak_ordering operator<=>(const Rung &a_2, const Rung &b_);
	inline bool operator==(::api::Shape a_2, ::api::Shape b_);
	inline bool operator!=(::api::Shape a_2, ::api::Shape b_);
	inline ::api::str Shape_debug(::api::Shape self);
	inline ::std::optional<::api::Shape> Shape_value_of(::rs::argument<::api::values::str, ::rs::str_view> name);
	inline ::std::vector<::api::Shape> Shape_ALL();
	inline ::std::array<::api::Shape, 2> Shape_BOTH();
	inline bool operator==(const ::api::Event &a_2, const ::api::Event &b_);
	inline bool operator!=(const ::api::Event &a_2, const ::api::Event &b_);
	inline ::api::str Event_debug(const ::api::Event &self);
	inline bool operator==(const ::api::Clash &a_2, const ::api::Clash &b_);
	inline bool operator!=(const ::api::Clash &a_2, const ::api::Clash &b_);
	inline ::api::str Clash_debug(const ::api::Clash &self);
	inline ::std::optional<::api::Point> Clash_point(const ::api::Clash &self);
	inline ::api::Clash Clash_of(double value);
	inline ::api::buf Clash_bytes(const ::api::Clash &self);
	inline ::api::Reading Clash_reading(const ::api::Clash &self, ::std::uint32_t kotlin);
	inline ::std::vector<::std::vector<::std::uint32_t>> Clash_listed(::api::slice<::std::uint32_t> java, const ::rs::ref_mut<::api::values::u32> &kotlin);
	template <class F0> inline ::api::Clash_after_future Clash_after(F0 first, double kotlin);
	inline ::api::buf Clash_joined(const ::api::Clash &self, ::rs::argument<::api::values::slice_u8, ::rs::view> lent, ::api::input owned, ::std::optional<::api::input> maybe);
	inline ::api::Clash_tagged_future Clash_tagged(const ::api::Clash &self, ::rs::ref<::api::values::str> tag);
	inline ::api::Stamp Clash_stamp(const ::api::Clash &self, ::std::uint64_t kotlin);
	inline ::api::Moment Clash_moment(const ::api::Clash &self, ::std::uint64_t kotlin);
	inline ::api::Clash Clash_at(const ::api::Point &api);
	inline ::api::str Clash_describe(const ::api::Clash &self, ::rs::argument<::api::values::str, ::rs::str_view> text, ::std::uint32_t n, ::api::Shape shape, const ::rs::ref_mut<::api::values::u32> &out);
	inline bool operator==(const ::api::Stage &a_2, const ::api::Stage &b_);
	inline bool operator!=(const ::api::Stage &a_2, const ::api::Stage &b_);
	inline ::api::str Stage_debug(const ::api::Stage &self);
	inline bool operator==(const ::api::Error &a_2, const ::api::Error &b_);
	inline bool operator!=(const ::api::Error &a_2, const ::api::Error &b_);
	inline ::api::str Error_to_string(const ::api::Error &self);
	inline ::api::str Error_debug(const ::api::Error &self);
	inline bool operator==(::api::Status_2 a_2, ::api::Status_2 b_);
	inline bool operator!=(::api::Status_2 a_2, ::api::Status_2 b_);
	inline ::api::str Status_2_debug(::api::Status_2 self);
	inline Badging Badging_default();
	inline ::std::optional<::api::Badge> Badging_badge(const ::api::Badging &self);
	inline bool Badging_on_own_thread(const ::api::Badging &self);
	inline ::api::Local Badging_local(const ::api::Badging &self);
	inline bool operator==(const ::api::Labelled &a_2, const ::api::Labelled &b_);
	inline bool operator!=(const ::api::Labelled &a_2, const ::api::Labelled &b_);
	inline ::api::str Labelled_debug(const ::api::Labelled &self);
	inline bool operator==(::api::Family a_2, ::api::Family b_);
	inline bool operator!=(::api::Family a_2, ::api::Family b_);
	inline ::api::str Family_debug(::api::Family self);
	inline bool operator==(::api::VecClashTone a_2, ::api::VecClashTone b_);
	inline bool operator!=(::api::VecClashTone a_2, ::api::VecClashTone b_);
	inline ::api::str VecClashTone_debug(::api::VecClashTone self);
	inline bool operator==(const ::api::b &a_2, const ::api::b &b_);
	inline bool operator!=(const ::api::b &a_2, const ::api::b &b_);
	inline ::api::str b_debug(const ::api::b &self);
	inline bool operator==(const ::api::Builtin &a_2, const ::api::Builtin &b_);
	inline bool operator!=(const ::api::Builtin &a_2, const ::api::Builtin &b_);
	inline bool operator==(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline bool operator!=(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline bool operator<(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline bool operator<=(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline bool operator>(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline bool operator>=(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline ::std::weak_ordering operator<=>(const ::api::Rank &a_2, const ::api::Rank &b_);
	inline ::api::str Rank_debug(const ::api::Rank &self);
	inline bool operator==(::api::Tier a_2, ::api::Tier b_);
	inline bool operator!=(::api::Tier a_2, ::api::Tier b_);
	inline bool operator<(::api::Tier a_2, ::api::Tier b_);
	inline bool operator<=(::api::Tier a_2, ::api::Tier b_);
	inline bool operator>(::api::Tier a_2, ::api::Tier b_);
	inline bool operator>=(::api::Tier a_2, ::api::Tier b_);
	inline ::std::weak_ordering operator<=>(::api::Tier a_2, ::api::Tier b_);
	inline ::api::str Tier_debug(::api::Tier self);
	inline bool operator==(const ::api::Lamp &a_2, const ::api::Lamp &b_);
	inline bool operator!=(const ::api::Lamp &a_2, const ::api::Lamp &b_);
	inline ::api::str Lamp_debug(const ::api::Lamp &self);
	inline bool Lamp_toggle(::api::Lamp &self);
	inline bool operator==(const ::api::TagChoice &a_2, const ::api::TagChoice &b_);
	inline bool operator!=(const ::api::TagChoice &a_2, const ::api::TagChoice &b_);
	inline bool operator==(::api::TagAlias a_2, ::api::TagAlias b_);
	inline bool operator!=(::api::TagAlias a_2, ::api::TagAlias b_);
	inline bool operator==(const ::api::clash_Candidate &a_2, const ::api::clash_Candidate &b_);
	inline bool operator!=(const ::api::clash_Candidate &a_2, const ::api::clash_Candidate &b_);
	inline ::api::str clash_Candidate_debug(const ::api::clash_Candidate &self);
	inline bool operator==(::api::clash_Level a_2, ::api::clash_Level b_);
	inline bool operator!=(::api::clash_Level a_2, ::api::clash_Level b_);
	inline ::api::str clash_Level_debug(::api::clash_Level self);
	inline clash_Level clash_Level_default();
	inline ::std::uint8_t clash_Level_index(::api::clash_Level self);
	inline bool operator==(const ::api::clash_Tag &a_2, const ::api::clash_Tag &b_);
	inline bool operator!=(const ::api::clash_Tag &a_2, const ::api::clash_Tag &b_);
	inline ::api::str clash_Tag_debug(const ::api::clash_Tag &self);
	inline ::std::uint32_t clash_Tag_number(const ::api::clash_Tag &self);
	inline bool operator==(::api::clash_Op a_2, ::api::clash_Op b_);
	inline bool operator!=(::api::clash_Op a_2, ::api::clash_Op b_);
	inline ::api::str clash_Op_debug(::api::clash_Op self);
	inline bool operator==(const ::api::clash_Change &a_2, const ::api::clash_Change &b_);
	inline bool operator!=(const ::api::clash_Change &a_2, const ::api::clash_Change &b_);
	inline ::api::str clash_Change_debug(const ::api::clash_Change &self);
	inline bool operator==(const ::api::clash_Tank &a_2, const ::api::clash_Tank &b_);
	inline bool operator!=(const ::api::clash_Tank &a_2, const ::api::clash_Tank &b_);
	inline ::api::str clash_Tank_debug(const ::api::clash_Tank &self);
	template <class F0> inline ::api::clash_Tank_awaited_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> clash_Tank_awaited(F0 future_);
	inline bool operator==(const ::api::clash_Shift_ &a_2, const ::api::clash_Shift_ &b_);
	inline bool operator!=(const ::api::clash_Shift_ &a_2, const ::api::clash_Shift_ &b_);
	inline ::api::str clash_Shift_debug(const ::api::clash_Shift_ &self);
	inline bool has_text(const ::api::Note &note);
	inline ::std::uint64_t marked(const ::api::Mark &api_marked);
	inline ::std::optional<::api::Reading> reading(::std::uint32_t n);
	inline ::api::str reading_debug(::std::uint32_t n);
	inline ::std::optional<::api::Reading> reading_echo(const ::std::optional<::api::Reading> &reading);
	inline void reading_bump(const ::rs::ref_mut<::api::values::option_Reading> &reading);
	template <class F0> inline ::api::after_counter_future after_counter(::rs::ref<::api::Counter> counter, F0 first);
	inline ::api::Stage advance(const ::api::Stage &stage);
	inline ::std::tuple<::api::Counter, ::std::vector<::std::tuple<::std::uint32_t, ::api::str>>> names_sorted(::std::tuple<::api::Counter, ::std::unordered_map<::std::uint32_t, ::api::str>> named);
	inline ::std::optional<::std::tuple<::api::Counter, ::std::vector<::std::tuple<::std::uint32_t, ::api::str>>>> names_listed(::std::optional<::std::tuple<::api::Counter, ::std::vector<::std::tuple<::std::uint32_t, ::api::str>>>> named);
	inline ::std::tuple<::std::uint32_t, ::std::tuple<::std::uint32_t, ::api::Counter>, ::api::Counter> regroup(::std::tuple<::api::Counter, ::std::tuple<::api::Counter, ::std::uint32_t>> outer);
	inline ::std::tuple<::api::Counter> only(::api::Counter counter);
	inline ::std::tuple<::std::uint8_t, ::std::int16_t, ::std::uint32_t, ::std::uint64_t> widths(::std::uint64_t n);
	inline ::api::result<::std::tuple<::std::uint64_t, ::std::uint64_t>, ::api::Error> divide(::std::uint64_t a_2, ::std::uint64_t b_);
	inline ::api::result<::std::tuple<::std::uint32_t, ::std::uint32_t>, ::api::Error> corner(bool unit_);
	inline ::api::corner_later_future corner_later();
	inline ::std::optional<::std::tuple<::std::uint8_t, ::std::int16_t, ::std::uint32_t, ::std::uint64_t>> spread(::std::uint64_t n);
	inline ::std::optional<::std::tuple<::std::size_t, ::std::size_t>> find(::rs::argument<::api::values::slice_u8, ::rs::view> haystack, ::rs::argument<::api::values::slice_u8, ::rs::view> needle);
	inline ::std::vector<::std::tuple<::api::str, ::api::Shape, ::api::Point>> rows(::rs::argument<::api::values::slice_Point, const ::std::vector<::api::Point> &> points);
	inline ::api::result<::std::uint16_t, ::api::str> port(::rs::argument<::api::values::str, ::rs::str_view> text);
	inline ::std::uint32_t span(::std::uint32_t start, ::std::uint32_t end);
	inline ::std::tuple<::std::tuple<::std::uint32_t, ::std::uint32_t>, ::std::tuple<::std::uint32_t, ::std::uint32_t>> halves(::rs::argument<::api::values::Span, const ::api::Span &> span);
	inline ::std::optional<::std::tuple<::std::optional<::std::uint32_t>>> doubled(const ::std::optional<::std::tuple<::std::optional<::std::uint32_t>>> &value);
	inline ::std::optional<::std::tuple<::api::str>> title(bool formal);
	inline ::std::optional<::std::tuple<::api::str>> named(::rs::argument<::api::values::str, ::rs::str_view> name);
	inline ::rs::ref<::api::values::tuple_vec_u8> lent_back(::rs::ref<::api::values::tuple_vec_u8> value);
	inline ::std::tuple<::api::buf> boxed_tuple(::api::input bytes);
	inline ::std::tuple<::std::uint32_t, ::api::str> swapped(const ::std::tuple<::api::str_view, ::std::uint32_t> &pair);
	inline bool lasting(const ::api::Draft &draft);
	inline ::std::uint32_t stored(::api::Receipt receipt);
	inline ::std::uint32_t tallied(::api::Receipt receipt);
	inline ::std::uint32_t summed_up_Receipt(::api::Receipt totaled);
	inline ::std::uint32_t erased(::api::Receipt receipt);
	inline ::api::Name longer(::api::Name a_2, ::rs::ref<::api::Name> b_);
	inline ::api::Name unnamed();
	inline ::std::uint64_t total(const ::api::range_u64 &range);
	inline ::std::uint32_t reach(::std::uint32_t start, ::std::uint32_t end);
	inline ::std::optional<::api::u128> scaled(::api::u128 v, ::std::uint64_t by);
	inline ::api::Batch_2 pair();
	inline ::std::uint64_t drain_4(const ::rs::ref_mut<::api::Batch> &batch);
	inline ::std::uint64_t drain_2(const ::rs::ref_mut<::api::Batch_2> &batch);
	inline ::std::size_t capacities_4_4(::rs::ref<::api::Batch> a_2, ::rs::ref<::api::Batch> b_);
	inline ::std::size_t capacities_4_2(::rs::ref<::api::Batch> a_2, ::rs::ref<::api::Batch_2> b_);
	inline ::std::size_t capacities_2_4(::rs::ref<::api::Batch_2> a_2, ::rs::ref<::api::Batch> b_);
	inline ::std::size_t capacities_2_2(::rs::ref<::api::Batch_2> a_2, ::rs::ref<::api::Batch_2> b_);
	inline ::api::fill_4_future fill_4(const ::rs::ref_mut<::api::Batch> &batch, ::std::uint32_t v);
	inline ::api::fill_2_future fill_2(const ::rs::ref_mut<::api::Batch_2> &batch, ::std::uint32_t v);
	inline ::api::range_u64 widen(const ::api::range_u64 &range, ::std::uint64_t by);
	inline ::api::range_usize indices(::std::size_t len);
	inline ::api::bound_isize beyond(::std::ptrdiff_t n);
	inline ::std::size_t count(const ::api::bounds_u64 &range);
	inline ::api::bound_u64 end(::std::uint64_t limit);
	inline ::std::tuple<::api::bound_u64, ::api::bound_u64> ends(::std::uint64_t limit);
	inline ::api::result<::std::uint64_t, ::api::bounds_u64> below(::std::uint64_t n, ::std::uint64_t limit);
	template <class F0> inline ::api::drive_future drive(const ::api::Moment &start, F0 &&poll);
	template <class F0> inline ::api::str made(::std::uint32_t n, F0 &&make);
	inline ::std::vector<::std::tuple<::api::str, ::api::Ticket>> tickets(const ::api::items<::std::tuple<::api::str_view, ::api::Ticket>> &entries);
	template <class F0> inline ::api::Ticket reissue(const ::api::Ticket &ticket, F0 &&swap);
	template <class F0> inline ::api::Ticket reissue_lent(const ::api::Ticket &ticket, F0 &&swap);
	inline ::api::Seat seat(const ::api::Mark &mark, ::std::uint32_t row);
	inline ::std::optional<::rs::ref<::api::values::Seat>> front_seat(::rs::ref<::api::values::slice_Seat> seats);
	inline ::std::uint64_t admit(::std::tuple<::api::Counter, ::api::Mark, ::api::Seat, ::api::Choice> entry);
	inline ::std::uint64_t choose(const ::api::Choice &choice);
	inline ::std::uint64_t heft(const ::std::tuple<::api::Mark, ::api::view> &marked, ::rs::ref<::api::values::Parcel> lent, ::std::tuple<::api::Counter, ::api::view> moved);
	inline ::api::result<::std::uint64_t, ::api::str> spend(::api::Counter e, ::api::Counter it);
	inline bool is_kept(::api::Status_2 status);
	template <class F0> inline ::api::result<void, ::api::str> attempt(F0 &&check);
	template <class F0> inline ::api::result<::std::tuple<::api::buf, ::std::uint64_t>, ::api::IoError> tail(F0 &file, ::std::uint64_t len);
	template <class F0> inline ::api::result<::std::uint64_t, ::api::IoError> seek_to(F0 &file, ::std::uint64_t at);
	inline ::api::halved_future halved(::std::uint32_t n);
	inline ::api::yielded_future yielded(::std::uint32_t value);
	template <class F0> inline ::api::after_future after(F0 first, ::std::uint32_t value);
	template <class F0> inline ::api::awaited_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> awaited(F0 future_);
	template <class F0> inline ::api::awaited_send_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> awaited_send(F0 future_);
	template <class F0> inline ::api::widened_future widened(F0 future_);
	template <class F0> inline ::api::quoted_future quoted(F0 future_);
	template <class F0> inline ::api::located_future located(F0 future_);
	template <class F0> inline ::api::adopted_future adopted(F0 future_);
	template <class F0> inline ::api::placed_future placed(F0 future_);
	template <class F0> inline ::api::verified_future verified(F0 future_);
	template <class F0> inline ::api::framed_future framed(F0 future_);
	template <class F0> inline ::api::chunked_future chunked(F0 future_);
	template <class F0> inline ::api::spanned_future spanned(F0 future_);
	template <class F0> inline ::api::gauged_future gauged(F0 future_);
	template <class F0> inline ::api::started_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> started(F0 future_);
	inline ::std::uint32_t starts();
	template <class F0> inline ::api::labeled_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> labeled(::rs::ref<::api::values::str> label, F0 future_);
	template <class F0, class F1> inline ::api::both_future<::api::detail::payload_t<F1>, (::api::detail::payload_throws<F1>)> both(F0 first, F1 second);
	template <class F0> inline ::api::consume_future consume(F0 future_);
	template <class F0> inline ::api::within_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> within(::std::uint32_t polls, F0 future_);
	template <class F0> inline ::api::within_at_future<::api::detail::payload_t<F0>, (::api::detail::payload_throws<F0>)> within_at(const ::api::Stamp &now, const ::api::Stamp &deadline, F0 future_);
	inline ::api::result<::api::Stamp, ::api::Stamp> past(const ::api::Stamp &at, const ::api::Stamp &deadline);
	inline ::api::result<::std::uint32_t, ::std::uint32_t> odd(::std::uint32_t n);
	inline ::api::result<::api::Moment, ::api::str> moment_at(::std::uint64_t ticks, ::std::uint64_t rate);
	inline ::api::result<::api::Stamp, ::api::str> stamp_at(::std::uint64_t millis);
	template <class F0> inline ::api::Moment shifted(const ::api::Moment &moment, F0 &&shift);
	inline ::std::uint32_t jvm_sum(const ::api::JvmField &field, const ::api::JvmStatic &method, const ::api::OptIn &opt);
	inline ::api::Clocked clocked_after(const ::api::Clocked &clocked, ::std::uint64_t ticks);
	inline ::std::uint32_t emit(::std::unique_ptr<::api::Log> log, ::api::input lines);
	inline ::std::uint32_t sensed(::std::unique_ptr<::api::Sensor> sensor);
	template <class F0> inline ::api::counted_future counted(::std::uint32_t n, F0 &&count);
	template <class F0> inline ::std::uint32_t filter(::api::input lines, F0 &&keep);
	inline ::api::log_later_future log_later(::std::unique_ptr<::api::Log> log);
	inline ::std::uint32_t log_counts(::std::unique_ptr<::api::Log> log, ::std::uint8_t level, ::rs::ref<::api::Counter> counter, ::std::vector<::api::Counter> more);
	inline bool on_first_thread();
	inline ::std::uint32_t locals_dropped();
	inline bool badges_on_own_thread(const ::std::vector<::api::Badged> &badges);
	inline ::std::optional<::std::uint32_t> badges_held(const ::std::optional<::std::vector<::api::Badged>> &badges);
	inline bool badged_fill(::std::optional<::api::Badged> &slot);
	inline ::api::Local local_by_badges(const ::std::vector<::api::Badged> &badges);
	inline ::api::Local local_by_badging(const ::api::Badging &badging);
	inline ::api::Local local_by_maybe(const ::api::MaybeBadged &maybe);
	inline ::api::Local local_by_pair(const ::std::tuple<::std::uint32_t, ::std::optional<::api::Badge>> &pair);
	inline ::rs::ref<::api::values::slice_Fudged> fudged_slice();
	inline ::api::Local local_or_new(const ::api::Local *local);
	inline ::api::local_or_new_later_future local_or_new_later(const ::api::Local *local);
	inline ::std::uint32_t bump_either(const ::api::Local *first, ::rs::ref<::api::Local> second);
	template <class F0> inline ::std::uint32_t with_local(F0 &&f);
	template <class F0> inline ::std::uint32_t with_mark(::std::uint32_t mark, F0 &&f);
	inline ::std::uint32_t thread_mark();
	template <class F0> inline ::api::with_local_later_future with_local_later(F0 &&f);
	inline ::api::local_after_future local_after();
	inline ::api::local_later_future local_later(::std::uint32_t n);
	inline ::api::found_later_future found_later(::std::uint32_t n);
	inline ::api::poll_tripled_future poll_tripled(::std::uint32_t n);
	template <class F0> inline ::std::uint64_t watch(::rs::ref<::api::Gauge> gauge, F0 &&watch);
	inline ::api::buf token_bytes(::std::uint32_t id, ::std::uint32_t len);
	inline ::api::buf token_slice(::std::uint32_t id, ::std::uint32_t len, ::std::uint32_t of);
	inline ::api::ByteFields byte_fields(bool full);
	inline ::std::size_t check_fields(const ::api::ByteFields &value, ::rs::argument<::api::values::ByteFields, const ::api::ByteFields &> borrowed, const ::std::vector<::api::ByteFields> &batch, ::rs::argument<::api::values::slice_ByteFields, const ::std::vector<::api::ByteFields> &> slice_);
	template <class F0> inline ::std::size_t read_field(F0 &&read);
	template <class F0> inline ::std::size_t call_packet(F0 &&make);
	template <class F0> inline ::std::uint64_t call_parcel(F0 &&make);
	template <class F0> inline ::std::size_t call_batch(F0 &&make);
	template <class F0> inline ::api::return_packet_future return_packet(F0 make);
	inline ::api::Packet next_packet(const ::api::Packet &packet);
	inline ::api::result<::std::array<::std::uint8_t, 4>, ::api::str> fingerprint(::rs::argument<::api::values::str, ::rs::str_view> hex);
	inline ::std::uint32_t dropped();
	inline ::std::uint32_t bump_both(::rs::ref<::api::Tally> a_2, ::rs::ref<::api::Tally> b_);
	template <class F0> inline ::std::uint32_t offset(F0 &&by, ::std::uint32_t by_data);
	template <class F0> inline ::std::uint32_t shift(F0 &&by_, ::std::uint32_t c_by_2);
	template <class F0> inline ::std::uint64_t walk(::std::uint64_t steps, F0 &&visit);
	template <class F0> inline ::std::uint32_t each(::std::uint32_t steps, F0 &&visit);
	template <class F0> inline ::std::uint32_t peek(::rs::ref<::api::Tally> tally, F0 &&peek);
	inline ::std::size_t len(::rs::argument<::api::values::slice_u8, ::rs::view> payload);
	inline ::api::str hex(::api::input payload);
	inline ::api::str timed_hex(::api::input payload);
	inline ::api::str sample_hex(::rs::argument<::api::values::slice_u8, ::rs::view> sample);
	inline ::api::str queued_hex(::api::input queued);
	inline ::api::str tick_name(const ::api::Label &tick);
	inline ::api::str rooted_name(const ::api::Label &rooted);
	inline ::api::str stored_text(::rs::argument<::api::values::str, ::rs::str_view> stored);
	inline ::api::str layer_name(const ::api::Label &layer);
	inline ::api::str greet(::api::str_input name, ::api::Shape shape);
	inline ::api::str describe(::rs::ref<::api::values::Event> event);
	inline ::api::Pair_Size_u8 tag(const ::api::Size &size, ::std::uint8_t tag);
	inline ::std::uint8_t cross(const ::api::Left_Right_u8 &left, const ::api::Right_Left_u8 &right);
	inline ::std::uint64_t kept_Point(const ::api::Point &from);
	inline ::std::uint64_t kept_Counter(::api::Counter from);
	inline ::std::uint64_t kept_Size(const ::api::Size &from);
	inline ::std::uint64_t kept_Wrap_u32(const ::api::Wrap_u32 &from);
	inline ::std::uint64_t kept_polar_Point(const ::api::polar_Point &from);
	inline ::std::int32_t keep_Point(const ::api::Point &kept);
	inline ::std::int32_t kept_or_Point(const ::std::optional<::api::Point> &kept);
	inline ::std::int32_t keeper_Point(const ::api::Point &keeper);
	inline ::api::Boxed_u16 BOXED();
	inline ::api::Boxed_u8 keeps(::std::unique_ptr<::api::Log> log);
	inline ::std::uint32_t weigh_Point(const ::api::Point &from);
	template <class F0> inline ::std::uint32_t apply_non_zero_u16(const ::api::Pair_non_zero_u16 &pair, F0 &&f);
	template <class F0> inline ::std::uint32_t apply_u32(const ::api::Pair_u32 &pair, F0 &&f);
	inline ::std::uint32_t report_non_zero_u16(const ::api::Pair_non_zero_u16 &pair, ::std::unique_ptr<::api::Log> log);
	inline ::std::uint32_t report_u32(const ::api::Pair_u32 &pair, ::std::unique_ptr<::api::Log> log);
	inline ::std::uint32_t tally_LogCount(::std::unique_ptr<::api::Log> log);
	inline ::std::uint32_t wind(const ::api::PolarTurn &whole, const ::api::polar_Turn &part);
	inline ::std::uint64_t area(const ::api::Size &size);
	inline ::std::uint64_t seeds_Point_Point(const ::api::Point &from);
	inline ::std::uint64_t seeds_Point_Counter(::rs::ref<::api::Counter> from);
	inline ::std::uint64_t seeds_Point_Size(const ::api::Size &from);
	inline ::std::uint64_t seeds_Point_Wrap_u32(const ::api::Wrap_u32 &from);
	inline ::std::uint64_t seeds_Point_polar_Point(const ::api::polar_Point &from);
	inline ::std::uint64_t seeds_Counter_Point(const ::api::Point &from);
	inline ::std::uint64_t seeds_Counter_Counter(::rs::ref<::api::Counter> from);
	inline ::std::uint64_t seeds_Counter_Size(const ::api::Size &from);
	inline ::std::uint64_t seeds_Counter_Wrap_u32(const ::api::Wrap_u32 &from);
	inline ::std::uint64_t seeds_Counter_polar_Point(const ::api::polar_Point &from);
	inline ::api::Area grow(::rs::ref<::api::Area> area, ::std::uint32_t by);
	inline ::api::Slot_u32 wide(::std::uint32_t value);
	inline ::std::optional<::api::str> host(::rs::ref<::api::Url> url);
	inline ::api::result<::api::Url, ::api::str> resolve(::api::Url base, ::rs::argument<::api::values::str, ::rs::str_view> path_);
	inline ::std::vector<::std::uint16_t> ports(const ::std::vector<::api::socket_addr> &addrs);
	inline ::api::duration doubled_ttl(::api::duration ttl);
	inline ::api::path file(::api::path_input dir, ::rs::argument<::api::values::str, ::rs::str_view> name);
	inline ::api::path stray();
	template <class F0> inline void visit_stray(F0 &&visit);
	inline ::std::optional<::api::scalar> next_char(::api::scalar c_);
	inline ::std::optional<::api::duration> extended(::api::duration duration_, ::api::duration by);
	inline ::std::vector<::std::optional<::api::path>> parents(const ::api::items<::api::path_view> &paths);
	inline ::std::vector<::api::str> words(::rs::argument<::api::values::str, ::rs::str_view> text);
	inline ::api::str sentence(const ::std::optional<::api::items<::api::str_view>> &words);
	inline void put_number(::std::uint32_t value, ::api::buf &buf_);
	inline ::api::duration second_later(::api::duration w235);
	inline ::api::result<::std::uint8_t, ::api::Error> digit(::api::buf &r);
	inline ::std::uint32_t push_counted(const ::rs::ref_mut<::api::values::tuple_vec_u8_u32> &entry, ::std::uint8_t byte);
	inline void nudge(const ::rs::ref_mut<::api::values::Point> &point, ::std::int32_t by);
	inline void nudge_by(const ::rs::ref_mut<::api::values::Point> &point, ::rs::ref<::api::Refusal> refusal);
	inline ::api::tls_Config secure(::rs::argument<::api::values::str, ::rs::str_view> alpn);
	inline ::api::str alpn(::api::tls_Config config);
	inline ::api::str alpn_lent(const ::api::tls_Config &config);
	inline ::api::tls_Cert certify(::rs::argument<::api::values::slice_u8, ::rs::view> der);
	inline ::api::byte_len_future byte_len(::rs::ref<::api::values::slice_u8> bytes);
	inline ::std::size_t cert_len(const ::api::tls_Cert &cert);
	inline ::api::buf cert_der(::api::tls_Cert cert);
	inline ::std::size_t chain_len(::std::vector<::api::tls_Cert> chain);
	inline ::api::result<::std::uint32_t, ::api::str> verify(const ::api::tls_Cert &cert);
	inline ::api::result<::std::uint32_t, ::api::str> parse_cert(::rs::ref<::api::values::str> text);
	inline ::api::parse_later_future parse_later(::rs::ref<::api::values::str> text);
	inline ::api::tls_Resolver resolver(::rs::argument<::api::values::str, ::rs::str_view> name);
	inline ::api::str resolved(::api::tls_Resolver resolver);
	inline ::api::IoError failure(::rs::argument<::api::values::str, ::rs::str_view> message);
	inline ::api::str failure_message(::rs::ref<::api::IoError> error);
	inline ::api::str failure_kind(::api::IoError error);
	inline ::std::optional<::std::int32_t> failure_code(::api::IoError error);
	inline ::api::result<::std::uint32_t, ::api::IoError> attempt_io(::std::int32_t code, ::rs::argument<::api::values::str, ::rs::str_view> message, bool invalid);
	inline ::api::result<::std::uint32_t, ::api::IoError> attempt_futures_io(::std::int32_t code);
	inline ::api::std_num_ParseIntError unparsed(::rs::argument<::api::values::str, ::rs::str_view> text);
	inline ::api::str unparsed_message(const ::api::std_num_ParseIntError &error);
	inline ::api::str unparsed_kind(::api::std_num_ParseIntError error);
	inline ::std::uint32_t sum_all(const ::std::vector<::std::uint32_t> &items_);
	inline ::rs::ref<::api::Counter> heavier_Counter(::rs::ref<::api::Counter> a_2, ::rs::ref<::api::Counter> b_);
	inline ::std::uint64_t weigh_all_Counter(::std::vector<::api::Counter> items_);
	inline ::std::size_t offered_len(const ::api::items<::api::view> &alpns);
	inline ::api::str join_words(const ::api::items<::api::str_view> &words);
	inline ::api::result<::api::tls_Session, ::api::str> resume(::rs::argument<::api::values::str, ::rs::str_view> alpn, ::std::uint32_t seconds);
	inline ::std::size_t either(::std::optional<::api::str_input> text);
	inline ::api::either_later_future either_later(::std::optional<::api::str_input> text);
	inline ::api::buf prefixed(::rs::argument<::api::values::slice_u8, ::rs::view> payload, ::std::optional<::api::input> prefix);
	inline ::std::int32_t sum_lists(::api::slice<::std::int32_t> a_2, ::std::optional<::api::slice<::std::int32_t>> b_, ::std::optional<::api::slice<::std::int32_t>> c_);
	inline ::std::int32_t coordinates(const ::std::optional<::api::Point> &point);
	inline ::std::vector<::api::buf> chunks(::rs::argument<::api::values::slice_u8, ::rs::view> bytes, ::std::size_t size);
	inline ::std::vector<::api::Counter> counters(const ::api::items<::api::str_view> &names);
	inline ::std::uint64_t worth(::std::optional<::std::vector<::api::Counter>> some, ::std::vector<::api::Counter> boxed);
	inline ::std::optional<::std::uint64_t> held_count(::std::optional<::std::tuple<::api::Counter>> held);
	inline ::std::optional<::api::Counter> boxed_counter(::std::optional<::api::str_input> name);
	inline ::std::optional<::api::str> boxed_name(::std::optional<::api::Counter> boxed);
	inline ::std::uint32_t less(::std::uint32_t value, ::std::uint32_t _value);
	inline ::std::vector<::std::uint32_t> sums(const ::std::vector<::std::vector<::std::uint32_t>> &rows);
	inline ::std::vector<::std::vector<::std::uint32_t>> least(const ::std::vector<::std::vector<::std::uint32_t>> &sets);
	inline ::std::tuple<::std::vector<::std::int32_t>, ::std::uint32_t> split_last(::api::slice<::std::int32_t> items_);
	inline ::std::uint64_t sum_u32(::rs::argument<::api::values::slice_u32, ::api::slice<::std::uint32_t>> items_);
	inline ::std::vector<::std::int64_t> doubled_i64(::rs::argument<::api::values::slice_i64, ::api::slice<::std::int64_t>> items_);
	template <class F0> inline ::std::vector<::std::uint64_t> visit_chunks(::rs::argument<::api::values::slice_u8, ::rs::view> payload, ::std::size_t size, F0 &&visit);
	inline ::std::uint64_t scanned(::std::unique_ptr<::api::Scan> scan, ::api::input payload);
	inline ::std::vector<double> boxed_floats(::api::slice<double> items_);
	inline ::api::Point summed(const ::std::vector<::api::Point> &points);
	inline ::api::duration breadth(const ::api::Limits_duration &limits);
	inline ::api::Limits_bytes byte_limits(::api::input low, ::api::input high);
	inline ::api::buf joined(::rs::argument<::api::values::slice_bytes, ::api::items<::api::view>> parts);
	inline ::std::optional<::rs::ref<::api::values::string>> first_of(::rs::ref<::api::values::slice_string> items_);
	inline ::std::uint64_t read_len(::rs::argument<::api::values::slice_u8, ::rs::view> reader);
	inline ::std::size_t longest(const ::api::items<::api::str_view> &words);
	inline ::api::str encode(::rs::ref<::api::Json> value);
	inline ::api::Json tagged(::api::Json doc, ::rs::argument<::api::values::str, ::rs::str_view> tag);
	inline ::std::vector<::std::tuple<::api::str, ::api::Json>> entries(::api::taken<::std::tuple<::api::str_view, ::api::Json>> entries, ::rs::argument<::api::values::str, ::rs::str_view> tag);
	inline ::std::vector<::std::tuple<::api::str, ::api::Json>> sections(::api::taken<::std::tuple<::api::str_view, ::api::Json>> entries);
	inline ::api::Instant now();
	inline ::api::Instant later(const ::api::Instant &at, ::api::duration by);
	inline ::api::duration since(const ::api::Instant &later, const ::api::Instant &earlier);
	inline bool has_instant(const ::api::Instant *at);
	inline ::std::optional<::api::Level> louder(const ::std::optional<::api::Level> &filter);
	inline ::api::str spell(const ::std::optional<::api::Level> &filter);
	inline ::std::vector<::api::str> GREETINGS();
	inline ::std::array<::std::uint32_t, 3> PRIMES();
	inline ::std::vector<::api::Counter> numbered(const ::api::items<::api::str_view> &names);
	inline ::std::tuple<::api::socket_addr_v4, ::api::socket_addr_v6> nexts(::api::socket_addr_v4 v4, ::api::socket_addr_v6 v6);
	inline ::std::tuple<::api::ipv4_addr, ::api::ipv6_addr> next_ips(::api::ipv4_addr v4, ::api::ipv6_addr v6);
	inline ::api::ip_addr flip(::api::ip_addr ip);
	inline ::api::str reasons(::std::vector<::std::tuple<::api::Counter, ::api::Refusal>> pairs, ::std::optional<::std::tuple<::api::Counter, ::api::Refusal>> last);
	inline ::std::size_t excuse(::api::input note, ::std::tuple<::api::view, ::api::Refusal> entry);
	inline ::std::uint32_t relay(::std::unique_ptr<::api::Log> log, ::std::vector<::api::Refusal> refusals);
	inline ::api::result<::std::uint32_t, ::api::Refusal> refuse(::rs::argument<::api::values::str, ::rs::str_view> reason);
	inline ::api::result<::std::uint32_t, ::api::Fault> jam(::std::uint32_t n);
	inline ::api::Platform platform();
	inline ::std::uint32_t pointer_bits(const ::api::Platform &platform);
	inline ::api::Labelled same_labelled(const ::api::Labelled &labelled);
	inline ::api::Placement placement();
	inline bool is_family(::api::Family family);
	inline ::std::uint32_t wasm_only();
	inline ::api::result<::std::uint64_t, ::api::Error> wasm_take(::api::Counter counter);
	inline void wasm_log(::std::unique_ptr<::api::Log> log);
	inline ::std::uint64_t booth_count(const ::api::Booth &booth);
	inline ::api::Page page();
	inline ::std::uint32_t beats(::std::unique_ptr<::api::Beat> beat);
	template <class F0, class F1> inline ::std::uint8_t paired(F0 &&f, F1 &&f_unwind);
	inline ::std::int32_t same(double a_2, double b_);
	inline ::std::int32_t errno_();
	inline bool assert_(bool holds);
	inline ::std::uint8_t offsetof_(::std::uint8_t field);
	inline ::api::result<::std::tuple<::api::str, ::std::optional<::std::tuple<::std::uint8_t, ::std::int16_t, ::std::uint32_t, ::std::uint64_t>>, ::std::vector<::api::buf>>, ::api::Error> return_values(const ::rs::ref_mut<::api::values::Point> &point, bool fail);
	inline ::api::result<::api::Counter, ::api::Error> return_moved(::api::Counter counter, bool fail);
	inline ::api::NonZeros non_zeros();
	inline ::api::str describe_non_zeros(const ::api::NonZeros &non_zeros);
	inline ::std::optional<::api::non_zero<::std::uint64_t>> next_hop(const ::std::optional<::api::non_zero<::std::uint64_t>> &hop);
	inline ::api::non_zero<::std::uint16_t> farther_hop(const ::api::Pair_non_zero_u16 &hops);
	inline ::std::int32_t WEXITSTATUS_(::std::int32_t status);
	inline ::api::duration same_duration(::api::duration v);
	inline ::std::uint64_t same_u64(::std::uint64_t v);
	inline ::std::size_t same_usize(::std::size_t v);
	inline ::std::ptrdiff_t same_isize(::std::ptrdiff_t v);
	inline ::api::u128 same_u128(::api::u128 v);
	inline ::api::scalar same_char(::api::scalar v);
	inline ::api::str same_string(::api::str_input v);
	inline ::api::path same_path(::api::path_input v);
	inline ::api::socket_addr same_socket_addr(::api::socket_addr v);
	inline ::api::socket_addr_v4 same_socket_addr_v4(::api::socket_addr_v4 v);
	inline ::api::socket_addr_v6 same_socket_addr_v6(::api::socket_addr_v6 v);
	inline ::api::ip_addr same_ip_addr(::api::ip_addr v);
	inline ::api::str unescaped(::rs::ref<::api::values::str> text);
	inline ::api::unescaped_later_future unescaped_later(::rs::ref<::api::values::str> text);
	inline ::api::unescaped_maybe_future unescaped_maybe(::std::optional<::api::str_input> text);
	inline ::api::buf unzeroed(::rs::ref<::api::values::slice_u8> bytes);
	inline ::std::uint8_t deprecated(::std::uint8_t note);
	inline ::std::uint8_t deprecated_(::std::uint8_t note);
	inline ::std::uint8_t all_2(::std::uint8_t note);
	inline ::std::uint8_t all_(::std::uint8_t note);
	[[deprecated]] inline ::api::Knob knob(const ::api::Dial &dial);
	[[deprecated("read its `level`")]] inline ::api::level_later_future level_later(const ::api::Dial &dial);
	inline ::api::result<::api::Dial, ::api::Error> turned(const ::api::Dial &dial, ::std::unique_ptr<::api::Turner> turner);
	inline ::std::uint32_t undone(::std::unique_ptr<::api::Undo> undo, ::std::uint32_t n);
	inline ::std::uint32_t unwound();
	template <class F0> inline ::std::size_t measured(F0 &&f);
	template <class F0> inline ::std::ptrdiff_t negated(F0 &&f);
	template <class F0> inline ::api::scalar lettered(F0 &&f);
	template <class F0> inline ::api::lettered_soon_future lettered_soon(const ::api::Local *local, F0 &&f);
	template <class F0> inline ::api::lettered_later_future lettered_later(const ::api::Local *local, F0 &&f);
	template <class F0> inline ::api::lettered_with_local_future lettered_with_local(F0 &&f);
	template <class F0> inline ::api::scalar bumped(const ::rs::ref_mut<::api::values::u32> &n, F0 &&f);
	inline ::std::size_t stretched(::std::unique_ptr<::api::Stretch> stretch);
	inline ::api::result<::std::uint32_t, ::api::unit> halve(::std::uint32_t v);
	inline ::api::Pinboard shared_pinboard();
	inline bool is_shared_pinboard(const ::api::Pinboard &pinboard, ::rs::argument<::api::values::str, ::rs::str_view> text);
	inline ::api::Gauge shared_gauge();
	inline bool is_shared_gauge(const ::api::Gauge &gauge, ::std::uint64_t level);
	inline ::std::vector<::api::result<::std::uint32_t, ::api::str>> doubled_results(const ::std::vector<::api::result<::std::uint32_t, ::api::str>> &results);
	inline ::std::vector<::api::result<::std::uint32_t, ::api::str>> results(::std::uint32_t n);
	inline ::api::str described(const ::std::vector<::api::result<::std::uint32_t, ::api::str>> &results);
	inline ::api::str given(const ::std::optional<::api::option<::std::uint32_t>> &v);
	inline ::std::optional<::api::option<::api::str>> spelled(::std::uint32_t n);
	inline ::std::uint32_t sum_three(const ::std::array<::std::uint16_t, 3> &v);
	inline ::std::uint64_t sum_pairs(const ::std::vector<::std::array<::std::uint32_t, 2>> &v);
	inline ::std::uint64_t sum_triples(const ::std::vector<::std::array<::std::uint32_t, 3>> &v);
	inline ::api::i128 negated_wide(::api::i128 v);
	inline ::std::unordered_map<::api::str, ::std::uint32_t> word_counts(::rs::argument<::api::values::str, ::rs::str_view> text);
	inline ::std::uint32_t count_of(const ::std::unordered_map<::api::str, ::std::uint32_t> &counts, ::rs::argument<::api::values::str, ::rs::str_view> word);
	inline ::api::Grid grid(::std::uint32_t n);
	inline bool same_grid(const ::api::Grid &a_2, const ::api::Grid &b_);
	inline ::std::unordered_map<::std::uint32_t, ::std::uint32_t> doubled_counts(const ::std::unordered_map<::std::uint32_t, ::std::uint32_t> &counts);
	inline ::api::str fallen();
	inline ::api::str interned_name(const ::rs::static_str &name);
	inline ::rs::ref<::api::values::str> first_word(::rs::ref<::api::values::str> text);
	inline ::rs::ref<::api::values::slice_u8> head(::rs::ref<::api::values::slice_u8> bytes, ::std::uint32_t n);
	inline ::api::result<::std::tuple<::rs::ref<::api::Book>, ::std::optional<::rs::ref<::api::Book>>, ::std::uint32_t>, ::rs::ref<::api::Book>> catalog(::rs::ref<::api::Book> first, ::rs::ref<::api::Book> second, bool fail);
	inline ::std::tuple<::rs::ref_mut<::api::Book>, ::rs::ref_mut<::api::Book>> pair_mut(const ::rs::ref_mut<::api::Shelf> &shelf);
	inline ::api::read_later_future read_later(const ::rs::ref_mut<::api::Book> &book, ::rs::ref<::api::Book> other, ::rs::ref<::api::Leaf> first, ::rs::ref<::api::Leaf> second);
	inline ::rs::ref<::api::Book> thicker(::rs::ref<::api::Book> a_2, ::rs::ref<::api::Book> b_);
	inline ::rs::ref<::api::Book> classic();
	inline ::rs::ref<::api::Book> first_over(::rs::ref<::api::Shelf> shelf, ::rs::ref<::api::Book> than);
	inline ::std::vector<::api::Key> shared_keys();
	inline ::std::vector<::std::tuple<::api::Key, ::std::uint32_t>> shared_key_map();
	inline bool has_entry(::rs::ref<::api::values::hash_set_PathEntry> keys, const ::api::PathEntry &key);
	inline ::std::uint32_t read_word(::rs::ref<::api::values::Word> word);
	inline ::rs::ref<::api::values::Word> word_view(::rs::ref<::api::values::Word> word);
	inline ::rs::ref<::api::values::string> label_name(::rs::ref<::api::values::Label> label);
	inline ::rs::ref<::api::values::str> text_of(::rs::ref<::api::values::string> name);
	inline ::rs::ref<::api::values::slice_Point> suffix(::rs::ref<::api::values::slice_Point> points);
	inline ::rs::ref<::api::values::slice_Point> points_view(::rs::ref<::api::values::vec_Point> points);
	inline ::std::vector<::api::str> cow_words(::rs::argument<::api::values::Label, const ::api::Label &> label);
	inline ::api::Ticket first_ticket(::rs::ref<::api::values::slice_Ticket> items_, const ::api::Ticket &fallback);
	inline void rename_label(const ::rs::ref_mut<::api::values::Label> &label, ::api::str_input name);
	inline ::rs::ref<::api::values::slice_u8> array_view(::rs::ref<::api::values::array_u8_3> input_);
	inline ::rs::ref<::api::values::slice_u8> vec_view(::rs::ref<::api::values::vec_u8> input_);
	inline ::rs::ref<::api::values::slice_u8> bytes_view(::rs::ref<::api::values::bytes> input_);
	inline ::std::uint64_t crowded(const ::api::Reading &reading, const ::api::Stamp &a_2, const ::api::Stamp &b_, ::std::uint64_t n0, ::std::uint64_t n1, ::std::uint64_t n2, ::std::uint64_t n3, ::std::uint64_t n4, ::std::uint64_t n5, ::std::uint64_t n6, ::std::uint64_t n7, ::std::uint64_t n8, ::std::uint64_t n9, ::std::uint64_t n10, ::std::uint64_t n11, ::std::uint64_t n12, ::std::uint64_t n13, ::std::uint64_t n14, ::std::uint64_t n15, ::std::uint64_t n16, ::std::uint64_t n17, ::std::uint64_t n18, ::std::uint64_t n19, ::std::uint64_t n20, ::std::uint64_t n21, ::std::uint64_t n22, ::std::uint64_t n23, ::std::uint64_t n24, ::std::uint64_t n25, ::std::uint64_t n26, ::std::uint64_t n27, ::std::uint64_t n28, ::std::uint64_t n29, ::std::uint64_t n30, ::std::uint64_t n31, ::std::uint64_t n32, ::std::uint64_t n33, ::std::uint64_t n34, ::std::uint64_t n35, ::std::uint64_t n36, ::std::uint64_t n37, ::std::uint64_t n38, ::std::uint64_t n39, ::std::uint64_t n40, ::std::uint64_t n41, ::std::uint64_t n42, ::std::uint64_t n43, ::std::uint64_t n44, ::std::uint64_t n45, ::std::uint64_t n46, ::std::uint64_t n47, ::std::uint64_t n48, ::std::uint64_t n49, ::std::uint64_t n50, ::std::uint64_t n51, ::std::uint64_t n52, ::std::uint64_t n53, ::std::uint64_t n54, ::std::uint64_t n55, ::std::uint64_t n56, ::std::uint64_t n57, ::std::uint64_t n58, ::std::uint64_t n59, ::std::uint64_t n60, ::std::uint64_t n61, ::std::uint64_t n62, ::std::uint64_t n63, ::std::uint64_t n64, ::std::uint64_t n65, ::std::uint64_t n66, ::std::uint64_t n67, ::std::uint64_t n68, ::std::uint64_t n69, ::std::uint64_t n70, ::std::uint64_t n71, ::std::uint64_t n72, ::std::uint64_t n73, ::std::uint64_t n74, ::std::uint64_t n75, ::std::uint64_t n76, ::std::uint64_t n77, ::std::uint64_t n78, ::std::uint64_t n79, ::std::uint64_t n80, ::std::uint64_t n81, ::std::uint64_t n82, ::std::uint64_t n83, ::std::uint64_t n84, ::std::uint64_t n85, ::std::uint64_t n86, ::std::uint64_t n87, ::std::uint64_t n88, ::std::uint64_t n89, ::std::uint64_t n90, ::std::uint64_t n91, ::std::uint64_t n92, ::std::uint64_t n93, ::std::uint64_t n94, ::std::uint64_t n95, ::std::uint64_t n96, ::std::uint64_t n97, ::std::uint64_t n98, ::std::uint64_t n99, ::std::uint64_t n100, ::std::uint64_t n101, ::std::uint64_t n102, ::std::uint64_t n103, ::std::uint64_t n104, ::std::uint64_t n105, ::std::uint64_t n106, ::std::uint64_t n107, ::std::uint64_t n108, ::std::uint64_t n109, ::std::uint64_t n110, ::std::uint64_t n111, ::std::uint64_t n112, ::std::uint64_t n113, ::std::uint64_t n114, ::std::uint64_t n115, ::std::uint64_t n116, ::std::uint64_t n117, ::std::uint64_t n118);
	inline ::std::uint64_t crammed(const ::api::Moment &a_2, const ::api::Moment &b_, ::std::uint64_t n0, ::std::uint64_t n1, ::std::uint64_t n2, ::std::uint64_t n3, ::std::uint64_t n4, ::std::uint64_t n5, ::std::uint64_t n6, ::std::uint64_t n7, ::std::uint64_t n8, ::std::uint64_t n9, ::std::uint64_t n10, ::std::uint64_t n11, ::std::uint64_t n12, ::std::uint64_t n13, ::std::uint64_t n14, ::std::uint64_t n15, ::std::uint64_t n16, ::std::uint64_t n17, ::std::uint64_t n18, ::std::uint64_t n19, ::std::uint64_t n20, ::std::uint64_t n21, ::std::uint64_t n22, ::std::uint64_t n23, ::std::uint64_t n24, ::std::uint64_t n25, ::std::uint64_t n26, ::std::uint64_t n27, ::std::uint64_t n28, ::std::uint64_t n29, ::std::uint64_t n30, ::std::uint64_t n31, ::std::uint64_t n32, ::std::uint64_t n33, ::std::uint64_t n34, ::std::uint64_t n35, ::std::uint64_t n36, ::std::uint64_t n37, ::std::uint64_t n38, ::std::uint64_t n39, ::std::uint64_t n40, ::std::uint64_t n41, ::std::uint64_t n42, ::std::uint64_t n43, ::std::uint64_t n44, ::std::uint64_t n45, ::std::uint64_t n46, ::std::uint64_t n47, ::std::uint64_t n48, ::std::uint64_t n49, ::std::uint64_t n50, ::std::uint64_t n51, ::std::uint64_t n52, ::std::uint64_t n53, ::std::uint64_t n54, ::std::uint64_t n55, ::std::uint64_t n56, ::std::uint64_t n57, ::std::uint64_t n58, ::std::uint64_t n59, ::std::uint64_t n60, ::std::uint64_t n61, ::std::uint64_t n62, ::std::uint64_t n63, ::std::uint64_t n64, ::std::uint64_t n65, ::std::uint64_t n66, ::std::uint64_t n67, ::std::uint64_t n68, ::std::uint64_t n69, ::std::uint64_t n70, ::std::uint64_t n71, ::std::uint64_t n72, ::std::uint64_t n73, ::std::uint64_t n74, ::std::uint64_t n75, ::std::uint64_t n76, ::std::uint64_t n77, ::std::uint64_t n78, ::std::uint64_t n79, ::std::uint64_t n80, ::std::uint64_t n81, ::std::uint64_t n82, ::std::uint64_t n83, ::std::uint64_t n84, ::std::uint64_t n85, ::std::uint64_t n86, ::std::uint64_t n87, ::std::uint64_t n88, ::std::uint64_t n89, ::std::uint64_t n90, ::std::uint64_t n91, ::std::uint64_t n92, ::std::uint64_t n93, ::std::uint64_t n94, ::std::uint64_t n95, ::std::uint64_t n96, ::std::uint64_t n97, ::std::uint64_t n98, ::std::uint64_t n99, ::std::uint64_t n100, ::std::uint64_t n101, ::std::uint64_t n102, ::std::uint64_t n103, ::std::uint64_t n104, ::std::uint64_t n105, ::std::uint64_t n106, ::std::uint64_t n107, ::std::uint64_t n108, ::std::uint64_t n109, ::std::uint64_t n110, ::std::uint64_t n111, ::std::uint64_t n112, ::std::uint64_t n113, ::std::uint64_t n114, ::std::uint64_t n115, ::std::uint64_t n116, ::std::uint64_t n117, ::std::uint64_t n118, ::std::uint64_t n119, ::std::uint64_t n120, ::std::uint64_t n121, ::std::uint64_t n122, ::std::uint64_t n123);
	inline ::std::vector<::api::path> path_keys(const ::api::items<::api::path_view> &keys);
	inline ::std::vector<::api::PathEntry> path_entries(const ::std::vector<::api::PathEntry> &keys);
	inline ::std::vector<::std::vector<::api::path>> path_sets(const ::std::vector<::std::vector<::api::path>> &keys);
	inline ::std::vector<::std::vector<::std::tuple<::api::path, ::std::uint32_t>>> path_maps(const ::std::vector<::std::vector<::std::tuple<::api::path, ::std::uint32_t>>> &keys);
	inline ::std::vector<::std::tuple<::api::path, ::std::uint32_t>> path_tree(const ::api::items<::std::tuple<::api::path_view, ::std::uint32_t>> &keys);
	inline ::std::vector<::api::path> path_members(const ::api::items<::api::path_view> &keys);
	inline ::std::vector<::api::KeyFields> key_fields(const ::std::vector<::api::KeyFields> &keys);
	inline ::std::vector<::std::tuple<::api::Tagged, ::std::uint32_t>> tagged_map(const ::std::vector<::std::tuple<::api::Tagged, ::std::uint32_t>> &keys);
	inline ::std::vector<::api::Tagged> tagged_tree(const ::std::vector<::api::Tagged> &keys);
	inline ::std::vector<::std::vector<::api::Tagged>> tagged_keys(const ::std::vector<::std::vector<::api::Tagged>> &keys);
	inline ::std::vector<::api::TaggedOuter> tagged_outers(const ::std::vector<::api::TaggedOuter> &keys);
	inline ::std::vector<::api::TagChoice> tag_choices(const ::std::vector<::api::TagChoice> &keys);
	inline ::std::vector<::api::TagAlias> tag_aliases(const ::std::vector<::api::TagAlias> &keys);
	inline ::std::vector<::std::tuple<::std::optional<::api::Tagged>, ::std::array<::api::Tagged, 2>>> tag_pairs(const ::std::vector<::std::tuple<::std::optional<::api::Tagged>, ::std::array<::api::Tagged, 2>>> &keys);
	inline ::std::vector<::std::array<::std::uint32_t, 2>> key_arrays(const ::std::vector<::std::array<::std::uint32_t, 2>> &keys);
	inline ::std::vector<::std::vector<::std::optional<::std::array<::std::uint32_t, 2>>>> key_points(const ::std::vector<::std::vector<::std::optional<::std::array<::std::uint32_t, 2>>>> &keys);
	inline ::std::vector<::api::bounds_u64> key_limits(const ::std::vector<::api::bounds_u64> &keys);
	inline ::std::vector<::std::vector<::std::vector<::std::tuple<::std::array<::std::uint32_t, 2>, ::api::path>>>> key_nested(const ::std::vector<::std::vector<::std::vector<::std::tuple<::std::array<::std::uint32_t, 2>, ::api::path>>>> &keys);
	inline ::std::vector<::std::vector<::std::vector<::std::uint32_t>>> key_trees(const ::std::vector<::std::vector<::std::vector<::std::uint32_t>>> &keys);
	inline ::std::vector<::std::vector<::std::vector<::std::uint32_t>>> key_vectors(const ::std::vector<::std::vector<::std::vector<::std::uint32_t>>> &keys);
	inline ::std::vector<::std::tuple<::std::vector<::api::str>, ::std::vector<::api::str>>> key_sequences(const ::std::vector<::std::tuple<::std::vector<::api::str>, ::std::vector<::api::str>>> &keys);
	inline ::std::vector<::std::vector<::std::uint32_t>> key_blocks(const ::std::vector<::std::vector<::std::uint32_t>> &keys);
	inline ::std::vector<::std::tuple<::api::Cell, ::std::uint32_t>> cell_map(const ::std::vector<::std::tuple<::api::Cell, ::std::uint32_t>> &keys);
	inline ::std::vector<::api::buf> key_bytes(const ::api::items<::api::view> &keys);
	inline ::std::vector<::std::array<::std::uint8_t, 4>> key_fixed(const ::std::vector<::std::array<::std::uint8_t, 4>> &keys);
	inline ::std::vector<::api::socket_addr> key_sockets(const ::std::vector<::api::socket_addr> &keys);
	inline ::std::vector<::api::socket_addr_v4> key_sockets_v4(const ::std::vector<::api::socket_addr_v4> &keys);
	inline ::std::vector<::api::socket_addr_v6> key_sockets_v6(const ::std::vector<::api::socket_addr_v6> &keys);
	inline ::std::vector<::api::ip_addr> key_ips(const ::std::vector<::api::ip_addr> &keys);
	inline ::std::vector<::api::range_u32> key_ranges(const ::std::vector<::api::range_u32> &keys);
	inline ::std::vector<::api::bound_u64> key_bounds(const ::std::vector<::api::bound_u64> &keys);
	inline ::std::vector<::std::tuple<::api::duration, ::api::non_zero<::std::uint32_t>, ::api::u128, ::api::i128>> key_numbers(const ::std::vector<::std::tuple<::api::duration, ::api::non_zero<::std::uint32_t>, ::api::u128, ::api::i128>> &keys);
	inline ::std::vector<::std::tuple<::std::vector<::std::uint32_t>, ::std::optional<::api::option<::std::uint32_t>>, ::api::result<::std::uint32_t, ::api::str>, ::api::socket_addr>> key_tuple(const ::std::vector<::std::tuple<::std::vector<::std::uint32_t>, ::std::optional<::api::option<::std::uint32_t>>, ::api::result<::std::uint32_t, ::api::str>, ::api::socket_addr>> &keys);
	inline ::std::vector<::api::Key> key_handles(::std::vector<::api::Key> keys);
	inline ::std::vector<::std::tuple<::api::Key, ::std::uint32_t>> key_handle_map(::std::vector<::std::tuple<::api::Key, ::std::uint32_t>> keys);
	inline ::std::vector<::std::vector<::api::Key>> key_handle_lists(::std::vector<::std::vector<::api::Key>> keys);
	inline ::std::vector<::std::tuple<::api::Key, ::std::vector<::std::uint32_t>>> key_handle_pairs(::std::vector<::std::tuple<::api::Key, ::std::vector<::std::uint32_t>>> keys);
	inline ::std::vector<::api::KeyBag> key_bags(::std::vector<::api::KeyBag> keys);
	inline ::std::vector<::api::KeyRef> copy_keys(const ::std::vector<::api::KeyRef> &keys);
	inline ::std::vector<::api::IdKey> id_keys(const ::std::vector<::api::IdKey> &keys);
	inline ::std::vector<::api::UniqueKey> unique_keys(::std::vector<::api::UniqueKey> keys);
	inline ::std::vector<::std::tuple<::api::UniqueKey, ::std::uint32_t>> unique_map(::std::vector<::std::tuple<::api::UniqueKey, ::std::uint32_t>> keys);
	inline ::std::vector<::std::vector<::api::UniqueKey>> unique_lists(::std::vector<::std::vector<::api::UniqueKey>> keys);
	inline ::std::vector<::std::vector<::api::UniqueKey>> unique_trees(::std::vector<::std::vector<::api::UniqueKey>> keys);
	inline ::std::uint32_t jni_one();
	inline ::std::optional<::api::polar_Point> polar_point(::std::uint32_t distance);
	inline ::std::uint32_t macros_streamed(const ::api::macros_Streams &streams, ::std::uint8_t errno_);
	inline ::api::clash_Any clash_any(::api::str_input type_url);
	inline ::api::clash_Candidate clash_candidate(::std::uint8_t at);
	inline ::std::uint8_t clash_ignore(::std::uint8_t arg0, ::std::uint8_t arg1, ::std::uint8_t arg2);
	inline ::api::clash_Empty_string clash_empty();
	inline ::std::uint32_t clash_described(const ::api::clash_Described &described);
	inline ::std::uint8_t clash_waited(::std::unique_ptr<::api::clash_Source> source);
	inline ::std::uint32_t clash_underscored(const ::api::clash_Underscored &underscored, ::api::clash_Op op, const ::api::clash_Change &change);
	inline ::std::tuple<::api::clash_Underscored, ::api::clash_Change> clash_underscored_next(const ::api::clash_Underscored &underscored, const ::api::clash_Change &change);
	inline ::std::uint32_t clash_erased(::std::unique_ptr<::api::clash_Eraser> eraser);
	inline ::std::vector<::api::clash_Notch_> clash_notches(::std::uint32_t n);
	inline ::std::uint8_t clash_shifted(::std::uint8_t at, const ::api::clash_Shift_ &shift);
	inline ::std::uint32_t clash_counted(::std::unique_ptr<::api::clash_Count_> count);
	inline ::std::uint8_t clash_erase_();
	inline ::std::uint8_t clash_erase();
	inline ::std::uint32_t clash_lend_(const ::api::clash_Store *store);
	inline ::std::uint32_t clash_lend();
	template <class F0> inline ::std::uint32_t clash_run(F0 &&work_, ::std::uint8_t work);
	inline ::api::result<::api::clash_Tone, ::std::vector<::api::clash_Tone>> clash_audible(const ::api::clash_Tone &tone);
	inline ::std::uint32_t clash_nested(const ::std::optional<::std::tuple<::std::tuple<::std::uint8_t, ::std::uint16_t>, ::std::uint32_t>> &a_2, const ::std::optional<::std::tuple<::std::tuple<::std::uint8_t, ::std::uint16_t, ::std::uint32_t>>> &b_);
	inline ::std::uint8_t clash_audio_encoder_finish();
	inline ::std::uint8_t clash_audio_encoder_finish_();
	inline ::std::uint32_t emit_from_thread(::std::unique_ptr<::api::Log> log, ::api::input lines);
	inline ::api::emit_later_future emit_later(::std::unique_ptr<::api::Log> log, ::api::input lines);
	inline void log_released(::std::unique_ptr<::api::Log> log, ::api::str_input line);
	inline void release_logs();
	inline ::api::log_on_drop_future log_on_drop(::std::unique_ptr<::api::Log> log);
	inline ::api::pend_holding_future pend_holding(::api::Token token);
	inline ::api::waker log_waker(::std::unique_ptr<::api::Log> log);
	template <class F0> inline void hook(F0 &&f);
	inline void unhook();
}
namespace std {
	template <> struct hash<::api::Local> {
		size_t operator()(const ::api::Local &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::Plain> {
		size_t operator()(const ::api::Plain &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::Labeled> {
		size_t operator()(const ::api::Labeled &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::Key> {
		size_t operator()(const ::api::Key &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::UniqueKey> {
		size_t operator()(const ::api::UniqueKey &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::CopyKey> {
		size_t operator()(const ::api::CopyKey &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::KeyBag> {
		size_t operator()(const ::api::KeyBag &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::clash_Notch_> {
		size_t operator()(const ::api::clash_Notch_ &value) const noexcept;
	};
}
namespace std {
	template <> struct hash<::api::Part> {
		size_t operator()(const ::api::Part &value) const noexcept;
	};
}
namespace rs::detail {
	template <> struct ref_proxy<::api::Board> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::vector<::std::tuple<::api::str, ::api::Counter>> ranked() const;
		::api::Counter best() const;
	};
	template <> struct ref_mut_proxy<::api::Board> : ref_proxy<::api::Board> {
		using ref_proxy<::api::Board>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Pad_u16> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint16_t tag() const;
		::std::uint16_t title() const;
		::rs::ref<::api::values::string> title_get() const;
		::std::uint32_t lines() const;
		::api::str describe() const;
	};
	template <> struct ref_mut_proxy<::api::Pad_u16> : ref_proxy<::api::Pad_u16> {
		using ref_proxy<::api::Pad_u16>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Pad_u8> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::str describe() const;
		::rs::ref<::api::values::string> title_get() const;
		::std::uint32_t lines() const;
	};
	template <> struct ref_mut_proxy<::api::Pad_u8> : ref_proxy<::api::Pad_u8> {
		using ref_proxy<::api::Pad_u8>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Layered> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::values::string> title_get() const;
		::std::uint32_t lines() const;
	};
	template <> struct ref_mut_proxy<::api::Layered> : ref_proxy<::api::Layered> {
		using ref_proxy<::api::Layered>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Marker> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::str label() const;
		::std::int32_t x() const;
		::std::int32_t x_get() const;
		::std::int32_t y_get() const;
		::api::Point offset(::std::int32_t dx, ::std::int32_t dy) const;
	};
	template <> struct ref_mut_proxy<::api::Marker> : ref_proxy<::api::Marker> {
		using ref_proxy<::api::Marker>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void x_set(::std::int32_t value);
		void y_set(::std::int32_t value);
	};
	template <> struct ref_proxy<::api::Batch> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::size_t capacity() const;
	};
	template <> struct ref_mut_proxy<::api::Batch> : ref_proxy<::api::Batch> {
		using ref_proxy<::api::Batch>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		bool push(::std::uint32_t v);
	};
	template <> struct ref_proxy<::api::Batch_2> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::size_t capacity() const;
	};
	template <> struct ref_mut_proxy<::api::Batch_2> : ref_proxy<::api::Batch_2> {
		using ref_proxy<::api::Batch_2>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		bool push(::std::uint32_t v);
	};
	template <> struct ref_proxy<::api::Waiter> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::waker waker() const;
		::api::waker context() const;
	};
	template <> struct ref_mut_proxy<::api::Waiter> : ref_proxy<::api::Waiter> {
		using ref_proxy<::api::Waiter>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Feed> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Feed> : ref_proxy<::api::Feed> {
		using ref_proxy<::api::Feed>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::api::Feed_next_future next();
	};
	template <> struct ref_proxy<::api::Countdown> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Countdown> : ref_proxy<::api::Countdown> {
		using ref_proxy<::api::Countdown>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::api::Countdown_next_future next();
	};
	template <> struct ref_proxy<::api::Retired> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Retired> : ref_proxy<::api::Retired> {
		using ref_proxy<::api::Retired>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::api::Retired_next_future next();
	};
	template <> struct ref_proxy<::api::Folio> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint16_t page_get() const;
		::api::str title_get() const;
		::std::optional<::api::str> note_get() const;
		::rs::ref<::api::Hasp> hasp_get() const;
		::rs::ref<::api::Hasp> dock_get() const;
		::std::uint8_t seed() const;
	};
	template <> struct ref_mut_proxy<::api::Folio> : ref_proxy<::api::Folio> {
		using ref_proxy<::api::Folio>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void page_set(::std::uint16_t value);
		void title_set(::api::str_input value);
		void note_set(::std::optional<::api::str_input> value);
		void hasp_set(::api::Hasp value);
	};
	template <> struct ref_proxy<::api::Moor> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Hasp> hasp_get() const;
	};
	template <> struct ref_mut_proxy<::api::Moor> : ref_proxy<::api::Moor> {
		using ref_proxy<::api::Moor>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void reset();
	};
	template <> struct ref_proxy<::api::Logger> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool write(::rs::argument<::api::values::str, ::rs::str_view> line) const;
		bool write_from_thread(::rs::argument<::api::values::str, ::rs::str_view> line) const;
	};
	template <> struct ref_mut_proxy<::api::Logger> : ref_proxy<::api::Logger> {
		using ref_proxy<::api::Logger>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Journal> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool write(::rs::argument<::api::values::str, ::rs::str_view> line) const;
	};
	template <> struct ref_mut_proxy<::api::Journal> : ref_proxy<::api::Journal> {
		using ref_proxy<::api::Journal>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void redirect(::std::unique_ptr<::api::Log> sink);
	};
	template <> struct ref_proxy<::api::Epilogue> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Epilogue> : ref_proxy<::api::Epilogue> {
		using ref_proxy<::api::Epilogue>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void redirect(::std::unique_ptr<::api::Log> sink);
	};
	template <> struct ref_proxy<::api::Wrapped> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t n_get() const;
		bool on_get() const;
		::std::uint64_t count() const;
		::std::uint64_t steps() const;
		::std::uint32_t locals() const;
		::std::uint32_t visit() const;
		::api::Plain again() const;
		::std::optional<::api::Plain> again_if_on() const;
		::api::PlainFields fields() const;
		::api::PlainState state() const;
		::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	template <> struct ref_mut_proxy<::api::Wrapped> : ref_proxy<::api::Wrapped> {
		using ref_proxy<::api::Wrapped>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void n_set(::std::uint64_t value);
		void on_set(bool value);
		void recount(::std::uint64_t n);
	};
	template <> struct ref_proxy<::api::Relabeled> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Labeled> labeled() const;
	};
	template <> struct ref_mut_proxy<::api::Relabeled> : ref_proxy<::api::Relabeled> {
		using ref_proxy<::api::Relabeled>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Buffer> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool zeroed() const;
	};
	template <> struct ref_mut_proxy<::api::Buffer> : ref_proxy<::api::Buffer> {
		using ref_proxy<::api::Buffer>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void blank();
	};
	template <> struct ref_proxy<::api::Retry> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::optional<::std::uint32_t> limit_get() const;
		::std::optional<::std::uint32_t> delay_get() const;
		::std::uint32_t limit() const;
		::std::uint32_t delay() const;
	};
	template <> struct ref_mut_proxy<::api::Retry> : ref_proxy<::api::Retry> {
		using ref_proxy<::api::Retry>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void limit_set(const ::std::optional<::std::uint32_t> &value);
		void delay_set(const ::std::optional<::std::uint32_t> &value);
		void set_limit(::std::uint32_t limit);
	};
	template <> struct ref_proxy<::api::Digest> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::array<::std::uint8_t, 4> sum_get() const;
		::std::array<::std::uint8_t, 4> flipped(const ::std::array<::std::uint8_t, 4> &mask) const;
	};
	template <> struct ref_mut_proxy<::api::Digest> : ref_proxy<::api::Digest> {
		using ref_proxy<::api::Digest>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void sum_set(const ::std::array<::std::uint8_t, 4> &value);
	};
	template <> struct ref_proxy<::api::Cursor> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t at() const;
	};
	template <> struct ref_mut_proxy<::api::Cursor> : ref_proxy<::api::Cursor> {
		using ref_proxy<::api::Cursor>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Outer_Inner_u8> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint8_t get() const;
	};
	template <> struct ref_mut_proxy<::api::Outer_Inner_u8> : ref_proxy<::api::Outer_Inner_u8> {
		using ref_proxy<::api::Outer_Inner_u8>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Slot_u32> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t value_get() const;
	};
	template <> struct ref_mut_proxy<::api::Slot_u32> : ref_proxy<::api::Slot_u32> {
		using ref_proxy<::api::Slot_u32>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void value_set(::std::uint32_t value);
	};
	template <> struct ref_proxy<::api::Slot_u8> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint8_t value_get() const;
		::std::uint16_t value() const;
	};
	template <> struct ref_mut_proxy<::api::Slot_u8> : ref_proxy<::api::Slot_u8> {
		using ref_proxy<::api::Slot_u8>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void value_set(::std::uint8_t value);
	};
	template <> struct ref_proxy<::api::Resolving> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::tls_Resolver _0_get() const;
	};
	template <> struct ref_mut_proxy<::api::Resolving> : ref_proxy<::api::Resolving> {
		using ref_proxy<::api::Resolving>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void _0_set(::api::tls_Resolver value);
	};
	template <> struct ref_proxy<::api::Codecs> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::vector<::api::tls_Codec> list_get() const;
	};
	template <> struct ref_mut_proxy<::api::Codecs> : ref_proxy<::api::Codecs> {
		using ref_proxy<::api::Codecs>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void list_set(::std::vector<::api::tls_Codec> value);
		::std::uint32_t ids();
	};
	template <> struct ref_proxy<::api::Der> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool shares(::rs::ref<::api::Der> other) const;
		::api::buf bytes() const;
	};
	template <> struct ref_mut_proxy<::api::Der> : ref_proxy<::api::Der> {
		using ref_proxy<::api::Der>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Verbosity> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::Level level_get() const;
		::std::optional<::api::Level> filter() const;
	};
	template <> struct ref_mut_proxy<::api::Verbosity> : ref_proxy<::api::Verbosity> {
		using ref_proxy<::api::Verbosity>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void level_set(::api::Level value);
	};
	template <> struct ref_proxy<::api::Site> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Url> home_get() const;
	};
	template <> struct ref_mut_proxy<::api::Site> : ref_proxy<::api::Site> {
		using ref_proxy<::api::Site>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void home_set(::api::Url value);
	};
	template <> struct ref_proxy<::api::Trail> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::values::slice_Point> points() const;
		::rs::ref<::api::values::slice_Label> labels() const;
		::std::vector<::api::Point> iter() const;
		::std::vector<::api::str> names() const;
		::std::vector<::api::Point> beyond(::std::int32_t x) const;
		::api::buf bytes() const;
	};
	template <> struct ref_mut_proxy<::api::Trail> : ref_proxy<::api::Trail> {
		using ref_proxy<::api::Trail>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::std::vector<::api::Label> drain();
	};
	template <> struct ref_proxy<::api::Worker> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t id() const;
	};
	template <> struct ref_mut_proxy<::api::Worker> : ref_proxy<::api::Worker> {
		using ref_proxy<::api::Worker>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Handle> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t count() const;
	};
	template <> struct ref_mut_proxy<::api::Handle> : ref_proxy<::api::Handle> {
		using ref_proxy<::api::Handle>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Holder> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t level_get() const;
		::std::uint64_t doubled() const;
	};
	template <> struct ref_mut_proxy<::api::Holder> : ref_proxy<::api::Holder> {
		using ref_proxy<::api::Holder>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Tag> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Tag> : ref_proxy<::api::Tag> {
		using ref_proxy<::api::Tag>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		template <class F0> ::rs::ref<::api::values::str> tagged(const ::rs::ref_mut<::api::values::u32> &n, F0 &&f);
	};
	template <> struct ref_proxy<::api::Shelf> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::values::str> genre_get() const;
		::rs::ref<::api::Book> book(::std::uint32_t at) const;
		::rs::ref<::api::values::str> label() const;
		::std::optional<::rs::ref<::api::Book>> find(::rs::argument<::api::values::str, ::rs::str_view> title) const;
		::std::optional<::rs::ref<::api::values::str>> first_title() const;
		::rs::ref<::api::values::str> tuck(::api::Leaf first, ::api::Leaf second) const;
		::rs::ref<::api::Book> titled(::rs::ref<::api::values::str> title) const;
	};
	template <> struct ref_mut_proxy<::api::Shelf> : ref_proxy<::api::Shelf> {
		using ref_proxy<::api::Shelf>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void add(::api::Book book);
		::rs::ref_mut<::api::Book> book_mut(::std::uint32_t at);
	};
	template <> struct ref_proxy<::api::Scratch> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::Scratch> : ref_proxy<::api::Scratch> {
		using ref_proxy<::api::Scratch>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::rs::ref_mut<::api::values::slice_u8> bytes_mut();
		::rs::ref_mut<::api::values::str> text_mut();
		::std::tuple<::std::optional<::rs::ref_mut<::api::values::slice_u8>>, ::std::optional<::rs::ref_mut<::api::values::str>>> parts_mut();
		::rs::ref_mut<::api::values::slice_u8> bytes_past(::rs::ref<::api::values::str> mark);
		::std::optional<::rs::ref_mut<::api::values::str>> text_past(::rs::ref<::api::values::str> mark);
	};
	template <> struct ref_proxy<::api::Satchel> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::Book book_get() const;
		::std::uint8_t seed() const;
	};
	template <> struct ref_mut_proxy<::api::Satchel> : ref_proxy<::api::Satchel> {
		using ref_proxy<::api::Satchel>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void book_set(::api::Book value);
	};
	template <> struct ref_proxy<::api::KeyIndex> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool contains(::rs::ref<::api::Key> key) const;
	};
	template <> struct ref_mut_proxy<::api::KeyIndex> : ref_proxy<::api::KeyIndex> {
		using ref_proxy<::api::KeyIndex>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Lexicon> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::vector<::api::str> words() const;
		::std::vector<::api::str> cows() const;
		::std::vector<::api::str> lent() const;
		::std::optional<::api::result<::api::str, ::api::str>> either(::std::uint32_t n) const;
		::std::optional<::api::str> last() const;
		::api::str boxed() const;
		::std::vector<::api::buf> bytes() const;
		::std::vector<::std::tuple<::api::str, ::api::str>> pairs() const;
	};
	template <> struct ref_mut_proxy<::api::Lexicon> : ref_proxy<::api::Lexicon> {
		using ref_proxy<::api::Lexicon>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Counter> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t get() const;
		::std::uint64_t offset(::std::uint64_t handle, ::std::uint64_t h) const;
		::rs::ref<::api::values::str> name() const;
		bool edited() const;
		::std::uint64_t plus(const ::api::Counter *other) const;
		::std::uint64_t clamped(const ::api::Counter *low, const ::api::Counter *high) const;
		::api::Counter_plus_later_future plus_later(const ::api::Counter *other) const;
		bool add_to(::api::Counter *other) const;
		bool is(::rs::argument<::api::values::str, ::rs::str_view> name) const;
	};
	template <> struct ref_mut_proxy<::api::Counter> : ref_proxy<::api::Counter> {
		using ref_proxy<::api::Counter>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::api::result<::std::uint64_t, ::api::Error> add(::std::uint64_t n);
		::api::result<::std::uint64_t, ::api::Error> sub(::std::uint64_t n);
		void rename(::api::str_input name);
	};
	template <> struct ref_proxy<::api::Meter> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t add(::std::uint64_t n) const;
		::std::uint64_t count() const;
		::api::Meter_sum_later_future sum_later(::rs::ref<::api::Meter> other) const;
	};
	template <> struct ref_mut_proxy<::api::Meter> : ref_proxy<::api::Meter> {
		using ref_proxy<::api::Meter>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void reset();
	};
	template <> struct ref_proxy<::api::Meters> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Meter> last_get() const;
		::std::optional<::rs::ref<::api::Meter>> spare_get() const;
		::rs::ref<::api::Meter> first() const;
	};
	template <> struct ref_mut_proxy<::api::Meters> : ref_proxy<::api::Meters> {
		using ref_proxy<::api::Meters>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void last_set(::api::Meter value);
		void spare_set(::std::optional<::api::Meter> value);
		void clear();
	};
	template <> struct ref_proxy<::api::Registry> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Counter> first_get() const;
		::std::optional<::rs::ref<::api::Counter>> last() const;
	};
	template <> struct ref_mut_proxy<::api::Registry> : ref_proxy<::api::Registry> {
		using ref_proxy<::api::Registry>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void first_set(::api::Counter value);
		void push(::api::Counter counter);
		template <class F0> bool edit(F0 &&edit);
	};
	template <> struct ref_proxy<::api::Ledger> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t published() const;
		::api::str title() const;
	};
	template <> struct ref_mut_proxy<::api::Ledger> : ref_proxy<::api::Ledger> {
		using ref_proxy<::api::Ledger>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void seal();
	};
	template <> struct ref_proxy<::api::Sheet> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::rs::ref<::api::values::string> title_get() const;
		::std::uint32_t lines() const;
		::api::str describe() const;
	};
	template <> struct ref_mut_proxy<::api::Sheet> : ref_proxy<::api::Sheet> {
		using ref_proxy<::api::Sheet>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void title_set(::api::str_input value);
		void write(::rs::argument<::api::values::str, ::rs::str_view> line);
	};
	template <> struct ref_proxy<::api::Name> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::rs::ref<::api::values::str> as_str() const;
		::api::Name join(::rs::ref<::api::Name> other) const;
		bool shares(::rs::ref<::api::Name> other) const;
	};
	template <> struct ref_mut_proxy<::api::Name> : ref_proxy<::api::Name> {
		using ref_proxy<::api::Name>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void rename(::api::str_input text);
	};
	template <> struct ref_proxy<::api::Channel> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		void send(::api::input payload) const;
		::api::Channel_recv_future recv() const;
		void notify(const ::api::waker &waker_) const;
		::api::Channel_send_later_future send_later(::api::input payload) const;
		::api::Channel_tagged_future tagged(::rs::ref<::api::values::str> tag) const;
		::api::Channel_itemized_future itemized(::std::optional<::api::slice<::std::uint32_t>> items_) const;
		::api::Channel_poll_take_future poll_take() const;
		void listen(const ::api::waker &cx) const;
		::api::Channel_recv_sized_future recv_sized() const;
		::api::Channel_recv_nonempty_future recv_nonempty() const;
		::api::Feed feed() const;
		void send_from_thread(::api::input payload) const;
	};
	template <> struct ref_mut_proxy<::api::Channel> : ref_proxy<::api::Channel> {
		using ref_proxy<::api::Channel>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void clear();
		::api::Channel_poll_measure_future poll_measure(::std::size_t extra);
	};
	template <> struct ref_proxy<::api::Hasp> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool set() const;
	};
	template <> struct ref_mut_proxy<::api::Hasp> : ref_proxy<::api::Hasp> {
		using ref_proxy<::api::Hasp>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Message> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::optional<::api::Stamp> stamp_get() const;
		::rs::ref<::api::values::slice_u8> payload_get() const;
		bool sent() const;
	};
	template <> struct ref_mut_proxy<::api::Message> : ref_proxy<::api::Message> {
		using ref_proxy<::api::Message>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void stamp_set(const ::std::optional<::api::Stamp> &value);
		void payload_set(::api::input value);
	};
	template <> struct ref_proxy<::api::Node> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t value_get() const;
		::std::optional<::rs::ref<::api::Node>> next_get() const;
		::std::uint64_t sum() const;
	};
	template <> struct ref_mut_proxy<::api::Node> : ref_proxy<::api::Node> {
		using ref_proxy<::api::Node>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void value_set(::std::uint64_t value);
		void next_set(::std::optional<::api::Node> value);
		void push(::std::uint64_t value);
	};
	template <> struct ref_proxy<::api::Tally> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint32_t bump() const;
		::std::uint32_t hold_dropping(::std::unique_ptr<::api::Log> log, ::rs::ref<::api::Barrier> barrier) const;
	};
	template <> struct ref_mut_proxy<::api::Tally> : ref_proxy<::api::Tally> {
		using ref_proxy<::api::Tally>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Tallies> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Tally> first() const;
		::rs::ref<::api::Meters> meters() const;
	};
	template <> struct ref_mut_proxy<::api::Tallies> : ref_proxy<::api::Tallies> {
		using ref_proxy<::api::Tallies>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Local> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Local> view() const;
		::std::uint32_t bump() const;
		::api::Local share() const;
		template <class F0> ::std::uint32_t visit(F0 &&f) const;
		::std::uint64_t thread_number() const;
		bool on_own_thread() const;
	};
	template <> struct ref_mut_proxy<::api::Local> : ref_proxy<::api::Local> {
		using ref_proxy<::api::Local>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::rs::ref_mut<::api::Local> view_mut();
	};
	template <> struct ref_proxy<::api::Fudged> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t n() const;
	};
	template <> struct ref_mut_proxy<::api::Fudged> : ref_proxy<::api::Fudged> {
		using ref_proxy<::api::Fudged>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Plain> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t n_get() const;
		bool on_get() const;
		::std::uint64_t count() const;
		::std::uint64_t steps() const;
		::std::uint32_t locals() const;
		::std::uint32_t visit() const;
		::api::Plain again() const;
		::std::optional<::api::Plain> again_if_on() const;
		::api::PlainFields fields() const;
		::api::PlainState state() const;
		::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	template <> struct ref_mut_proxy<::api::Plain> : ref_proxy<::api::Plain> {
		using ref_proxy<::api::Plain>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void n_set(::std::uint64_t value);
		void on_set(bool value);
		void recount(::std::uint64_t n);
	};
	template <> struct ref_proxy<::api::PlainState> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::PlainState> : ref_proxy<::api::PlainState> {
		using ref_proxy<::api::PlainState>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Labeled> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::rs::ref<::api::values::str> label() const;
	};
	template <> struct ref_mut_proxy<::api::Labeled> : ref_proxy<::api::Labeled> {
		using ref_proxy<::api::Labeled>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Gauge> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		void set(::std::uint64_t level) const;
		::std::uint64_t level() const;
		::api::Gauge_later_future later() const;
		::api::Gauge_reaches_future reaches(::std::uint64_t this_) const;
	};
	template <> struct ref_mut_proxy<::api::Gauge> : ref_proxy<::api::Gauge> {
		using ref_proxy<::api::Gauge>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Latch> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool set(::std::uint32_t value) const;
		::std::optional<::std::uint32_t> get() const;
	};
	template <> struct ref_mut_proxy<::api::Latch> : ref_proxy<::api::Latch> {
		using ref_proxy<::api::Latch>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Token> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t id_get() const;
		::std::vector<::api::Token> twice() const;
	};
	template <> struct ref_mut_proxy<::api::Token> : ref_proxy<::api::Token> {
		using ref_proxy<::api::Token>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void id_set(::std::uint32_t value);
	};
	template <> struct ref_proxy<::api::Stack> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::size_t depth() const;
		::std::uint64_t depth_past_Point(const ::api::Point &from) const;
		::std::uint64_t depth_past_Counter(::rs::ref<::api::Counter> from) const;
		::std::uint64_t depth_past_Size(const ::api::Size &from) const;
		::std::uint64_t depth_past_Wrap_u32(const ::api::Wrap_u32 &from) const;
		::std::uint64_t depth_past_polar_Point(const ::api::polar_Point &from) const;
	};
	template <> struct ref_mut_proxy<::api::Stack> : ref_proxy<::api::Stack> {
		using ref_proxy<::api::Stack>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void push(::api::Counter item);
		::std::optional<::api::Counter> pop();
	};
	template <> struct ref_proxy<::api::Refusal> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str to_string() const;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::Refusal> : ref_proxy<::api::Refusal> {
		using ref_proxy<::api::Refusal>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Fault> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str to_string() const;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::Fault> : ref_proxy<::api::Fault> {
		using ref_proxy<::api::Fault>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::c> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::c> : ref_proxy<::api::c> {
		using ref_proxy<::api::c>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Quantity> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::Quantity> : ref_proxy<::api::Quantity> {
		using ref_proxy<::api::Quantity>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Pass> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::Pass> : ref_proxy<::api::Pass> {
		using ref_proxy<::api::Pass>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Key> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t hash_of() const;
	};
	template <> struct ref_mut_proxy<::api::Key> : ref_proxy<::api::Key> {
		using ref_proxy<::api::Key>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Pinboard> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		void post(::rs::argument<::api::values::str, ::rs::str_view> text) const;
		::api::str posts() const;
		::api::str take_posts() const;
	};
	template <> struct ref_mut_proxy<::api::Pinboard> : ref_proxy<::api::Pinboard> {
		using ref_proxy<::api::Pinboard>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void clear();
	};
	template <> struct ref_proxy<::api::Book> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::rs::ref<::api::values::str> title() const;
		::std::uint32_t pages() const;
		bool same(::rs::ref<::api::Book> other) const;
	};
	template <> struct ref_mut_proxy<::api::Book> : ref_proxy<::api::Book> {
		using ref_proxy<::api::Book>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void retitle(::rs::argument<::api::values::str, ::rs::str_view> title);
	};
	template <> struct ref_proxy<::api::UniqueKey> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::str name() const;
	};
	template <> struct ref_mut_proxy<::api::UniqueKey> : ref_proxy<::api::UniqueKey> {
		using ref_proxy<::api::UniqueKey>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::KeyBag> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::ref<::api::Key> key_get() const;
	};
	template <> struct ref_mut_proxy<::api::KeyBag> : ref_proxy<::api::KeyBag> {
		using ref_proxy<::api::KeyBag>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void key_set(::api::Key value);
	};
	template <> struct ref_proxy<::api::clash_Seed> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t value() const;
		bool bool_() const;
	};
	template <> struct ref_mut_proxy<::api::clash_Seed> : ref_proxy<::api::clash_Seed> {
		using ref_proxy<::api::clash_Seed>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::clash_Empty_string> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool is_empty() const;
	};
	template <> struct ref_mut_proxy<::api::clash_Empty_string> : ref_proxy<::api::clash_Empty_string> {
		using ref_proxy<::api::clash_Empty_string>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::clash_Store> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint32_t free() const;
		::std::uint32_t close() const;
		void wait() const;
		void finalize() const;
		::std::uint32_t take(const ::api::Ticket &ticket) const;
		::std::uint32_t count() const;
		::std::uint32_t open() const;
	};
	template <> struct ref_mut_proxy<::api::clash_Store> : ref_proxy<::api::clash_Store> {
		using ref_proxy<::api::clash_Store>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::clash_Reader> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		void wait(::std::uint64_t ms) const;
	};
	template <> struct ref_mut_proxy<::api::clash_Reader> : ref_proxy<::api::clash_Reader> {
		using ref_proxy<::api::clash_Reader>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::api::result<::std::uint8_t, ::api::clash_Malformed> read_byte();
		::api::result<void, ::api::clash_Malformed> unread_byte();
	};
	template <> struct ref_proxy<::api::clash_Notch_> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str to_string() const;
		::rs::str debug() const;
		::std::uint32_t count() const;
	};
	template <> struct ref_mut_proxy<::api::clash_Notch_> : ref_proxy<::api::clash_Notch_> {
		using ref_proxy<::api::clash_Notch_>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Pinned> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t value_get() const;
		::rs::ref<::api::Tally> tally() const;
		::rs::ref<::api::Part> part() const;
	};
	template <> struct ref_mut_proxy<::api::Pinned> : ref_proxy<::api::Pinned> {
		using ref_proxy<::api::Pinned>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void value_set(::std::uint64_t value);
	};
	template <> struct ref_proxy<::api::Guarded> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t n_get() const;
		bool on_get() const;
		::std::uint64_t count() const;
		::std::uint64_t steps() const;
		::std::uint32_t locals() const;
		::std::uint32_t visit() const;
		::api::Plain again() const;
		::std::optional<::api::Plain> again_if_on() const;
		::api::PlainFields fields() const;
		::api::PlainState state() const;
		::std::array<::std::uint64_t, 2> beside(::rs::argument<::api::values::str, ::rs::str_view> text) const;
	};
	template <> struct ref_mut_proxy<::api::Guarded> : ref_proxy<::api::Guarded> {
		using ref_proxy<::api::Guarded>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Barrier> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		void open() const;
	};
	template <> struct ref_mut_proxy<::api::Barrier> : ref_proxy<::api::Barrier> {
		using ref_proxy<::api::Barrier>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::Hooked> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t n_get() const;
		::std::uint64_t count() const;
	};
	template <> struct ref_mut_proxy<::api::Hooked> : ref_proxy<::api::Hooked> {
		using ref_proxy<::api::Hooked>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void n_set(::std::uint64_t value);
	};
	template <> struct ref_proxy<::api::Forged> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t n_get() const;
	};
	template <> struct ref_mut_proxy<::api::Forged> : ref_proxy<::api::Forged> {
		using ref_proxy<::api::Forged>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void n_set(::std::uint64_t value);
	};
	template <> struct ref_proxy<::api::Part> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t value_get() const;
	};
	template <> struct ref_mut_proxy<::api::Part> : ref_proxy<::api::Part> {
		using ref_proxy<::api::Part>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void value_set(::std::uint64_t value);
	};
	template <> struct ref_proxy<::api::Tolled> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::std::uint64_t n() const;
		::std::array<::api::Tolled, 1> alone() const;
	};
	template <> struct ref_mut_proxy<::api::Tolled> : ref_proxy<::api::Tolled> {
		using ref_proxy<::api::Tolled>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Clash> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::optional<::api::Point> point() const;
		::api::buf bytes() const;
		::api::Reading reading(::std::uint32_t kotlin) const;
		::api::buf joined(::rs::argument<::api::values::slice_u8, ::rs::view> lent, ::api::input owned, ::std::optional<::api::input> maybe) const;
		::api::Clash_tagged_future tagged(::rs::ref<::api::values::str> tag) const;
		::api::Stamp stamp(::std::uint64_t kotlin) const;
		::api::Moment moment(::std::uint64_t kotlin) const;
		::api::str describe(::rs::argument<::api::values::str, ::rs::str_view> text, ::std::uint32_t n, ::api::Shape shape, const ::rs::ref_mut<::api::values::u32> &out) const;
	};
	template <> struct ref_mut_proxy<::api::values::Clash> : ref_proxy<::api::values::Clash> {
		using ref_proxy<::api::values::Clash>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Extent> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Extent> : ref_proxy<::api::values::Extent> {
		using ref_proxy<::api::values::Extent>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void start_set(::std::uint64_t value);
		::std::uint64_t slide(::std::uint64_t by);
	};
	template <> struct ref_proxy<::api::values::Hits> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Hits> : ref_proxy<::api::values::Hits> {
		using ref_proxy<::api::values::Hits>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void hits_set(::std::uint64_t value);
		void misses_set(::std::uint64_t value);
		void add(const ::api::Hits &other);
		bool eq(const ::api::Hits &other);
	};
	template <> struct ref_proxy<::api::values::Label> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::result<::std::tuple<::rs::ref<::api::values::str>, ::std::optional<::rs::ref<::api::values::str>>>, ::rs::ref<::api::values::string>> words() const;
	};
	template <> struct ref_mut_proxy<::api::values::Label> : ref_proxy<::api::values::Label> {
		using ref_proxy<::api::values::Label>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Lamp> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Lamp> : ref_proxy<::api::values::Lamp> {
		using ref_proxy<::api::values::Lamp>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		bool toggle();
	};
	template <> struct ref_proxy<::api::values::Packet> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Packet> : ref_proxy<::api::values::Packet> {
		using ref_proxy<::api::values::Packet>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void advance();
	};
	template <> struct ref_proxy<::api::values::Peer> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::vector<::api::str> aliases() const;
		::api::Peer next(::rs::argument<::api::values::str, ::rs::str_view> name) const;
	};
	template <> struct ref_mut_proxy<::api::values::Peer> : ref_proxy<::api::values::Peer> {
		using ref_proxy<::api::values::Peer>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Reading> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::optional<::api::Reading> next() const;
	};
	template <> struct ref_mut_proxy<::api::values::Reading> : ref_proxy<::api::values::Reading> {
		using ref_proxy<::api::values::Reading>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Regs> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Regs> : ref_proxy<::api::values::Regs> {
		using ref_proxy<::api::values::Regs>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void fcw_set(::std::uint16_t value);
		void wide_set(::std::uint64_t value);
		void at_set(const ::api::Point &value);
		void tag_set(::std::uint8_t value);
	};
	template <> struct ref_proxy<::api::values::Score> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Score> : ref_proxy<::api::values::Score> {
		using ref_proxy<::api::values::Score>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		void add(const ::api::Score &other);
		::std::uint64_t take();
		::std::uint64_t note(const ::api::Mark &mark);
		::std::tuple<::std::uint64_t, ::std::uint64_t> absorb(const ::rs::ref_mut<::api::values::Score> &other);
	};
	template <> struct ref_proxy<::api::values::Seat> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t count() const;
	};
	template <> struct ref_mut_proxy<::api::values::Seat> : ref_proxy<::api::values::Seat> {
		using ref_proxy<::api::values::Seat>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Stamped> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t total() const;
	};
	template <> struct ref_mut_proxy<::api::values::Stamped> : ref_proxy<::api::values::Stamped> {
		using ref_proxy<::api::values::Stamped>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Walk> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
	};
	template <> struct ref_mut_proxy<::api::values::Walk> : ref_proxy<::api::values::Walk> {
		using ref_proxy<::api::values::Walk>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
		::std::uint32_t step(::std::uint32_t n, ::rs::argument<::api::values::str, ::rs::str_view> last_);
		::rs::ref<::api::values::str> feed(::rs::ref<::api::values::str> text);
	};
	template <> struct ref_proxy<::api::values::Weighted> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::std::uint64_t total() const;
	};
	template <> struct ref_mut_proxy<::api::values::Weighted> : ref_proxy<::api::values::Weighted> {
		using ref_proxy<::api::values::Weighted>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
	template <> struct ref_proxy<::api::values::Window> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		bool contains(::std::uint64_t n) const;
	};
	template <> struct ref_mut_proxy<::api::values::Window> : ref_proxy<::api::values::Window> {
		using ref_proxy<::api::values::Window>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// core.hpp
#ifndef API_HPP_CRATE0
#define API_HPP_CRATE0
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE IoError {
		RUST2_FFI_UNCONSUMED IoError(IoError &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		IoError &operator=(IoError &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str to_string() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		RUST2_FFI_CALLABLE ::api::IoErrorKind kind() const;
		RUST2_FFI_CALLABLE ::std::optional<::std::int32_t> raw_os_error() const;
	};
	class RUST2_FFI_CONSUMABLE std_num_ParseIntError {
		RUST2_FFI_UNCONSUMED std_num_ParseIntError(std_num_ParseIntError &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		std_num_ParseIntError &operator=(std_num_ParseIntError &&other) noexcept = default;
	};
	class IoErrorKind {
		friend bool operator==(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend bool operator!=(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend bool operator<(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend bool operator<=(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend bool operator>(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend bool operator>=(const IoErrorKind &a_2, const IoErrorKind &b_);
		friend ::std::weak_ordering operator<=>(const IoErrorKind &a_2, const IoErrorKind &b_);
		::api::str to_string() const;
		::api::str debug() const;
	};
	inline bool operator==(const IoErrorKind &a_2, const IoErrorKind &b_);
	inline bool operator<(const IoErrorKind &a_2, const IoErrorKind &b_);
	inline bool operator<=(const IoErrorKind &a_2, const IoErrorKind &b_);
	inline bool operator>(const IoErrorKind &a_2, const IoErrorKind &b_);
	inline bool operator>=(const IoErrorKind &a_2, const IoErrorKind &b_);
	inline ::std::weak_ordering operator<=>(const IoErrorKind &a_2, const IoErrorKind &b_);
}
namespace rs::detail {
	template <> struct ref_proxy<::api::IoError> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str to_string() const;
		::rs::str debug() const;
		::api::IoErrorKind kind() const;
		::std::optional<::std::int32_t> raw_os_error() const;
	};
	template <> struct ref_mut_proxy<::api::IoError> : ref_proxy<::api::IoError> {
		using ref_proxy<::api::IoError>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// dep.hpp
#ifndef API_HPP_CRATE2
#define API_HPP_CRATE2
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE Area {
		RUST2_FFI_UNCONSUMED Area(Area &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Area &operator=(Area &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Area(const Area &other) = default;
		Area &operator=(const Area &other) = default;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::Area new_(const ::api::Size &size);
		RUST2_FFI_CALLABLE ::api::Size size() const;
		RUST2_FFI_CALLABLE ::std::uint64_t pixels() const;
		RUST2_FFI_CALLABLE ::std::uint64_t scaled_Point(const ::api::Point &by) const;
	};
	struct Size {
		::std::uint32_t width;
		::std::uint32_t height;
		friend bool operator==(const Size &a_2, const Size &b_);
		friend bool operator!=(const Size &a_2, const Size &b_);
		::api::str debug() const;
	};
	inline bool operator==(const Size &a_2, const Size &b_);
}
namespace rs::detail {
	template <> struct ref_proxy<::api::Area> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str debug() const;
		::api::Size size() const;
		::std::uint64_t pixels() const;
		::std::uint64_t scaled_Point(const ::api::Point &by) const;
	};
	template <> struct ref_mut_proxy<::api::Area> : ref_proxy<::api::Area> {
		using ref_proxy<::api::Area>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// rt.hpp
#ifndef API_HPP_RT
#define API_HPP_RT
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "../api.h"
#include "rust2/std.hpp"
#ifdef __ANDROID__
#include <android/log.h>
#include <android/set_abort_message.h>
#endif
extern "C" ::std_ref api_reborrow(::std_ref, ::std_status *);
extern "C" ::std_ref api_Board_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Board_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pad_u16_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pad_u16_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pad_u8_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pad_u8_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Layered_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Layered_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Marker_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Marker_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Batch_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Batch_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Batch_2_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Batch_2_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Waiter_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Waiter_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Feed_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Feed_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Countdown_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Countdown_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Retired_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Retired_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Folio_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Folio_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Moor_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Moor_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Logger_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Logger_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Journal_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Journal_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Epilogue_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Epilogue_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Wrapped_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Wrapped_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Relabeled_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Relabeled_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Buffer_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Buffer_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_LocalWaiter_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_LocalWaiter_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Retry_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Retry_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Digest_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Digest_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Cursor_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Cursor_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Outer_Inner_u8_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Outer_Inner_u8_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Slot_u32_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Slot_u32_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Slot_u8_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Slot_u8_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Resolving_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Resolving_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Codecs_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Codecs_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Der_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Der_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Verbosity_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Verbosity_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Site_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Site_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Trail_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Trail_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Worker_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Worker_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Handle_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Handle_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Holder_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Holder_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tag_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tag_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Shelf_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Shelf_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Scratch_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Scratch_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Leaf_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Leaf_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Satchel_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Satchel_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_KeyIndex_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_KeyIndex_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Lexicon_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Lexicon_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Area_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Area_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Counter_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Counter_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Meter_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Meter_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Meters_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Meters_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Registry_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Registry_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Ledger_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Ledger_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Sheet_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Sheet_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Name_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Name_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Channel_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Channel_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hasp_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hasp_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Message_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Message_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Node_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Node_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tally_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tally_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tallies_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tallies_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Local_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Local_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Fudged_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Fudged_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Plain_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Plain_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_PlainState_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_PlainState_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Labeled_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Labeled_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Gauge_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Gauge_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Latch_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Latch_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Token_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Token_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Stack_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Stack_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Refusal_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Refusal_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Fault_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Fault_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_c_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_c_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Quantity_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Quantity_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pass_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pass_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Key_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Key_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pinboard_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pinboard_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Book_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Book_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_UniqueKey_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_UniqueKey_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_KeyBag_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_KeyBag_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Seed_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Seed_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Empty_string_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Empty_string_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Store_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Store_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Reader_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Reader_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Notch_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_clash_Notch_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_tls_Session_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_tls_Session_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Url_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Url_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Json_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Json_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_IoError_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_IoError_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Spawned_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Spawned_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_LogThread_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_LogThread_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_LogKeeper_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_LogKeeper_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pinned_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Pinned_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Guarded_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Guarded_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Barrier_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Barrier_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hooked_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hooked_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Forged_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Forged_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Part_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Part_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tolled_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Tolled_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_ByteFields_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_ByteFields_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Clash_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Clash_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Event_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Event_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Extent_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Extent_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hits_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Hits_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Label_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Label_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Lamp_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Lamp_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Packet_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Packet_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Parcel_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Parcel_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Peer_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Peer_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Point_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Point_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Reading_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Reading_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Regs_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Regs_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Score_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Score_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Seat_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Seat_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Span_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Span_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Stamped_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Stamped_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Walk_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Walk_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Weighted_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Weighted_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Window_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Window_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_Word_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_Word_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_array_u8_3_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_array_u8_3_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_bytes_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_hash_set_PathEntry_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_option_Reading_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_option_Reading_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_set_Rung_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_ByteFields_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_Fudged_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_Label_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_Point_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_Seat_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_Ticket_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_bytes_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_i64_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_string_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_slice_u32_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_string_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_tuple_vec_u8_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_tuple_vec_u8_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_tuple_vec_u8_u32_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_tuple_vec_u8_u32_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_u32_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_u32_lend_mut(::std_ref, ::std_status *);
extern "C" ::std_ref api_vec_Point_lend_ref(::std_ref, ::std_status *);
extern "C" ::std_ref api_vec_u8_lend_ref(::std_ref, ::std_status *);
extern "C" void api_Score_absorb_ref_native(api_Score *self, api_Score_mut other, uint64_t *out0, uint64_t *out1, std_status *status);
extern "C" api_Peer api_Peer_next_ref_native(const api_Peer *self, api_str_arg name, std_status *status);
extern "C" uint32_t api_Walk_step_ref_native(api_Walk *self, uint32_t n, api_str_arg last, std_status *status);
extern "C" std_str_ref api_Walk_feed_ref_native(api_Walk *self, std_str_ref text, std_status *status);
extern "C" std_buf api_Clash_joined_ref_native(const api_Clash *self, api_bytes_arg lent, std_buf owned, std_buf maybe, std_status *status);
extern "C" api_Clash_tagged_future *api_Clash_tagged_ref_native(const api_Clash *self, std_str_ref tag, std_status *status);
extern "C" std_buf api_Clash_describe_ref_native(const api_Clash *self, api_str_arg text, uint32_t n, api_Shape shape, api_u32_mut out_, std_status *status);
namespace api {
	using namespace ::rs;
	using bound = ::std_bound;
	using bound_isize = ::api_bound_isize;
	using bound_u64 = ::api_bound_u64;
	using bounds_u64 = ::api_bounds_u64;
	using range_u32 = ::api_range_u32;
	using range_u64 = ::api_range_u64;
	using range_usize = ::api_range_usize;
	enum class Shape;
	enum class Status_2;
	enum class Family;
	enum class VecClashTone;
	enum class Tier;
	enum class TagAlias;
	enum class clash_Level;
	enum class clash_Op;
	enum class Level;
	struct Parcel;
	struct Needle_f32;
	struct Weighted;
	struct Stamped;
	struct CancellationError;
	struct PacketBatch;
	struct Hasher;
	struct IdKey;
	struct Size;
	struct Point;
	struct Label;
	struct Note;
	struct Reading;
	struct Packaged;
	struct Atlas;
	struct Span;
	struct Window;
	class Ticket;
	struct Seat;
	class Stamp;
	class Moment;
	class LongArray;
	struct JvmField;
	struct JvmStatic;
	struct OptIn;
	class Wide;
	struct Clocked;
	class Rated;
	class Score;
	class Hits;
	class Regs;
	class Extent;
	struct Badged;
	struct MaybeBadged;
	class Loose;
	struct PlainFields;
	struct Packet;
	struct ByteFields;
	struct Pair_Size_u8;
	struct Pair_non_zero_u16;
	struct Pair_u32;
	struct Pair_u8_Size;
	struct Left_Right_u8;
	struct Left_u8;
	struct Right_Left_u8;
	struct Right_u8;
	struct Inner_u8;
	struct Boxed_u16;
	struct Boxed_u8;
	struct LogCount;
	struct Wrap_u32;
	struct PolarTurn;
	struct Peer;
	struct Shadowed;
	struct Numbers;
	struct Measure;
	struct Limits_bytes;
	struct Limits_duration;
	struct Page;
	struct Booth;
	struct Cancelled;
	struct StartSeekable;
	struct DoubleArray;
	struct NonZeros;
	struct a;
	struct Qualifiers;
	struct Version;
	struct Spot;
	struct Deprecated;
	struct Dial;
	struct Knob;
	struct Walk;
	struct Cell;
	struct Grid;
	struct Tagged;
	struct TaggedOuter;
	struct PathEntry;
	struct KeyFields;
	struct KeyRef;
	class Word;
	struct polar_Point;
	struct polar_Turn;
	struct macros_Streams;
	struct clash_Tone;
	struct clash_TONE;
	struct clash_Span;
	struct clash_Any;
	struct clash_Break;
	struct clash_Malformed;
	struct clash_Described;
	struct clash_Errno;
	struct clash_Escaped;
	struct clash_Underscored;
	struct tls_policy_Lifetime;
	class IoErrorKind;
	struct Core;
	struct Rung;
	class Board;
	class Tab;
	class Receipt;
	class Draft;
	class Filed_Receipt;
	class Pad_u16;
	class Pad_u8;
	class Layered;
	class Marker;
	class Batch;
	class Batch_2;
	class Waiter;
	class Feed;
	class Countdown;
	class Retired;
	class Folio;
	class Moor;
	class Logger;
	class Journal;
	class Epilogue;
	class Wrapped;
	class Relabeled;
	class Buffer;
	class LocalWaiter;
	class Retry;
	class Digest;
	class Cursor;
	class Outer_Inner_u8;
	class Slot_u32;
	class Slot_u8;
	class Resolving;
	class Codecs;
	class Der;
	class Verbosity;
	class Site;
	class Trail;
	class Worker;
	class Handle;
	class Holder;
	class Tag;
	class Shelf;
	class Scratch;
	class Leaf;
	class Satchel;
	class KeyIndex;
	class Lexicon;
	class Area;
	class Counter;
	class Meter;
	class Meters;
	class Registry;
	class Ledger;
	class Slip;
	class Sheet;
	class Name;
	class Channel;
	class Gap;
	class Berth;
	class Mark;
	class Hasp;
	class Message;
	class Node;
	class Tally;
	class Tallies;
	class Local;
	class Badge;
	class Fudged;
	class Plain;
	class PlainState;
	class Labeled;
	class Gauge;
	class Latch;
	class Token;
	class Stack;
	class Refusal;
	class Fault;
	class c;
	class Quantity;
	class Pass;
	class Key;
	class Pinboard;
	class Book;
	class UniqueKey;
	class CopyKey;
	class KeyBag;
	class clash_Seed;
	class clash_Empty_string;
	class clash_Store;
	class clash_Reader;
	class clash_Notch_;
	class tls_Session;
	class Url;
	class Json;
	class Instant;
	class IoError;
	class std_num_ParseIntError;
	class tls_Config;
	class tls_Cert;
	class tls_Resolver;
	class tls_Codec;
	class Spawned;
	class LogThread;
	class LogKeeper;
	class Pinned;
	class Guarded;
	class Barrier;
	class Hooked;
	class Forged;
	class Part;
	class Tolled;
	class Log;
	class Sensor;
	class Scan;
	class Beat;
	class Turner;
	class Undo;
	class Stretch;
	class clash_Source;
	class clash_Eraser;
	class clash_Count_;
	struct Choice_Empty;
	struct Choice_Picked;
	using Choice = ::std::variant<Choice_Empty, Choice_Picked>;
	struct Array_U8x4;
	using Array = ::std::variant<Array_U8x4>;
	struct Platform_Wasm;
	struct Platform_Native;
	using Platform = ::std::variant<Platform_Wasm, Platform_Native>;
	struct Placement_Anywhere;
	struct Placement_Pinned;
	using Placement = ::std::variant<Placement_Anywhere, Placement_Pinned>;
	struct Event_Moved;
	struct Event_Named;
	struct Event_Done;
	using Event = ::std::variant<Event_Moved, Event_Named, Event_Done>;
	struct Clash_Point;
	struct Clash_Shape;
	struct Clash_Event;
	struct Clash_Double;
	struct Clash_Float;
	struct Clash_String;
	struct Clash_Int;
	struct Clash_Boolean;
	struct Clash_Native;
	struct Clash_Bytes;
	struct Clash_Any;
	struct Clash_Unit;
	struct Clash_Waker;
	struct Clash_Mut;
	struct Clash_Pair;
	struct Clash_Stamp;
	struct Clash_Moment;
	using Clash = ::std::variant<Clash_Point, Clash_Shape, Clash_Event, Clash_Double, Clash_Float, Clash_String, Clash_Int, Clash_Boolean, Clash_Native, Clash_Bytes, Clash_Any, Clash_Unit, Clash_Waker, Clash_Mut, Clash_Pair, Clash_Stamp, Clash_Moment>;
	struct Stage_Init;
	struct Stage_Done;
	using Stage = ::std::variant<Stage_Init, Stage_Done>;
	struct Error_Underflow;
	struct Error_Overflow;
	using Error = ::std::variant<Error_Underflow, Error_Overflow>;
	struct Badging_Blank;
	struct Badging_Badge;
	using Badging = ::std::variant<Badging_Blank, Badging_Badge>;
	struct ByteItem_Empty;
	struct ByteItem_Data;
	using ByteItem = ::std::variant<ByteItem_Empty, ByteItem_Data>;
	struct Labelled_Tagged;
	struct Labelled_Bare;
	using Labelled = ::std::variant<Labelled_Tagged, Labelled_Bare>;
	struct b_One;
	struct b_Two;
	using b = ::std::variant<b_One, b_Two>;
	struct Builtin_Any;
	struct Builtin_Boolean;
	struct Builtin_Int;
	struct Builtin_Native;
	using Builtin = ::std::variant<Builtin_Any, Builtin_Boolean, Builtin_Int, Builtin_Native>;
	struct Rank_Unranked;
	struct Rank_Ranked;
	using Rank = ::std::variant<Rank_Unranked, Rank_Ranked>;
	struct Lamp_Off;
	struct Lamp_On;
	using Lamp = ::std::variant<Lamp_Off, Lamp_On>;
	struct Marks_Blank;
	struct Marks_Cells;
	using Marks = ::std::variant<Marks_Blank, Marks_Cells>;
	struct TagChoice_Left;
	struct TagChoice_Right;
	using TagChoice = ::std::variant<TagChoice_Left, TagChoice_Right>;
	struct clash_Candidate_None;
	struct clash_Candidate_Match;
	using clash_Candidate = ::std::variant<clash_Candidate_None, clash_Candidate_Match>;
	struct clash_Tag_Application;
	struct clash_Tag_Private;
	using clash_Tag = ::std::variant<clash_Tag_Application, clash_Tag_Private>;
	struct clash_Change_Set;
	struct clash_Change_Clear;
	using clash_Change = ::std::variant<clash_Change_Set, clash_Change_Clear>;
	struct clash_Tank_TOutput;
	struct clash_Tank_Empty;
	using clash_Tank = ::std::variant<clash_Tank_TOutput, clash_Tank_Empty>;
	struct clash_Shift_Up;
	struct clash_Shift_Down;
	struct clash_Shift_Tag;
	using clash_Shift_ = ::std::variant<clash_Shift_Up, clash_Shift_Down, clash_Shift_Tag>;
	namespace values {
		class ByteFields;
		class Clash;
		class Event;
		class Extent;
		class Hits;
		class Label;
		class Lamp;
		class Packet;
		class Parcel;
		class Peer;
		class Point;
		class Reading;
		class Regs;
		class Score;
		class Seat;
		class Span;
		class Stamped;
		class Walk;
		class Weighted;
		class Window;
		class Word;
		class array_u8_3;
		class bytes;
		class hash_set_PathEntry;
		class option_Reading;
		class set_Rung;
		class slice_ByteFields;
		class slice_Fudged;
		class slice_Label;
		class slice_Point;
		class slice_Seat;
		class slice_Ticket;
		class slice_bytes;
		class slice_i64;
		class slice_string;
		class slice_u32;
		class string;
		class tuple_vec_u8;
		class tuple_vec_u8_u32;
		class u32;
		class vec_Point;
		class vec_u8;
	}
	namespace values {
		class str {
			explicit str(::rs::str_view v);
			::rs::ref<str> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<str> as_ref() const && = delete;
			::rs::str clone() const;
		};
		class slice_u8 {
			explicit slice_u8(::rs::view v);
			::rs::ref<slice_u8> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_u8> as_ref() const && = delete;
			::rs::buf clone() const;
		};
		class array_u8_3 {
			explicit array_u8_3(const ::std::array<::std::uint8_t, 3> &v);
			::rs::ref<array_u8_3> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<array_u8_3> as_ref() const && = delete;
			::rs::ref_mut<array_u8_3> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::std::array<::std::uint8_t, 3> clone() const;
		};
		class bytes {
			explicit bytes(::rs::view v);
			::rs::ref<bytes> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<bytes> as_ref() const && = delete;
			::api::buf clone() const;
		};
		class slice_bytes {
			explicit slice_bytes(::api::items<::api::view> v);
			::rs::ref<slice_bytes> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_bytes> as_ref() const && = delete;
			::std::vector<::api::buf> clone() const;
		};
		class slice_i64 {
			explicit slice_i64(::api::slice<::std::int64_t> v);
			::rs::ref<slice_i64> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_i64> as_ref() const && = delete;
			::std::vector<::std::int64_t> clone() const;
		};
		class slice_string {
			explicit slice_string(::api::items<::api::str_view> v);
			::rs::ref<slice_string> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_string> as_ref() const && = delete;
			::std::vector<::api::str> clone() const;
		};
		class slice_u32 {
			explicit slice_u32(::api::slice<::std::uint32_t> v);
			::rs::ref<slice_u32> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<slice_u32> as_ref() const && = delete;
			::std::vector<::std::uint32_t> clone() const;
		};
		class string {
			explicit string(::rs::str_view v);
			::rs::ref<string> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<string> as_ref() const && = delete;
			::api::str clone() const;
		};
		class tuple_vec_u8 {
			explicit tuple_vec_u8(const ::std::tuple<::api::buf> &v);
			::rs::ref<tuple_vec_u8> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<tuple_vec_u8> as_ref() const && = delete;
			::rs::ref_mut<tuple_vec_u8> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::std::tuple<::api::buf> clone() const;
		};
		class tuple_vec_u8_u32 {
			explicit tuple_vec_u8_u32(const ::std::tuple<::api::buf, ::std::uint32_t> &v);
			::rs::ref<tuple_vec_u8_u32> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<tuple_vec_u8_u32> as_ref() const && = delete;
			::rs::ref_mut<tuple_vec_u8_u32> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::std::tuple<::api::buf, ::std::uint32_t> clone() const;
		};
		class u32 {
			explicit u32(const ::std::uint32_t &v);
			::rs::ref<u32> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<u32> as_ref() const && = delete;
			::rs::ref_mut<u32> as_mut() & RUST2_FFI_LIFETIMEBOUND;
			::std::uint32_t clone() const;
		};
		class vec_u8 {
			explicit vec_u8(::rs::view v);
			::rs::ref<vec_u8> as_ref() const & RUST2_FFI_LIFETIMEBOUND;
			::rs::ref<vec_u8> as_ref() const && = delete;
			::api::buf clone() const;
		};
	}
	using Clash_after_future = ::api::future<detail::Clash_after_future_op>;
	using Clash_tagged_future = ::api::future<detail::Clash_tagged_future_op>;
	template <class T, bool Throws = false> using clash_Tank_awaited_future = ::api::future<detail::clash_Tank_awaited_future_op<T, Throws>>;
	using Waiter_poll_future_future = ::api::future<detail::Waiter_poll_future_future_op>;
	using Feed_next_future = ::api::future<detail::Feed_next_future_op>;
	using Countdown_next_future = ::api::future<detail::Countdown_next_future_op>;
	using Retired_next_future = ::api::future<detail::Retired_next_future_op>;
	using LocalWaiter_poll_ready_future = ::api::future<detail::LocalWaiter_poll_ready_future_op>;
	using Handle_later_future = ::api::future<detail::Handle_later_future_op>;
	using Counter_plus_later_future = ::api::future<detail::Counter_plus_later_future_op>;
	using Meter_sum_later_future = ::api::future<detail::Meter_sum_later_future_op>;
	using Channel_recv_future = ::api::future<detail::Channel_recv_future_op>;
	using Channel_send_later_future = ::api::future<detail::Channel_send_later_future_op>;
	using Channel_tagged_future = ::api::future<detail::Channel_tagged_future_op>;
	using Channel_itemized_future = ::api::future<detail::Channel_itemized_future_op>;
	using Channel_poll_take_future = ::api::future<detail::Channel_poll_take_future_op>;
	using Channel_poll_measure_future = ::api::future<detail::Channel_poll_measure_future_op>;
	using Channel_recv_sized_future = ::api::future<detail::Channel_recv_sized_future_op>;
	using Channel_recv_nonempty_future = ::api::future<detail::Channel_recv_nonempty_future_op>;
	using Tally_bump_later_future = ::api::future<detail::Tally_bump_later_future_op>;
	using Local_later_future = ::api::future<detail::Local_later_future_op>;
	using Local_poll_count_future = ::api::future<detail::Local_poll_count_future_op>;
	using Gauge_later_future = ::api::future<detail::Gauge_later_future_op>;
	using Gauge_reaches_future = ::api::future<detail::Gauge_reaches_future_op>;
	using after_counter_future = ::api::future<detail::after_counter_future_op>;
	using corner_later_future = ::api::future<detail::corner_later_future_op>;
	using fill_4_future = ::api::future<detail::fill_4_future_op>;
	using fill_2_future = ::api::future<detail::fill_2_future_op>;
	using drive_future = ::api::future<detail::drive_future_op>;
	using halved_future = ::api::future<detail::halved_future_op>;
	using yielded_future = ::api::future<detail::yielded_future_op>;
	using after_future = ::api::future<detail::after_future_op>;
	template <class T, bool Throws = false> using awaited_future = ::api::future<detail::awaited_future_op<T, Throws>>;
	template <class T, bool Throws = false> using awaited_send_future = ::api::future<detail::awaited_send_future_op<T, Throws>>;
	using widened_future = ::api::future<detail::widened_future_op>;
	using quoted_future = ::api::future<detail::quoted_future_op>;
	using located_future = ::api::future<detail::located_future_op>;
	using adopted_future = ::api::future<detail::adopted_future_op>;
	using placed_future = ::api::future<detail::placed_future_op>;
	using verified_future = ::api::future<detail::verified_future_op>;
	using framed_future = ::api::future<detail::framed_future_op>;
	using chunked_future = ::api::future<detail::chunked_future_op>;
	using spanned_future = ::api::future<detail::spanned_future_op>;
	using gauged_future = ::api::future<detail::gauged_future_op>;
	template <class T, bool Throws = false> using started_future = ::api::future<detail::started_future_op<T, Throws>>;
	template <class T, bool Throws = false> using labeled_future = ::api::future<detail::labeled_future_op<T, Throws>>;
	template <class T, bool Throws = false> using both_future = ::api::future<detail::both_future_op<T, Throws>>;
	using consume_future = ::api::future<detail::consume_future_op>;
	template <class T, bool Throws = false> using within_future = ::api::future<detail::within_future_op<T, Throws>>;
	template <class T, bool Throws = false> using within_at_future = ::api::future<detail::within_at_future_op<T, Throws>>;
	using counted_future = ::api::future<detail::counted_future_op>;
	using log_later_future = ::api::future<detail::log_later_future_op>;
	using local_or_new_later_future = ::api::future<detail::local_or_new_later_future_op>;
	using with_local_later_future = ::api::future<detail::with_local_later_future_op>;
	using local_after_future = ::api::future<detail::local_after_future_op>;
	using local_later_future = ::api::future<detail::local_later_future_op>;
	using found_later_future = ::api::future<detail::found_later_future_op>;
	using poll_tripled_future = ::api::future<detail::poll_tripled_future_op>;
	using return_packet_future = ::api::future<detail::return_packet_future_op>;
	using byte_len_future = ::api::future<detail::byte_len_future_op>;
	using parse_later_future = ::api::future<detail::parse_later_future_op>;
	using either_later_future = ::api::future<detail::either_later_future_op>;
	using unescaped_later_future = ::api::future<detail::unescaped_later_future_op>;
	using unescaped_maybe_future = ::api::future<detail::unescaped_maybe_future_op>;
	using level_later_future = ::api::future<detail::level_later_future_op>;
	using lettered_soon_future = ::api::future<detail::lettered_soon_future_op>;
	using lettered_later_future = ::api::future<detail::lettered_later_future_op>;
	using lettered_with_local_future = ::api::future<detail::lettered_with_local_future_op>;
	using read_later_future = ::api::future<detail::read_later_future_op>;
	using emit_later_future = ::api::future<detail::emit_later_future_op>;
	using log_on_drop_future = ::api::future<detail::log_on_drop_future_op>;
	using pend_holding_future = ::api::future<detail::pend_holding_future_op>;
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// serdejson.hpp
#ifndef API_HPP_CRATE4
#define API_HPP_CRATE4
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE Json {
		RUST2_FFI_UNCONSUMED Json(Json &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Json &operator=(Json &&other) noexcept = default;
		static ::api::result<::api::Json, ::api::str> parse(::rs::argument<::api::values::str, ::rs::str_view> input_);
		RUST2_FFI_CALLABLE ::api::str to_text() const;
	};
}
namespace rs::detail {
	template <> struct ref_proxy<::api::Json> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::str to_text() const;
	};
	template <> struct ref_mut_proxy<::api::Json> : ref_proxy<::api::Json> {
		using ref_proxy<::api::Json>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// std.hpp
#ifndef API_HPP_CRATE1
#define API_HPP_CRATE1
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE Instant {
		RUST2_FFI_UNCONSUMED Instant(Instant &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Instant &operator=(Instant &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Instant(const Instant &other) = default;
		Instant &operator=(const Instant &other) = default;
		friend bool operator==(const Instant &a_2, const Instant &b_);
		friend bool operator!=(const Instant &a_2, const Instant &b_);
		friend bool operator<(const Instant &a_2, const Instant &b_);
		friend bool operator<=(const Instant &a_2, const Instant &b_);
		friend bool operator>(const Instant &a_2, const Instant &b_);
		friend bool operator>=(const Instant &a_2, const Instant &b_);
		friend ::std::weak_ordering operator<=>(const Instant &a_2, const Instant &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
	};
}
namespace std {
	template <> struct hash<::api::Instant> {
		size_t operator()(const ::api::Instant &value) const noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// tls.hpp
#ifndef API_HPP_CRATE6
#define API_HPP_CRATE6
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE tls_Session {
		RUST2_FFI_UNCONSUMED tls_Session(tls_Session &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		tls_Session &operator=(tls_Session &&other) noexcept = default;
		RUST2_FFI_CALLABLE ::api::str alpn() const;
		RUST2_FFI_CALLABLE ::api::tls_policy_Lifetime lifetime() const;
	};
	class RUST2_FFI_CONSUMABLE tls_Config {
		RUST2_FFI_UNCONSUMED tls_Config(tls_Config &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		tls_Config &operator=(tls_Config &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED tls_Config(const tls_Config &other) = default;
		tls_Config &operator=(const tls_Config &other) = default;
	};
	class RUST2_FFI_CONSUMABLE tls_Cert {
		RUST2_FFI_UNCONSUMED tls_Cert(tls_Cert &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		tls_Cert &operator=(tls_Cert &&other) noexcept = default;
	};
	class RUST2_FFI_CONSUMABLE tls_Resolver {
		RUST2_FFI_UNCONSUMED tls_Resolver(tls_Resolver &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		tls_Resolver &operator=(tls_Resolver &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED tls_Resolver(const tls_Resolver &other) = default;
		tls_Resolver &operator=(const tls_Resolver &other) = default;
	};
	class RUST2_FFI_CONSUMABLE tls_Codec {
		RUST2_FFI_UNCONSUMED tls_Codec(tls_Codec &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		tls_Codec &operator=(tls_Codec &&other) noexcept = default;
	};
	struct tls_policy_Lifetime {
		::std::uint32_t seconds;
		friend bool operator==(const tls_policy_Lifetime &a_2, const tls_policy_Lifetime &b_);
		friend bool operator!=(const tls_policy_Lifetime &a_2, const tls_policy_Lifetime &b_);
		::api::str debug() const;
	};
	inline bool operator==(const tls_policy_Lifetime &a_2, const tls_policy_Lifetime &b_);
}
namespace rs::detail {
	template <> struct ref_proxy<::api::tls_Session> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::api::str alpn() const;
		::api::tls_policy_Lifetime lifetime() const;
	};
	template <> struct ref_mut_proxy<::api::tls_Session> : ref_proxy<::api::tls_Session> {
		using ref_proxy<::api::tls_Session>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// tracingcore.hpp
#ifndef API_HPP_CRATE3
#define API_HPP_CRATE3
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	enum class Level {
		error = 0,
		warn = 1,
		info = 2,
		debug = 3,
		trace = 4,
	};
	inline bool operator==(::api::Level a_2, ::api::Level b_);
	inline bool operator!=(::api::Level a_2, ::api::Level b_);
	inline bool operator<(::api::Level a_2, ::api::Level b_);
	inline bool operator<=(::api::Level a_2, ::api::Level b_);
	inline bool operator>(::api::Level a_2, ::api::Level b_);
	inline bool operator>=(::api::Level a_2, ::api::Level b_);
	inline ::std::weak_ordering operator<=>(::api::Level a_2, ::api::Level b_);
	inline ::api::str Level_to_string(::api::Level self);
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// url.hpp
#ifndef API_HPP_CRATE5
#define API_HPP_CRATE5
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wdeprecated-declarations"
#elif defined(_MSC_VER)
#pragma warning(push)
#pragma warning(disable : 4996)
#endif
#include "rt.hpp"
namespace api {
	class RUST2_FFI_CONSUMABLE Url {
		RUST2_FFI_UNCONSUMED Url(Url &&other RUST2_FFI_MOVED_FROM) noexcept = default;
		Url &operator=(Url &&other) noexcept = default;
		RUST2_FFI_UNCONSUMED Url(const Url &other) = default;
		Url &operator=(const Url &other) = default;
		friend bool operator==(const Url &a_2, const Url &b_);
		friend bool operator!=(const Url &a_2, const Url &b_);
		friend bool operator<(const Url &a_2, const Url &b_);
		friend bool operator<=(const Url &a_2, const Url &b_);
		friend bool operator>(const Url &a_2, const Url &b_);
		friend bool operator>=(const Url &a_2, const Url &b_);
		friend ::std::weak_ordering operator<=>(const Url &a_2, const Url &b_);
		RUST2_FFI_CALLABLE ::std::uint64_t hash() const;
		RUST2_FFI_CALLABLE ::api::str to_string() const;
		RUST2_FFI_CALLABLE ::api::str debug() const;
		static ::api::result<::api::Url, ::api::str> parse(::rs::argument<::api::values::str, ::rs::str_view> input_);
	};
}
namespace std {
	template <> struct hash<::api::Url> {
		size_t operator()(const ::api::Url &value) const noexcept;
	};
}
namespace rs::detail {
	template <> struct ref_proxy<::api::Url> {
		explicit ref_proxy(::std_ref raw) noexcept;
		const ref_proxy *operator->() const noexcept;
		::rs::str to_string() const;
		::rs::str debug() const;
	};
	template <> struct ref_mut_proxy<::api::Url> : ref_proxy<::api::Url> {
		using ref_proxy<::api::Url>::ref_proxy;
		ref_mut_proxy *operator->() noexcept;
	};
}
#if defined(__GNUC__) || defined(__clang__)
#pragma GCC diagnostic pop
#elif defined(_MSC_VER)
#pragma warning(pop)
#endif
#endif

// rust2/std.hpp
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
#if !defined(__clang__) && (defined(_MSC_VER) || (defined(__GNUC__) && __GNUC__ < 14))
#define RUST2_FFI_CONSTEVAL constexpr
#define RUST2_FFI_RUNTIME_LITERALS
#else
#define RUST2_FFI_CONSTEVAL consteval
#endif
namespace rs {
	template <class T> class ref;
	template <class T> class ref_mut {
		ref_mut(T &owner RUST2_FFI_LIFETIMEBOUND) requires requires { owner.lend_mut_(); };
		ref_mut(T &&) = delete;
		ref_mut(const ref_mut &) = delete;
		ref_mut &operator=(const ref_mut &) = delete;
		ref_mut(ref_mut &&other) noexcept;
		ref_mut &operator=(ref_mut &&other) noexcept;
		detail::ref_mut_proxy<T> operator->() const noexcept;
	};
	template <class T> class ref {
		ref(const T &owner RUST2_FFI_LIFETIMEBOUND) requires requires { owner.lend_ref_(); };
		ref(const T &&) = delete;
		ref(const ref_mut<T> &parent) requires requires { T::reborrow_(parent.get()); };
		detail::ref_proxy<T> operator->() const noexcept;
		auto clone() const requires requires { T::clone_ref_(raw_); };
	};
	template <class T, class V> class argument {
		argument(ref<T> r);
		argument(const ref_mut<T> &r) requires ::std::is_convertible_v<ref_mut<T>, ref<T>>;
		argument(V v RUST2_FFI_LIFETIMEBOUND);
		template <detail::literal C, ::std::size_t N> requires requires(const V &v);
		&& (!::std::is_convertible_v<const char *, V>) RUST2_FFI_CONSTEVAL argument(C (&literal)[N]);
		template <class... A> requires (!::std::is_reference_v<V> && ::std::is_constructible_v<V, A...>) argument(A &&...a);
		template <class E> requires (!::std::is_reference_v<V> && ::std::is_constructible_v<V, ::std::initializer_list<E>>) argument(::std::initializer_list<E> list RUST2_FFI_LIFETIMEBOUND);
	};
	using u128 = ::std_u128;
	using ipv4_addr = ::std_ipv4_addr;
	using ipv6_addr = ::std_ipv6_addr;
	using ip_addr = ::std_ip_addr;
	using socket_addr_v4 = ::std_socket_addr_v4;
	using socket_addr_v6 = ::std_socket_addr_v6;
	using socket_addr = ::std_socket_addr;
	struct i128 {
		::std::uint64_t lo;
		::std::int64_t hi;
	};
	struct unit {
	};
	class buf;
	template <class T> class borrow {
		explicit borrow(T &object) noexcept;
		borrow(const borrow &) = delete;
		borrow &operator=(const borrow &) = delete;
		T *operator->() const noexcept;
	};
	class RUST2_FFI_POINTER(::std::uint8_t) view {
		view() noexcept;
		view(const void *data, ::std::size_t size) noexcept;
		view(const char *text) noexcept;
		template <class R, class = ::std::enable_if_t<sizeof(*::std::declval<const R &>().data()) == 1 && !::std::is_pointer_v<::std::decay_t<R>>>, class = decltype(::std::declval<const R &>().size())> view(const R &range RUST2_FFI_LIFETIMEBOUND) noexcept;
		const ::std::uint8_t *data() const noexcept;
		::std::size_t size() const noexcept;
		bool empty() const noexcept;
		const ::std::uint8_t *begin() const noexcept;
		const ::std::uint8_t *end() const noexcept;
		::std::string_view str() const noexcept;
	};
	class static_bytes {
		explicit static_bytes(view bytes);
		::std_static_bytes raw() const noexcept;
	};
	#if defined(__GNUC__) && !defined(__clang__)
	#pragma GCC diagnostic push
	#pragma GCC diagnostic ignored "-Winit-list-lifetime"
	#endif
	template <class T> class RUST2_FFI_POINTER(T) slice {
		slice() noexcept;
		slice(const T *data, ::std::size_t size) noexcept;
		template <::std::size_t N> slice(const T (&array RUST2_FFI_LIFETIMEBOUND)[N]) noexcept;
		slice(::std::initializer_list<T> list RUST2_FFI_LIFETIMEBOUND) noexcept;
		template <class R, class = ::std::enable_if_t<::std::is_same_v< ::std::remove_cv_t<::std::remove_pointer_t<decltype(::std::declval<const R &>().data())>>, T>>, class = decltype(::std::declval<const R &>().size())> slice(const R &range RUST2_FFI_LIFETIMEBOUND) noexcept;
		const T *data() const noexcept;
		::std::size_t size() const noexcept;
		bool empty() const noexcept;
		const T *begin() const noexcept;
		const T *end() const noexcept;
	};
	#if defined(__GNUC__) && !defined(__clang__)
	#pragma GCC diagnostic pop
	#endif
	class [[nodiscard]] RUST2_FFI_OWNER(::std::uint8_t) buf {
		constexpr buf() noexcept;
		explicit buf(view bytes);
		buf(const buf &other);
		buf(buf &&other) noexcept;
		buf &operator=(const buf &other);
		buf &operator=(buf &&other) noexcept;
		constexpr ~buf();
		const ::std::uint8_t *data() const noexcept RUST2_FFI_LIFETIMEBOUND;
		::std::size_t size() const noexcept;
		bool empty() const noexcept;
		const ::std::uint8_t *begin() const noexcept;
		const ::std::uint8_t *end() const noexcept;
		::std::string_view str() const noexcept RUST2_FFI_LIFETIMEBOUND;
		friend bool operator==(const buf &a, const buf &b) noexcept;
		friend bool operator!=(const buf &a, const buf &b) noexcept;
	};
	using str = detail::text<detail::utf8>;
	using str_view = detail::text_view<detail::utf8>;
	using path = detail::text<detail::os>;
	using path_view = detail::text_view<detail::os>;
	using input = detail::argument_of<buf, view>;
	using str_input = detail::argument_of<str, str_view>;
	using path_input = detail::argument_of<path, path_view>;
	class static_str {
		template <detail::literal C, ::std::size_t N> RUST2_FFI_CONSTEVAL static_str(C (&literal)[N]);
		explicit static_str(const str &text);
		explicit static_str(str &&text) noexcept;
		static ::std::optional<static_str> try_from(view text);
		::std_static_str raw() const noexcept;
	};
	template <class T> class non_zero {
		RUST2_FFI_CONSTEVAL non_zero(T value);
		template <detail::integer U> requires(detail::integer<T> && !::std::is_same_v<U, T>) RUST2_FFI_CONSTEVAL non_zero(U value);
		static constexpr ::std::optional<non_zero> try_from(T value) noexcept;
		template <detail::integer U> requires(detail::integer<T> && !::std::is_same_v<U, T>) static constexpr ::std::optional<non_zero> try_from(U value) noexcept;
		constexpr T get() const noexcept;
		friend constexpr bool operator==(non_zero a, non_zero b) noexcept;
	};
	class scalar {
		constexpr scalar() noexcept = default;
		template <::std::integral C> RUST2_FFI_CONSTEVAL scalar(C value);
		template <::std::integral C> static constexpr ::std::optional<scalar> try_from(C value) noexcept;
		constexpr char32_t get() const noexcept;
		friend constexpr bool operator==(scalar a, scalar b) noexcept = default;
		friend constexpr auto operator<=>(scalar a, scalar b) noexcept = default;
	};
	class duration {
		constexpr duration() noexcept = default;
		template <detail::integer S, detail::integer N> RUST2_FFI_CONSTEVAL duration(S secs, N nanos);
		template <detail::integer S, detail::integer N> static constexpr ::std::optional<duration> try_from(S secs, N nanos) noexcept;
		constexpr ::std::uint64_t secs() const noexcept;
		constexpr ::std::uint32_t nanos() const noexcept;
		friend constexpr bool operator==(duration a, duration b) noexcept = default;
		friend constexpr auto operator<=>(duration a, duration b) noexcept = default;
	};
	template <class T> class RUST2_FFI_POINTER(T) items {
		items(const ::std::vector<T> &vector RUST2_FFI_LIFETIMEBOUND) noexcept;
		items(::std::initializer_list<T> list);
		template <class R, class = ::std::enable_if_t<!::std::is_same_v<::std::decay_t<R>, ::std::vector<T>> && !::std::is_same_v<::std::decay_t<R>, items> && detail::lasting<const R, T> && ::std::is_convertible_v<decltype(*::std::begin(::std::declval<const R &>())), T>>> items(const R &range RUST2_FFI_LIFETIMEBOUND);
		template <class U, class = ::std::enable_if_t<!::std::is_same_v<U, T> && ::std::is_convertible_v<U &&, T>>> items(::std::vector<U> &&vector RUST2_FFI_LIFETIMEBOUND);
		items(const items &) = delete;
		items &operator=(const items &) = delete;
		items(items &&other) noexcept = default;
		const T *begin() const noexcept;
		const T *end() const noexcept;
		::std::size_t size() const noexcept;
		bool empty() const noexcept;
	};
	template <class T> class taken {
		taken() noexcept = default;
		taken(::std::vector<T> &&vector) noexcept;
		template <class R, class = ::std::enable_if_t<!::std::is_reference_v<R> && !::std::is_same_v<R, ::std::vector<T>> && !::std::is_same_v<R, taken> && detail::lasting<R, T> && ::std::is_convertible_v<decltype(::std::move(*::std::begin(::std::declval<R &>()))), T>>> taken(R &&range RUST2_FFI_LIFETIMEBOUND);
		T *begin() noexcept;
		T *end() noexcept;
		::std::size_t size() const noexcept;
		bool empty() const noexcept;
	};
	template <class T, class E> class [[nodiscard]] result {
		result() requires ::std::is_void_v<T> = default;
		explicit result(::std::expected<T, E> value);
		::std::expected<T, E> to_expected() const &;
		::std::expected<T, E> to_expected() &&;
		template <class U = T> static result ok(::std::type_identity_t<U> value) requires ::std::is_same_v<U, T>;
		static result ok() requires ::std::is_void_v<T>;
		static result err(E error);
		bool has_value() const noexcept;
		explicit operator bool() const noexcept;
		decltype(auto) value() &;
		decltype(auto) value() const &;
		decltype(auto) value() &&;
		decltype(auto) value() const &&;
		decltype(auto) operator*() &;
		decltype(auto) operator*() const &;
		decltype(auto) operator*() &&;
		decltype(auto) operator*() const &&;
		auto operator->() requires (!::std::is_void_v<T>);
		auto operator->() const requires (!::std::is_void_v<T>);
		decltype(auto) error() &;
		decltype(auto) error() const &;
		decltype(auto) error() &&;
		decltype(auto) error() const &&;
		template <class F> auto and_then(F &&f) &;
		template <class F> auto and_then(F &&f) const &;
		template <class F> auto and_then(F &&f) &&;
		template <class F> auto and_then(F &&f) const &&;
		template <class F> auto transform(F &&f) &;
		template <class F> auto transform(F &&f) const &;
		template <class F> auto transform(F &&f) &&;
		template <class F> auto transform(F &&f) const &&;
		template <class F> auto or_else(F &&f) &;
		template <class F> auto or_else(F &&f) const &;
		template <class F> auto or_else(F &&f) &&;
		template <class F> auto or_else(F &&f) const &&;
		template <class F> auto transform_error(F &&f) &;
		template <class F> auto transform_error(F &&f) const &;
		template <class F> auto transform_error(F &&f) &&;
		template <class F> auto transform_error(F &&f) const &&;
	};
	template <class T> class option : public ::std::optional<T> {
		using ::std::optional<T>::optional;
		option() noexcept = default;
		option(const ::std::optional<T> &value);
		option(::std::optional<T> &&value);
	};
	class waker {
		template <class F, class = ::std::enable_if_t<!::std::is_same_v<::std::decay_t<F>, waker>>> explicit waker(F f);
		waker(const waker &other) noexcept;
		waker &operator=(const waker &other) noexcept;
		~waker();
		void wake() const noexcept;
	};
	template <class T> using poll_t = ::std::conditional_t<::std::is_void_v<T>, bool, ::std::optional<T>>;
	class task;
	class [[nodiscard]] task {
		task() noexcept = default;
		task(task &&other) noexcept;
		task &operator=(task &&other) noexcept;
		~task();
	};
	template <class Op> class [[nodiscard]] future {
		using output = typename Op::output;
		future(future &&other) noexcept;
		future &operator=(future &&other) noexcept;
		~future();
		poll_t<output> poll(const waker &w);
		output get() &&;
		template <class Exec, class F> task then(Exec exec, F f) &&;
		template <class Exec, class F, class E> task then(Exec exec, F f, E on_error) &&;
		template <class Exec> auto via(Exec exec) &&;
	};
}
namespace std {
	template <> struct hash<::rs::buf> {
		size_t operator()(const ::rs::buf &b) const noexcept;
	};
	template <class Rule> struct hash<::rs::detail::text<Rule>> {
		size_t operator()(const ::rs::detail::text<Rule> &t) const noexcept;
	};
	template <> struct hash<::rs::scalar> {
		size_t operator()(::rs::scalar c) const noexcept;
	};
}
#endif
