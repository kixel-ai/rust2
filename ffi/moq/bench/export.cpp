// bench/export.c's cases through the generated C++ header, so the two differ by what the
// C++ wrapper adds. Futures are polled by hand with a waker that does nothing. Each case
// prints its wall time and the process's CPU time, or under Valgrind, runs once for swole
// to count.

#include <algorithm>
#include <atomic>
#include <chrono>
#include <ctime>
#include <cstdio>
#include <cstdlib>
#include <optional>
#include <string>
#include <thread>
#include <vector>

#include "hooks.h"
#include "moq.hpp"

namespace {

// A tenth under Valgrind, which counts every call exactly.
int groups = 10000;
constexpr int frames = 100;
int n = groups * frames;
constexpr int threads = 4;
constexpr std::size_t sizes[] = {100, 1024, 16384, 65536, 1048576};

// What the loops sum, kept so the compiler cannot drop the calls.
volatile unsigned sink;

// Wall and CPU nanoseconds: a point, or a span per call.
struct span {
	double wall, cpu;
};

double clock_ns(clockid_t clock) {
	timespec ts;
	clock_gettime(clock, &ts);
	return static_cast<double>(ts.tv_sec) * 1e9 + static_cast<double>(ts.tv_nsec);
}

span now() {
	return {clock_ns(CLOCK_MONOTONIC), clock_ns(CLOCK_PROCESS_CPUTIME_ID)};
}

// Nanoseconds per call since `start`, over `calls` calls.
span per(span start, double calls = n) {
	span end = now();
	return {(end.wall - start.wall) / calls, (end.cpu - start.cpu) / calls};
}

// Whether Valgrind counts this run, which then skips the warm-up and the threaded cases.
bool measured;

// A case's start: now, and Valgrind counting from here.
span begin() {
	span start = now();
	hooks_start();
	return start;
}

// The case `name`'s nanoseconds per call since `start`, over `calls` calls.
span end(span start, const char *name, double calls = n) {
	hooks_stop(name);
	return per(start, calls);
}

template <class T>
T must(std::optional<T> value, const char *what) {
	if (!value) {
		std::fprintf(stderr, "bench: %s\n", what);
		std::exit(1);
	}
	return std::move(*value);
}

template <class T, class E>
T must(moq::result<T, E> value, const char *what) {
	if (!value) {
		std::fprintf(stderr, "bench: %s\n", what);
		std::exit(1);
	}
	return std::move(*value);
}

template <class E>
void must(moq::result<void, E> value, const char *what) {
	if (!value) {
		std::fprintf(stderr, "bench: %s\n", what);
		std::exit(1);
	}
}

const moq::waker &noop() {
	static const moq::waker waker([]() {});
	return waker;
}

// The output of a future ready at its first poll, which must be some value.
template <class F>
auto ready(F future, const char *what) {
	return must(must(must(future.poll(noop()), what), what), what);
}

// `call` made n times on each of `threads` threads at once, thread i on handles[i]: wall
// nanoseconds per call on one thread, and CPU nanoseconds per call.
template <class T, class F>
span concurrent(const T *const (&handles)[threads], F call, unsigned &sum) {
	std::atomic<int> ready{0};
	std::atomic<bool> go{false};
	unsigned sums[threads] = {};
	std::vector<std::thread> workers;
	for (int i = 0; i < threads; i++) {
		workers.emplace_back([&, i] {
			unsigned local = 0;
			ready.fetch_add(1);
			while (!go.load()) {
			}
			for (int j = 0; j < n; j++) {
				local += call(*handles[i]);
			}
			sums[i] = local;
		});
	}
	while (ready.load() < threads) {
	}
	span start = now();
	go.store(true);
	for (auto &worker : workers) {
		worker.join();
	}
	span end = now();
	for (unsigned s : sums) {
		sum += s;
	}
	return {(end.wall - start.wall) / n, (end.cpu - start.cpu) / (static_cast<double>(n) * threads)};
}

// A timed track named `name` on `broadcast`. It caches every group written to it until it is
// dropped, as the broadcast's pool, which nothing polls, evicts none, so each case that writes
// groups writes them to a track of its own, dropped once it ends: a round holds one case's
// frames at a time instead of every case's, about 2 GB.
moq::track_Producer create_track(const moq::broadcast_Producer &broadcast, const std::string &name) {
	return must(broadcast.create_track(name, moq::track_Info::default_().with_timescale(moq::Timescale::MICRO())), "create_track");
}

moq::track_Subscriber subscribe(const moq::track_Producer &track) {
	return must(must(track.consume().subscribe(std::nullopt).poll(noop()), "subscribe"), "subscribe");
}

// Groups of 100 frames of `size` bytes written and each read back, its payload's first byte
// touched, in about 64 MiB and at least 300 frames: megabytes a wall and a CPU second.
span throughput(const moq::broadcast_Producer &broadcast, std::uint64_t &micros, std::size_t size, unsigned &sum) {
	std::size_t count = std::clamp<std::size_t>((64u << 20) / (size * frames), 3, 2000);
	std::vector<std::uint8_t> payload(size);
	std::string name = "throughput[" + std::to_string(size) + "]";
	auto track = create_track(broadcast, name);
	auto subscriber = subscribe(track);
	auto start = begin();
	for (std::size_t g = 0; g < count; g++) {
		auto at = must(moq::Timestamp::from_micros(micros++), "from_micros");
		auto group = must(track.append_group(at), "append_group");
		auto reader = ready(subscriber.recv_group(), "recv_group");
		for (int f = 0; f < frames; f++) {
			must(group.write_frame(at, payload), "write_frame");
			auto read = ready(reader.read_frame(), "read_frame");
			sum += read.payload_get().data()[0];
		}
		must(std::move(group).finish(), "finish");
	}
	span ns = end(start, name.c_str(), static_cast<double>(count * frames * size));
	return {1e3 / ns.wall, 1e3 / ns.cpu};
}

void round(bool print) {
	moq::broadcast_Producer broadcast = moq::broadcast_Info::new_().produce();
	auto track = create_track(broadcast, "bench");

	std::uint8_t bytes[100] = {0};
	moq::view frame(bytes, sizeof bytes);
	unsigned sum = 0;

	auto start = begin();
	for (int i = 0; i < n; i++) {
		sum += track.is_closed();
	}
	span call = end(start, "call");

	// Groups are keyed by their start, which only moves forward on a track: each group starts
	// at its first frame's time, the next microsecond.
	std::uint64_t micros = 0;
	span getter, shared_call{}, own_call{}, shared_getter{}, own_getter{};
	{
		auto demanded = must(track.append_group(must(moq::Timestamp::from_micros(micros++), "from_micros")), "append_group");
		auto demand = demanded.demand();
		start = begin();
		for (int i = 0; i < n; i++) {
			sum += static_cast<unsigned>(demand.start());
		}
		getter = end(start, "getter");

		// The handle call and the getter from `threads` threads: on one shared handle, then
		// on a clone each, a handle of its own to the same value. Valgrind runs
		// one thread at a time, which contends for nothing, so it skips them.
		if (!measured) {
			auto is_closed = [](const moq::track_Producer &t) { return static_cast<unsigned>(t.is_closed()); };
			auto sequence = [](const moq::group_Demand &d) { return static_cast<unsigned>(d.start()); };
			std::vector<moq::track_Producer> tracks;
			std::vector<moq::group_Demand> demands;
			for (int i = 0; i < threads; i++) {
				tracks.push_back(track.clone());
				demands.push_back(demand.clone());
			}
			const moq::track_Producer *shared_tracks[threads], *own_tracks[threads];
			const moq::group_Demand *shared_demands[threads], *own_demands[threads];
			for (int i = 0; i < threads; i++) {
				shared_tracks[i] = &track;
				own_tracks[i] = &tracks[i];
				shared_demands[i] = &demand;
				own_demands[i] = &demands[i];
			}
			shared_call = concurrent(shared_tracks, is_closed, sum);
			own_call = concurrent(own_tracks, is_closed, sum);
			shared_getter = concurrent(shared_demands, sequence, sum);
			own_getter = concurrent(own_demands, sequence, sum);
		}
		must(std::move(demanded).finish(), "finish");
	}

	start = begin();
	for (int i = 0; i < n; i++) {
		sum += track.largest().has_value();
	}
	span record = end(start, "record");

	start = begin();
	for (int i = 0; i < n; i++) {
		(void)track.info();
	}
	span object = end(start, "object");

	// Each frame stamped through a fresh timestamp, as a caller holding a u64 must.
	span stamped;
	{
		auto track = create_track(broadcast, "stamped");
		start = begin();
		for (int g = 0; g < groups; g++) {
			auto group = must(track.append_group(must(moq::Timestamp::from_micros(micros), "from_micros")), "append_group");
			for (int f = 0; f < frames; f++) {
				auto at = must(moq::Timestamp::from_micros(micros++), "from_micros");
				must(group.write_frame(at, frame), "write_frame");
			}
			must(std::move(group).finish(), "finish");
		}
		stamped = end(start, "stamped");
	}

	// One timestamp per group, every frame of it stamped alike.
	span write;
	{
		auto track = create_track(broadcast, "write");
		start = begin();
		for (int g = 0; g < groups; g++) {
			auto at = must(moq::Timestamp::from_micros(micros++), "from_micros");
			auto group = must(track.append_group(at), "append_group");
			for (int f = 0; f < frames; f++) {
				must(group.write_frame(at, frame), "write_frame");
			}
			must(std::move(group).finish(), "finish");
		}
		write = end(start, "write");
	}

	// Each frame written, then read through a new future ready at its first poll.
	std::optional<moq::frame_Frame> last;
	span read;
	{
		auto track = create_track(broadcast, "ready");
		auto subscriber = subscribe(track);
		start = begin();
		for (int g = 0; g < groups; g++) {
			auto at = must(moq::Timestamp::from_micros(micros++), "from_micros");
			auto group = must(track.append_group(at), "append_group");
			auto reader = ready(subscriber.recv_group(), "recv_group");
			for (int f = 0; f < frames; f++) {
				must(group.write_frame(at, frame), "write_frame");
				last = ready(reader.read_frame(), "read_frame");
			}
			must(std::move(group).finish(), "finish");
		}
		read = end(start, "ready");
	}

	// Each read polled before its frame is written, so it pends, then polled again.
	span woken;
	{
		auto track = create_track(broadcast, "woken");
		auto subscriber = subscribe(track);
		start = begin();
		for (int g = 0; g < groups; g++) {
			auto at = must(moq::Timestamp::from_micros(micros++), "from_micros");
			auto group = must(track.append_group(at), "append_group");
			auto reader = ready(subscriber.recv_group(), "recv_group");
			for (int f = 0; f < frames; f++) {
				auto reading = reader.read_frame();
				if (reading.poll(noop())) {
					std::fprintf(stderr, "bench: woken read_frame ready\n");
					std::exit(1);
				}
				must(group.write_frame(at, frame), "write_frame");
				(void)must(must(must(reading.poll(noop()), "woken read_frame"), "woken read_frame"), "woken read_frame");
			}
			must(std::move(group).finish(), "finish");
		}
		woken = end(start, "woken");
	}

	// The last frame's 100 bytes, owned without a copy, then freed.
	start = begin();
	for (int i = 0; i < n; i++) {
		sum += last->payload_get().data()[0];
	}
	span payload = end(start, "payload");

	span mbps[std::size(sizes)];
	for (std::size_t i = 0; i < std::size(sizes); i++) {
		mbps[i] = throughput(broadcast, micros, sizes[i], sum);
	}
	sink = sum;

	if (print) {
		const char *names[] = {"call", "getter", "shared:call", "own:call", "shared:getter", "own:getter", "record", "object", "stamped", "write", "ready", "woken", "payload"};
		span values[] = {call, getter, shared_call, own_call, shared_getter, own_getter, record, object, stamped, write, read, woken, payload};
		for (std::size_t i = 0; i < std::size(names); i++) {
			std::printf("%s\t%f\t%f\n", names[i], values[i].wall, values[i].cpu);
		}
		for (std::size_t i = 0; i < std::size(sizes); i++) {
			std::printf("mbps:%zu\t%f\t%f\n", sizes[i], mbps[i].wall, mbps[i].cpu);
		}
	}
}

// bench/ffi/README.md's rs.* spike: each container as today's copied value, then as a handle
// a newtype object stands in for, in ns per op, per element for the sized cases.
void spike(bool print) {
	unsigned sum = 0;
	std::vector<std::pair<std::string, span>> out;
	auto record = [&](std::string name, span start, double calls) {
		out.emplace_back(name, end(start, name.c_str(), calls));
	};

	{
		moq::buf cur;
		auto start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u8(cur, 100);
			sum += cur.data()[0];
		}
		record("rs:fill8:copy", start, n);
		auto v = moq::spike_VecU8::new_();
		start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u8_in(v, 100);
			sum += v.get(0);
		}
		record("rs:fill8:handle", start, n);
		start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u8_in(v, 100);
			sum += v.to_vec().data()[0];
		}
		record("rs:fill8:bulk", start, n);
	}
	{
		std::vector<std::uint32_t> cur;
		auto start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u32(cur, 100);
			sum += cur[0];
		}
		record("rs:fill32:copy", start, n);
		auto v = moq::spike_VecU32::new_();
		start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u32_in(v, 100);
			sum += v.get(0);
		}
		record("rs:fill32:handle", start, n);
		start = begin();
		for (int i = 0; i < n; i++) {
			moq::spike_fill_u32_in(v, 100);
			sum += v.to_vec()[0];
		}
		record("rs:fill32:bulk", start, n);
	}
	for (int len : {10, 100, 10000}) {
		int reps = n / len;
		std::string prefix = "rs:iter:" + std::to_string(len);
		auto start = begin();
		for (int r = 0; r < reps; r++) {
			for (auto x : moq::spike_make_u32(len)) {
				sum += x;
			}
		}
		record(prefix + ":list", start, double(reps) * len);
		start = begin();
		for (int r = 0; r < reps; r++) {
			auto h = moq::spike_make_u32_vec(len);
			for (std::size_t i = 0, l = h.len(); i < l; i++) {
				sum += h.get(i);
			}
		}
		record(prefix + ":get", start, double(reps) * len);
		start = begin();
		for (int r = 0; r < reps; r++) {
			auto h = moq::spike_make_u32_vec(len);
			for (auto x : h.to_vec()) {
				sum += x;
			}
		}
		record(prefix + ":bulk", start, double(reps) * len);
	}
	for (int len : {100, 10000}) {
		int reps = n / len;
		std::string prefix = "rs:pass:";
		std::string size = ":" + std::to_string(len);
		auto start = begin();
		for (int r = 0; r < reps; r++) {
			auto v = moq::spike_make_u32(len);
			moq::spike_bump_u32(v);
			sum += static_cast<unsigned>(moq::spike_sum_u32(v));
		}
		record(prefix + "vec" + size + ":copy", start, double(reps) * len);
		start = begin();
		for (int r = 0; r < reps; r++) {
			auto h = moq::spike_make_u32_vec(len);
			moq::spike_bump_u32_vec(h);
			sum += static_cast<unsigned>(moq::spike_sum_u32_vec(std::move(h)));
		}
		record(prefix + "vec" + size + ":handle", start, double(reps) * len);
		start = begin();
		for (int r = 0; r < reps; r++) {
			auto m = moq::spike_make_map(len);
			moq::spike_bump_map(m);
			sum += static_cast<unsigned>(moq::spike_sum_map(m));
		}
		record(prefix + "map" + size + ":copy", start, double(reps) * len);
		start = begin();
		for (int r = 0; r < reps; r++) {
			auto h = moq::spike_make_map_handle(len);
			moq::spike_bump_map_handle(h);
			sum += static_cast<unsigned>(moq::spike_sum_map_handle(std::move(h)));
		}
		record(prefix + "map" + size + ":handle", start, double(reps) * len);
	}
	{
		int batches = n / 32;
		auto reader = moq::spike_Reader::new_(100);
		auto start = begin();
		for (int b = 0; b < batches; b++) {
			for (auto &[at, payload, arrived] : must(reader.read_batch(32).poll(noop()), "read_batch")) {
				sum += payload.data()[0];
			}
		}
		record("rs:batch:owned", start, double(batches) * 32);
		auto batch = moq::spike_Batch::new_();
		start = begin();
		for (int b = 0; b < batches; b++) {
			if (!reader.read_batch_into(batch, 32).poll(noop())) {
				std::fprintf(stderr, "bench: read_batch_into\n");
				std::exit(1);
			}
			for (std::size_t i = 0, l = batch.len(); i < l; i++) {
				auto at = batch.timestamp(i);
				(void)at;
				sum += batch.payload(i).data()[0];
			}
		}
		record("rs:batch:get", start, double(batches) * 32);
		start = begin();
		for (int b = 0; b < batches; b++) {
			if (!reader.read_batch_into(batch, 32).poll(noop())) {
				std::fprintf(stderr, "bench: read_batch_into\n");
				std::exit(1);
			}
			for (auto &[at, payload, arrived] : batch.to_vec()) {
				sum += payload.data()[0];
			}
		}
		record("rs:batch:bulk", start, double(batches) * 32);
	}
	sink = sum;
	if (print) {
		for (auto &[name, ns] : out) {
			std::printf("%s\t%f\t%f\n", name.c_str(), ns.wall, ns.cpu);
		}
	}
}

} // namespace

int main() {
	// Under Valgrind, one round, which prints nothing: swole counts each case.
	measured = hooks_init("ffi/moq/bench/export.cpp::cpp");
	if (measured) {
		groups /= 10;
		n = groups * frames;
	} else {
		round(false);
		spike(false);
	}
	round(!measured);
	spike(!measured);
	return 0;
}
