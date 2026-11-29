/* Every case bench/ffi/README.md lists, through the exported C ABI: the floor every other
 * language's binding builds on. bench/export.rs times the same in Rust, and
 * bench/export.cpp through the C++ header. Futures are polled by hand with a null waker.
 * Each case prints its wall time and the process's CPU time, or under Valgrind, runs once
 * for swole to count. */

#define _POSIX_C_SOURCE 200112L

#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "hooks.h"
#include "moq.h"

/* A tenth under Valgrind, which counts every call exactly. */
static int GROUPS = 10000;
#define FRAMES 100
#define N (GROUPS * FRAMES)
#define THREADS 4

static const size_t sizes[] = {100, 1024, 16384, 65536, 1048576};

static double clock_ns(clockid_t clock) {
	struct timespec ts;
	clock_gettime(clock, &ts);
	return (double)ts.tv_sec * 1e9 + (double)ts.tv_nsec;
}

/* Wall and CPU nanoseconds: a point, an elapsed span, or a span per call. */
typedef struct {
	double wall, cpu;
} span;

static span now(void) {
	return (span){clock_ns(CLOCK_MONOTONIC), clock_ns(CLOCK_PROCESS_CPUTIME_ID)};
}

/* Nanoseconds per call since `start`, over `n` calls. */
static span per(span start, double n) {
	span end = now();
	return (span){(end.wall - start.wall) / n, (end.cpu - start.cpu) / n};
}

/* Whether Valgrind counts this run, which then skips the warm-up and the threaded cases. */
static bool measured;

/* A case's start: now, and Valgrind counting from here. */
static span begin(void) {
	span start = now();
	hooks_start();
	return start;
}

/* The case `name`'s nanoseconds per call since `start`, over `n` calls. */
static span end(span start, double n, const char *name) {
	hooks_stop(name);
	return per(start, n);
}

static moq_buf str(const char *s) {
	return (moq_buf){.ptr = (const uint8_t *)s, .len = strlen(s)};
}

static void fail(const char *what) {
	fprintf(stderr, "bench: %s\n", what);
	exit(1);
}

static const moq_waker waker = {0};

/* What the loops sum, kept so the compiler cannot drop the calls. */
static volatile unsigned sink;

static moq_group_Consumer *recv_group(moq_track_Subscriber *subscriber) {
	moq_track_Subscriber_recv_group_future *receiving = moq_track_Subscriber_recv_group(subscriber, NULL);
	moq_group_Consumer *reader = NULL;
	moq_Error *err = NULL;
	if (moq_track_Subscriber_recv_group_poll(receiving, waker, &reader, &err) != MOQ_POLL_READY || reader == NULL) {
		fail("recv_group");
	}
	moq_track_Subscriber_recv_group_future_free(receiving);
	return reader;
}

/* A read ready at once: made and polled in one call, with no handle. */
static moq_frame_Frame *read_frame(moq_group_Consumer *reader) {
	moq_group_Consumer_read_frame_future *reading = NULL;
	moq_frame_Frame *read = NULL;
	moq_Error *err = NULL;
	if (moq_group_Consumer_read_frame_start(reader, &read, &err, &reading, NULL) != MOQ_POLL_READY || read == NULL) {
		fail("read_frame");
	}
	return read;
}

/* A timestamp `micros` microseconds in. */
static moq_Timestamp stamp(uint64_t micros) {
	moq_Timestamp at;
	moq_TimeOverflow overflow;
	if (!moq_Timestamp_from_micros(micros, &at, &overflow)) {
		fail("from_micros");
	}
	return at;
}

/* A group keyed by its start, which must exceed every earlier group's on the track. */
static moq_group_Producer *append_group(moq_track_Producer *track, moq_Timestamp start) {
	moq_group_Producer *group = NULL;
	moq_Error *err = NULL;
	if (!moq_track_Producer_append_group(track, start, &group, &err, NULL)) {
		fail("append_group");
	}
	return group;
}

