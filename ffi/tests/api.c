/* The api fixture's C test: the script fixtures/api/examples/transcript.rs runs
 * natively, through the exported C ABI. tests/fixtures.rs compares the transcripts.
 *
 * The script is transcript.c, which tests/fixtures/transcript generates from the
 * transcript's; this file holds the functions it calls by the transcript's names, and
 * the checks its output does not show.
 *
 * With an argument, it instead breaks one contract of the ABI, which must abort. */

#include <assert.h>
#include <errno.h>
#include <math.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifdef __linux__
#include <sys/prctl.h>
#endif

#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

#include "api.h"
/* After api.h: on Windows it includes <windows.h>, whose macros, such as `near`, would
 * rewrite the header's names. */
#include "thread.h"

/* A constant only some of the header's targets have is defined only where it compiles for
 * one: a 64-bit host has `WORD`, and only wasm32 `WASM_PAGE`. */
_Static_assert(API_WORD == SIZE_MAX, "API_WORD is a 64-bit target's largest size_t");
#ifdef API_WASM_PAGE
#error "API_WASM_PAGE is wasm32's alone"
#endif

/* A borrow's four words, its epoch 64 bits on every target: wasm32's is checked beside its
 * header. */
_Static_assert(sizeof(std_ref) == 32 && offsetof(std_ref, epoch_and_kind) == 24, "std_ref is 32 bytes on a 64-bit target");

_Static_assert(sizeof(api_Book_ref) == sizeof(std_ref), "shared borrow layout");
_Static_assert(sizeof(api_Book_mut) == sizeof(std_ref), "mutable borrow layout");
_Static_assert(sizeof(std_bytes_ref) == sizeof(std_ref), "byte borrow layout");
_Static_assert(sizeof(std_str_ref) == sizeof(std_ref), "string borrow layout");

/* Rust reads these views as Buf. Its last word is reserved for internal glue. */
_Static_assert(sizeof(std_static_str) == sizeof(std_buf) &&
               _Alignof(std_static_str) == _Alignof(std_buf) &&
               offsetof(std_static_str, ptr) == offsetof(std_buf, ptr) &&
               offsetof(std_static_str, len) == offsetof(std_buf, len) &&
               offsetof(std_static_str, reserved) == offsetof(std_buf, owner), "std_static_str layout");
_Static_assert(sizeof(std_static_bytes) == sizeof(std_buf) &&
               _Alignof(std_static_bytes) == _Alignof(std_buf) &&
               offsetof(std_static_bytes, ptr) == offsetof(std_buf, ptr) &&
               offsetof(std_static_bytes, len) == offsetof(std_buf, len) &&
               offsetof(std_static_bytes, reserved) == offsetof(std_buf, owner), "std_static_bytes layout");

static std_buf str(const char *s) {
	return (std_buf){.ptr = (const uint8_t *)s, .len = strlen(s)};
}

/* Print a returned buffer, then free it. */
static void print(const char *before, std_buf buf, const char *after) {
	printf("%s%.*s%s", before, (int)buf.len, (const char *)buf.ptr, after);
	api_buf_free(buf);
}

/* Drops a must-use result on purpose: before C23, GCC warns of one even cast to void. */
#define DISCARD(call) ((void)!(call))

static int wakes = 0;
static int drops = 0;

static void wake(void *data) {
	(void)data;
	wakes++;
}

static void drop(void *data) {
	(void)data;
	drops++;
}

/* A future C implements: ready on its `ready`th poll, holding the waker of the last. */
typedef struct {
	int ready;
	int polls;
	bool freed;
	std_waker waker;
	api_Token *result;
} foreign;

static void foreign_drop(foreign *f) {
	if (f->waker.drop) {
		f->waker.drop(f->waker.data);
	}
	f->waker = (std_waker){0};
}

static bool foreign_poll(void *data, std_waker waker) {
	foreign *f = data;
	foreign_drop(f);
	if (++f->polls >= f->ready) {
		waker.drop(waker.data);
		return true;
	}
	f->waker = waker;
	return false;
}

static void foreign_free(void *data) {
	foreign *f = data;
	if (f->freed) {
		abort();
	}
	foreign_drop(f);
	if (f->result) {
		api_Token_free(f->result);
	}
	f->freed = true;
}

static std_foreign_future foreign_future(foreign *f) {
	return (std_foreign_future){.poll = foreign_poll, .free = foreign_free, .data = f};
}

/* How many payloads were released. */
static int released;

static void payload_release(void *data) {
	(void)data;
	released++;
}

/* What tags this file's payloads. */
static const char payload_tag = 0;

/* A future C implements whose payload is the future itself, which Rust hands back. */
static bool payload_poll(void *data, std_waker waker, api_payload *out) {
	if (!foreign_poll(data, waker)) {
		return false;
	}
	*out = (api_payload){.data = data, .free = payload_release, .tag = &payload_tag};
	return true;
}

static api_payload_future payload_future(foreign *f) {
	return (api_payload_future){.poll = payload_poll, .free = foreign_free, .data = f};
}

/* Futures C implements, which Rust polls: whether each behaved. */
static bool foreign_futures(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	uint32_t out = 0;

	/* Ready at once. */
	foreign now = {.ready = 1};
	api_after_future *after = api_after(foreign_future(&now), 4);
	bool ok = api_after_poll(after, waker, &out) == STD_POLL_READY && out == 8 && now.polls == 1;
	api_after_future_free(after);
	ok = ok && now.freed;

	/* Cancelling before the first poll still releases everything owned by the input. */
	uint32_t before = api_dropped();
	foreign unpolled = {.ready = 1, .result = api_Token_new(1)};
	api_within_future_free(api_within(1, api_payload_future_from(foreign_future(&unpolled))));
	ok = ok && unpolled.freed && unpolled.polls == 0 && api_dropped() == before + 1;

	/* Pending once: its wake reaches the waker Rust was polled with. */
	foreign later = {.ready = 2};
	after = api_after(foreign_future(&later), 5);
	int woken = wakes;
	ok = ok && api_after_poll(after, waker, &out) == STD_POLL_PENDING && later.waker.wake;
	later.waker.wake(later.waker.data);
	ok = ok && wakes == woken + 1;
	ok = ok && api_after_poll(after, waker, &out) == STD_POLL_READY && out == 10 && !later.waker.wake;
	api_after_future_free(after);
	ok = ok && later.freed;

	/* Never ready: Rust gives up on it, freeing it and the waker it held once it finishes. */
	foreign never = {.ready = 1000};
	api_within_future *within = api_within(0, api_payload_future_from(foreign_future(&never)));
	api_Error err;
	api_payload got = {0};
	ok = ok && api_within_poll(within, waker, &got, &err) == STD_POLL_ERROR && err.tag == API_ERROR_OVERFLOW;
	api_Error_free(&err);
	ok = ok && never.polls == 1 && never.freed && !never.waker.wake;
	api_within_future_free(within);

	/* Ready in time, by a second poll: the payload it produced comes back as it was, the
	 * caller's to release. */
	foreign twice = {.ready = 2};
	within = api_within(1, payload_future(&twice));
	ok = ok && api_within_poll(within, waker, &got, &err) == STD_POLL_PENDING;
	ok = ok && api_within_poll(within, waker, &got, &err) == STD_POLL_READY && twice.polls == 2;
	ok = ok && got.data == &twice && got.free == payload_release && got.tag == &payload_tag;
	api_within_future_free(within);
	ok = ok && twice.freed && released == 0;
	got.free(got.data);
	ok = ok && released == 1;

	/* A plain future, through the adapter: once ready, its own data is the payload, released
	 * through its free and tagged with its poll, which only the caller's release frees. */
	foreign whole = {.ready = 1};
	within = api_within(0, api_payload_future_from(foreign_future(&whole)));
	ok = ok && api_within_poll(within, waker, &got, &err) == STD_POLL_READY;
	ok = ok && got.data == &whole && got.free == foreign_free && got.tag == (const void *)(uintptr_t)foreign_poll;
	api_within_future_free(within);
	ok = ok && !whole.freed;
	got.free(got.data);
	ok = ok && whole.freed;

	/* A poll of a waiter, made of each poll's waker, of a future C implements, which the
	 * future owns and lends it pinned: freed once it finishes. */
	foreign lent = {.ready = 2};
	api_Waiter_poll_future_future *polled = api_Waiter_poll_future(foreign_future(&lent));
	ok = ok && api_Waiter_poll_future_poll(polled, waker) == STD_POLL_PENDING && lent.waker.wake;
	woken = wakes;
	lent.waker.wake(lent.waker.data);
	ok = ok && wakes == woken + 1 && !lent.freed;
	ok = ok && api_Waiter_poll_future_poll(polled, waker) == STD_POLL_READY && lent.polls == 2 && lent.freed;
	api_Waiter_poll_future_future_free(polled);

	/* Dropped before it finishes, it frees the future it owns. */
	foreign dropped = {.ready = 1000};
	polled = api_Waiter_poll_future(foreign_future(&dropped));
	ok = ok && api_Waiter_poll_future_poll(polled, waker) == STD_POLL_PENDING;
	api_Waiter_poll_future_future_free(polled);
	return ok && dropped.freed && !dropped.waker.wake;
}

/* Futures started, made and polled once in one call: whether each behaved. */
static bool started_futures(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	uint32_t out = 0;

	/* Ready at once: the result is written, the future freed, and the handle nulled
	 * over what the caller left in it. */
	foreign now = {.ready = 1};
	api_after_future *after = (api_after_future *)&out;
	bool ok = api_after_start(foreign_future(&now), 4, &out, &after) == STD_POLL_READY;
	ok = ok && out == 8 && !after && now.polls == 1 && now.freed;

	/* Pending: the handle is returned, and a poll with a waker replaces the first's,
	 * which wakes nothing. */
	foreign later = {.ready = 3};
	ok = ok && api_after_start(foreign_future(&later), 5, &out, &after) == STD_POLL_PENDING && after;
	later.waker.wake(later.waker.data);
	int woken = wakes;
	ok = ok && api_after_poll(after, waker, &out) == STD_POLL_PENDING && later.polls == 2;
	later.waker.wake(later.waker.data);
	ok = ok && wakes == woken + 1;
	ok = ok && api_after_poll(after, waker, &out) == STD_POLL_READY && out == 10;
	api_after_future_free(after);
	ok = ok && later.freed;

	/* Pending, then freed unfinished: the future it owns is freed with it. */
	foreign dropped = {.ready = 1000};
	after = NULL;
	ok = ok && api_after_start(foreign_future(&dropped), 6, &out, &after) == STD_POLL_PENDING;
	api_after_future_free(after);
	ok = ok && dropped.freed && !dropped.waker.wake;

	/* Failed at once: the error is written, and the handle nulled. */
	foreign never = {.ready = 1000};
	api_within_future *within = (api_within_future *)&out;
	api_Error err;
	api_payload got = {0};
	ok = ok && api_within_start(0, api_payload_future_from(foreign_future(&never)), &got, &err, &within) == STD_POLL_ERROR;
	ok = ok && err.tag == API_ERROR_OVERFLOW && !within && never.freed;
	api_Error_free(&err);
	return ok;
}

/* A future C implements of a value: as foreign, and once ready it sets its output, what the
 * fields after f hold, through its slot's setter. */
typedef struct {
	foreign f;
	uint32_t number;
	const char *text;
	api_Label label;
	api_Counter *counter;
	api_Point point;
	/* Whether a Result's output is its error, error. */
	bool fails;
	api_Error error;
	std_buf bytes;
	api_range_u32 range;
	float level;
} valued;

static bool u32_poll(void *data, std_waker waker, api_u32_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_u32_slot_set(slot, v->number);
	return true;
}

static bool string_poll(void *data, std_waker waker, api_string_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	/* Rust copies the string, which stays C's. */
	api_string_slot_set(slot, str(v->text));
	return true;
}

static bool Label_poll(void *data, std_waker waker, api_Label_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_Label_slot_set(slot, v->label);
	return true;
}

static bool Counter_poll(void *data, std_waker waker, api_Counter_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	/* Moves the counter out of its handle, which stays C's to free. */
	api_Counter_slot_set(slot, v->counter, NULL);
	return true;
}

static bool Point_poll(void *data, std_waker waker, api_result_Point_Error_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	if (v->fails) {
		api_result_Point_Error_slot_fail(slot, v->error);
	} else {
		api_result_Point_Error_slot_set(slot, v->point);
	}
	return true;
}

static bool unit_poll(void *data, std_waker waker, api_result_unit_Error_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	if (v->fails) {
		api_result_unit_Error_slot_fail(slot, v->error);
	} else {
		api_result_unit_Error_slot_set(slot);
	}
	return true;
}

static bool vec_u8_poll(void *data, std_waker waker, api_vec_u8_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_vec_u8_slot_set(slot, v->bytes);
	return true;
}

static bool bytes_poll(void *data, std_waker waker, api_bytes_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_bytes_slot_set(slot, v->bytes);
	return true;
}

static bool range_poll(void *data, std_waker waker, api_box_range_u32_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_box_range_u32_slot_set(slot, v->range);
	return true;
}

static bool Needle_f32_poll(void *data, std_waker waker, api_Needle_f32_slot *slot) {
	valued *v = data;
	if (!foreign_poll(&v->f, waker)) {
		return false;
	}
	api_Needle_f32_slot_set(slot, (api_Needle_f32){.level = v->level});
	return true;
}

static void valued_free(void *data) {
	foreign_free(&((valued *)data)->f);
}

static api_u32_future u32_future(valued *v) {
	return (api_u32_future){.poll = u32_poll, .free = valued_free, .data = v};
}

/* Whether a call through borrows failed with `want`, else names `what` and fails. */
static int expect(const char *what, std_status status, std_status want) {
	if (status == want) {
		return 0;
	}
	fprintf(stderr, "%s wrote %d, not %d\n", what, status, want);
	return 1;
}

/* Print the bytes a std_str_ref borrows. */
static void print_ref(const char *before, std_str_ref text, const char *after) {
	std_status status = 0;
	std_buf copy = api_ref_bytes(text.bytes, &status);
	if (status != 0) {
		fprintf(stderr, "reading a str borrow wrote %d\n", status);
		exit(1);
	}
	print(before, copy, after);
}

/* Print the bytes a [u8] borrow names, as Rust's {:?} prints a slice. */
static void print_bytes(const char *before, std_bytes_ref borrowed) {
	std_status status = 0;
	std_buf copy = api_ref_bytes(borrowed, &status);
	if (status != 0) {
		fprintf(stderr, "reading a [u8] borrow wrote %d\n", status);
		exit(1);
	}
	printf("%s[", before);
	for (size_t i = 0; i < copy.len; i++) {
		printf("%s%u", i ? ", " : "", copy.ptr[i]);
	}
	printf("]\n");
	api_buf_free(copy);
}

/* Moving the book into the shelf leaves its handle for C to free. */
static void add_book(api_Shelf *shelf, const char *title, uint32_t pages) {
	api_Book *book = api_Book_new(str(title), pages);
	api_Shelf_add(shelf, book, NULL);
	api_Book_free(book);
}

static void *cancel_read(void *future) {
	api_read_later_future_free(future);
	return NULL;
}

typedef struct {
	api_Local_ref view;
	std_status status;
	uint32_t count;
} local_view;

static void *use_view(void *data) {
	local_view *v = data;
	v->count = api_Local_bump_ref_homed(v->view, &v->status);
	return NULL;
}

static void retitle(api_Book_mut book, const char *title, std_status *status) {
	api_Book_retitle_ref(book, (api_str_arg){.is_view = true, .view = str(title)}, status);
}

/* While visit_chunks holds a checked title, shared reentry succeeds and a
 * conflicting write fails. A failed outer check must never run this code. */
typedef struct {
	api_Book *book;
	size_t calls;
} visit_state;

static uint64_t reenter(void *data, std_buf chunk) {
	visit_state *state = data;
	state->calls++;
	if (state->book) {
		std_status status = 0;
		retitle(api_Book_as_mut(state->book), "blocked", &status);
		if (expect("write during visit", status, STD_STATUS_BORROWED)) abort();
	}
	return api_len_ref((api_bytes_arg){.is_view = true, .view = chunk}, NULL);
}

