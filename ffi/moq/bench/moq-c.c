/* bench/export.c's stamped frame writes, through moq's hand-written rs/libmoq: a timed
 * track, groups of 100 frames of 100 bytes, each frame stamped, in wall and CPU time, or
 * under Valgrind, once for swole to count. */

#define _POSIX_C_SOURCE 199309L

#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#include "hooks.h"
#include "moq.h"

/* A tenth under Valgrind, as bench/export.c. */
static int GROUPS = 10000;
#define FRAMES 100

static double clock_ns(clockid_t clock) {
	struct timespec ts;
	clock_gettime(clock, &ts);
	return (double)ts.tv_sec * 1e9 + (double)ts.tv_nsec;
}

int main(void) {
	int32_t origin = moq_origin_create();
	if (origin <= 0) {
		return 1;
	}
	/* No options: announced at once. */
	int32_t route = moq_origin_route((uint32_t)origin, "b", 1, NULL);
	int32_t broadcast = route > 0 ? moq_route_broadcast((uint32_t)route) : route;
	/* The default microsecond timescale, with the same age policy as the generated bindings. */
	moq_track_info info = {.max_age_unlimited = true};
	int32_t track = broadcast > 0 ? moq_publish_track((uint32_t)broadcast, "bench", 5, &info) : broadcast;
	if (route <= 0 || broadcast <= 0 || track <= 0) {
		return 1;
	}

	/* Two rounds, printing the second, as bench/export.c does; under Valgrind, one. */
	bool measured = hooks_init("ffi/moq/bench/moq-c.c::moq-c");
	if (measured) {
		GROUPS /= 10;
	}
	uint8_t payload[100] = {0};
	uint64_t micros = 0;
	for (int round = measured; round < 2; round++) {
		double wall = clock_ns(CLOCK_MONOTONIC);
		double cpu = clock_ns(CLOCK_PROCESS_CPUTIME_ID);
		hooks_start();
		for (int g = 0; g < GROUPS; g++) {
			/* Groups are keyed by their start, which only moves forward: each starts at its
			 * first frame's time. */
			moq_timestamp first = {.value = micros++, .scale = 1000000, .has_scale = true};
			int32_t group = moq_publish_track_group((uint32_t)track, payload, sizeof payload, &first);
			if (group <= 0) {
				return 2;
			}
			for (int f = 1; f < FRAMES; f++) {
				moq_timestamp at = {.value = micros++, .scale = 1000000, .has_scale = true};
				if (moq_publish_group_frame((uint32_t)group, payload, sizeof payload, &at) < 0) {
					return 2;
				}
			}
			if (moq_publish_group_finish((uint32_t)group) < 0) {
				return 2;
			}
		}
		hooks_stop("stamped");
		wall = (clock_ns(CLOCK_MONOTONIC) - wall) / (GROUPS * FRAMES);
		cpu = (clock_ns(CLOCK_PROCESS_CPUTIME_ID) - cpu) / (GROUPS * FRAMES);

		if (round == 1 && !measured) {
			printf("stamped\t%f\t%f\n", wall, cpu);
		}
	}
	moq_publish_close((uint32_t)broadcast);
	moq_route_free((uint32_t)route);
	moq_origin_close((uint32_t)origin);
	return 0;
}