static void write_frame(moq_group_Producer *group, moq_Timestamp at, moq_buf frame) {
	moq_Error *err = NULL;
	if (!moq_group_Producer_write_frame(group, at, frame, &err, NULL)) {
		fail("write_frame");
	}
}

static void finish(moq_group_Producer *group) {
	moq_group_Finished *finished = NULL;
	moq_Error *err = NULL;
	if (!moq_group_Producer_finish(group, &finished, &err, NULL)) {
		fail("finish");
	}
	moq_group_Finished_free(finished);
	moq_group_Producer_free(group);
}

/* A timed track named `name` on `broadcast`. It caches every group written to it until it is
 * freed, as the broadcast's pool, which nothing polls, evicts none, so each case that writes
 * groups writes them to a track of its own, freed once it ends: a round holds one case's
 * frames at a time instead of every case's, about 2 GB. */
static moq_track_Producer *create_track(moq_broadcast_Producer *broadcast, const char *name) {
	moq_option_Timescale micro = {.some = true, .value = moq_Timescale_MICRO()};
	/* Builders take the handle's value, leaving the handle to free. */
	moq_track_Info *defaults = moq_track_Info_default();
	moq_track_Info *info = moq_track_Info_with_timescale(defaults, micro, NULL);
	moq_track_Info_free(defaults);
	moq_track_Producer *track = NULL;
	moq_Error *err = NULL;
	if (!moq_broadcast_Producer_create_track(broadcast, str(name), info, &track, &err, NULL)) {
		fail("create_track");
	}
	moq_track_Info_free(info);
	return track;
}

static moq_track_Subscriber *subscribe(moq_track_Producer *track) {
	moq_track_Consumer *consumer = moq_track_Producer_consume(track, NULL);
	moq_track_Consumer_subscribe_future *subscribing = moq_track_Consumer_subscribe(consumer, NULL, NULL);
	moq_track_Subscriber *subscriber = NULL;
	moq_Error *err = NULL;
	if (moq_track_Consumer_subscribe_poll(subscribing, waker, &subscriber, &err) != MOQ_POLL_READY) {
		fail("subscribe");
	}
	moq_track_Consumer_subscribe_future_free(subscribing);
	moq_track_Consumer_free(consumer);
	return subscriber;
}

/* Groups of 100 frames of `size` bytes written and each read back, its payload's first byte
 * touched, in about 64 MiB and at least 300 frames: megabytes a wall and a CPU second. Each
 * group starts at the next of `micros`, and its frames share that start. */
static span throughput(moq_broadcast_Producer *broadcast, uint64_t *micros, size_t size, unsigned *sum) {
	size_t groups = (64u << 20) / (size * FRAMES);
	groups = groups < 3 ? 3 : groups > 2000 ? 2000 : groups;
	uint8_t *payload = calloc(size, 1);
	moq_buf frame = {.ptr = payload, .len = size};
	char name[32];
	snprintf(name, sizeof name, "throughput[%zu]", size);
	moq_track_Producer *track = create_track(broadcast, name);
	moq_track_Subscriber *subscriber = subscribe(track);
	span start = begin();
	for (size_t g = 0; g < groups; g++) {
		moq_Timestamp at = stamp((*micros)++);
		moq_group_Producer *group = append_group(track, at);
		moq_group_Consumer *reader = recv_group(subscriber);
		for (int f = 0; f < FRAMES; f++) {
			write_frame(group, at, frame);
			moq_frame_Frame *read = read_frame(reader);
			moq_buf bytes = moq_frame_Frame_payload_get(read, NULL);
			*sum += bytes.ptr[0];
			moq_buf_free(bytes);
			moq_frame_Frame_free(read);
		}
		finish(group);
		moq_group_Consumer_free(reader);
	}
	span ns = end(start, (double)(groups * FRAMES * size), name);
	moq_track_Subscriber_free(subscriber);
	moq_track_Producer_free(track);
	free(payload);
	return (span){1e3 / ns.wall, 1e3 / ns.cpu};
}