static int views(void) {
	std_buf hay = api_buf_copy(str("abcde")), needle = api_buf_copy(str("bc"));
	api_bytes_arg haystack[] = {{.is_view = true, .view = hay}, {.loan = api_buf_as_ref(hay)}};
	api_bytes_arg needles[] = {{.is_view = true, .view = needle}, {.loan = api_buf_as_ref(needle)}};
	for (size_t i = 0; i < 2; i++) {
		for (size_t j = 0; j < 2; j++) {
			api_option_tuple_usize_usize hit = api_find_ref(haystack[i], needles[j], NULL);
			if (!hit.some) return 1;
			printf("match %zu %zu\n", hit.value._0, hit.value._1);
		}
	}
	api_buf_free(needle);
	std_status status = 0;
	(void)api_find_ref(haystack[0], needles[1], &status);
	if (expect("stale second", status, STD_STATUS_OUTLIVED)) return 1;
	status = 0;
	(void)api_find_ref(needles[1], haystack[1], &status);
	if (expect("stale first", status, STD_STATUS_OUTLIVED)) return 1;
	api_buf_free(hay);

	api_ByteFields fields = api_byte_fields(true);
	api_vec_ByteFields batch = {.ptr = &fields, .len = 1};
	for (int i = 0; i < 2; i++) {
		api_ByteFields moved = api_byte_fields(true);
		size_t total = api_check_fields_ref(moved,
			(api_ByteFields_arg){.is_view = true, .view = fields}, batch,
			(api_slice_ByteFields_arg){.is_view = true, .view = batch}, NULL);
		api_vec_bytes_free(moved.parts); /* Array items stay with C even in a moved record. */
		printf("fields %zu\n", total);
	}
	api_ByteFields_free(&fields);
	uint32_t words[] = {7, 11};
	api_vec_u32 list = {.ptr = words, .len = 2};
	api_slice_u32_ref loan = api_slice_u32_as_ref(list);
	printf("words %llu %llu\n",
		(unsigned long long)api_sum_u32_ref((api_slice_u32_arg){.is_view = true, .view = list}, NULL),
		(unsigned long long)api_sum_u32_ref((api_slice_u32_arg){.loan = loan}, NULL));
	api_slice_u32_ref_free(loan);

	/* Only parse_cert's error borrows the text. */
	std_buf empty = api_buf_copy(str("")), error;
	uint32_t parsed;
	if (api_parse_cert_ref(api_str_as_ref(empty), &parsed, &error, NULL)) return 1;
	api_buf_free(empty);
	print("parse ", error, "\n");

	api_Book *book = api_Book_new(str("abcde"), 1);
	api_Book_mut writer = api_Book_as_mut(book);
	std_str_ref title = api_Book_title_ref(writer.shared, NULL);
	api_bytes_arg bytes = {.loan = title.bytes};
	visit_state state = {0};
	std_buf owner = api_buf_copy(str("abcde"));
	api_bytes_arg inputs[] = {{.is_view = true, .view = owner}, bytes};
	for (size_t i = 0; i < 2; i++) {
		state = (visit_state){.book = i ? book : NULL};
		api_vec_u64 seen = api_visit_chunks_ref(inputs[i], 3, reenter, &state, NULL);
		if (state.calls != 3 || seen.len != 3) return 1;
		printf("chunks %llu %llu %llu\n", (unsigned long long)seen.ptr[0],
			(unsigned long long)seen.ptr[1], (unsigned long long)seen.ptr[2]);
		api_vec_u64_free(seen);
	}
	api_buf_free(owner);
	/* A later failed check also drops the first guard before returning. */
	status = 0;
	(void)api_find_ref(bytes, needles[1], &status);
	if (expect("late failure", status, STD_STATUS_OUTLIVED)) return 1;
	retitle(writer, "after", NULL);
	status = 0;
	api_vec_u64 refused = api_visit_chunks_ref(bytes, 3, reenter, &state, &status);
	(void)refused;
	if (expect("stale callback input", status, STD_STATUS_OUTLIVED) || state.calls != 3) return 1;
	title = api_Book_title_ref(writer.shared, NULL);
	status = 0;
	api_Book_retitle_ref(writer, (api_str_arg){.loan = title}, &status);
	if (expect("title aliases writer", status, STD_STATUS_EXCLUSIVE)) return 1;
	print_ref("unchanged ", api_Book_title_ref(writer.shared, NULL), "\n");
	api_Book_free(book);
	return 0;
}

/* The borrows _ref functions return, used through other _ref functions: printing what
 * fixtures/api/examples/refs.rs prints natively, then failing each use Rust's borrow checker
 * refuses, as the comment beside it spells in Rust. */
