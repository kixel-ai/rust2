/* rust2-std's C types: what every rust2 export's C header shares, whatever its prefix, so two
 * exports in one program agree on them. An export's header includes it as "rust2/std.h". It
 * declares types alone, and needs only a freestanding C11's headers. Do not edit a copy. */

/* Ends in _, so no export's <PREFIX>_H guard is it, even rust2_std's. */
#ifndef RUST2_STD_H_
#define RUST2_STD_H_

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** The number of rust2-std's ABI these types are: their layouts, and a buffer owner's
 * vtable's. An export's header refuses to compile beside another, and each library's
 * <prefix>_std_abi returns the one it was built with. */
#define STD_ABI 2

/** Bytes in the C contract (--features c). Binding-only builds return copy-only strings
 * whose opaque owner word only the producing library may free, with the full buffer intact.
 * Returned to C, an owned buffer to free once, through its owner's vtable or any rust2
 * library's <prefix>_buf_free, or pass back to Rust by value, ptr and len narrowed to any range of its bytes. Passed by value, one whose owner is
 * set is Rust's from then on, taken without a copy, and one whose owner is NULL is a view
 * Rust reads during the call and never frees; in a value passed by pointer, or an array's
 * item, either is only read, but for a `&mut self` receiver Rust writes back, which frees
 * the owned buffers it held as it writes their replacement, so keep one past that call only
 * as a second owner, through its vtable's share. A null ptr is None. */
typedef struct std_buf {
	const uint8_t *ptr;
	size_t len;
	void *owner;
} std_buf;

/** UTF-8 the library interns permanently by content. Keep the bytes live and unchanged
 * during each call. The view is reusable and reserved must be NULL. */
typedef struct std_static_str {
	const uint8_t *ptr;
	size_t len;
	void *reserved;
} std_static_str;

/** Bytes interned like std_static_str, with the same lifetime and NULL reserved field. */
typedef struct std_static_bytes {
	const uint8_t *ptr;
	size_t len;
	void *reserved;
} std_static_bytes;

/** What every owner of an owned buffer points at first: the functions of the library that
 * made it, which free it, make a second owner of the same bytes, and view all of its bytes.
 * Each may be called from any thread. A library of another ABI reads only abi. */
typedef struct std_vtable {
	uint32_t abi;
	void (*free)(void *owner);
	void *(*share)(void *owner);
	std_buf (*view)(void *owner);
} std_vtable;

/** A u128: lo holds its low 64 bits and hi its high 64. */
typedef struct std_u128 {
	uint64_t lo;
	uint64_t hi;
} std_u128;

typedef struct std_duration {
	uint64_t secs;
	uint32_t nanos;
} std_duration;

/** An IPv4 address, in network order. */
typedef struct std_ipv4_addr {
	uint8_t octets[4];
} std_ipv4_addr;

/** An IPv6 address, in network order. */
typedef struct std_ipv6_addr {
	uint8_t octets[16];
} std_ipv6_addr;

/** An IP address: ip.v6 if v6, else ip.v4. */
typedef struct std_ip_addr {
	bool v6;
	union {
		std_ipv4_addr v4;
		std_ipv6_addr v6;
	} ip;
} std_ip_addr;

/** An IPv4 socket address, its port in the host's order. */
typedef struct std_socket_addr_v4 {
	std_ipv4_addr ip;
	uint16_t port;
} std_socket_addr_v4;

/** An IPv6 socket address, its port in the host's order. */
typedef struct std_socket_addr_v6 {
	std_ipv6_addr ip;
	uint16_t port;
	uint32_t flowinfo;
	uint32_t scope_id;
} std_socket_addr_v6;

/** A socket address: addr.v6 if v6, else addr.v4. */
typedef struct std_socket_addr {
	bool v6;
	union {
		std_socket_addr_v4 v4;
		std_socket_addr_v6 v6;
	} addr;
} std_socket_addr;

/** What a range's start or end bound does: nothing, include its value, or exclude it. */
typedef enum std_bound {
	STD_BOUND_UNBOUNDED = 0,
	STD_BOUND_INCLUDED = 1,
	STD_BOUND_EXCLUDED = 2,
} std_bound;

/** Why a call failed a check of a handle, before it ran any Rust: a borrow or move Rust's
 * borrow checker would refuse. A function that can fail one takes a status last, through
 * which it writes the failure, returning a zeroed value to ignore; passed null, it aborts
 * with the message instead, which <prefix>_status_message also gives. */