/* `concurrent`'s start: each thread counts itself ready, then waits for go. macOS has no
 * pthread barrier. */
typedef struct {
	atomic_int ready;
	atomic_bool go;
} gate;

/* One of `concurrent`'s threads: N calls on its handle once every thread is ready. */
typedef struct {
	gate *start;
	const void *handle;
	int getter;
	unsigned sum;
} worker;

static void *work(void *arg) {
	worker *w = arg;
	unsigned sum = 0;
	atomic_fetch_add(&w->start->ready, 1);
	while (!atomic_load(&w->start->go)) {
	}
	if (w->getter) {
		for (int i = 0; i < N; i++) {
			sum += (unsigned)moq_group_Demand_start(w->handle, NULL);
		}
	} else {
		for (int i = 0; i < N; i++) {
			sum += moq_track_Producer_is_closed(w->handle, NULL);
		}
	}
	w->sum = sum;
	return NULL;
}

/* N calls on each of THREADS threads at once, thread i on handles[i]: wall nanoseconds per
 * call on one thread, and CPU nanoseconds per call. */
static span concurrent(const void *const *handles, int getter, unsigned *sum) {
	gate start = {0};
	worker workers[THREADS];
	pthread_t threads[THREADS];
	for (int i = 0; i < THREADS; i++) {
		workers[i] = (worker){.start = &start, .handle = handles[i], .getter = getter};
		if (pthread_create(&threads[i], NULL, work, &workers[i]) != 0) {
			fail("pthread_create");
		}
	}
	while (atomic_load(&start.ready) < THREADS) {
	}
	span begin = now();
	atomic_store(&start.go, true);
	for (int i = 0; i < THREADS; i++) {
		pthread_join(threads[i], NULL);
		*sum += workers[i].sum;
	}
	span end = now();
	return (span){(end.wall - begin.wall) / N, (end.cpu - begin.cpu) / ((double)N * THREADS)};
}