static int refs(void) {
	int failed = views();
	std_status status = 0;
	{
		api_Fudged *left = api_Fudged_new(7), *right = api_Fudged_new(11);
		api_Fudged *items[] = {left, right, left};
		api_vec_Fudged list = {.ptr = items, .len = 3};
		api_slice_Fudged_ref values = api_slice_Fudged_into_ref(list, &status);
		failed |= expect("duplicate move", status, STD_STATUS_BORROWED);
		if (values.raw.ptr) return 1;
		printf("duplicate %s retained %llu %llu\n", status == STD_STATUS_BORROWED ? "true" : "false",
		       (unsigned long long)api_Fudged_n(left, NULL),
		       (unsigned long long)api_Fudged_n(right, NULL));
		status = 0;
		list.len = 2;
		values = api_slice_Fudged_into_ref(list, &status);
		if (status) return 1;
		(void)api_Fudged_n(left, &status);
		failed |= expect("moved left", status, STD_STATUS_MOVED);
		status = 0;
		(void)api_Fudged_n(right, &status);
		failed |= expect("moved right", status, STD_STATUS_MOVED);
		api_Fudged_free(left);
		api_Fudged_free(right);
		api_vec_Fudged copies = api_slice_Fudged_clone_ref(values, NULL);
		api_slice_Fudged_ref_free(values);
		if (copies.len != 2) return 1;
		printf("copies %llu %llu\n", (unsigned long long)api_Fudged_n(copies.ptr[0], NULL),
		       (unsigned long long)api_Fudged_n(copies.ptr[1], NULL));
		api_vec_Fudged_free(copies);
		api_Seat seat = {api_Mark_of(3), 5};
		api_Seat_mut read = api_Seat_copy_mut(seat, NULL);
		if (api_Seat_count_ref(read.shared, NULL) != 3) return 1;
		api_Seat_ref_free(read.shared);
		if (api_Mark_count(seat.mark, NULL) != 3) return 1;
		api_Seat_ref one = api_Seat_into_ref(seat, NULL);
		status = 0;
		(void)api_Mark_count(seat.mark, &status);
		failed |= expect("moved mark", status, STD_STATUS_MOVED);
		api_Seat_free(&seat);
		printf("seat %llu\n", (unsigned long long)api_Seat_count_ref(one, NULL));
		api_Seat_ref_free(one);
		status = 0;
	}
	{
		api_Label label = {.name = api_buf_copy(str("cedar"))};
		api_Label_mut owned = api_Label_as_mut(label);
		api_Label_ref root = owned.shared;
		api_Label_free(&label);
		api_string_ref name = api_label_name_ref(root, &status);
		std_str_ref text = api_text_of_ref(name, &status);
		print_ref("label name ", text, " ");
		print_ref("", api_text_of_ref(name, &status), "\n");
		api_vec_string words = api_cow_words_ref((api_Label_arg){.loan = root}, &status);
		if (status || words.len != 1) return 1;
		printf("cow %.*s\n", (int)words.ptr[0].len, (const char *)words.ptr[0].ptr);
		api_vec_string_free(words);
		api_rename_label_ref(owned, str("ash"), &status);
		(void)api_text_of_ref(name, &status);
		failed |= expect("returned String after rename", status, STD_STATUS_OUTLIVED);
		status = 0;
		name = api_label_name_ref(root, &status);
		print_ref("renamed ", api_text_of_ref(name, &status), "\n");
		api_Label_ref_free(root);
		(void)api_text_of_ref(name, &status);
		failed |= expect("returned String after free", status, STD_STATUS_OUTLIVED);
		status = 0;
		DISCARD(api_len_ref((api_bytes_arg){.loan = text.bytes}, &status));
		failed |= expect("text after label free", status, STD_STATUS_OUTLIVED);
		status = 0;
		api_Ticket items[] = {api_Ticket_new(7)};
		api_Ticket fallback = api_Ticket_new(5);
		api_slice_Ticket_ref tickets = api_slice_Ticket_as_ref((api_vec_Ticket){.ptr = items, .len = 1});
		api_Ticket ticket = api_first_ticket_ref(tickets, fallback, &status);
		printf("ticket %u clones %u\n", api_Ticket_number(&ticket), api_Ticket_clones());
		api_slice_Ticket_ref_free(tickets);
		api_Word_ref word = api_Word_as_ref(api_Word_fixed());
		api_Word_ref view = api_word_view_ref(word, &status);
		printf("word view %u\n", api_read_word_ref(view, &status));
		api_Word_ref_free(word);
		DISCARD(api_read_word_ref(view, &status));
		failed |= expect("word after free", status, STD_STATUS_OUTLIVED);
		status = 0;
		api_Point points[] = {{1, 2}, {3, 4}};
		api_vec_Point_ref vec_points = api_vec_Point_as_ref((api_vec_Point){.ptr = points, .len = 2});
		api_slice_Point_ref list = api_points_view_ref(vec_points, &status);
		api_slice_Point_ref tail = api_suffix_ref(list, &status);
		points[1].x = 0;
		api_vec_Point copy = api_slice_Point_clone_ref(tail, &status);
		printf("points %zu %zu %d\n", tail.raw.len, api_suffix_ref(tail, &status).raw.len, copy.ptr[0].x);
		api_vec_Point_free(copy);
		api_vec_Point_ref_free(vec_points);
		(void)api_suffix_ref(tail, &status);
		failed |= expect("slice after free", status, STD_STATUS_OUTLIVED);
		status = 0;
		api_array_u8_3_ref array = api_array_u8_3_as_ref((api_array_u8_3){{5, 6, 7}});
		print_bytes("array ", api_array_view_ref(array, &status));
		api_array_u8_3_ref_free(array);
		api_vec_u8_ref vec = api_vec_u8_as_ref((std_buf){.ptr = (uint8_t[]){8, 9}, .len = 2});
		print_bytes("vec ", api_vec_view_ref(vec, &status));
		api_vec_u8_ref_free(vec);
		api_bytes_ref bytes = api_bytes_as_ref((std_buf){.ptr = (uint8_t[]){10, 11}, .len = 2});
		print_bytes("shared ", api_bytes_view_ref(bytes, &status));
		api_bytes_ref_free(bytes);
		api_Score original = api_Score_of(13);
		api_Score_mut a = api_Score_as_mut(original);
		api_Score_mut b = api_Score_as_mut(api_Score_of(17));
		uint64_t x, y;
		api_Score_absorb_ref(a, a, &x, &y, &status);
		failed |= expect("two exclusive borrows", status, STD_STATUS_BORROWED);
		status = 0;
		api_Score_absorb_ref(a, b, &x, &y, &status);
		api_Score sum = api_Score_clone_ref(a.shared, &status);
		printf("absorb (%llu, %llu) %llu %llu\n", (unsigned long long)x, (unsigned long long)y,
			(unsigned long long)api_Score_count(&sum), (unsigned long long)api_Score_take_ref(b, &status));
		if (api_Score_count(&original) != 13 || status) return 1;
		api_Score changed = api_Score_ref_take(a, &status);
		if (status || api_Score_count(&changed) != api_Score_count(&sum)) return 1;
		changed = api_Score_ref_take(a, &status);
		failed |= expect("take twice", status, STD_STATUS_MOVED);
		status = 0;
		api_Score_ref_free(a.shared);
		api_Score_ref_free(b.shared);
	}
	{
		api_Pinned *pinned = api_Pinned_new_homed(42);
		api_Pinned_ref root = api_Pinned_as_ref(pinned);
		api_Part_ref part = api_Pinned_part_ref_homed(root, &status);
		if (status) return 1;
		printf("part %llu\n", (unsigned long long)api_Part_value_get_ref(part, &status));
		failed |= expect("shared part", status, 0);
		status = 0;
		api_Tally_ref tally = api_Pinned_tally_ref(root, &status);
		if (status) return 1;
		uint32_t bumps = api_Tally_bump_ref(tally, &status);
		failed |= expect("homed tally method", status, 0);
		status = 0;
		api_Tally *fresh = api_Tally_new();
		bool equal = api_Tally_eq_ref(api_Tally_as_ref(fresh), tally, &status);
		printf("tally %u %s\n", bumps, equal ? "true" : "false");
		api_Tally_free(fresh);
		failed |= expect("homed tally comparison", status, 0);
		api_Pinned_free(pinned);
		status = 0;
		for (int home = 0; home < 2; ++home) {
			api_Local *local = home ? api_Local_new_homed() : api_Local_new();
			api_Local_ref owned = api_Local_as_ref(local);
			api_Local_ref view = api_Local_view_ref_homed(owned, &status);
			if (status || !api_Local_eq_ref(view, owned, &status) || status) return 1;
			api_Local *other = api_Local_new_homed();
			DISCARD(api_Local_eq_ref_homed(view, api_Local_as_ref(other), &status));
			failed |= expect("different homes", status, STD_STATUS_NOT_SEND);
			api_Local_free(other);
			status = 0;
			local_view v = {.view = view};
			pthread_t worker;
			if (pthread_create(&worker, NULL, use_view, &v) || pthread_join(worker, NULL)) return 1;
			failed |= expect("thread of returned borrow", v.status, home ? 0 : STD_STATUS_NOT_SEND);
			uint32_t count = home ? v.count : api_Local_bump_ref(view, &status);
			printf("local %u %u\n", count, api_bump_either_ref_homed(NULL, view, &status));
			if (status) return 1;
			api_Local_mut exclusive = api_Local_view_mut_ref_homed(api_Local_as_mut(local), &status);
			if (status) return 1;
			printf("exclusive %u\n", api_Local_bump_ref(exclusive.shared, &status));
			if (status) return 1;
			api_Local_free(local);
			DISCARD(api_Local_bump_ref(view, &status));
			failed |= expect("ended local loan", status, STD_STATUS_OUTLIVED);
			status = 0;
		}
		api_Book *left = api_Book_new(str("left"), 10), *right = api_Book_new(str("right"), 20);
		api_Book_ref a, b, err;
		uint32_t pages;
		if (!api_catalog_ref(api_Book_as_ref(left), api_Book_as_ref(right), false, &a, &b, &pages, &err, &status)) return 1;
		printf("catalog %u %u\n", api_Book_pages_ref(a, &status), pages);
		retitle(api_Book_as_mut(left), "changed", &status);
		DISCARD(api_Book_pages_ref(a, &status));
		failed |= expect("first loan ended", status, STD_STATUS_OUTLIVED);
		status = 0;
		printf("remaining %u\n", api_Book_pages_ref(b, &status));
		if (api_catalog_ref(api_Book_as_ref(left), api_Book_as_ref(right), true, &a, &b, &pages, &err, &status)) return 1;
		api_Book_free(left);
		printf("error %u\n", api_Book_pages_ref(err, &status));
		api_Book_free(right);
		DISCARD(api_Book_pages_ref(err, &status));
		failed |= expect("error loan ended", status, STD_STATUS_OUTLIVED);
		status = 0;
		api_Shelf *pair = api_Shelf_new(str("pair"));
		add_book(pair, "one", 1);
		add_book(pair, "two", 2);
		api_Book_mut x, y;
		api_pair_mut_ref(api_Shelf_as_mut(pair), &x, &y, &status);
		for (int poll = 0; poll < 2; ++poll) {
			api_Leaf *one = api_Leaf_new(str("a")), *two = api_Leaf_new(str("bb"));
			api_read_later_future *future;
			if (poll) {
				std_poll started = api_read_later_start_ref(
					x, y.shared, api_Leaf_as_ref(one), api_Leaf_as_ref(two), &pages, &future, &status
				);
				if (started != STD_POLL_PENDING || !future) return 1;
			} else {
				future = api_read_later_ref(x, y.shared, api_Leaf_as_ref(one), api_Leaf_as_ref(two), &status);
			}
			api_Leaf_free(one);
			api_Leaf_free(two);
			DISCARD(api_Book_pages_ref(x.shared, &status));
			failed |= expect("future holds mutable loan", status, STD_STATUS_EXCLUSIVE);
			status = 0;
			retitle(y, "refused", &status);
			failed |= expect("future holds shared loan", status, STD_STATUS_BORROWED);
			status = 0;
			if (poll) {
				if (api_read_later_poll(future, (std_waker){0}, &pages) != STD_POLL_PENDING) return 1;
				if (api_read_later_poll(future, (std_waker){0}, &pages) != STD_POLL_READY || pages != 6) return 1;
			} else {
				pthread_t thread;
				if (pthread_create(&thread, NULL, cancel_read, future) || pthread_join(thread, NULL)) return 1;
			}
			uint32_t first_pages = api_Book_pages_ref(x.shared, &status);
			printf("released %u %u ", first_pages, api_Book_pages_ref(y.shared, &status));
			print("", api_fallen(), "\n");
			if (poll) api_read_later_future_free(future);
			failed |= expect("future released both loans", status, 0);
		}
		api_Shelf_free(pair);
	}
	api_Shelf *shelf = api_Shelf_new(str("fiction"));
	add_book(shelf, "dune", 412);
	add_book(shelf, "emma", 474);
	api_Book_ref first = api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status);
	print_ref("book ", api_Book_title_ref(first, &status), "");
	printf(" %u\n", api_Book_pages_ref(first, &status));
	print_ref("label ", api_Shelf_label_ref(api_Shelf_as_ref(shelf), &status), "\n");
	api_Book_mut second = api_Shelf_book_mut_ref(api_Shelf_as_mut(shelf), 1, &status);
	retitle(second, "persuasion", &status);
	print_ref("retitled ", api_Book_title_ref(second.shared, &status), "\n");
	api_Book_ref thick = api_thicker_ref(
		api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status),
		api_Shelf_book_ref(api_Shelf_as_ref(shelf), 1, &status),
		&status
	);
	print_ref("thicker ", api_Book_title_ref(thick, &status), "");
	printf(" %u\n", api_Book_pages_ref(thick, &status));
	api_Book *copy = api_Book_clone_ref(thick, &status);
	print_ref("cloned ", api_Book_title_ref(api_Book_as_ref(copy), &status), "");
	print(" ", api_Book_debug_ref(thick, &status), "");
	printf(" %s\n", api_Book_eq_ref(api_Book_as_ref(copy), thick, &status) ? "true" : "false");
	api_Book_free(copy);
	api_Book *other = api_Book_new(str("hamlet"), 100);
	api_Book_ref over = api_first_over_ref(api_Shelf_as_ref(shelf), api_Book_as_ref(other), &status);
	api_Book_free(other);
	print_ref("first over ", api_Book_title_ref(over, &status), "\n");
	api_Book *dune = api_Book_new(str("dune"), 1);
	printf(
		"same %s\n",
		api_Book_same_ref(api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status), api_Book_as_ref(dune), &status)
			? "true"
			: "false"
	);
	api_Book_free(dune);
	/* A 'static field's borrow names no lender, so it outlives the shelf it was read from. */
	api_Shelf *spare = api_Shelf_new(str("spare"));
	std_str_ref genre = api_Shelf_genre_get_ref(api_Shelf_as_ref(spare), &status);
	api_Shelf_free(spare);
	print_ref("genre ", genre, "\n");
	/* A str a borrow is lent from crosses as a std_str_ref of an owned buffer, checked to be
	 * UTF-8 once as it is made, and a [u8] as a std_bytes_ref. */
	std_buf original = api_same_string(str("hello wide world"));
	std_buf text = api_buf_clone(original);
	api_buf_free(original);
	std_str_ref word = api_first_word_ref(api_str_as_ref(text), &status);
	print_ref("word ", word, " ");
	print_ref("", api_first_word_ref(word, &status), "\n");
	const uint8_t three[] = {1, 2, 3};
	std_buf bytes = api_buf_copy((std_buf){.ptr = three, .len = 3});
	print_bytes("head ", api_head_ref(api_buf_as_ref(bytes), 2, &status));
	api_buf_free(bytes);
	/* An interned str is 'static, so it lends no borrow, and its twin is its own form. */
	print("interned ", api_interned_name((std_static_str){(const uint8_t *)"kept", 4, NULL}), "\n");
	/* A str's bytes pass as a [u8], as Rust's as_bytes. */
	print_bytes("bytes ", api_head_ref(word.bytes, 3, &status));
	std_buf persuasion = api_buf_copy(str("persuasion"));
	api_Book_ref titled = api_Shelf_titled_ref(api_Shelf_as_ref(shelf), api_str_as_ref(persuasion), &status);
	printf("titled %u\n", api_Book_pages_ref(titled, &status));
	failed |= expect("each use that Rust accepts", status, 0);

	/* let first = shelf.book(0); shelf.add(..); first.pages() // refused */
	first = api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status);
	add_book(shelf, "ulysses", 730);
	DISCARD(api_Book_pages_ref(first, &status));
	failed |= expect("a borrow used past a &mut use of its lender", status, STD_STATUS_OUTLIVED);

	/* let m = shelf.book_mut(1); shelf.label(); m.retitle(..) // refused */
	status = 0;
	second = api_Shelf_book_mut_ref(api_Shelf_as_mut(shelf), 1, &status);
	api_buf_free(api_ref_bytes(api_Shelf_label_ref(api_Shelf_as_ref(shelf), &status).bytes, &status));
	retitle(second, "x", &status);
	failed |= expect("a &mut borrow used past a shared use of its lender", status, STD_STATUS_OUTLIVED);

	/* let a = shelf.book_mut(0); let b = shelf.book_mut(1); a.pages() // refused */
	status = 0;
	api_Book_mut a = api_Shelf_book_mut_ref(api_Shelf_as_mut(shelf), 0, &status);
	api_Book_mut b = api_Shelf_book_mut_ref(api_Shelf_as_mut(shelf), 1, &status);
	DISCARD(api_Book_pages_ref(b.shared, &status));
	failed |= expect("the second of two &mut borrows", status, 0);
	DISCARD(api_Book_pages_ref(a.shared, &status));
	failed |= expect("the first of two &mut borrows", status, STD_STATUS_OUTLIVED);

	api_Book *owned = api_Book_new(str("emma"), 1);
	status = 0;
	retitle(api_Book_as_mut(owned), "y", &status);
	failed |= expect("an owned handle's &mut borrow", status, 0);
	api_Book_free(owned);

	/* A packed struct's unaligned book, which its getter clones out, as no borrow reaches it. */
	api_Book *book = api_Book_new(str("kim"), 2);
	api_Satchel *satchel = api_Satchel_new(book, &status);
	api_Book_free(book);
	api_Book *carried = api_Satchel_book_get_ref(api_Satchel_as_ref(satchel), &status);
	api_Satchel_free(satchel);
	std_buf kim = api_ref_bytes(api_Book_title_ref(api_Book_as_ref(carried), &status).bytes, &status);
	failed |= expect("a book cloned out of a freed satchel", status, 0);
	if (kim.len != 3 || memcmp(kim.ptr, "kim", 3) != 0) {
		fprintf(stderr, "a satchel's book reads %.*s, not kim\n", (int)kim.len, (const char *)kim.ptr);
		failed = 1;
	}
	api_buf_free(kim);
	api_Book_free(carried);

	/* let t = thicker(shelf.book(0), other.book(0)); drop(other); t.pages() // refused */
	status = 0;
	api_Shelf *away = api_Shelf_new(str("away"));
	add_book(away, "odyssey", 1);
	thick = api_thicker_ref(
		api_Shelf_book_ref(api_Shelf_as_ref(shelf), 0, &status),
		api_Shelf_book_ref(api_Shelf_as_ref(away), 0, &status),
		&status
	);
	DISCARD(api_Book_pages_ref(thick, &status));
	failed |= expect("a borrow of two lenders", status, 0);
	api_Shelf_free(away);
	DISCARD(api_Book_pages_ref(thick, &status));
	failed |= expect("a borrow of two lenders, one freed", status, STD_STATUS_OUTLIVED);

	/* A borrow lent from the shelf alone outlives the book it was compared with, and a
	 * borrow of the book alone does not outlive it. */
	status = 0;
	other = api_Book_new(str("hamlet"), 100);
	over = api_first_over_ref(api_Shelf_as_ref(shelf), api_Book_as_ref(other), &status);
	std_str_ref title = api_Book_title_ref(api_Book_as_ref(other), &status);
	api_Book_free(other);
	DISCARD(api_Book_pages_ref(over, &status));
	failed |= expect("a borrow of the shelf past the book's free", status, 0);
	api_buf_free(api_ref_bytes(title.bytes, &status));
	failed |= expect("a str of a freed book", status, STD_STATUS_OUTLIVED);

	/* let word = first_word(&text); drop(text); word.len() // refused */
	status = 0;
	api_buf_free(text);
	api_buf_free(api_ref_bytes(word.bytes, &status));
	failed |= expect("a str borrow of a freed buffer", status, STD_STATUS_OUTLIVED);
	status = 0;
	std_str_ref passed = api_first_word_ref(word, &status);
	(void)passed;
	failed |= expect("a str borrow of a freed buffer, passed on", status, STD_STATUS_OUTLIVED);

	/* let b = shelf.titled(&title); drop(title); b.pages() // refused, though the shelf stands */
	status = 0;
	titled = api_Shelf_titled_ref(api_Shelf_as_ref(shelf), api_str_as_ref(persuasion), &status);
	DISCARD(api_Book_pages_ref(titled, &status));
	failed |= expect("a borrow of a shelf and a title", status, 0);
	api_buf_free(persuasion);
	DISCARD(api_Book_pages_ref(titled, &status));
	failed |= expect("a borrow of a shelf and a freed title", status, STD_STATUS_OUTLIVED);

	/* let t = String::from(..); let w = first_word(&t); same_string(t); w.len() // refused */
	status = 0;
	std_buf taken = api_buf_copy(str("moved away"));
	word = api_first_word_ref(api_str_as_ref(taken), &status);
	api_buf_free(api_same_string(taken));
	api_buf_free(api_ref_bytes(word.bytes, &status));
	failed |= expect("a str borrow of a buffer moved into a call", status, STD_STATUS_OUTLIVED);

	/* A slice of an owned buffer lends from the same owner. */
	status = 0;
	std_buf whole = api_buf_copy(str("one two"));
	std_buf tail = {.ptr = whole.ptr + 4, .len = 3, .owner = whole.owner};
	print_ref("tail ", api_first_word_ref(api_str_as_ref(tail), &status), "\n");
	failed |= expect("a borrow of a slice of an owned buffer", status, 0);
	api_buf_free(whole);

	/* A 'static borrow of an object names no lender, so it outlives any value it was read
	 * through, as a dock outlives its folio. */
	api_Book_ref iliad = api_classic_ref(&status);
	print_ref("classic ", api_Book_title_ref(iliad, &status), "");
	printf(" %u\n", api_Book_pages_ref(iliad, &status));
	api_Folio *folio = api_Folio_new(1, str("folio"));
	api_Hasp_ref dock = api_Folio_dock_get_ref(api_Folio_as_ref(folio), &status);
	api_Folio_free(folio);
	bool docked = api_Hasp_set_ref(dock, &status);
	printf("dock %s %s\n", docked ? "true" : "false", api_Hasp_set_ref(dock, &status) ? "true" : "false");
	failed |= expect("a 'static borrow past the value it was read through", status, 0);

	/* An Option of a borrow is a borrow whose null std_ref ptr is None. */
	std_buf present = api_buf_copy(str("dune")), absent = api_buf_copy(str("nope"));
	api_Book_ref found = api_Shelf_find_ref(api_Shelf_as_ref(shelf), (api_str_arg){.is_view = true, .view = present}, &status);
	api_Book_ref missing = api_Shelf_find_ref(api_Shelf_as_ref(shelf), (api_str_arg){.loan = api_str_as_ref(absent)}, &status);
	api_buf_free(present);
	api_buf_free(absent);
	if (found.raw.ptr == NULL || missing.raw.ptr != NULL) {
		fprintf(stderr, "find returns %p and %p\n", found.raw.ptr, missing.raw.ptr);
		failed = 1;
	} else {
		printf("find Some(%u) None\n", api_Book_pages_ref(found, &status));
	}
	api_Shelf *empty = api_Shelf_new(str("empty"));
	std_str_ref none = api_Shelf_first_title_ref(api_Shelf_as_ref(empty), &status);
	std_str_ref some = api_Shelf_first_title_ref(api_Shelf_as_ref(shelf), &status);
	if (some.bytes.raw.ptr == NULL || none.bytes.raw.ptr != NULL) {
		fprintf(stderr, "first_title returns %p and %p\n", some.bytes.raw.ptr, none.bytes.raw.ptr);
		failed = 1;
	} else {
		print_ref("first title Some(\"", some, "\") None\n");
	}
	api_Shelf_free(empty);
	failed |= expect("an Option of a borrow", status, 0);

	/* A call drops the values it takes in the order Rust's does. */
	api_Leaf *first_leaf = api_Leaf_new(str("first"));
	api_Leaf *second_leaf = api_Leaf_new(str("second"));
	std_str_ref tucked = api_Shelf_tuck_ref(api_Shelf_as_ref(shelf), first_leaf, second_leaf, &status);
	api_Leaf_free(first_leaf);
	api_Leaf_free(second_leaf);
	print_ref("tucked ", tucked, " ");
	print("", api_fallen(), "\n");
	failed |= expect("a call dropping what it takes", status, 0);

	/* An Option field's borrow is of the object it holds, in a box or not. */
	api_Node *inner = api_Node_new(2, NULL, NULL);
	api_Node *node = api_Node_new(1, inner, NULL);
	api_Node_free(inner);
	api_Node_ref next = api_Node_next_get_ref(api_Node_as_ref(node), &status);
	api_Node_ref after = api_Node_next_get_ref(next, &status);
	if (next.raw.ptr == NULL || after.raw.ptr != NULL) {
		fprintf(stderr, "next returns %p and %p\n", next.raw.ptr, after.raw.ptr);
		failed = 1;
	} else {
		printf("next Some(%llu) None\n", (unsigned long long)api_Node_value_get_ref(next, &status));
	}
	api_Meters *meters = api_Meters_new();
	api_Meter_ref unspared = api_Meters_spare_get_ref(api_Meters_as_ref(meters), &status);
	api_Meter *meter = api_Meter_default();
	api_Meters_spare_set(meters, meter, NULL);
	api_Meter_free(meter);
	api_Meter_ref spared = api_Meters_spare_get_ref(api_Meters_as_ref(meters), &status);
	if (unspared.raw.ptr != NULL || spared.raw.ptr == NULL) {
		fprintf(stderr, "spare returns %p and %p\n", unspared.raw.ptr, spared.raw.ptr);
		failed = 1;
	} else {
		printf("spare None Some(%llu)\n", (unsigned long long)api_Meter_add_ref(spared, 3, &status));
	}
	failed |= expect("a borrow of an Option field's object", status, 0);

	/* An instance's erased lifetime may be either argument's, so its borrow is lent from both. */
	api_Counter *light = api_Counter_new(str("light"), 1);
	api_Counter *heavy = api_Counter_new(str("heavy"), 2);
	api_Counter_ref heaviest = api_heavier_Counter_ref(api_Counter_as_ref(light), api_Counter_as_ref(heavy), &status);
	printf("heavier %llu\n", (unsigned long long)api_Counter_get_ref(heaviest, &status));
	/* A &'static mut field's borrow is lent from its holder, which may write through it. */
	api_Moor *moor = api_Moor_new(false);
	api_Hasp_ref moored = api_Moor_hasp_get_ref(api_Moor_as_ref(moor), &status);
	api_Moor *other_moor = api_Moor_new(false);
	api_Hasp_ref other_moored = api_Moor_hasp_get_ref(api_Moor_as_ref(other_moor), &status);
	if (moored.raw.ptr == other_moored.raw.ptr) failed = 1;
	bool was = api_Hasp_set_ref(moored, &status);
	printf("moored %s %s\n", was ? "true" : "false", api_Hasp_set_ref(moored, &status) ? "true" : "false");
	/* A &mut [u8] and a &mut str cross as carriers of their own, whose shared lends on. */
	api_Scratch *scratch = api_Scratch_new(str("ab cd"));
	std_bytes_mut bytes_mut = api_Scratch_bytes_mut_ref(api_Scratch_as_mut(scratch), &status);
	print_bytes("bytes mut ", api_head_ref(bytes_mut.shared, 2, &status));
	std_str_mut text_mut = api_Scratch_text_mut_ref(api_Scratch_as_mut(scratch), &status);
	print_ref("text mut ", api_first_word_ref(text_mut.shared, &status), "\n");
	std_status stale = 0;
	api_buf_free(api_ref_bytes(bytes_mut.shared, &stale));
	failed |= expect("a &mut [u8] past the next &mut borrow", stale, STD_STATUS_OUTLIVED);
	api_Scratch_parts_mut_ref(api_Scratch_as_mut(scratch), &bytes_mut, &text_mut, &status);
	std_buf parts = api_ref_bytes(bytes_mut.shared, &status);
	printf("parts mut [");
	for (size_t i = 0; i < parts.len; i++) printf("%s%u", i ? ", " : "", parts.ptr[i]);
	api_buf_free(parts);
	print_ref("] ", text_mut.shared, "\n");
	api_Scratch_free(scratch);
	scratch = api_Scratch_new(str(""));
	api_Scratch_parts_mut_ref(api_Scratch_as_mut(scratch), &bytes_mut, &text_mut, &status);
	printf(
		"blank mut %s %s\n",
		bytes_mut.shared.raw.ptr ? "false" : "true",
		text_mut.shared.bytes.raw.ptr ? "false" : "true"
	);
	api_Scratch_free(scratch);
	failed |= expect("an instance's borrow and a &'static mut field's", status, 0);

	/* let h = heavier(&light, &heavy); drop(light); h.get() // refused, though h is heavy */
	status = 0;
	api_Counter_free(light);
	DISCARD(api_Counter_get_ref(heaviest, &status));
	failed |= expect("an instance's borrow past either lender's free", status, STD_STATUS_OUTLIVED);
	api_Counter_free(heavy);

	/* let h = &*moor.hasp; moor.reset(); h.set() // refused */
	status = 0;
	api_Moor_reset(moor, &status);
	DISCARD(api_Hasp_set_ref(moored, &status));
	failed |= expect("a &'static mut field's borrow past a write through its holder", status, STD_STATUS_OUTLIVED);
	api_Moor_free(moor);
	api_Moor_free(other_moor);
	api_Meters_free(meters);
	api_Node_free(node);

	status = 0;
	api_Shelf_free(shelf);
	DISCARD(api_Book_pages_ref(over, &status));
	failed |= expect("a borrow of a freed shelf", status, STD_STATUS_OUTLIVED);
	return failed;
}

static void packet_out(void *data, api_Packet_slot *slot) {
	if (data != NULL) {
		uint8_t payload[] = {97, 98};
		api_Packet_slot_set(slot, (api_Packet){.seq = 1, .payload = {.ptr = payload, .len = sizeof payload}});
	}
}

/* A failed setter drops what it took and leaves the slot empty. */
static void parcel_out(void *data, api_Parcel_slot *slot) {
	api_Mark *gone = api_Mark_of(1);
	api_Mark_drop(gone, NULL);
	uint32_t before = api_dropped();
	std_status status = 0;
	api_Parcel_slot_set(slot, (api_Parcel){.mark = gone, .payload = api_token_bytes(1, 2)}, &status);
	api_Mark_free(gone);
	if (status != STD_STATUS_MOVED || api_dropped() != before + 1) {
		abort();
	}
	api_Parcel_slot_set(slot, (api_Parcel){.mark = data, .payload = api_token_bytes(2, 3)}, NULL);
}

static void batch_out(void *data, uint32_t seq, api_result_option_PacketBatch_string_slot *slot) {
	if (data == NULL) {
		api_result_option_PacketBatch_string_slot_fail(slot, str("oops"));
		return;
	}
	std_buf parts[] = {str("a"), str("bc")};
	uint16_t tail[] = {1, 2, 3};
	api_option_PacketBatch batch = {
		.some = *(bool *)data,
		.value = {
			.packet = {.seq = seq, .payload = str("ab")},
			.parts = {.ptr = parts, .len = 2},
			.tail = {.ptr = tail, .len = 3},
		},
	};
	api_result_option_PacketBatch_string_slot_set(slot, batch);
}