typedef int32_t std_status;
enum {
	STD_STATUS_MOVED = 1,
	STD_STATUS_EXCLUSIVE = 2,
	STD_STATUS_BORROWED = 3,
	STD_STATUS_THREAD = 4,
	STD_STATUS_LENT = 5,
	STD_STATUS_OUTLIVED = 6,
	STD_STATUS_NOT_SEND = 7,
};

/** A borrow C holds between calls, `&T` or `&mut T`: a value with nothing to free, which
 * every use checks against what lent it, failing with STD_STATUS_OUTLIVED once that was
 * borrowed exclusively, moved out, or freed since. ptr is the referent, len a `str`'s or a
 * slice's length and 0 for any other, and node and epoch_and_kind what lent it, which only
 * Rust reads. A borrow of an owned handle has a null node, and its ptr is the handle, checked
 * as the handle on each use: a `&mut T` only where <T>_as_mut made it. Copy it freely: a copy
 * is the same borrow. */
typedef struct std_ref {
	const void *ptr;
	size_t len;
	const void *node;
	uint64_t epoch_and_kind;
} std_ref;

/** A borrow of a `[u8]`. Copy typed borrows freely, but never construct one from raw fields. */
typedef struct std_bytes_ref {
	std_ref raw;
} std_bytes_ref;

/** A std_ref of a `str`, whose bytes are UTF-8: only <prefix>_str_as_ref, which checks them
 * once, and a _ref function returning a `str` make one, so a function taking a `str` takes
 * no other std_ref, and checks no bytes again. Its bytes is the same borrow as a `[u8]`, as
 * Rust's as_bytes makes, for <prefix>_ref_bytes or a function taking a `[u8]`. Copy it
 * freely, but never make one of another std_ref. */
typedef struct std_str_ref {
	std_bytes_ref bytes;
} std_str_ref;

/** An exclusive borrow of a `[u8]`, which only a _ref function returning a `&mut [u8]` makes.
 * Its shared is the same borrow as a `&[u8]`. */
typedef struct std_bytes_mut {
	std_bytes_ref shared;
} std_bytes_mut;

/** An exclusive borrow of a `str`, which only a _ref function returning a `&mut str` makes.
 * Its shared is the same borrow as a `&str`, and nothing here lends its bytes to write, as they
 * must stay UTF-8. */
typedef struct std_str_mut {
	std_str_ref shared;
} std_str_mut;

/** Wakes a future's poller: wake may be called from any thread, any number of times, until
 * drop releases data. A poll given a waker whose wake, drop, and data all match the waker its
 * future holds from an earlier poll reuses that one; it takes over any other, even when it
 * refuses to poll, so C never passes that one again. Either function may be null. One Rust
 * returns is the caller's, to drop once or pass back into Rust. */
typedef struct std_waker {
	void (*wake)(void *data);
	void (*drop)(void *data);
	void *data;
} std_waker;

/** A future C implements, of nothing: Rust polls it from any thread with a waker of its own
 * each time, which C wakes once the future can make progress and drops once, until poll
 * returns true, and calls free with data once it drops the future, done or not. free may
 * be null. */
typedef struct std_foreign_future {
	bool (*poll)(void *data, std_waker waker);
	void (*free)(void *data);
	void *data;
} std_foreign_future;

/** A reader C implements, which Rust reads and seeks only during the call it is passed to,
 * one call at a time from any thread. read reads up to len bytes into buf, writing how many
 * to *n, none only at the end; seek moves offset from whence, SEEK_SET, SEEK_CUR, or
 * SEEK_END, writing the position from the start to *position; from SEEK_SET, offset's bits
 * are a uint64_t, which may pass INT64_MAX. Each returns whether it succeeded, else writing
 * its error's message to *err as an owned buffer, such as <prefix>_buf_copy makes. */
typedef struct std_foreign_reader {
	bool (*read)(void *data, uint8_t *buf, size_t len, size_t *n, std_buf *err);
	bool (*seek)(void *data, int whence, int64_t offset, uint64_t *position, std_buf *err);
	void *data;
} std_foreign_reader;

typedef enum std_poll {
	STD_POLL_PENDING = 0,
	STD_POLL_READY = 1,
	STD_POLL_ERROR = 2,
} std_poll;

#ifdef __cplusplus
}
#endif

#endif /* RUST2_STD_H_ */