static void round_(int print) {
	moq_broadcast_Info *binfo = moq_broadcast_Info_new();
	moq_broadcast_Producer *broadcast = moq_broadcast_Info_produce(binfo, NULL);
	moq_broadcast_Info_free(binfo);
	moq_track_Producer *track = create_track(broadcast, "bench");
	moq_Error *err = NULL;

	uint8_t payload[100] = {0};
	moq_buf frame = {.ptr = payload, .len = sizeof payload};
	unsigned sum = 0;
	span start;

	start = begin();
	for (int i = 0; i < N; i++) {
		sum += moq_track_Producer_is_closed(track, NULL);
	}
	span call = end(start, N, "call");

	/* Groups start where the frames before them left off, as moq's own bench keys them. */
	uint64_t micros = 0;
	moq_group_Producer *demanded = append_group(track, stamp(micros++));
	moq_group_Demand *demand = moq_group_Producer_demand(demanded, NULL);
	start = begin();
	for (int i = 0; i < N; i++) {
		sum += (unsigned)moq_group_Demand_start(demand, NULL);
	}
	span getter = end(start, N, "getter");

	/* The handle call and the getter from THREADS threads: on one shared handle, then on a
	 * clone each, a handle of its own to the same value. Valgrind runs one
	 * thread at a time, which contends for nothing, so it skips them. */
	span shared_call = {0}, own_call = {0}, shared_getter = {0}, own_getter = {0};
	if (!measured) {
		const void *shared_track[THREADS], *shared_demand[THREADS], *own_track[THREADS], *own_demand[THREADS];
		for (int i = 0; i < THREADS; i++) {
			shared_track[i] = track;
			shared_demand[i] = demand;
			own_track[i] = moq_track_Producer_clone(track, NULL);
			own_demand[i] = moq_group_Demand_clone(demand, NULL);
		}
		shared_call = concurrent(shared_track, 0, &sum);
		own_call = concurrent(own_track, 0, &sum);
		shared_getter = concurrent(shared_demand, 1, &sum);
		own_getter = concurrent(own_demand, 1, &sum);
		for (int i = 0; i < THREADS; i++) {
			moq_track_Producer_free((moq_track_Producer *)own_track[i]);
			moq_group_Demand_free((moq_group_Demand *)own_demand[i]);
		}
	}
	moq_group_Demand_free(demand);
	finish(demanded);

	start = begin();
	for (int i = 0; i < N; i++) {
		sum += moq_track_Producer_largest(track, NULL).some;
	}
	span record = end(start, N, "record");

	start = begin();
	for (int i = 0; i < N; i++) {
		moq_track_Info_free(moq_track_Producer_info(track, NULL));
	}
	span object = end(start, N, "object");

	/* A primitive pub field read, which reaches no user code. */
	moq_track_Info *read = moq_track_Producer_info(track, NULL);
	start = begin();
	for (int i = 0; i < N; i++) {
		sum += (unsigned)moq_track_Info_priority_get(read, NULL);
	}
	span field = end(start, N, "field");
	moq_track_Info_free(read);

	/* Each frame stamped through a fresh timestamp, as a caller holding a u64 must, and each
	 * group started at its first frame's. */
	moq_track_Producer *stamping = create_track(broadcast, "stamped");
	start = begin();
	for (int g = 0; g < GROUPS; g++) {
		moq_group_Producer *group = append_group(stamping, stamp(micros));
		for (int f = 0; f < FRAMES; f++) {
			write_frame(group, stamp(micros++), frame);
		}
		finish(group);
	}
	span stamped = end(start, N, "stamped");
	moq_track_Producer_free(stamping);

	/* Every frame at its group's start, converted once per group. */
	moq_track_Producer *writing = create_track(broadcast, "write");
	start = begin();
	for (int g = 0; g < GROUPS; g++) {
		moq_Timestamp at = stamp(micros++);
		moq_group_Producer *group = append_group(writing, at);
		for (int f = 0; f < FRAMES; f++) {
			write_frame(group, at, frame);
		}
		finish(group);
	}
	span write = end(start, N, "write");
	moq_track_Producer_free(writing);

	/* Each frame written, then read through a new future ready at its first poll. */
	moq_track_Producer *readying = create_track(broadcast, "ready");
	moq_track_Subscriber *subscriber = subscribe(readying);
	moq_frame_Frame *last = NULL;
	start = begin();
	for (int g = 0; g < GROUPS; g++) {
		moq_Timestamp at = stamp(micros++);
		moq_group_Producer *group = append_group(readying, at);
		moq_group_Consumer *reader = recv_group(subscriber);
		for (int f = 0; f < FRAMES; f++) {
			write_frame(group, at, frame);
			if (last != NULL) {
				moq_frame_Frame_free(last);
			}
			last = read_frame(reader);
		}
		finish(group);
		moq_group_Consumer_free(reader);
	}
	span ready = end(start, N, "ready");
	moq_track_Subscriber_free(subscriber);
	moq_track_Producer_free(readying);

	/* Each read polled before its frame is written, so it pends, then polled again. */
	moq_track_Producer *waking = create_track(broadcast, "woken");
	subscriber = subscribe(waking);
	start = begin();
	for (int g = 0; g < GROUPS; g++) {
		moq_Timestamp at = stamp(micros++);
		moq_group_Producer *group = append_group(waking, at);
		moq_group_Consumer *reader = recv_group(subscriber);
		for (int f = 0; f < FRAMES; f++) {
			moq_group_Consumer_read_frame_future *reading = moq_group_Consumer_read_frame(reader, NULL);
			moq_frame_Frame *read = NULL;
			if (moq_group_Consumer_read_frame_poll(reading, waker, &read, &err) != MOQ_POLL_PENDING) {
				fail("woken read_frame ready");
			}
			write_frame(group, at, frame);
			if (moq_group_Consumer_read_frame_poll(reading, waker, &read, &err) != MOQ_POLL_READY || read == NULL) {
				fail("woken read_frame");
			}
			moq_group_Consumer_read_frame_future_free(reading);
			moq_frame_Frame_free(read);
		}
		finish(group);
		moq_group_Consumer_free(reader);
	}
	span woken = end(start, N, "woken");
	moq_track_Subscriber_free(subscriber);
	moq_track_Producer_free(waking);

	/* The last frame's 100 bytes, owned without a copy, then freed. */
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_buf bytes = moq_frame_Frame_payload_get(last, NULL);
		sum += bytes.ptr[0];
		moq_buf_free(bytes);
	}
	span payload_ = end(start, N, "payload");
	moq_frame_Frame_free(last);

	span mbps[sizeof sizes / sizeof sizes[0]];
	for (size_t i = 0; i < sizeof sizes / sizeof sizes[0]; i++) {
		mbps[i] = throughput(broadcast, &micros, sizes[i], &sum);
	}

	sink = sum;
	moq_track_Producer_free(track);
	moq_broadcast_Producer_free(broadcast);

	if (print) {
		const char *names[] = {"call", "getter", "shared:call", "own:call", "shared:getter", "own:getter", "record", "object", "field", "stamped", "write", "ready", "woken", "payload"};
		span values[] = {call, getter, shared_call, own_call, shared_getter, own_getter, record, object, field, stamped, write, ready, woken, payload_};
		for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) {
			printf("%s\t%f\t%f\n", names[i], values[i].wall, values[i].cpu);
		}
		for (size_t i = 0; i < sizeof sizes / sizeof sizes[0]; i++) {
			printf("mbps:%zu\t%f\t%f\n", sizes[i], mbps[i].wall, mbps[i].cpu);
		}
	}
}