/* Each function taking a future of a concrete output, over futures of that output, as
 * fixtures/api/examples/outputs.rs runs them natively. */
static int outputs(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};

	valued number = {.f = {.ready = 2}, .number = 21};
	api_widened_future *widened = api_widened(u32_future(&number));
	uint64_t wide;
	while (api_widened_poll(widened, waker, &wide) == STD_POLL_PENDING) {
	}
	api_widened_future_free(widened);
	printf("widened %llu\n", (unsigned long long)wide);

	std_buf out;
	valued text = {.f = {.ready = 1}, .text = "moved"};
	api_quoted_future *quoted =
		api_quoted((api_string_future){.poll = string_poll, .free = valued_free, .data = &text});
	while (api_quoted_poll(quoted, waker, &out) == STD_POLL_PENDING) {
	}
	api_quoted_future_free(quoted);
	print("quoted ", out, "\n");

	valued labels[] = {
		{
			.f = {.ready = 2},
			.label = {
				.name = str("home"),
				.at = {.some = true, .value = {.x = 1, .y = -2}},
				.ttl = {.some = true, .value = {.secs = 1, .nanos = 500000000}},
			},
		},
		{.f = {.ready = 1}, .label = {.name = str("")}},
	};
	for (size_t i = 0; i < 2; i++) {
		api_located_future *located =
			api_located((api_Label_future){.poll = Label_poll, .free = valued_free, .data = &labels[i]});
		while (api_located_poll(located, waker, &out) == STD_POLL_PENDING) {
		}
		api_located_future_free(located);
		print("located ", out, "\n");
	}

	valued counter = {.f = {.ready = 2}, .counter = api_Counter_new(str("kept"), 41)};
	api_adopted_future *adopted =
		api_adopted((api_Counter_future){.poll = Counter_poll, .free = valued_free, .data = &counter});
	while (api_adopted_poll(adopted, waker, &out) == STD_POLL_PENDING) {
	}
	api_adopted_future_free(adopted);
	api_Counter_free(counter.counter);
	print("adopted ", out, "\n");

	valued points[] = {
		{.f = {.ready = 2}, .point = {.x = 3, .y = 4}},
		{.f = {.ready = 1}, .fails = true, .error = {.tag = API_ERROR_UNDERFLOW, .underflow = {.by = 5}}},
	};
	for (size_t i = 0; i < 2; i++) {
		api_placed_future *placed = api_placed(
			(api_result_Point_Error_future){.poll = Point_poll, .free = valued_free, .data = &points[i]}
		);
		while (api_placed_poll(placed, waker, &out) == STD_POLL_PENDING) {
		}
		api_placed_future_free(placed);
		print("placed ", out, "\n");
	}

	valued checks[] = {
		{.f = {.ready = 2}},
		{.f = {.ready = 1}, .fails = true, .error = {.tag = API_ERROR_OVERFLOW}},
	};
	for (size_t i = 0; i < 2; i++) {
		api_verified_future *verified = api_verified(
			(api_result_unit_Error_future){.poll = unit_poll, .free = valued_free, .data = &checks[i]}
		);
		uint32_t n;
		api_Error err;
		std_poll polled;
		while ((polled = api_verified_poll(verified, waker, &n, &err)) == STD_POLL_PENDING) {
		}
		api_verified_future_free(verified);
		if (polled == STD_POLL_READY) {
			printf("verified ok %u\n", n);
		} else {
			print("verified error ", api_Error_to_string(&err), "\n");
			api_Error_free(&err);
		}
	}

	/* Rust copies each buffer, which stays C's. */
	static const uint8_t framed_bytes[] = {1, 2, 3};
	valued framed = {.f = {.ready = 2}, .bytes = {.ptr = framed_bytes, .len = sizeof framed_bytes}};
	api_framed_future *framing =
		api_framed((api_vec_u8_future){.poll = vec_u8_poll, .free = valued_free, .data = &framed});
	while (api_framed_poll(framing, waker, &out) == STD_POLL_PENDING) {
	}
	api_framed_future_free(framing);
	print("framed ", out, "\n");

	static const uint8_t chunked_bytes[] = {255, 0};
	valued chunked = {.f = {.ready = 1}, .bytes = {.ptr = chunked_bytes, .len = sizeof chunked_bytes}};
	api_chunked_future *chunking =
		api_chunked((api_bytes_future){.poll = bytes_poll, .free = valued_free, .data = &chunked});
	while (api_chunked_poll(chunking, waker, &out) == STD_POLL_PENDING) {
	}
	api_chunked_future_free(chunking);
	print("chunked ", out, "\n");

	valued spanned = {.f = {.ready = 2}, .range = {.start = 3, .end = 7}};
	api_spanned_future *spanning =
		api_spanned((api_box_range_u32_future){.poll = range_poll, .free = valued_free, .data = &spanned});
	while (api_spanned_poll(spanning, waker, &out) == STD_POLL_PENDING) {
	}
	api_spanned_future_free(spanning);
	print("spanned ", out, "\n");

	valued needle = {.f = {.ready = 2}, .level = 3.25f};
	api_gauged_future *gauged =
		api_gauged((api_Needle_f32_future){.poll = Needle_f32_poll, .free = valued_free, .data = &needle});
	while (api_gauged_poll(gauged, waker, &out) == STD_POLL_PENDING) {
	}
	api_gauged_future_free(gauged);
	print("gauged ", out, "\n");
	bool some = true, none = false;
	printf("packet %zu\n", api_call_packet(packet_out, &some));
	printf("batch %zu %zu %zu\n", api_call_batch(batch_out, &some, NULL), api_call_batch(batch_out, &none, NULL),
		api_call_batch(batch_out, NULL, NULL));
	return 0;
}

/* Futures C implements of values, beyond what outputs prints: whether each behaved. */
static bool value_futures(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	uint64_t out = 0;

	/* Pending once: its wake reaches the waker Rust was polled with, and only the ready
	 * poll's value is read. */
	valued later = {.f = {.ready = 2}, .number = 5};
	api_widened_future *widened = api_widened(u32_future(&later));
	int woken = wakes;
	bool ok = api_widened_poll(widened, waker, &out) == STD_POLL_PENDING && later.f.waker.wake;
	later.f.waker.wake(later.f.waker.data);
	ok = ok && wakes == woken + 1;
	ok = ok && api_widened_poll(widened, waker, &out) == STD_POLL_READY && out == 10 && later.f.freed;
	api_widened_future_free(widened);

	/* Started ready at once: the value is read, and the future freed. */
	valued now = {.f = {.ready = 1}, .number = 7};
	ok = ok && api_widened_start(u32_future(&now), &out, &widened) == STD_POLL_READY;
	ok = ok && out == 14 && !widened && now.f.freed;

	/* Freed before its first poll, or pending: Rust frees the future, never asking its value. */
	valued unpolled = {.f = {.ready = 1}, .number = 1};
	api_widened_future_free(api_widened(u32_future(&unpolled)));
	ok = ok && unpolled.f.freed && unpolled.f.polls == 0;
	valued never = {.f = {.ready = 1000}, .number = 1};
	widened = api_widened(u32_future(&never));
	ok = ok && api_widened_poll(widened, waker, &out) == STD_POLL_PENDING;
	api_widened_future_free(widened);
	ok = ok && never.f.freed && !never.f.waker.wake;

	/* An object set moves out of the handle C keeps, which later calls find moved. */
	valued counter = {.f = {.ready = 1}, .counter = api_Counter_new(str("c"), 3)};
	api_adopted_future *adopted =
		api_adopted((api_Counter_future){.poll = Counter_poll, .free = valued_free, .data = &counter});
	std_buf text;
	bool ready = api_adopted_poll(adopted, waker, &text) == STD_POLL_READY;
	api_adopted_future_free(adopted);
	ok = ok && ready && text.len == 3 && memcmp(text.ptr, "c 3", 3) == 0;
	if (ready) {
		api_buf_free(text);
	}
	std_status status = 0;
	api_Counter_get(counter.counter, &status);
	ok = ok && status == STD_STATUS_MOVED;
	api_Counter_free(counter.counter);
	return ok;
}

/* A poll that breaks its slot's contract: ready, it sets nothing, sets twice, or, pending,
 * it sets. */
static bool broken_poll(void *data, std_waker waker, api_u32_slot *slot) {
	const char *which = data;
	waker.drop(waker.data);
	if (strcmp(which, "unset") == 0) {
		return true;
	}
	api_u32_slot_set(slot, 1);
	if (strcmp(which, "set twice") == 0) {
		api_u32_slot_set(slot, 2);
	}
	return strcmp(which, "pending set") != 0;
}


static uint32_t spawned_task(void *data) {
	(void)data;
	return 7;
}

static void spawned_free(void *data) {
	*(bool *)data = true;
}

/* made's closure, returning a view of bytes Rust does not own. */
static std_buf made_view(void *data, uint32_t n) {
	(void)data;
	(void)n;
	return str("viewed");
}

/* drive's closure, as the transcript's: asks for a later moment, then waits for its
 * waiter, which it wakes, then stops. Rust frees it once it drops it. */
typedef struct {
	int calls;
	api_Moment start;
	bool freed;
} driver;

static bool drive_poll(void *data, api_Moment now, const api_Waiter *waiter, api_option_Moment *out, std_buf *err) {
	driver *d = data;
	d->calls++;
	if (d->calls == 1) {
		*out = (api_option_Moment){.some = true, .value = api_Moment_after(&now, 5)};
		return true;
	}
	if (d->calls == 2) {
		printf("drive %llu\n", (unsigned long long)(api_Moment_millis(&now) - api_Moment_millis(&d->start)));
		std_waker returned = api_Waiter_waker(waiter, NULL);
		returned.wake(returned.data);
		returned.drop(returned.data);
		*out = (api_option_Moment){0};
		return true;
	}
	char text[32];
	snprintf(text, sizeof text, "stopped after %d", d->calls);
	*err = api_buf_copy(str(text));
	return false;
}

/* A drive that only ever waits. */
static bool drive_idle(void *data, api_Moment now, const api_Waiter *waiter, api_option_Moment *out, std_buf *err) {
	(void)data;
	(void)now;
	(void)waiter;
	(void)err;
	*out = (api_option_Moment){0};
	return true;
}

static void drive_free(void *data) {
	driver *d = data;
	d->freed = true;
}

/* A reader of bytes in memory. */
typedef struct {
	const char *bytes;
	size_t len;
	size_t at;
} memory;

static bool memory_read(void *data, uint8_t *buf, size_t len, size_t *n, std_buf *err) {
	memory *m = data;
	(void)err;
	size_t left = m->len - m->at;
	*n = len < left ? len : left;
	if (*n > 0) {
		memcpy(buf, m->bytes + m->at, *n);
	}
	m->at += *n;
	return true;
}

static bool memory_seek(void *data, int whence, int64_t offset, uint64_t *position, std_buf *err) {
	memory *m = data;
	if (whence == SEEK_SET) {
		/* Anywhere from the start, as Rust's `Cursor` lands. */
		m->at = (size_t)(uint64_t)offset;
		*position = m->at;
		return true;
	}
	int64_t base = whence == SEEK_CUR ? (int64_t)m->at : (int64_t)m->len;
	if (base + offset < 0) {
		*err = api_buf_copy(str("before the start"));
		return false;
	}
	m->at = (size_t)(base + offset);
	*position = m->at;
	return true;
}

/* A reader whose reads fail, as the transcript's: each seek lands at 0. */
static bool broken_read(void *data, uint8_t *buf, size_t len, size_t *n, std_buf *err) {
	(void)data;
	(void)buf;
	(void)len;
	(void)n;
	*err = api_buf_copy(str("broken"));
	return false;
}

static bool broken_seek(void *data, int whence, int64_t offset, uint64_t *position, std_buf *err) {
	(void)data;
	(void)whence;
	(void)offset;
	(void)err;
	*position = 0;
	return true;
}

/* The payload sent last, ready at the first poll. */
static std_buf received(api_Channel *channel) {
	api_Channel_recv_future *recv = api_Channel_recv(channel, NULL);
	std_buf payload = {0};
	bool ready = api_Channel_recv_poll(recv, (std_waker){0}, &payload) == STD_POLL_READY;
	api_Channel_recv_future_free(recv);
	return ready ? payload : (std_buf){0};
}

/* A payload Rust returned goes back to Rust in place: taken whole, taken narrowed to a
 * range of it, shared by a second owner while kept, and carried in a record. Its bytes
 * stay where Rust put them, and drop once, with its last owner. */
static bool forwarding(void) {
	uint32_t before = api_dropped();
	api_Channel *channel = api_Channel_new();
	std_buf payload = api_token_bytes(3, 64);
	const uint8_t *at = payload.ptr;
	api_Channel_send(channel, payload, NULL);
	payload = received(channel);
	bool same = payload.ptr == at && payload.len == 64;
	api_Channel_send(channel, (std_buf){.ptr = payload.ptr + 1, .len = 62, .owner = payload.owner}, NULL);
	payload = received(channel);
	same = same && payload.ptr == at + 1 && payload.len == 62;
	api_Channel_send(channel, api_buf_clone(payload), NULL);
	std_buf shared = received(channel);
	same = same && shared.ptr == payload.ptr && shared.len == 62;
	api_buf_free(payload);
	api_Packet packet = api_next_packet((api_Packet){.seq = 1, .payload = shared});
	same = same && packet.payload.ptr == at + 1 && api_dropped() == before;
	api_Packet_free(&packet);
	api_Channel_free(channel);
	return same && api_dropped() == before + 1;
}

static void tail(std_foreign_reader reader) {
	std_buf bytes;
	uint64_t at;
	api_IoError *err;
	if (api_tail(reader, 5, &bytes, &at, &err)) {
		print("tail ", bytes, "");
		printf(" %llu\n", (unsigned long long)at);
	} else {
		print("tail error ", api_IoError_to_string(err, NULL), "\n");
		api_IoError_free(err);
	}
}


/* The Log callback: keeps even levels. */
static bool log_line(void *data, uint8_t level, std_buf line) {
	(void)data;
	printf("log %u %.*s\n", level, (int)line.len, (const char *)line.ptr);
	return level % 2 == 0;
}

static void log_free(void *data) {
	(void)data;
	printf("freed\n");
}

/* The Undo callback, whose members C names apart from keywords and from its own free. */
static uint32_t edits_delete(void *data, uint32_t n) {
	(void)data;
	return n - 1;
}

static uint32_t edits_free(void *data) {
	(void)data;
	return 2;
}

static uint8_t edits_type(void *data) {
	(void)data;
	return 3;
}


/* Breaks a lent handle's contract: frees it, or moves its value out. */
static bool free_lent(void *data, api_Counter *counter) {
	(void)data;
	api_Counter_free(counter);
	return false;
}

static bool move_lent(void *data, api_Counter *counter) {
	(void)data;
	api_Label label = api_Counter_into_label(counter, (api_option_Point){0}, NULL);
	api_Label_free(&label);
	return false;
}


/* The transcript's own functions, which the generated script calls by the names
 * transcript.rs gives them, defined after it, beside the helpers it defines. */
static api_Log Print(void);
static api_Undo Edits(void);
static void channel(void);
static void drive(void);
static void readers(void);
static void streams(void);
static void local_later(const api_Local *local);
static std_buf hex(std_buf bytes);
static std_buf escaped(std_buf path);
static std_buf path_hex(std_buf path);
static std_buf seconds(std_duration d);
static uint64_t millis(std_duration d);
static uint32_t code(uint32_t c);
static api_vec_tls_Codec reversed(api_vec_tls_Codec list);
static api_vec_u64 f64_bits(api_vec_f64 floats);
static std_buf socket_hex(std_socket_addr addr);
static std_buf ip_hex(std_ip_addr ip);
static void numbers(std_buf what, api_Numbers n);
static std_buf unspelled(void);

#include "transcript.c"

/* Each string a function of the transcript's returns is the script's to free. */

static std_buf copied(const char *text, size_t len) {
	return api_buf_copy((std_buf){.ptr = (const uint8_t *)text, .len = len});
}

/* Print's Log: keeps even levels, and says when Rust frees it. */
static api_Log Print(void) {
	static const api_Log_vtable vtable = {.free = log_free, .log = log_line};
	return (api_Log){.vtable = &vtable};
}

/* Edits' Undo: each method returns its own digit. */
static api_Undo Edits(void) {
	static const api_Undo_vtable vtable = {.delete_ = edits_delete, .free_ = edits_free, .type_ = edits_type};
	return (api_Undo){.vtable = &vtable};
}

/* A count named with a trailing underscore in Rust, whose C names join no `__`. */
static uint32_t count_next(void *data) {
	(void)data;
	return 4;
}

static void count_free(void *data) {
	(void)data;
}

static api_clash_Count_ Count(void) {
	static const api_clash_Count_vtable vtable = {.free = count_free, .next = count_next};
	return (api_clash_Count_){.vtable = &vtable};
}

/* Whether `buf` holds `text`, which it frees. */
static bool printed(std_buf buf, const char *text) {
	bool same = buf.len == strlen(text) && memcmp(buf.ptr, text, buf.len) == 0;
	api_buf_free(buf);
	return same;
}

/* A channel's futures, polled by hand. */
static void channel(void) {
	api_Channel *channel = api_Channel_new();
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	api_Error err;
	api_Channel_recv_future *recv = api_Channel_recv(channel, NULL);
	std_buf payload;
	printf("recv pending %s\n", api_Channel_recv_poll(recv, waker, &payload) == STD_POLL_PENDING ? "true" : "false");
	api_Channel_send(channel, str("hi"), NULL);
	printf("woken %d\n", wakes);
	if (api_Channel_recv_poll(recv, waker, &payload) == STD_POLL_READY) {
		print("recv ", payload, "\n");
	}
	api_Channel_recv_future_free(recv);
	api_Channel_send(channel, str(""), NULL);
	api_Channel_recv_nonempty_future *nonempty = api_Channel_recv_nonempty(channel, NULL);
	switch (api_Channel_recv_nonempty_poll(nonempty, waker, &payload, &err)) {
	case STD_POLL_READY:
		printf("nonempty %zu\n", payload.len);
		api_buf_free(payload);
		break;
	case STD_POLL_ERROR:
		print("nonempty err ", api_Error_to_string(&err), "\n");
		api_Error_free(&err);
		break;
	default:
		printf("nonempty pending\n");
	}
	api_Channel_recv_nonempty_future_free(nonempty);
	api_Batch *fill4 = api_Batch_new();
	api_Batch_2 *fill2 = api_pair();
	api_fill_4_future *filling4 = api_fill_4(fill4, 9, NULL);
	api_fill_2_future *filling2 = api_fill_2(fill2, 1, NULL);
	api_vec_u32 filled4, filled2;
	if (api_fill_4_poll(filling4, waker, &filled4) == STD_POLL_READY && api_fill_2_poll(filling2, waker, &filled2) == STD_POLL_READY) {
		printf("fill");
		for (size_t i = 0; i < filled4.len; i++) {
			printf(" %u", (unsigned)filled4.ptr[i]);
		}
		for (size_t i = 0; i < filled2.len; i++) {
			printf(" %u", (unsigned)filled2.ptr[i]);
		}
		printf("\n");
		api_vec_u32_free(filled4);
		api_vec_u32_free(filled2);
	}
	api_fill_4_future_free(filling4);
	api_fill_2_future_free(filling2);
	api_Batch_2_free(fill2);
	api_Batch_free(fill4);

	/* The send happens at the call: the future is dropped unpolled. */
	api_Channel_send_later_future_free(api_Channel_send_later(channel, str("eager"), NULL));
	recv = api_Channel_recv(channel, NULL);
	if (api_Channel_recv_poll(recv, waker, &payload) == STD_POLL_READY) {
		print("recv ", payload, "\n");
	}
	api_Channel_recv_future_free(recv);
	/* The send happens at the call, and the future borrows the channel and the tag. */
	api_Channel_tagged_future *tagging = api_Channel_tagged(channel, str("tag"), NULL);
	std_buf tagged_text;
	if (api_Channel_tagged_poll(tagging, waker, &tagged_text) == STD_POLL_READY) {
		print("tagged ", tagged_text, "\n");
	}
	api_Channel_tagged_future_free(tagging);
	/* So does a future borrowing an optional slice, which the export owns while it is pending. */
	const uint32_t items[] = {1, 2, 3};
	api_Channel_itemized_future *itemizing = api_Channel_itemized(channel, (api_vec_u32){.ptr = items, .len = 3}, NULL);
	size_t itemized;
	if (api_Channel_itemized_poll(itemizing, waker, &itemized) == STD_POLL_READY) {
		printf("itemized %zu\n", itemized);
	}
	api_Channel_itemized_future_free(itemizing);
	/* Another crate's future borrowing its bytes, which the export owns while it is pending. */
	api_byte_len_future *measuring = api_byte_len(str("abc"));
	size_t byte_len;
	if (api_byte_len_poll(measuring, waker, &byte_len) == STD_POLL_READY) {
		printf("byte_len %zu\n", byte_len);
	}
	api_byte_len_future_free(measuring);
	api_Channel_send(channel, str("sized"), NULL);
	api_Channel_recv_sized_future *sized = api_Channel_recv_sized(channel, NULL);
	size_t len;
	if (api_Channel_recv_sized_poll(sized, waker, &payload, &len) == STD_POLL_READY) {
		print("sized ", payload, " ");
		printf("%zu\n", len);
	}
	api_Channel_recv_sized_future_free(sized);
	/* The waker moves into Rust, which drops it once it wakes. */
	api_Channel_notify(channel, waker, NULL);
	api_Channel_send(channel, str("rung"), NULL);
	printf("woken %d\n", wakes);
	/* A poll with no async twin is a future: it takes what the last send left. */
	api_Channel_poll_take_future *take = api_Channel_poll_take(channel, NULL);
	if (api_Channel_poll_take_poll(take, waker, &payload) == STD_POLL_READY) {
		print("take ", payload, "\n");
	}
	api_Channel_poll_take_future_free(take);
	api_Channel_send(channel, str("measured"), NULL);
	api_Channel_poll_measure_future *measure = api_Channel_poll_measure(channel, 2, NULL);
	if (api_Channel_poll_measure_poll(measure, waker, &len, &err) == STD_POLL_READY) {
		printf("measure %zu\n", len);
	}
	api_Channel_poll_measure_future_free(measure);
	/* A context is made of the waker, which Rust keeps until the send wakes it. */
	api_Channel_listen(channel, waker, NULL);
	api_Channel_send(channel, str("heard"), NULL);
	printf("woken %d\n", wakes);
	/* A returned waker is the caller's: it wakes the waiter's task until dropped. */
	api_Waiter *waiter = api_Waiter_new(waker);
	std_waker returned = api_Waiter_waker(waiter, NULL);
	returned.wake(returned.data);
	returned.drop(returned.data);
	returned = api_Waiter_context(waiter, NULL);
	returned.wake(returned.data);
	printf("woken %d\n", wakes);

	/* Passed back, it moves into Rust as any waker does. */
	int woken = wakes;
	api_Channel_notify(channel, returned, NULL);
	api_Waiter_free(waiter);
	api_Channel_send(channel, str("again"), NULL);
	if (wakes != woken + 1) {
		tr_fail("a waker passed back did not wake");
	}
	api_Channel_clear(channel, NULL);
	/* The waiter a pending poll registers lives until the next poll, so the send wakes it. */
	take = api_Channel_poll_take(channel, NULL);
	if (api_Channel_poll_take_poll(take, waker, &payload) != STD_POLL_PENDING) {
		tr_fail("a poll_take of an empty channel was ready");
	}
	woken = wakes;
	api_Channel_send(channel, str("later"), NULL);
	if (wakes != woken + 1 || api_Channel_poll_take_poll(take, waker, &payload) != STD_POLL_READY) {
		tr_fail("a pending poll_take's waiter did not wake");
	}
	api_buf_free(payload);
	api_Channel_poll_take_future_free(take);
	api_Channel_free(channel);
	/* Each future dropped its waker once it finished, and Rust the one it was given. */
	if (drops != 15) {
		tr_fail("a waker was not dropped");
	}
}

/* A kept closure: called again at the instant it asks for, then once its waiter wakes. */
static void drive(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	api_Moment start = api_Moment_new(0, 1000).value;
	driver d = {.start = start};
	api_drive_future *drive = api_drive(start, drive_poll, &d, drive_free);
	std_buf stopped;
	int woken = wakes;
	while (api_drive_poll(drive, waker, &stopped) == STD_POLL_PENDING) {
	}
	print("drive ", stopped, "\n");
	if (!d.freed || wakes != woken + 1) {
		tr_fail("drive kept its closure, or its waiter did not wake");
	}
	api_drive_future_free(drive);
}

/* Readers C implements: one over bytes, one whose reads fail, and a seek from the start
 * past INT64_MAX, which reaches the reader whole, as `Cursor` takes one. */
static void readers(void) {
	memory hello = {.bytes = "hello world", .len = 11};
	tail((std_foreign_reader){.read = memory_read, .seek = memory_seek, .data = &hello});
	tail((std_foreign_reader){.read = broken_read, .seek = broken_seek, .data = NULL});
	memory empty = {.bytes = "", .len = 0};
	uint64_t landed = 0;
	api_IoError *landed_err;
	if (api_seek_to((std_foreign_reader){.read = memory_read, .seek = memory_seek, .data = &empty}, UINT64_MAX, &landed,
			&landed_err)) {
		printf("sought %llu\n", (unsigned long long)landed);
	} else {
		print("sought error ", api_IoError_to_string(landed_err, NULL), "\n");
		api_IoError_free(landed_err);
	}
}

/* A future whose error is an object: pending, then the handle its poll wrote, whose kind
 * reads where it was caught and which Rust then takes back by value. */
static bool io_future(void) {
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	uint32_t out = 0;
	api_IoError *err = NULL;
	api_found_later_future *found = api_found_later(4);
	bool ok = api_found_later_poll(found, waker, &out, &err) == STD_POLL_PENDING;
	while (ok && api_found_later_poll(found, waker, &out, &err) == STD_POLL_PENDING) {
	}
	ok = ok && out == 8 && err == NULL;
	api_found_later_future_free(found);
	found = api_found_later(0);
	ok = ok && api_found_later_poll(found, waker, &out, &err) == STD_POLL_PENDING;
	std_poll poll;
	while ((poll = api_found_later_poll(found, waker, &out, &err)) == STD_POLL_PENDING) {
	}
	api_found_later_future_free(found);
	if (poll != STD_POLL_ERROR || err == NULL) {
		return false;
	}
	std_status status = 0;
	api_IoErrorKind kind = api_IoError_kind(err, &status);
	ok = ok && status == 0 && printed(api_IoErrorKind_debug(&kind), "NotFound");
	ok = ok && printed(api_failure_kind(err, &status), "NotFound") && status == 0;
	api_IoError_kind(err, &status);
	ok = ok && status == STD_STATUS_MOVED;
	api_IoError_free(err);
	return ok;
}

/* A countdown's next count, polled until ready: false once it ends. */
static bool countdown_next(api_Countdown *countdown, uint32_t *count) {
	api_Countdown_next_future *next = api_Countdown_next(countdown, NULL);
	api_option_u32 out;
	while (api_Countdown_next_poll(next, (std_waker){0}, &out) == STD_POLL_PENDING) {
	}
	api_Countdown_next_future_free(next);
	*count = out.value;
	return out.some;
}

/* Streams, each next polled in turn, as C has no iteration of its own. */
static void streams(void) {
	uint32_t count;
	api_Countdown *countdown = api_Countdown_new(3);
	printf("countdown");
	while (countdown_next(countdown, &count)) {
		printf(" %u", (unsigned)count);
	}
	printf("\n");
	api_Countdown_free(countdown);
	countdown = api_Countdown_new(5);
	while (countdown_next(countdown, &count) && count != 4) {
	}
	countdown_next(countdown, &count);
	printf("countdown after break %u\n", (unsigned)count);
	api_Countdown_free(countdown);
	api_Channel *channel = api_Channel_new();
	api_Feed *feed = api_Channel_feed(channel, NULL);
	const char *firsts[2] = {"a", "c"};
	for (int i = 0; i < 2; i++) {
		api_Channel_send(channel, str(firsts[i]), NULL);
		for (;;) {
			api_Feed_next_future *next = api_Feed_next(feed, NULL);
			std_buf payload;
			api_Error err;
			std_poll poll;
			while ((poll = api_Feed_next_poll(next, (std_waker){0}, &payload, &err)) == STD_POLL_PENDING) {
			}
			api_Feed_next_future_free(next);
			if (poll == STD_POLL_ERROR) {
				print("feed error ", api_Error_to_string(&err), "\n");
				api_Error_free(&err);
				break;
			}
			if (payload.ptr == NULL) {
				printf("feed end\n");
				break;
			}
			char first = payload.len == 1 ? (char)payload.ptr[0] : 0;
			print("feed ", payload, "\n");
			api_Channel_send(channel, str(first == 'a' ? "b" : first == 'b' ? "!" : ""), NULL);
		}
	}
	api_Feed_free(feed);
	api_Channel_free(channel);
}

/* Futures of a value that is not Send, polled on this thread until each is ready. */
static void local_later(const api_Local *local) {
	std_status status = 0;
	const api_Local *froms[2] = {local, NULL};
	const char *labels[2] = {"local later", "local later fresh"};
	for (int i = 0; i < 2; i++) {
		api_local_or_new_later_future *later = api_local_or_new_later(froms[i], &status);
		api_Local *made = NULL;
		while (status == 0 && api_local_or_new_later_poll(later, (std_waker){0}, &made, &status) == STD_POLL_PENDING) {
		}
		printf("%s %u\n", labels[i], made ? api_Local_bump(made, &status) : 0);
		api_Local_free(made);
		api_local_or_new_later_future_free(later);
	}
	if (status != 0) {
		tr_fail("a local's future failed");
	}
}

/* Bytes in hex, two digits each. */
static std_buf hex(std_buf bytes) {
	char text[256];
	size_t n = 0;
	for (size_t i = 0; i < bytes.len && n + 3 <= sizeof text; i++) {
		n += (size_t)snprintf(text + n, sizeof text - n, "%02x", bytes.ptr[i]);
	}
	return copied(text, n);
}

/* A path's bytes as `escape_ascii` prints them. */
static std_buf escaped(std_buf path) {
	tr_text t = {0};
	for (size_t i = 0; i < path.len; i++) {
		uint8_t b = path.ptr[i];
		switch (b) {
		case '\t':
			tr_str(&t, "\\t");
			break;
		case '\r':
			tr_str(&t, "\\r");
			break;
		case '\n':
			tr_str(&t, "\\n");
			break;
		case '\\':
		case '\'':
		case '"':
			tr_fmt(&t, "\\%c", b);
			break;
		default:
			if (b >= 0x20 && b < 0x7f) {
				tr_put(&t, (const char *)&b, 1);
			} else {
				tr_fmt(&t, "\\x%02x", b);
			}
		}
	}
	return tr_done(&t);
}

static std_buf path_hex(std_buf path) {
	return hex(path);
}

/* A duration as its seconds and nine digits of nanoseconds. */
static std_buf seconds(std_duration d) {
	char text[64];
	int n = snprintf(text, sizeof text, "%llu.%09u", (unsigned long long)d.secs, (unsigned)d.nanos);
	return copied(text, (size_t)n);
}

/* A duration in whole milliseconds. */
static uint64_t millis(std_duration d) {
	return d.secs * 1000 + d.nanos / 1000000;
}

/* A char's code point. */
static uint32_t code(uint32_t c) {
	return c;
}

/* The list reversed in place, a view of it: the script frees the list it passed. */
static api_vec_tls_Codec reversed(api_vec_tls_Codec list) {
	api_tls_Codec **items = (api_tls_Codec **)list.ptr;
	for (size_t i = 0; i < list.len / 2; i++) {
		api_tls_Codec *swap = items[i];
		items[i] = items[list.len - 1 - i];
		items[list.len - 1 - i] = swap;
	}
	return (api_vec_tls_Codec){.ptr = list.ptr, .len = list.len};
}

/* Each float's bits, a view of storage of its own. */
static api_vec_u64 f64_bits(api_vec_f64 floats) {
	static uint64_t bits[64];
	if (floats.len > sizeof bits / sizeof bits[0]) {
		tr_fail("f64_bits of too many floats");
	}
	for (size_t i = 0; i < floats.len; i++) {
		memcpy(&bits[i], &floats.ptr[i], sizeof bits[i]);
	}
	return (api_vec_u64){.ptr = bits, .len = floats.len};
}

static void put_hex(tr_text *t, const uint8_t *bytes, size_t len) {
	for (size_t i = 0; i < len; i++) {
		tr_fmt(t, "%02x", bytes[i]);
	}
}

/* A socket address as its IP's bytes in hex, its port, flow label, and scope, each
 * IPv6's alone, apart by colons. */
static std_buf socket_hex(std_socket_addr addr) {
	tr_text t = {0};
	if (!addr.v6) {
		put_hex(&t, addr.addr.v4.ip.octets, 4);
		tr_fmt(&t, ":%u", addr.addr.v4.port);
	} else {
		put_hex(&t, addr.addr.v6.ip.octets, 16);
		tr_fmt(&t, ":%u:%u:%u", addr.addr.v6.port, addr.addr.v6.flowinfo, addr.addr.v6.scope_id);
	}
	return tr_done(&t);
}

/* An address's bytes in hex, so the length shows its family. */
static std_buf ip_hex(std_ip_addr ip) {
	tr_text t = {0};
	if (ip.v6) {
		put_hex(&t, ip.ip.v6.octets, 16);
	} else {
		put_hex(&t, ip.ip.v4.octets, 4);
	}
	return tr_done(&t);
}

static unsigned long long bits32(float f) {
	uint32_t bits;
	memcpy(&bits, &f, sizeof bits);
	return bits;
}

static unsigned long long bits64(double f) {
	uint64_t bits;
	memcpy(&bits, &f, sizeof bits);
	return bits;
}

/* Print each of `numbers`' lists, its floats as their bits. */
#define PRINT_LIST(list, fmt, cast)                                           \
	do {                                                                  \
		printf("[");                                                  \
		for (size_t i_ = 0; i_ < (list).len; i_++) {                  \
			printf(i_ ? ", " fmt : fmt, cast((list).ptr[i_]));    \
		}                                                             \
		printf("]");                                                  \
	} while (0)