/* bench/ffi/README.md's rs.* spike: each container today's copied value, then a handle a
 * newtype object stands in for. Each prints `rs:<case>` in ns per op, per element for the
 * sized cases. */
static void check(moq_status st) {
	if (st != 0) {
		fail(moq_status_message(st));
	}
}

static void spike(int print) {
	unsigned sum = 0;
	moq_status st = 0;
	span start;
	span out[64];
	const char *names[64];
	int count = 0;
#define RECORD(label, ns) \
	do { \
		names[count] = (label); \
		out[count++] = (ns); \
	} while (0)

	/* Clear and fill 100 bytes or words a call into one buffer the caller reuses. */
	moq_buf cur8 = {0};
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_buf next;
		/* An owned buffer passed by value is Rust's from then on. */
		moq_spike_fill_u8(cur8, 100, &next);
		sum += next.ptr[0];
		cur8 = next;
	}
	RECORD("rs:fill8:copy", end(start, N, "rs:fill8:copy"));
	moq_buf_free(cur8);
	moq_spike_VecU8 *v8 = moq_spike_VecU8_new();
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_spike_fill_u8_in(v8, 100, &st);
		sum += moq_spike_VecU8_get(v8, 0, &st);
	}
	RECORD("rs:fill8:handle", end(start, N, "rs:fill8:handle"));
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_spike_fill_u8_in(v8, 100, &st);
		moq_buf copy = moq_spike_VecU8_to_vec(v8, &st);
		sum += copy.ptr[0];
		moq_buf_free(copy);
	}
	RECORD("rs:fill8:bulk", end(start, N, "rs:fill8:bulk"));
	check(st);
	moq_spike_VecU8_free(v8);

	moq_vec_u32 cur32 = {0};
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_vec_u32 next;
		moq_spike_fill_u32(cur32, 100, &next);
		sum += next.ptr[0];
		moq_vec_u32_free(cur32);
		cur32 = next;
	}
	RECORD("rs:fill32:copy", end(start, N, "rs:fill32:copy"));
	moq_vec_u32_free(cur32);
	moq_spike_VecU32 *v32 = moq_spike_VecU32_new();
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_spike_fill_u32_in(v32, 100, &st);
		sum += moq_spike_VecU32_get(v32, 0, &st);
	}
	RECORD("rs:fill32:handle", end(start, N, "rs:fill32:handle"));
	start = begin();
	for (int i = 0; i < N; i++) {
		moq_spike_fill_u32_in(v32, 100, &st);
		moq_vec_u32 copy = moq_spike_VecU32_to_vec(v32, &st);
		sum += copy.ptr[0];
		moq_vec_u32_free(copy);
	}
	RECORD("rs:fill32:bulk", end(start, N, "rs:fill32:bulk"));
	check(st);
	moq_spike_VecU32_free(v32);

	/* N words made in Rust and summed here, ns per word: a native list, a handle read a call
	 * a word, and a handle copied out whole. */
	static const int lens[] = {10, 100, 10000};
	static char labels[3][3][32];
	for (int l = 0; l < 3; l++) {
		int n = lens[l];
		int reps = N / n;
		snprintf(labels[l][0], 32, "rs:iter:%d:list", n);
		snprintf(labels[l][1], 32, "rs:iter:%d:get", n);
		snprintf(labels[l][2], 32, "rs:iter:%d:bulk", n);
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_vec_u32 v = moq_spike_make_u32((size_t)n);
			for (size_t i = 0; i < v.len; i++) {
				sum += v.ptr[i];
			}
			moq_vec_u32_free(v);
		}
		RECORD(labels[l][0], end(start, (double)reps * n, labels[l][0]));
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_spike_VecU32 *h = moq_spike_make_u32_vec((size_t)n);
			size_t len = moq_spike_VecU32_len(h, &st);
			for (size_t i = 0; i < len; i++) {
				sum += moq_spike_VecU32_get(h, i, &st);
			}
			moq_spike_VecU32_free(h);
		}
		RECORD(labels[l][1], end(start, (double)reps * n, labels[l][1]));
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_spike_VecU32 *h = moq_spike_make_u32_vec((size_t)n);
			moq_vec_u32 v = moq_spike_VecU32_to_vec(h, &st);
			for (size_t i = 0; i < v.len; i++) {
				sum += v.ptr[i];
			}
			moq_vec_u32_free(v);
			moq_spike_VecU32_free(h);
		}
		RECORD(labels[l][2], end(start, (double)reps * n, labels[l][2]));
		check(st);
	}

	/* a() -> b(&mut) -> c(by value) in Rust, ns per element: copied across each call, then a
	 * handle passed along. */
	static const int pass[] = {100, 10000};
	static char plabels[2][4][32];
	for (int l = 0; l < 2; l++) {
		int n = pass[l];
		int reps = N / n;
		snprintf(plabels[l][0], 32, "rs:pass:vec:%d:copy", n);
		snprintf(plabels[l][1], 32, "rs:pass:vec:%d:handle", n);
		snprintf(plabels[l][2], 32, "rs:pass:map:%d:copy", n);
		snprintf(plabels[l][3], 32, "rs:pass:map:%d:handle", n);
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_vec_u32 v = moq_spike_make_u32((size_t)n);
			moq_vec_u32 bumped;
			moq_spike_bump_u32(v, &bumped);
			moq_vec_u32_free(v);
			sum += (unsigned)moq_spike_sum_u32(bumped);
			moq_vec_u32_free(bumped);
		}
		RECORD(plabels[l][0], end(start, (double)reps * n, plabels[l][0]));
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_spike_VecU32 *h = moq_spike_make_u32_vec((size_t)n);
			moq_spike_bump_u32_vec(h, &st);
			sum += (unsigned)moq_spike_sum_u32_vec(h, &st);
			moq_spike_VecU32_free(h);
		}
		RECORD(plabels[l][1], end(start, (double)reps * n, plabels[l][1]));
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_vec_tuple_u32_u32 m = moq_spike_make_map((size_t)n);
			moq_vec_tuple_u32_u32 bumped;
			moq_spike_bump_map(m, &bumped);
			moq_vec_tuple_u32_u32_free(m);
			sum += (unsigned)moq_spike_sum_map(bumped);
			moq_vec_tuple_u32_u32_free(bumped);
		}
		RECORD(plabels[l][2], end(start, (double)reps * n, plabels[l][2]));
		start = begin();
		for (int r = 0; r < reps; r++) {
			moq_spike_MapU32 *h = moq_spike_make_map_handle((size_t)n);
			moq_spike_bump_map_handle(h, &st);
			sum += (unsigned)moq_spike_sum_map_handle(h, &st);
			moq_spike_MapU32_free(h);
		}
		RECORD(plabels[l][3], end(start, (double)reps * n, plabels[l][3]));
		check(st);
	}

	/* A batch read of 32 ready 100 B frames, ns per frame, each frame's timestamp and payload
	 * taken: an owned Vec returned, a reused Batch read a call a field, and a reused Batch
	 * copied out whole. */
	int batches = N / 32;
	moq_spike_Reader *reader = moq_spike_Reader_new(100);
	start = begin();
	for (int b = 0; b < batches; b++) {
		moq_vec_tuple_Timestamp_bytes_clock_Instant v;
		moq_spike_Reader_read_batch_future *f = NULL;
		if (moq_spike_Reader_read_batch_start(reader, 32, &v, &f, &st) != MOQ_POLL_READY) {
			fail("read_batch");
		}
		for (size_t i = 0; i < v.len; i++) {
			sum += (unsigned)v.ptr[i]._0.opaque[0] + v.ptr[i]._1.ptr[0];
		}
		moq_vec_tuple_Timestamp_bytes_clock_Instant_free(v);
	}
	RECORD("rs:batch:owned", end(start, (double)batches * 32, "rs:batch:owned"));
	moq_spike_Batch *batch = moq_spike_Batch_new();
	start = begin();
	for (int b = 0; b < batches; b++) {
		moq_spike_Reader_read_batch_into_future *f = NULL;
		if (moq_spike_Reader_read_batch_into_start(reader, batch, 32, &f, &st) != MOQ_POLL_READY) {
			fail("read_batch_into");
		}
		size_t len = moq_spike_Batch_len(batch, &st);
		for (size_t i = 0; i < len; i++) {
			moq_Timestamp at = moq_spike_Batch_timestamp(batch, i, &st);
			moq_buf payload = moq_spike_Batch_payload(batch, i, &st);
			sum += (unsigned)at.opaque[0] + payload.ptr[0];
			moq_buf_free(payload);
		}
	}
	RECORD("rs:batch:get", end(start, (double)batches * 32, "rs:batch:get"));
	start = begin();
	for (int b = 0; b < batches; b++) {
		moq_spike_Reader_read_batch_into_future *f = NULL;
		if (moq_spike_Reader_read_batch_into_start(reader, batch, 32, &f, &st) != MOQ_POLL_READY) {
			fail("read_batch_into");
		}
		moq_vec_tuple_Timestamp_bytes_clock_Instant v = moq_spike_Batch_to_vec(batch, &st);
		for (size_t i = 0; i < v.len; i++) {
			sum += (unsigned)v.ptr[i]._0.opaque[0] + v.ptr[i]._1.ptr[0];
		}
		moq_vec_tuple_Timestamp_bytes_clock_Instant_free(v);
	}
	RECORD("rs:batch:bulk", end(start, (double)batches * 32, "rs:batch:bulk"));
	check(st);
	moq_spike_Batch_free(batch);
	moq_spike_Reader_free(reader);
#undef RECORD
	sink += sum;
	if (print) {
		for (int i = 0; i < count; i++) {
			printf("%s\t%f\t%f\n", names[i], out[i].wall, out[i].cpu);
		}
	}
}

int main(void) {
	/* Under Valgrind, one round, which prints nothing: swole counts each case. */
	measured = hooks_init("ffi/moq/bench/export.c::c");
	if (measured) {
		GROUPS /= 10;
	} else {
		round_(0);
		spike(0);
	}
	round_(!measured);
	spike(!measured);
	return 0;
}