static void numbers(std_buf what_buf, api_Numbers n) {
	int w = (int)what_buf.len;
	const char *what = (const char *)what_buf.ptr;
	printf("%.*s u16 ", w, what);
	PRINT_LIST(n.u16s, "%u", (unsigned));
	printf("\n%.*s u32 ", w, what);
	PRINT_LIST(n.u32s, "%u", (unsigned));
	printf("\n%.*s u64 ", w, what);
	PRINT_LIST(n.u64s, "%llu", (unsigned long long));
	printf("\n%.*s i8 ", w, what);
	PRINT_LIST(n.i8s, "%d", (int));
	printf("\n%.*s i16 ", w, what);
	PRINT_LIST(n.i16s, "%d", (int));
	printf("\n%.*s i32 ", w, what);
	PRINT_LIST(n.i32s, "%d", (int));
	printf("\n%.*s i64 ", w, what);
	PRINT_LIST(n.i64s, "%lld", (long long));
	printf("\n%.*s f32 ", w, what);
	PRINT_LIST(n.f32s, "%llu", bits32);
	printf("\n%.*s f64 ", w, what);
	PRINT_LIST(n.f64s, "%llu", bits64);
	printf("\n");
	if (n.some.ptr) {
		printf("%.*s some Some(", w, what);
		PRINT_LIST(n.some, "%d", (int));
		printf(")\n");
	} else {
		printf("%.*s some None\n", w, what);
	}
}

/* A path no Rust string spells: on Unix, bytes that are not UTF-8; on Windows, a lone
 * surrogate, which is WTF-8's `ed a0 80`. */
static std_buf unspelled(void) {
#ifdef _WIN32
	return api_buf_copy(str("\xed\xa0\x80"));
#else
	return api_stray();
#endif
}


/* What the transcript's output does not show: each check of the ABI's contract beyond it. */
static void checks(void) {
	{
		const uint8_t data[] = {0x41, 0, 0x42};
		std_static_str text = {data, sizeof(data), NULL};
		std_static_bytes bytes = {data, sizeof(data), NULL};
		api_Name *a = api_Name_borrowed(text);
		api_Name *b = api_Name_borrowed(text);
		api_Der *x = api_Der_from_slice(bytes);
		api_Der *y = api_Der_from_slice(bytes);
		if (!api_Name_shares(a, b, NULL) || !api_Der_shares(x, y, NULL)) {
			tr_fail("static views are reusable");
		}
		api_Name_free(a);
		api_Name_free(b);
		api_Der_free(x);
		api_Der_free(y);
	}

	/* A null list of records holding a value that is not Send, with a stale length beside it, is
	 * no list where the call reads which thread to run on, as where it converts the list. */
	api_option_u32 held = api_badges_held((api_vec_Badged){.ptr = NULL, .len = 3}, NULL);
	if (held.some) {
		tr_fail("a null list with a length is no list");
	}

	/* Names that differ only by trailing underscores, which C keeps apart, each reaching its own
	 * Rust. */
	api_clash_Underscored underscored = {1, 2, 3, 4};
	api_clash_Change set = {.tag = API_CLASH_CHANGE_SET, .set = {5, 6}};
	if (api_clash_underscored(underscored, API_CLASH_OP_DELETE, set) != 2561234 || api_clash_erase_() != 2 || api_clash_erase() != 1) {
		tr_fail("names apart by trailing underscores");
	}

	/* Items whose Rust names end in `_`, so every C name joined to them keeps one `_`. */
	api_clash_Notch_ *notch = api_clash_Notch_new(3);
	api_clash_Notch_ *copy = api_clash_Notch_clone(notch, NULL);
	api_clash_Notch_ *zero = api_clash_Notch_default();
	if (api_clash_Notch_count(notch, NULL) != 3 || !api_clash_Notch_eq(copy, notch, NULL) || api_clash_Notch_hash(copy, NULL) != api_clash_Notch_hash(notch, NULL)
		|| api_clash_Notch_cmp(zero, notch, NULL) >= 0) {
		tr_fail("a class named with a trailing underscore");
	}
	if (!printed(api_clash_Notch_to_string(notch, NULL), "notch 3") || !printed(api_clash_Notch_debug(notch, NULL), "Notch_ { count: 3 }")) {
		tr_fail("a class named with a trailing underscore prints");
	}
	api_clash_Notch_free(zero);
	api_clash_Notch_free(copy);
	api_clash_Notch_free(notch);
	api_vec_clash_Notch_ notches = api_clash_notches(2);
	if (notches.len != 2) {
		tr_fail("a list of a class named with a trailing underscore");
	}
	api_vec_clash_Notch_free(notches);
	api_clash_Shift_ up = {.tag = API_CLASH_SHIFT_UP, .up = {2}};
	api_clash_Shift_ down = {.tag = API_CLASH_SHIFT_DOWN};
	if (api_clash_shifted(1, up) != 3 || api_clash_shifted(1, down) != 0 || !printed(api_clash_Shift_debug(&up), "Up(2)")) {
		tr_fail("an enum named with a trailing underscore");
	}
	api_clash_Shift_ tagged = {.tag = API_CLASH_SHIFT_TAG, .tag_ = {2}};
	if (api_clash_shifted(5, tagged) != 3 || !printed(api_clash_Shift_debug(&tagged), "Tag(2)")) {
		tr_fail("a variant named as the tag");
	}
	if (api_clash_counted(Count()) != 5) {
		tr_fail("a callback named with a trailing underscore");
	}

	/* A field named as errno.h's macro, escaped. */
	api_clash_Errno none = api_clash_Errno_NULL();
	if (none.errno_ != 0 || API_EOF != -1 || api_WEXITSTATUS(0x300) != 3) {
		tr_fail("names of system macros");
	}
	/* A field and a parameter named as `errno`, a macro of <errno.h>, which take a trailing `_`
	 * rather than expand. */
	api_macros_Streams streams = {1, 2, 3, 4};
	if (streams.errno_ != 4 || api_macros_streamed(streams, 5) != 15 || api_errno() != 7) {
		tr_fail("names of C library macros");
	}

	/* A name takes a copy: the caller's buffer is its own again. */
	api_Name *name = api_Name_owned(str("a"));
	char text[] = "c";
	api_Name_rename(name, str(text), NULL);
	text[0] = 'x';
	std_buf renamed = api_Name_as_str(name, NULL);
	if (renamed.len != 1 || renamed.ptr[0] != 'c') {
		tr_fail("a rename kept the caller's buffer");
	}
	api_buf_free(renamed);
	api_Name_free(name);

	/* A path's bytes as the OS holds them, which need not be UTF-8. A second owner of the
	 * buffer goes to Rust, which takes it, so stray stays ours. */
	std_buf stray = unspelled();
	std_buf in_stray = api_file(api_buf_clone(stray), str("f"));
#ifdef _WIN32
	static const char filed[] = "\xed\xa0\x80\\f";
#else
	static const char filed[] = "\xff/f";
#endif
	if (in_stray.len != sizeof filed - 1 || memcmp(in_stray.ptr, filed, sizeof filed - 1) != 0) {
		tr_fail("a cloned buffer passed to Rust was not its own");
	}
	api_buf_free(stray);
	api_buf_free(in_stray);

	api_Key *key = api_Key_new(str("a"));
	if (api_Key_hash(key, NULL) != api_Key_hash_of(key, NULL)) {
		tr_fail("api_Key_hash differs from Rust's own hash");
	}
	api_Key_free(key);

	/* A returned `Vec<&Token>` holds clones, which its free drops. */
	api_Token *twice = api_Token_new(9);
	uint32_t before = api_dropped();
	api_vec_Token tokens = api_Token_twice(twice, NULL);
	if (tokens.len != 2 || api_Token_id_get(tokens.ptr[1], NULL) != 9) {
		tr_fail("api_Token_twice");
	}
	api_vec_Token_free(tokens);
	if (api_dropped() != before + 2) {
		tr_fail("a returned vec's free did not drop its clones");
	}
	api_Token_free(twice);

	/* A kept closure, called on another thread after the call that took it returned. */
	bool spawned_freed = false;
	api_Spawned *spawned = api_Spawned_new(spawned_task, &spawned_freed, spawned_free);
	uint32_t joined = api_Spawned_join(spawned, NULL);
	api_Spawned_free(spawned);
	if (joined != 7 || !spawned_freed) {
		tr_fail("a spawned closure");
	}

	/* Dropped before it finishes, a drive frees the closure it kept. */
	std_waker waker = {.wake = wake, .drop = drop, .data = NULL};
	api_Moment start = api_Moment_new(0, 1000).value;
	driver idle = {.start = start};
	api_drive_future *drive = api_drive(start, drive_idle, &idle, drive_free);
	std_buf stopped;
	if (api_drive_poll(drive, waker, &stopped) != STD_POLL_PENDING || idle.freed) {
		tr_fail("an idle drive");
	}
	api_drive_future_free(drive);
	if (!idle.freed) {
		tr_fail("a dropped drive kept its closure");
	}

	if (!foreign_futures()) {
		tr_fail("foreign futures");
	}
	if (!io_future()) {
		tr_fail("a future's object error");
	}
	if (!forwarding()) {
		tr_fail("forwarding");
	}
	if (!started_futures()) {
		tr_fail("started futures");
	}
	if (!value_futures()) {
		tr_fail("value futures");
	}
}


/* Each breaks a contract, which must abort with a message naming the function. */
/* A counter a closure was lent, which it fails to move out, then reads as it was. */
static bool move_lent_status(void *data, api_Counter *counter) {
	std_status *status = data;
	/* The refused call returns a zeroed label, which holds nothing to free. */
	api_Label refused = api_Counter_into_label(counter, (api_option_Point){0}, status);
	(void)refused;
	return *status == STD_STATUS_LENT && api_Counter_get(counter, NULL) == 0;
}

/* Each check a call fails writes its status through a non-null one, and changes nothing. */
/* What a second thread does with the main thread's local and future: each use fails as
 * not Send, and each free queues the drop back to the main thread. */
typedef struct {
	api_Local *local;
	api_local_later_future *later;
	api_Local_poll_count_future *count;
	std_status bumped;
	std_status polled;
	std_status counted;
	std_poll poll;
} elsewhere;

static void *use_elsewhere(void *data) {
	elsewhere *e = data;
	api_Local_bump(e->local, &e->bumped);
	uint32_t out = 0;
	e->poll = api_local_later_poll(e->later, (std_waker){0}, &out, &e->polled);
	DISCARD(api_Local_poll_count_poll(e->count, (std_waker){0}, &out, &e->counted));
	api_Local_free(e->local);
	api_local_later_future_free(e->later);
	api_Local_poll_count_future_free(e->count);
	return NULL;
}

/* A local a second thread makes, which it keeps until told it was freed: then it exits,
 * which drops it there. */
typedef struct {
	api_Local *local;
	/* Whether it also makes a future borrowing the local, which then holds it last. */
	bool later_too;
	api_Local_later_future *later;
	atomic_bool made;
	atomic_bool freed;
} kept;

static void *keep_local(void *data) {
	kept *k = data;
	k->local = api_Local_new();
	if (k->later_too) {
		std_status status = 0;
		k->later = api_Local_later(k->local, &status);
	}
	atomic_store(&k->made, true);
	while (!atomic_load(&k->freed)) {
	}
	return NULL;
}

/* A local a second thread bumps, writing why it could not. */
typedef struct {
	api_Local *local;
	uint32_t count;
	std_status status;
} bumped;

static void *bump_local(void *data) {
	bumped *b = data;
	b->status = 0;
	b->count = api_Local_bump(b->local, &b->status);
	return NULL;
}

/* A future making a local, which a second thread polls until it finishes or fails. */
typedef struct {
	api_local_or_new_later_future *future;
	api_Local *out;
	std_poll poll;
	std_status status;
} polled_later;

static void *poll_later(void *data) {
	polled_later *p = data;
	p->status = 0;
	do {
		p->poll = api_local_or_new_later_poll(p->future, (std_waker){0}, &p->out, &p->status);
	} while (p->poll == STD_POLL_PENDING && p->status == 0);
	return NULL;
}

/* Two locals on two homes, each visit calling into the other's. */
typedef struct {
	api_Local *a;
	api_Local *b;
	std_status status;
} homes;

static uint32_t bump_a(void *data) {
	homes *h = data;
	return api_Local_bump(h->a, &h->status);
}

static uint32_t visit_b(void *data) {
	homes *h = data;
	return api_Local_visit(h->b, bump_a, h, &h->status);
}

static void *make_local(void *data) {
	*(api_Local **)data = api_Local_new();
	return NULL;
}

/* A value that is not Send stays on the thread that made it. */
static int not_send(void) {
	int failed = 0;
	std_status status = 0;
	api_Local *local = api_Local_new();
	api_Local *shared = api_Local_share(local, &status);
	api_Local_bump(local, &status);
	if (api_Local_bump(shared, &status) != 2 || status != 0 || !api_Local_eq(local, shared, &status) ||
		api_Local_hash(local, &status) != api_Local_hash(shared, &status) || status != 0) {
		fprintf(stderr, "a shared local counted apart\n");
		failed = 1;
	}
	api_local_later_future *later = api_local_later(3);
	uint32_t out = 0;
	if (api_local_later_poll(later, (std_waker){0}, &out, &status) != STD_POLL_PENDING || status != 0) {
		fprintf(stderr, "a local future finished at once\n");
		failed = 1;
	}
	uint32_t before = api_locals_dropped();
	elsewhere e = {.local = local, .later = later, .count = api_Local_poll_count(local, &status)};
	pthread_t thread;
	pthread_create(&thread, NULL, use_elsewhere, &e);
	pthread_join(thread, NULL);
	if (e.bumped != STD_STATUS_NOT_SEND || e.polled != STD_STATUS_NOT_SEND || e.counted != STD_STATUS_NOT_SEND ||
		e.poll != STD_POLL_PENDING ||
		strcmp(api_status_message(e.bumped), "a value that is not Send is used on another thread than the one that made it") != 0) {
		fprintf(stderr, "a local used elsewhere wrote %d and %d\n", e.bumped, e.polled);
		failed = 1;
	}
	/* Freed elsewhere, it drops here at this thread's next check. */
	if (api_locals_dropped() != before) {
		fprintf(stderr, "a local freed elsewhere dropped there\n");
		failed = 1;
	}
	if (api_Local_bump(shared, &status) != 3 || status != 0 || api_locals_dropped() != before + 1) {
		fprintf(stderr, "a local freed elsewhere never dropped on its thread\n");
		failed = 1;
	}
	api_Local_free(shared);

	/* Freed while its thread runs, it drops there as the thread exits. */
	kept k = {0};
	before = api_locals_dropped();
	pthread_create(&thread, NULL, keep_local, &k);
	while (!atomic_load(&k.made)) {
	}
	api_Local_free(k.local);
	atomic_store(&k.freed, true);
	pthread_join(thread, NULL);
	if (api_locals_dropped() != before + 1) {
		fprintf(stderr, "a local freed elsewhere never dropped as its thread exited\n");
		failed = 1;
	}

	/* A future freed elsewhere that borrows a local freed before it: dropped as the thread
	 * exits, the future lets go of the local, whose drop runs there too. */
	kept l = {.later_too = true};
	before = api_locals_dropped();
	pthread_create(&thread, NULL, keep_local, &l);
	while (!atomic_load(&l.made)) {
	}
	api_Local_free(l.local);
	api_Local_later_future_free(l.later);
	atomic_store(&l.freed, true);
	pthread_join(thread, NULL);
	if (api_locals_dropped() != before + 1) {
		fprintf(stderr, "a local a future freed elsewhere borrowed never dropped as its thread exited\n");
		failed = 1;
	}

	/* Made on a home, a thread Rust owns, it stays there, and each call runs there. */
	api_Local *homed = api_Local_new_homed();
	status = 0;
	if (api_Local_bump(homed, &status) != 1 || !api_Local_on_own_thread(homed, &status) || status != 0) {
		fprintf(stderr, "a homed local ran here, writing %d\n", status);
		failed = 1;
	}
	api_local_later_future *homed_later = NULL;
	std_poll poll = api_local_later_start_homed(4, &out, &homed_later);
	while (poll == STD_POLL_PENDING) {
		poll = api_local_later_poll(homed_later, (std_waker){0}, &out, &status);
	}
	if (out != 8 || status != 0) {
		fprintf(stderr, "a homed future returned %u, writing %d\n", out, status);
		failed = 1;
	}
	if (homed_later != NULL) {
		api_local_later_future_free(homed_later);
	}
	/* A maker whose optional handle is absent runs on a home, as one taking none does, so
	 * any thread may use what it makes; with the handle present, it runs where that stays. */
	uint32_t before_made = api_locals_dropped();
	bumped b = {.local = api_local_or_new_homed(NULL, &status)};
	pthread_create(&thread, NULL, bump_local, &b);
	pthread_join(thread, NULL);
	if (status != 0 || b.status != 0 || b.count != 1) {
		fprintf(stderr, "a local made with no handle stayed here, writing %d and %d\n", status, b.status);
		failed = 1;
	}
	api_Local *mine = api_Local_new();
	bumped m = {.local = api_local_or_new_homed(mine, &status)};
	pthread_create(&thread, NULL, bump_local, &m);
	pthread_join(thread, NULL);
	if (status != 0 || m.status != STD_STATUS_NOT_SEND || api_Local_bump(mine, &status) != 1 || status != 0) {
		fprintf(stderr, "a local made from one here left it, writing %d and %d\n", status, m.status);
		failed = 1;
	}
	api_Local_free(m.local);
	api_Local_free(mine);
	api_Local_free(b.local);
	while (api_locals_dropped() != before_made + 3) {
	}
	/* So does such a future, which a second thread then polls: on its home with the
	 * handle absent, and failing its check with it present, as it stays here. */
	before_made = api_locals_dropped();
	polled_later none = {0};
	if (api_local_or_new_later_start_homed(NULL, &none.out, &none.future, &status) != STD_POLL_PENDING ||
		status != 0) {
		fprintf(stderr, "a future made with no handle finished at once, writing %d\n", status);
		failed = 1;
	}
	pthread_create(&thread, NULL, poll_later, &none);
	pthread_join(thread, NULL);
	if (none.poll != STD_POLL_READY || none.status != 0 || api_Local_bump(none.out, &status) != 1 || status != 0) {
		fprintf(stderr, "a future made with no handle left its home, writing %d and %d\n", none.status, status);
		failed = 1;
	}
	api_Local *here = api_Local_new();
	polled_later some = {0};
	if (api_local_or_new_later_start_homed(here, &some.out, &some.future, &status) != STD_POLL_PENDING ||
		status != 0) {
		fprintf(stderr, "a future made from a local here finished at once, writing %d\n", status);
		failed = 1;
	}
	pthread_create(&thread, NULL, poll_later, &some);
	pthread_join(thread, NULL);
	if (some.status != STD_STATUS_NOT_SEND) {
		fprintf(stderr, "a future made from a local here was polled elsewhere, writing %d\n", some.status);
		failed = 1;
	}
	poll_later(&some);
	if (some.poll != STD_POLL_READY || some.status != 0 || api_Local_bump(some.out, &status) != 1 ||
		api_Local_bump(here, &status) != 2 || status != 0) {
		fprintf(stderr, "a future made from a local here did not share it, writing %d and %d\n", some.status, status);
		failed = 1;
	}
	api_local_or_new_later_future_free(none.future);
	api_local_or_new_later_future_free(some.future);
	api_Local_free(none.out);
	api_Local_free(some.out);
	api_Local_free(here);
	while (api_locals_dropped() != before_made + 3) {
	}
	/* A call on one home's value whose callback calls on another's, which calls back on
	 * the first's: the first home runs that while it waits on the second. */
	homes h = {.a = api_Local_new_homed(), .b = api_Local_new_homed()};
	if (api_Local_visit(h.a, visit_b, &h, &status) != 1 || status != 0 || h.status != 0) {
		fprintf(stderr, "two homes calling each other wrote %d and %d\n", status, h.status);
		failed = 1;
	}
	before_made = api_locals_dropped();
	api_Local_free(h.a);
	api_Local_free(h.b);
	while (api_locals_dropped() != before_made + 2) {
	}
	/* A home whose value was closed, then freed elsewhere, goes idle, so a later value made
	 * from none lives there: one of the next few, as the home sees it in its own time. */
	api_Local *closed = api_Local_new_homed();
	uint64_t closed_on = api_Local_thread_number(closed, &status);
	api_Local_drop(closed, &status);
	api_Local_free(closed);
	api_Local *made[100];
	size_t count = 0;
	bool reused = false;
	while (count < 100 && !reused) {
		made[count] = api_Local_new_homed();
		reused = api_Local_thread_number(made[count], &status) == closed_on;
		count++;
		struct timespec start, now;
		timespec_get(&start, TIME_UTC);
		do {
			timespec_get(&now, TIME_UTC);
		} while (!reused && (now.tv_sec - start.tv_sec) * 1000000000L + (now.tv_nsec - start.tv_nsec) < 20000000L);
	}
	if (!reused || status != 0) {
		fprintf(stderr, "a home whose value was closed never went idle, writing %d\n", status);
		failed = 1;
	}
	before_made = api_locals_dropped();
	for (size_t i = 0; i < count; i++) {
		api_Local_free(made[i]);
	}
	while (api_locals_dropped() != before_made + count) {
	}
	/* A poll through a waiter that is not Send keeps it, so its future is not Send either. */
	api_LocalWaiter_poll_ready_future *waited = NULL;
	uint32_t ready = 0;
	if (api_LocalWaiter_poll_ready_start(2, &ready, &waited) != STD_POLL_READY || ready != 2) {
		fprintf(stderr, "a waiter's own poll returned %u\n", ready);
		failed = 1;
	}
	api_poll_tripled_future *tripled = NULL;
	if (api_poll_tripled_start(3, &ready, &tripled) != STD_POLL_READY || ready != 9) {
		fprintf(stderr, "a poll through a waiter returned %u\n", ready);
		failed = 1;
	}
	/* Freed here, it drops on its home, which waits for work. */
	uint32_t before_homed = api_locals_dropped();
	api_Local_free(homed);
	while (api_locals_dropped() != before_homed + 1) {
	}
	return failed;
}

/* A local freed once its thread exited leaks, saying so, since nothing may drop it. */
static int orphan(void) {
	uint32_t before = api_locals_dropped();
	api_Local *local = NULL;
	pthread_t thread;
	pthread_create(&thread, NULL, make_local, &local);
	pthread_join(thread, NULL);
	api_Local_free(local);
	return api_locals_dropped() != before;
}

static int statuses(void) {
	int failed = 0;
	std_status status = 0;
	api_Channel *channel = api_Channel_new();
	api_Channel_send(channel, str("x"), NULL);
	api_Channel_recv_future *recv = api_Channel_recv(channel, NULL);
	api_Channel_clear(channel, &status);
	if (status != STD_STATUS_BORROWED || strcmp(api_status_message(status), "a handle is already borrowed") != 0) {
		fprintf(stderr, "a clear during a recv wrote %d\n", status);
		failed = 1;
	}
	/* The recv still has what was sent, and once it ends the clear passes. */
	std_waker waker = {0};
	std_buf payload;
	if (api_Channel_recv_poll(recv, waker, &payload) != STD_POLL_READY || payload.len != 1) {
		fprintf(stderr, "a failed clear changed the channel\n");
		failed = 1;
	}
	api_buf_free(payload);
	api_Channel_recv_future_free(recv);
	status = 0;
	api_Channel_clear(channel, &status);
	if (status != 0) {
		fprintf(stderr, "a clear after the recv wrote %d\n", status);
		failed = 1;
	}
	api_Channel_free(channel);

	/* A drop under a running call is refused; once it ends the drop takes the value, which
	 * a later call then finds moved, and free frees only the handle. */
	channel = api_Channel_new();
	api_Channel_send(channel, str("y"), NULL);
	recv = api_Channel_recv(channel, NULL);
	status = 0;
	api_Channel_drop(channel, &status);
	if (status != STD_STATUS_BORROWED) {
		fprintf(stderr, "a drop during a recv wrote %d\n", status);
		failed = 1;
	}
	if (api_Channel_recv_poll(recv, waker, &payload) != STD_POLL_READY || payload.len != 1) {
		fprintf(stderr, "a refused drop changed the channel\n");
		failed = 1;
	}
	api_buf_free(payload);
	api_Channel_recv_future_free(recv);
	status = 0;
	api_Channel_drop(channel, &status);
	api_Channel_drop(channel, &status);
	if (status != 0) {
		fprintf(stderr, "a drop after the recv wrote %d\n", status);
		failed = 1;
	}
	api_Channel_clear(channel, &status);
	if (status != STD_STATUS_MOVED) {
		fprintf(stderr, "a clear after a drop wrote %d\n", status);
		failed = 1;
	}
	api_Channel_free(channel);

	/* A draft holds its ledger's exclusive borrow until it drops: any other use of the
	 * ledger fails meanwhile, as Rust's borrow checker refuses it, and a commit, a close,
	 * or a free of the draft gives it back. */
	{
		api_Ledger *ledger = api_Ledger_new();
		api_Draft *draft;
		api_Error err;
		DISCARD(api_Ledger_edit(ledger, &draft, &err, NULL));
		status = 0;
		api_Ledger_published(ledger, &status);
		if (status != STD_STATUS_EXCLUSIVE) {
			fprintf(stderr, "a read of a lent ledger wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		api_Draft *second;
		if (api_Ledger_edit(ledger, &second, &err, &status) || status != STD_STATUS_BORROWED) {
			fprintf(stderr, "a second draft of a lent ledger wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		api_Ledger_drop(ledger, &status);
		if (status != STD_STATUS_BORROWED) {
			fprintf(stderr, "a drop of a lent ledger wrote %d\n", status);
			failed = 1;
		}
		/* A draft that must outlive the program, which a lent one never does. */
		status = 0;
		if (api_lasting(draft, &status) || status != STD_STATUS_LENT) {
			fprintf(stderr, "a lent draft passed as lasting wrote %d\n", status);
			failed = 1;
		}
		api_Draft_write(draft, str("x"), NULL);
		status = 0;
		if (api_Draft_commit(draft, &status) != 1 || status != 0) {
			fprintf(stderr, "a commit wrote %d\n", status);
			failed = 1;
		}
		/* The commit moved the draft out and gave the borrow back. */
		status = 0;
		api_Draft_lines(draft, &status);
		if (status != STD_STATUS_MOVED) {
			fprintf(stderr, "a committed draft wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		if (api_Ledger_published(ledger, &status) != 1 || status != 0) {
			fprintf(stderr, "a ledger after a commit wrote %d\n", status);
			failed = 1;
		}
		api_Draft_free(draft);
		/* A close gives it back too, publishing what the draft marked. */
		DISCARD(api_Ledger_edit(ledger, &draft, &err, NULL));
		api_Draft_write(draft, str("y"), NULL);
		status = 0;
		api_Draft_drop(draft, &status);
		if (status != 0 || api_Ledger_published(ledger, &status) != 2 || status != 0) {
			fprintf(stderr, "a ledger after a close wrote %d\n", status);
			failed = 1;
		}
		api_Draft_free(draft);
		/* The ledger freed while lent drops once the draft does, which still works. */
		DISCARD(api_Ledger_edit(ledger, &draft, &err, NULL));
		api_Ledger_free(ledger);
		api_Draft_write(draft, str("z"), NULL);
		status = 0;
		if (api_Draft_commit(draft, &status) != 3 || status != 0) {
			fprintf(stderr, "a draft of a freed ledger wrote %d\n", status);
			failed = 1;
		}
		api_Draft_free(draft);
		/* Clones of a receipt share its borrow, which the last one to drop gives back. */
		ledger = api_Ledger_new();
		api_Receipt *receipt = api_Ledger_receipt(ledger, NULL);
		api_Receipt *copy = api_Receipt_clone(receipt, NULL);
		api_Receipt_free(receipt);
		status = 0;
		api_Ledger_seal(ledger, &status);
		if (status != STD_STATUS_BORROWED || api_Receipt_count(copy, NULL) != 0) {
			fprintf(stderr, "a ledger a cloned receipt borrows wrote %d\n", status);
			failed = 1;
		}
		api_Receipt_free(copy);
		status = 0;
		api_Ledger_seal(ledger, &status);
		if (status != 0) {
			fprintf(stderr, "a ledger after its receipts wrote %d\n", status);
			failed = 1;
		}
		/* A receipt whose bound lets it live as long as the program, and a field of a
		 * slip's clone, which would carry the ledger's borrow out, each fail as lent. */
		receipt = api_Ledger_receipt(ledger, NULL);
		status = 0;
		api_stored(receipt, &status);
		if (status != STD_STATUS_LENT || api_Receipt_count(receipt, NULL) != 0) {
			fprintf(stderr, "a lent receipt stored wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		api_erased(receipt, &status);
		if (status != STD_STATUS_LENT) {
			fprintf(stderr, "a lent receipt erased wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		api_summed_up_Receipt(receipt, &status);
		if (status != STD_STATUS_LENT) {
			fprintf(stderr, "a lent receipt summed up wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		if (api_tallied(receipt, &status) != 0 || status != 0) {
			fprintf(stderr, "a lent receipt tallied wrote %d\n", status);
			failed = 1;
		}
		status = 0;
		api_Ledger_seal(ledger, &status);
		if (status != 0) {
			fprintf(stderr, "a ledger after its receipt moved into a call wrote %d\n", status);
			failed = 1;
		}
		api_Receipt_free(receipt);
		/* A lend bounded on its own borrow by a trait every lifetime meets borrows the
		 * ledger as any lend does. */
		receipt = api_Ledger_noted(ledger, NULL);
		status = 0;
		api_Ledger_seal(ledger, &status);
		if (status != STD_STATUS_BORROWED || api_Receipt_count(receipt, NULL) != 0) {
			fprintf(stderr, "a ledger a noted receipt borrows wrote %d\n", status);
			failed = 1;
		}
		api_Receipt_free(receipt);
		api_Slip *slip = api_Ledger_slip(ledger, NULL);
		api_Slip *twin = api_Slip_clone(slip, NULL);
		api_Slip_free(slip);
		status = 0;
		DISCARD(api_Slip_receipt_get(twin, &status));
		if (status != STD_STATUS_LENT || api_Slip_count(twin, NULL) != 0) {
			fprintf(stderr, "a lent slip's receipt wrote %d\n", status);
			failed = 1;
		}
		/* A field that borrows only what outlives the ledger reads as ever. */
		status = 0;
		api_Receipt *global = api_Slip_global_get(twin, &status);
		if (status != 0 || api_Receipt_count(global, NULL) != 7) {
			fprintf(stderr, "a lent slip's global receipt wrote %d\n", status);
			failed = 1;
		}
		api_Receipt_free(global);
		api_Slip_free(twin);
		status = 0;
		api_Ledger_seal(ledger, &status);
		if (status != 0) {
			fprintf(stderr, "a ledger after its slips wrote %d\n", status);
			failed = 1;
		}
		api_Ledger_free(ledger);
		/* Only `Pad<u8>`'s own `describe` hides its sheet's. */
		api_Pad_u8 *small = api_Pad_u8_small();
		api_Pad_u16 *wide = api_Pad_u16_wide();
		std_buf padded = api_Pad_u8_describe(small, NULL);
		std_buf sheeted = api_Pad_u16_describe(wide, NULL);
		if (padded.len != 5 || memcmp(padded.ptr, "pad 1", 5) != 0 || sheeted.len != 6 ||
		    memcmp(sheeted.ptr, "sheet ", 6) != 0 || api_Pad_u16_tag(wide, NULL) != 2) {
			fprintf(stderr, "pads describe as %.*s and %.*s\n", (int)padded.len, (const char *)padded.ptr,
			        (int)sheeted.len, (const char *)sheeted.ptr);
			failed = 1;
		}
		api_buf_free(padded);
		api_buf_free(sheeted);
		/* `Pad<u16>`'s own `title`, whose path the config shares with its sheet's field. */
		if (api_Pad_u16_title(wide, NULL) != 2) {
			fprintf(stderr, "a pad's title is %u\n", api_Pad_u16_title(wide, NULL));
			failed = 1;
		}
		/* A sheet behind a layer that does not export, whose `lines` it reaches. */
		api_Layered *layered = api_Layered_new();
		if (api_Layered_lines(layered, NULL) != 0) {
			fprintf(stderr, "a layered sheet has lines\n");
			failed = 1;
		}
		api_Layered_free(layered);
		/* A record's fields, reached through `Deref` and written through `DerefMut`. */
		api_Marker *marker = api_Marker_new(str("m"), 3, 5);
		api_Marker_y_set(marker, 7, NULL);
		if (api_Marker_x_get(marker, NULL) != 3 || api_Marker_y_get(marker, NULL) != 7) {
			fprintf(stderr, "a marker's point is %d, %d\n", api_Marker_x_get(marker, NULL), api_Marker_y_get(marker, NULL));
			failed = 1;
		}
		api_Marker_free(marker);
		api_Pad_u8_free(small);
		api_Pad_u16_free(wide);
	}

	/* A leaf call's failed check is recoverable, as any call's is: it writes its status. */
	{
		api_Plain *plain = api_Plain_new(3, true);
		status = 0;
		if (api_Plain_count(plain, &status) != 3 || status != 0) {
			fprintf(stderr, "a leaf count wrote %d\n", status);
			failed = 1;
		}
		api_Plain_drop(plain, &status);
		if (api_Plain_count(plain, &status) != 0 || status != STD_STATUS_MOVED ||
			(status = 0, api_Plain_n_get(plain, &status) != 0) || status != STD_STATUS_MOVED) {
			fprintf(stderr, "a leaf call on a dropped value wrote %d\n", status);
			failed = 1;
		}
		api_Plain_free(plain);
	}

	status = 0;
	api_Meters *meters = api_Meters_new();
	api_Meter *first = api_Meters_first(meters, NULL);
	api_Meters_clear(meters, NULL);
	if (api_Meter_count(first, &status) != 0 || status != STD_STATUS_OUTLIVED) {
		fprintf(stderr, "a meter that outlived its meters wrote %d\n", status);
		failed = 1;
	}
	api_Meter_free(first);
	api_Meters_free(meters);

	/* A packed object's fields are read and written where they lie unaligned: a `String` is
	 * cloned from its field and the folio still drops the original, and its latch, which
	 * no packing misaligns, is lent in place. */
	status = 0;
	api_Folio *folio = api_Folio_new(5, str("title"));
	std_buf title = api_Folio_title_get(folio, &status);
	if (status != 0 || title.len != 5 || memcmp(title.ptr, "title", 5) != 0) {
		fprintf(stderr, "a packed folio's title is %.*s\n", (int)title.len, (const char *)title.ptr);
		failed = 1;
	}
	api_buf_free(title);
	api_Folio_title_set(folio, str("renamed"), &status);
	api_Folio_note_set(folio, str("a note"), &status);
	api_Folio_page_set(folio, 9, &status);
	title = api_Folio_title_get(folio, &status);
	std_buf note = api_Folio_note_get(folio, &status);
	if (status != 0 || api_Folio_page_get(folio, &status) != 9 || api_Folio_seed(folio, &status) != 3 ||
	    title.len != 7 || memcmp(title.ptr, "renamed", 7) != 0 || note.len != 6 ||
	    memcmp(note.ptr, "a note", 6) != 0) {
		fprintf(stderr, "a packed folio's fields read %.*s %.*s, status %d\n", (int)title.len,
		        (const char *)title.ptr, (int)note.len, (const char *)note.ptr, status);
		failed = 1;
	}
	api_buf_free(title);
	api_buf_free(note);
	api_Hasp *hasp = api_Folio_hasp_get(folio, &status);
	api_Hasp *again = api_Folio_hasp_get(folio, &status);
	bool first_set = api_Hasp_set(hasp, &status);
	if (first_set || !api_Hasp_set(again, &status) || status != 0) {
		fprintf(stderr, "a packed folio's hasp is not the one it holds, status %d\n", status);
		failed = 1;
	}
	api_Hasp_free(hasp);
	api_Hasp_free(again);
	api_Hasp *dock = api_Folio_dock_get(folio, &status);
	api_Hasp *docked = api_Folio_dock_get(folio, &status);
	bool dock_first = api_Hasp_set(dock, &status);
	if (dock_first || !api_Hasp_set(docked, &status) || status != 0) {
		fprintf(stderr, "a packed folio's dock is not the one it points to, status %d\n", status);
		failed = 1;
	}
	api_Hasp_free(dock);
	api_Hasp_free(docked);
	api_Folio_free(folio);

	/* A counter moved in beside a dropped mark, alone or held in a record or an enum, is
	 * refused before the move, so the counter is still there; once every mark is live,
	 * the call moves it. */
	api_Counter *admitted = api_Counter_new(str("a"), 5);
	api_Mark *mark = api_Mark_of(3);
	api_Mark *dropped = api_Mark_of(4);
	api_Mark_drop(dropped, NULL);
	api_Choice picked = {.tag = API_CHOICE_PICKED, .picked = {._0 = mark}};
	api_Choice empty = {.tag = API_CHOICE_EMPTY};
	api_tuple_Counter_Mark_Seat_Choice entries[] = {
		{admitted, dropped, {mark, 1}, empty},
		{admitted, mark, {dropped, 1}, empty},
		{admitted, mark, {mark, 1}, {.tag = API_CHOICE_PICKED, .picked = {._0 = dropped}}},
	};
	for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); i++) {
		status = 0;
		api_admit(entries[i], &status);
		uint64_t still = api_Counter_get(admitted, NULL);
		if (status != STD_STATUS_MOVED || still != 5) {
			fprintf(stderr, "admitting beside a dropped mark %zu wrote %d, leaving %llu\n", i, status, (unsigned long long)still);
			failed = 1;
		}
	}
	status = 0;
	uint64_t sum = api_admit((api_tuple_Counter_Mark_Seat_Choice){admitted, mark, {mark, 1}, picked}, &status);
	if (status != 0 || sum != 14) {
		fprintf(stderr, "admitting wrote %d, summing %llu\n", status, (unsigned long long)sum);
		failed = 1;
	}
	api_Counter_get(admitted, &status);
	if (status != STD_STATUS_MOVED) {
		fprintf(stderr, "a counter admitted wrote %d\n", status);
		failed = 1;
	}
	/* A record's method lifts the handle its receiver holds, failing as a call does. */
	status = 0;
	api_Seat seat = {dropped, 2};
	api_Seat_count(&seat, &status);
	if (status != STD_STATUS_MOVED) {
		fprintf(stderr, "a seat's count with a dropped mark wrote %d\n", status);
		failed = 1;
	}
	/* A value's `&mut self` method refused over a dropped mark leaves the value as it was. */
	status = 0;
	api_Score refused = api_Score_of(2);
	api_Score_note(&refused, dropped, &status);
	if (status != STD_STATUS_MOVED || api_Score_count(&refused) != 2) {
		fprintf(stderr, "a score noting a dropped mark wrote %d, leaving %llu\n", status, (unsigned long long)api_Score_count(&refused));
		failed = 1;
	}
	status = 0;
	if (api_choose(empty, &status) != 0 || api_choose(picked, &status) != 3 || status != 0) {
		fprintf(stderr, "choosing wrote %d\n", status);
		failed = 1;
	}
	api_Counter_free(admitted);
	api_Mark_free(mark);
	api_Mark_free(dropped);

	/* A refused call frees each buffer it was given: beside the failing handle, in a record
	 * lent, and beside a move, which it leaves undone. Each case gives three. */
	api_Mark *live = api_Mark_of(2);
	uint32_t before_parcel = api_dropped();
	if (api_call_parcel(parcel_out, live) != 5 || api_dropped() != before_parcel + 2 || api_Mark_count(live, NULL) != 2) {
		fprintf(stderr, "a closure must copy the mark and drop each payload once\n");
		failed = 1;
	}
	api_Mark *gone = api_Mark_of(2);
	api_Mark_drop(gone, NULL);
	api_Counter *weight = api_Counter_new(str("w"), 1);
	api_Counter *dropped_weight = api_Counter_new(str("d"), 1);
	api_Counter_drop(dropped_weight, NULL);
	struct {
		api_Mark *marked, *lent;
		api_Counter *moved;
	} hefts[] = {{gone, live, weight}, {live, gone, weight}, {live, live, dropped_weight}};
	for (size_t i = 0; i < sizeof(hefts) / sizeof(hefts[0]); i++) {
		uint32_t before = api_dropped();
		status = 0;
		api_heft((api_tuple_Mark_bytes){hefts[i].marked, api_token_bytes(1, 2)},
			(api_Parcel){.mark = hefts[i].lent, .payload = api_token_bytes(2, 3)},
			(api_tuple_Counter_bytes){hefts[i].moved, api_token_bytes(3, 4)}, &status);
		if (status != STD_STATUS_MOVED || api_dropped() != before + 3 || api_Counter_get(weight, NULL) != 1) {
			fprintf(stderr, "a refused heft %zu wrote %d, freeing %u buffers\n", i, status, api_dropped() - before);
			failed = 1;
		}
	}
	uint32_t before_heft = api_dropped();
	status = 0;
	uint64_t heft = api_heft((api_tuple_Mark_bytes){live, api_token_bytes(1, 2)},
		(api_Parcel){.mark = live, .payload = api_token_bytes(2, 3)},
		(api_tuple_Counter_bytes){weight, api_token_bytes(3, 4)}, &status);
	if (status != 0 || heft != 14 || api_dropped() != before_heft + 3) {
		fprintf(stderr, "a heft wrote %d, weighing %llu\n", status, (unsigned long long)heft);
		failed = 1;
	}
	api_Counter_free(dropped_weight);
	api_Counter_free(weight);
	api_Mark_free(gone);
	api_Mark_free(live);

	status = 0;
	api_Counter *kept = api_Counter_new(str("c"), 0);
	api_Registry *registry = api_Registry_new(kept, NULL);
	api_Counter_free(kept);
	if (!api_Registry_edit(registry, move_lent_status, &status, NULL)) {
		fprintf(stderr, "a lent counter moved out wrote %d\n", status);
		failed = 1;
	}
	api_Registry_free(registry);
	return failed;
}

typedef struct {
	api_Meter_sum_later_future *future;
	uint64_t sum;
	std_poll poll;
} polled_meter;

static void *poll_meter(void *data) {
	polled_meter *meter = data;
	meter->poll = api_Meter_sum_later_poll(meter->future, (std_waker){0}, &meter->sum);
	return NULL;
}

static void *cancel_meter(void *data) {
	api_Meter_sum_later_future_free(data);
	return NULL;
}

/* Run `f(data)` on another thread. */
static int elsewhere_run(void *(*f)(void *), void *data) {
	pthread_t worker;
	return pthread_create(&worker, NULL, f, data) != 0 || pthread_join(worker, NULL) != 0;
}

/* Whether a drop of the tallies is refused as borrowed, as while a future pins them. */
static int tallies_stay(api_Tallies *root) {
	std_status status = 0;
	api_Tallies_drop(root, &status);
	return status == STD_STATUS_BORROWED;
}

/* Whether the tallies lend their first tally. */
static int tallies_lend(const api_Tallies *root) {
	std_status status = 0;
	api_Tally *tally = api_Tallies_first(root, &status);
	if (tally) {
		api_Tally_free(tally);
	}
	return tally && status == 0;
}

/* Meters lent through tallies, which are not Sync: futures on them, polled and dropped on
 * any thread, pin the tallies, beside which calls on the meters and shared calls on the
 * tallies run, as `&tallies` beside a `&Meter` sent away does. */
static int lent_future(void) {
	int failed = 0;
	std_status status = 0;
	api_Tallies *root = api_Tallies_new();
	api_Meters *middle = api_Tallies_meters(root, &status);
	api_Meter *first = middle ? api_Meters_first(middle, &status) : NULL;
	api_Meter *last = middle ? api_Meters_last_get(middle, &status) : NULL;
	if (!first || !last || status != 0 || api_Meter_add(first, 7, &status) != 7 ||
		api_Meter_add(last, 2, &status) != 2 || status != 0) {
		fprintf(stderr, "meters lent through tallies wrote %d\n", status);
		failed = 1;
	}
	for (int cancel = 0; cancel < 2 && !failed; cancel++) {
		/* Two meters of one lender in one future, and a second future on one of them. */
		polled_meter both = {.future = api_Meter_sum_later(first, last, &status)};
		polled_meter one = {.future = both.future ? api_Meter_sum_later(last, last, &status) : NULL};
		if (!one.future || status != 0) {
			fprintf(stderr, "a future on lent meters wrote %d\n", status);
			if (both.future) {
				api_Meter_sum_later_future_free(both.future);
			}
			failed = 1;
			break;
		}
		/* Each finishes on its third poll. */
		poll_meter(&one);
		poll_meter(&one);
		if (elsewhere_run(poll_meter, &both) || both.poll != STD_POLL_PENDING || one.poll != STD_POLL_PENDING) {
			fprintf(stderr, "futures on lent meters finished at once\n");
			failed = 1;
		}
		if (api_Meter_count(first, &status) != 7 || status != 0 || !tallies_lend(root)) {
			fprintf(stderr, "a pinned lender's meter wrote %d, or its tallies refused\n", status);
			failed = 1;
		}
		if (elsewhere_run(poll_meter, &one) || one.poll != STD_POLL_READY || one.sum != 4) {
			fprintf(stderr, "a future on a lent meter polled elsewhere got %llu\n", (unsigned long long)one.sum);
			failed = 1;
		}
		api_Meter_sum_later_future_free(one.future);
		if (!tallies_lend(root) || !tallies_stay(root)) {
			fprintf(stderr, "tallies refused a shared call, or dropped, while a future pins them\n");
			failed = 1;
		}
		if (cancel) {
			failed |= elsewhere_run(cancel_meter, both.future);
		} else {
			poll_meter(&both);
			if (both.poll != STD_POLL_PENDING || elsewhere_run(poll_meter, &both) || both.poll != STD_POLL_READY ||
				both.sum != 9) {
				fprintf(stderr, "a future on two lent meters got %llu\n", (unsigned long long)both.sum);
				failed = 1;
			}
			api_Meter_sum_later_future_free(both.future);
		}
		if (!tallies_lend(root)) {
			fprintf(stderr, "tallies refused once their futures ended\n");
			failed = 1;
		}
	}
	if (first) {
		api_Meter_free(first);
	}
	if (last) {
		api_Meter_free(last);
	}
	if (middle) {
		api_Meters_free(middle);
	}
	api_Tallies_free(root);
	return failed;
}

static int broken(const char *which) {
#ifdef __linux__
	/* Non-dumpable, the expected abort writes no core and never starts the host's crash
	 * handler. */
	if (prctl(PR_SET_DUMPABLE, 0, 0, 0, 0) != 0) {
		perror("prctl");
		return 1;
	}
#endif
	if (strcmp(which, "statuses") == 0) {
		return statuses();
	}
	if (strcmp(which, "threads") == 0) {
		return lent_future() | not_send();
	}
	if (strcmp(which, "orphan") == 0) {
		return orphan();
	}
	if (strcmp(which, "outputs") == 0) {
		return outputs();
	}
	if (strcmp(which, "refs") == 0) {
		return refs();
	}
	if (strcmp(which, "moved") == 0) {
		api_Counter *c = api_Counter_new(str("c"), 0);
		api_Label label = api_Counter_into_label(c, (api_option_Point){0}, NULL);
		api_Label_free(&label);
		api_Counter_get(c, NULL);
	} else if (strcmp(which, "borrowed") == 0) {
		api_Channel *channel = api_Channel_new();
		api_Channel_recv_future *recv = api_Channel_recv(channel, NULL);
		(void)recv;
		api_Channel_clear(channel, NULL);
	} else if (strcmp(which, "utf8") == 0) {
		std_buf bad = {.ptr = (const uint8_t *)"\xff", .len = 1};
		api_buf_free(api_greet(bad, API_SHAPE_CIRCLE));
	} else if (strcmp(which, "str utf8") == 0) {
		std_buf bad = api_buf_copy((std_buf){.ptr = (const uint8_t *)"\xff", .len = 1});
		std_str_ref refused = api_str_as_ref(bad);
		(void)refused;
	} else if (strcmp(which, "str split") == 0) {
		/* Each byte UTF-8 owns, but a range ending inside a char's encoding is no str. */
		std_buf e = api_buf_copy(str("\xc3\xa9"));
		std_str_ref refused = api_str_as_ref((std_buf){.ptr = e.ptr, .len = 1, .owner = e.owner});
		(void)refused;
	} else if (strcmp(which, "finished") == 0) {
		api_Channel *channel = api_Channel_new();
		api_Channel_send(channel, str("x"), NULL);
		api_Channel_recv_future *recv = api_Channel_recv(channel, NULL);
		std_waker waker = {0};
		std_buf payload;
		DISCARD(api_Channel_recv_poll(recv, waker, &payload));
		api_buf_free(payload);
		DISCARD(api_Channel_recv_poll(recv, waker, &payload));
	} else if (strcmp(which, "enum") == 0) {
		api_buf_free(api_greet(str("x"), (api_Shape)2));
	} else if (strcmp(which, "lent") == 0 || strcmp(which, "lent moved") == 0) {
		api_Registry *registry = api_Registry_new(api_Counter_new(str("c"), 0), NULL);
		api_Registry_edit(registry, strcmp(which, "lent") == 0 ? free_lent : move_lent, NULL, NULL);
	} else if (strcmp(which, "outlived") == 0) {
		api_Meters *meters = api_Meters_new();
		api_Meter *first = api_Meters_first(meters, NULL);
		api_Meters_clear(meters, NULL);
		api_Meter_count(first, NULL);
	} else if (strcmp(which, "lent shared") == 0) {
		api_Meters *meters = api_Meters_new();
		api_Meter_reset(api_Meters_first(meters, NULL), NULL);
	} else if (strcmp(which, "null") == 0) {
		api_Registry *registry = api_Registry_new(api_Counter_new(str("c"), 0), NULL);
		api_Registry_edit(registry, NULL, NULL, NULL);
	} else if (strcmp(which, "returned") == 0) {
		api_buf_free(api_made(1, made_view, NULL));
	} else if (strcmp(which, "reader") == 0) {
		std_buf bytes;
		uint64_t at;
		api_IoError *err;
		DISCARD(api_tail((std_foreign_reader){0}, 1, &bytes, &at, &err));
	} else if (strcmp(which, "bound") == 0) {
		api_count((api_bounds_u64){.start = {.kind = (std_bound)3}});
	} else if (strcmp(which, "future") == 0) {
		/* A future with no poll. */
		DISCARD(api_after((std_foreign_future){0}, 1));
	} else if (strcmp(which, "started") == 0) {
		/* A future with no poll, through a start, which the abort names. */
		uint32_t out;
		api_after_future *after;
		DISCARD(api_after_start((std_foreign_future){0}, 1, &out, &after));
	} else if (strcmp(which, "start") == 0) {
		/* A start with nowhere to put the handle of a future that pends. */
		uint32_t out;
		DISCARD(api_yielded_start(1, &out, NULL));
	} else if (strcmp(which, "array") == 0) {
		api_vec_u16 ports = api_ports((api_vec_socket_addr){0});
		ports.len = 1;
		api_vec_u16_free(ports);
	} else if (strcmp(which, "target") == 0) {
		/* The header serves wasm32 too, whose items the host's library lacks. */
		api_wasm_only();
	} else if (strcmp(which, "variant") == 0) {
		api_pointer_bits((api_Platform){.tag = API_PLATFORM_WASM, .wasm = {.bits = 32}});
	} else if (strcmp(which, "plain variant") == 0) {
		api_is_family(API_FAMILY_WASM);
	} else if (strcmp(which, "zero") == 0) {
		api_next_hop((api_option_non_zero_u64){.some = true, .value = 0});
	} else if (strcmp(which, "unset") == 0 || strcmp(which, "set twice") == 0 || strcmp(which, "pending set") == 0) {
		uint64_t out;
		api_widened_future *widened;
		DISCARD(api_widened_start((api_u32_future){.poll = broken_poll, .data = (void *)which}, &out, &widened));
	} else if (strcmp(which, "unset closure") == 0) {
		DISCARD(api_call_packet(packet_out, NULL));
	} else if (strcmp(which, "null slot") == 0) {
		api_u32_slot_set(NULL, 1);
	}
	return 0;
}

int main(int argc, char **argv) {
#ifdef _WIN32
	/* The transcript's lines end as Rust's do, which text mode would turn into CRLF. */
	if (_setmode(_fileno(stdout), _O_BINARY) == -1) {
		perror("set stdout to binary mode");
		return 2;
	}
#endif
	if (api_contract() != API_CONTRACT) {
		fprintf(stderr, "api.h and the library are from different builds\n");
		return 1;
	}
	if (api_std_abi() != API_STD_ABI) {
		fprintf(stderr, "api.h and the library use different std ABIs\n");
		return 1;
	}
	if (argc > 1) {
		return broken(argv[1]);
	}
	script();
	checks();
	return 0;
}
