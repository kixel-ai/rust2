// moq.c's script through the generated C++ header: a broadcast's track, published and
// subscribed to in one process, with every read polled as a future, and an origin, with
// moq-net, kio, moq-tokio, hang, and moq-mux exported into the same library,
// the catalog lent to C++ for a call, and a session's config filled in field by field.
//
// The local reads need no runtime: the waker counts wakes, and each poll that must wait
// is polled again after the write that wakes it. A session over QUIC runs on moq-tokio's
// fallback runtime, whose threads wake C++'s.

#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <functional>
#include <mutex>
#include <string>
#include <thread>

#include "moq.hpp"

namespace {

int failures = 0;

#define CHECK(cond)                                                                                                    \
	do {                                                                                                               \
		if (!(cond)) {                                                                                                 \
			std::fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #cond);                                            \
			failures++;                                                                                                \
		}                                                                                                              \
	} while (0)

// Whether returned bytes or text hold `s`.
bool is(moq::view buf, const char *s) {
	bool same = buf.str() == s;
	if (!same) {
		std::fprintf(stderr, "got \"%.*s\", want \"%s\"\n", static_cast<int>(buf.size()),
		             reinterpret_cast<const char *>(buf.data()), s);
	}
	return same;
}

bool is(rs::ref<moq::values::str> text, const char *s) {
	return is(text.clone(), s);
}

int wakes = 0;

// Runs the jobs an executor is given on a thread of its own, until destroyed.
class worker {
	std::mutex mutex_;
	std::condition_variable cv_;
	std::deque<std::function<void()>> jobs_;
	bool stopping_ = false;
	std::thread thread_;

	void run() {
		for (;;) {
			std::function<void()> job;
			{
				std::unique_lock<std::mutex> lock(mutex_);
				cv_.wait(lock, [&]() { return stopping_ || !jobs_.empty(); });
				if (jobs_.empty()) {
					return;
				}
				job = std::move(jobs_.front());
				jobs_.pop_front();
			}
			job();
		}
	}

public:
	worker() : thread_([this]() { run(); }) {}
	~worker() {
		{
			std::lock_guard<std::mutex> lock(mutex_);
			stopping_ = true;
		}
		cv_.notify_one();
		thread_.join();
	}

	auto executor() {
		return [this](std::function<void()> job) {
			{
				std::lock_guard<std::mutex> lock(mutex_);
				jobs_.push_back(std::move(job));
			}
			cv_.notify_one();
		};
	}
};

// Fails the run rather than hanging when what it guards stalls past `limit`.
class watchdog {
	std::mutex mutex_;
	std::condition_variable cv_;
	bool done_ = false;
	std::thread thread_;

public:
	explicit watchdog(std::chrono::seconds limit)
	    : thread_([this, limit]() {
		      std::unique_lock<std::mutex> lock(mutex_);
		      if (!cv_.wait_for(lock, limit, [&]() { return done_; })) {
			      std::fprintf(stderr, "stalled for %lld seconds\n", static_cast<long long>(limit.count()));
			      std::abort();
		      }
	      }) {}
	~watchdog() {
		{
			std::lock_guard<std::mutex> lock(mutex_);
			done_ = true;
		}
		cv_.notify_one();
		thread_.join();
	}
};

} // namespace

int main() {
	moq::waker waker([]() { wakes++; });

	moq::broadcast_Producer broadcast = moq::broadcast_Info::new_().produce();
	auto track = broadcast.create_track("video", std::nullopt);
	CHECK(track && is(track->name(), "video"));

	CHECK(!broadcast.create_track("video", std::nullopt));

	moq::track_Consumer consumer = track->consume();
	auto subscribed = consumer.subscribe(std::nullopt).poll(waker);
	CHECK(subscribed && *subscribed);
	moq::track_Subscriber subscriber = std::move(**subscribed);

	// A group's arrival wakes the subscriber's pending receive.
	auto receiving = subscriber.recv_group();
	CHECK(!receiving.poll(waker));
	// The track is untimed, so its group's start is a bare key.
	auto first_frame = track->append_frame({5, moq::Timestamp::unscaled(0)});
	CHECK(first_frame && wakes == 1);
	auto received = receiving.poll(waker);
	CHECK(received && *received && received->value());
	moq::group_Consumer group = std::move(*received->value());
	CHECK(group.index() == 0);

	// So does a frame's.
	std::optional<moq::group_Producer> writer;
	{
		auto reading = group.read_frame();
		CHECK(!reading.poll(waker));
		CHECK(first_frame->write("hello"));
		auto finished_frame = std::move(*first_frame).finish();
		CHECK(finished_frame);
		writer.emplace(std::move(*finished_frame));
		CHECK(wakes == 2);
		auto frame = reading.poll(waker);
		CHECK(frame && *frame && frame->value());
		const moq::frame_Frame &hello = *frame->value();
		CHECK(is(hello.payload, "hello"));
		CHECK(!hello.timestamp.scale());
		CHECK(moq::clock_now().checked_duration_since(hello.created).has_value());
	}

	// A timestamp is a `Copy` value copied across, which allocates nothing. The track is
	// untimed, so a timed frame is refused.
	auto at = moq::Timestamp::from_millis(1500);
	CHECK(at && at->as_secs() && *at->as_secs() == 1);
	// Timestamps order in time across scales, and a scaled one and an unscaled key not at all.
	{
		auto second = moq::Timestamp::from_secs(1);
		auto key = moq::Timestamp::unscaled(0);
		CHECK(second && *second < *at && *at > *second && !(key < *at) && !(key >= *at));
	}
	auto late = writer->write_frame(moq::frame_Frame::new_(*at, "late"));
	CHECK(!late && is(late.error().to_string(), "frame timestamp doesn't fit its track"));
	CHECK(at->as_secs() && *at->as_secs() == 1);

	// The last frame, bytes that are not UTF-8, then the group's end, which reads as None,
	// both blocking.
	CHECK(writer->write_frame(moq::frame_Frame::new_(moq::Timestamp::unscaled(0), "\xffworld")));
	CHECK(std::move(*writer).finish());
	auto world = group.read_frame().get();
	CHECK(world && world.value() && is(world.value()->payload, "\xffworld"));
	auto end = group.read_frame().get();
	CHECK(end && !end.value());

	// An origin and the driver that runs it, a tuple. Its root, which it lends, is returned
	// as a new handle to a clone.
	auto [origin, driver] = moq::origin_Producer::new_(moq::origin_Config::default_());
	CHECK(is(origin.root()->as_str(), ""));

	// Scoped beneath a root to a set of path prefixes.
	{
		auto alice = moq::Prefix::all().rooted("alice");
		CHECK(alice);
		moq::Prefixes prefixes = moq::Prefixes::new_();
		CHECK(prefixes.insert(*alice));
		auto scoped = origin.scope("room", prefixes);
		CHECK(scoped);
		CHECK(is(scoped->root()->as_str(), "room"));
		auto absolute = scoped->absolute("alice");
		CHECK(absolute && is(absolute->as_str(), "room/alice"));
		moq::Prefixes allowed = scoped->allowed();
		CHECK(allowed.matches("alice/cam"));
		CHECK(!allowed.matches("bob"));
		absolute = scoped->consume().absolute("bob");
		CHECK(absolute && is(absolute->as_str(), "room/bob"));
	}

	// A broadcast the origin routes is stamped with its path, which its info lends.
	{
		auto publication = origin.route("room/alice", moq::origin_RouteOptions::default_());
		CHECK(publication);
		moq::broadcast_Producer producer = publication->broadcast().clone();
		moq::Path path = producer.info()->path_get().clone();
		CHECK(is(path.as_str(), "room/alice"));
		// A path's clone is a value no call tells apart, so its copies share one handle,
		// while a producer's clone counts producers, so it crosses into Rust.
		moq::Path shared = path;
		CHECK(shared == path);
		moq::broadcast_Producer cloned = producer.clone();
		CHECK(is(cloned.info()->path_get()->as_str(), "room/alice"));

		// Paths own their segments, so C++ builds them, and relative ones, from a string.
		auto empty = moq::Path::new_("/cam/");
		CHECK(!empty && empty.error() == moq::path_Error::empty_segment);
		auto cam = moq::Path::new_("cam");
		CHECK(cam && is(cam->as_str(), "cam"));
		auto joined = path.join(*cam);
		CHECK(joined && is(joined->as_str(), "room/alice/cam"));
		std::optional<moq::Path> stripped = joined->strip_prefix(path);
		CHECK(stripped && *stripped == *cam);
		CHECK(!path.strip_prefix(*joined));
		auto up = moq::path_Relative::new_("../bob");
		CHECK(up);
		auto resolved = joined->resolve(*up);
		CHECK(resolved && is(resolved->as_str(), "room/bob"));
	}

	// The driver, polled as a language's event loop would: at the time, and with a waiter
	// made from the waker and held across polls, since what a poll registers lives only as
	// long as its waiter. It runs until every owner of the origin is gone.
	moq::Waiter waiter = moq::Waiter::new_(waker);
	CHECK(driver.poll(moq::clock_now(), waiter));
	{
		// A client publishes the origin through moq-net's generic `with_publisher`, at each
		// type that implements its bound, by reference, so C++ keeps its handle.
		moq::Client publishing = moq::Client::new_().with_publisher_Producer(origin);
		(void)publishing;
	}
	int before = wakes;
	{
		moq::origin_Producer last = std::move(origin);
	}
	// The last owner's drop wakes the driver, which then finishes, cleanly.
	CHECK(wakes > before);
	auto closed = driver.poll(moq::clock_now(), waiter);
	CHECK(!closed && is(closed.error().to_string(), "closed"));

	// moq-mux reads an OpusHead into hang's catalog config: 44.1 kHz in, stereo, which the
	// catalog lists at the decoder's 48 kHz, keeping the head as its description.
	static const std::uint8_t head[] = {'O', 'p', 'u', 's', 'H', 'e', 'a', 'd', 1, 2, 0x38, 0x01, 0x44, 0xac, 0, 0, 0, 0, 0};
	auto audio = moq::mux_codec_opus_config(moq::view(head, sizeof head));
	CHECK(audio);
	CHECK(audio->sample_rate_get() == 48000);
	CHECK(audio->channel_count_get() == 2);
	CHECK(std::holds_alternative<moq::hang_catalog_AudioCodec_Opus>(audio->codec_get().clone()));
	auto description = audio->description_get().clone();
	CHECK(description && description->size() == sizeof head && std::memcmp(description->data(), head, sizeof head) == 0);
	// A truncated head is moq-mux's error.
	auto truncated = moq::mux_codec_opus_config(moq::view(head, 8));
	CHECK(!truncated && !truncated.error().to_string().empty());

	// A subscription's ranges, from any iterable of them: a vector.
	{
		auto live = moq::track_Range::default_();
		auto times = live;
		times.start = moq::track_Start_Time{2};
		times.end = 6;
		moq::track_Subscription ranged = moq::track_Subscription::default_().with_ranges({live, times});
		std::vector<moq::track_Range> got = ranged.ranges_get().clone();
		CHECK(got.size() == 2 && got[0] == live);
		CHECK(got.size() == 2 && std::get<moq::track_Start_Time>(got[1].start)._0 == 2);
		CHECK(got.size() == 2 && got[1].end == 6);
	}

	// A catalog at moq-mux's untyped extension, from the config C++ builds, whose generic
	// `is_claimed` is named by the last segment of its argument, and whose `mutate` lends
	// the catalog to C++.
	{
		moq::broadcast_Producer publisher = moq::broadcast_Info::new_().produce();
		moq::mux_catalog_Config_Extra extra =
		    moq::mux_catalog_Config::default_().with_catalog_Extra(moq::hang_Catalog_Extra::default_());
		auto catalog = moq::mux_catalog_Producer_Extra::new_(publisher, std::move(extra));
		CHECK(catalog);
		CHECK(!catalog->is_claimed_BinaryConfig("state"));
		int read_catalog = 0;
		CHECK(catalog->mutate([&](moq::borrow<moq::hang_Catalog_Extra> lent) {
			auto json = lent->to_json();
			CHECK(json);
			if (json && json.value().str().substr(0, 1) == "{") {
				read_catalog++;
			}
		}, catalog->next_timestamp()));
		CHECK(read_catalog == 1);

		// A JSON track the catalog lists, published through moq-mux's generic
		// `json_snapshot` at a JSON document, and a section C++ parses from text, set in the
		// lent catalog and read back as text.
		// Its track has a timescale, since every write is stamped.
		auto milli = moq::Timescale::MILLI();
		auto status = publisher.create_track("status", moq::track_Info::default_().with_timescale(milli));
		CHECK(status);
		auto status_snapshot = catalog->json_snapshot_Config(std::move(*status), moq::mux_json_Config::default_(),
		                                                     moq::mux_json_Options::default_());
		CHECK(status_snapshot && is(status_snapshot->name(), "status"));
		CHECK(catalog->is_claimed_JsonConfig("status"));
		// A value C++ parses is published as the track's latest, which a subscriber reads
		// back as JSON text.
		auto update = moq::Json::parse(R"({"on": true})").value();
		CHECK(status_snapshot->update(update, moq::Timestamp::from_millis(1).value()));
		moq::track_Subscriber status_subscriber = status_snapshot->consume();
		auto status_group = status_subscriber.recv_group().get();
		CHECK(status_group && status_group.value());
		if (status_group && status_group.value()) {
			auto status_frame = status_group.value()->read_frame().get();
			CHECK(status_frame && status_frame.value() && is(status_frame.value()->payload, R"({"on":true})"));
		}
		auto app = moq::Json::parse(R"({"v": [1, true]})");
		CHECK(app);
		CHECK(catalog->mutate([&](moq::borrow<moq::hang_Catalog_Extra> lent) {
			auto sections = lent->ext_get().clone();
			CHECK(sections.set("app", std::move(*app)));
			lent->ext_set(std::move(sections));
		}, catalog->next_timestamp()));
		CHECK(catalog->mutate([&](moq::borrow<moq::hang_Catalog_Extra> lent) {
			auto json = lent->to_json();
			CHECK(json && json.value().str().find("\"status\"") != std::string_view::npos);
			auto section = lent->ext_get()->get("app");
			CHECK(section && is((*section)->to_text(), R"({"v":[1,true]})"));
		}, catalog->next_timestamp()));
		// Malformed text fails to parse, and a reserved section is hang's error.
		auto broken = moq::Json::parse(R"({"v":)");
		CHECK(!broken && is(broken.error(), "EOF while parsing a value at line 1 column 5"));
		auto sections = moq::hang_catalog_Extra::default_();
		auto reserved = sections.set("json", moq::Json::parse("1").value());
		CHECK(!reserved && is(reserved.error().to_string(), "reserved catalog section: json"));
	}

	// A session's config, filled in as Rust assigns it, and a nested field by getting a copy,
	// editing it, and setting it back.
	{
		moq::tokio_connect_Config connect = moq::tokio_connect_Config::default_();
		moq::tokio_tls_Connect tls = connect.tls_get().clone();
		tls.insecure_set(true);
		tls.host_name_set("relay.example");
		tls.fingerprint_set({"ab:cd"});
		connect.tls_set(std::move(tls));
		connect.implementation_set("moq.cpp");
		connect.url_set(moq::Url::parse("https://relay.example:4443/demo").value());
		CHECK(connect.tls_get()->insecure_get() == std::optional<bool>(true));
		CHECK(is(*connect.tls_get()->host_name_get().clone(), "relay.example"));
		auto fingerprints = connect.tls_get()->fingerprint_get().clone();
		CHECK(fingerprints.size() == 1 && is(fingerprints[0], "ab:cd"));
		CHECK(is(*connect.implementation_get().clone(), "moq.cpp"));
		CHECK(is(connect.url_get().clone()->to_string(), "https://relay.example:4443/demo"));

		// A listener's bind, a socket address.
		moq::socket_addr_v6 addr_v6{};
		addr_v6.ip.octets[15] = 1;
		addr_v6.port = 4443;
		moq::socket_addr addr{};
		addr.v6 = true;
		addr.addr.v6 = addr_v6;
		moq::tokio_listen_Config listen = moq::tokio_listen_Config::default_();
		listen.bind_set(moq::tokio_listen_Bind(moq::tokio_listen_Bind_Addr{addr}));
		auto bind = listen.bind_get().clone();
		CHECK(bind && is(moq::tokio_listen_Bind_to_string(*bind), "[::1]:4443"));
		// The preferred address of each family, which takes only that family.
		listen.preferred_v6_set(addr_v6);
		auto preferred = listen.preferred_v6_get();
		CHECK(preferred && preferred->port == 4443 && !listen.preferred_v4_get());
		// A constant slice, as a vector of clones.
		CHECK(!moq::ALPNS().empty());
	}

	// moq-tokio's terminal connect errors, which moq-net's `Error` shares no names with.
	CHECK(moq::tokio_ConnectError_is_auth(moq::tokio_ConnectError::unauthorized));
	CHECK(is(moq::tokio_ConnectError_to_string(moq::tokio_ConnectError::unauthorized), "unauthorized"));

	// A session, as moq.c runs it: a server bound to port 0 reads back the port it got and
	// serves with one call, on an executor of its own, and a client dials it with one call
	// and reads a frame back, blocking on each read while moq-tokio's fallback runtime wakes
	// it from its threads.
	{
		watchdog limit(std::chrono::seconds(30));
		moq::origin_Producer served = moq::tokio_origin_spawn();
		auto live = served.route("live", moq::origin_RouteOptions::default_());
		CHECK(live);
		moq::broadcast_Producer live_broadcast = live->broadcast().clone();
		auto live_track = live_broadcast.create_track("video", std::nullopt);
		CHECK(live_track);
		CHECK(live_track->write_frame(moq::frame_Frame::new_(moq::Timestamp::unscaled(0), "hello")));

		moq::tokio_server_Config server_config = moq::tokio_server_Config::default_();
		moq::tokio_listen_Config listen = server_config.listen_get().clone();
		moq::socket_addr any{};
		any.v6 = true;
		listen.bind_set(moq::tokio_listen_Bind(moq::tokio_listen_Bind_Addr{any}));
		moq::tokio_tls_Listen tls = listen.tls_get().clone();
		tls.generate_set({"localhost"});
		listen.tls_set(std::move(tls));
		server_config.listen_set(std::move(listen));
		auto server = std::move(server_config).init();
		CHECK(server);
		auto local = server->local_addr();
		CHECK(local && local->v6 && local->addr.v6.port != 0);
		worker serving_thread;
		std::atomic<bool> stopped{false};
		moq::task serving = std::move(*server).serve_publish(served.consume()).then(serving_thread.executor(),
		                                                                            [&](auto &&) { stopped = true; });

		moq::tokio_connect_Config connect = moq::tokio_connect_Config::default_();
		connect.url_set(moq::Url::parse(moq::str_view::try_from("moqt://localhost:" + std::to_string(local->addr.v6.port)).value()).value());
		moq::tokio_tls_Connect insecure = connect.tls_get().clone();
		insecure.insecure_set(true);
		connect.tls_set(std::move(insecure));
		moq::tokio_client_Config client_config = moq::tokio_client_Config::default_();
		client_config.connect_set(std::move(connect));
		auto client = std::move(client_config).init();
		CHECK(client);
		moq::origin_Producer incoming = moq::tokio_origin_spawn();
		moq::origin_Consumer remote = incoming.consume();
		auto connection = client->clone().with_reconnect(false).consume(std::move(incoming));
		CHECK(connection);
		auto established = connection->poll_established().get();
		CHECK(established);

		auto remote_broadcast = remote.request("live", std::nullopt).get();
		CHECK(remote_broadcast);
		auto remote_track = remote_broadcast->track("video");
		CHECK(remote_track);
		auto remote_subscriber = remote_track->subscribe(std::nullopt).get();
		CHECK(remote_subscriber);
		auto remote_group = remote_subscriber->recv_group().get();
		CHECK(remote_group && remote_group.value());
		auto remote_frame = remote_group.value()->read_frame().get();
		CHECK(remote_frame && remote_frame.value() && is(remote_frame.value()->payload, "hello"));

		CHECK(std::move(*established).close().get());
		std::move(*client).close().get();
		serving = moq::task();
		CHECK(!stopped);
	}

	if (failures == 0) {
		std::printf("ok\n");
	}
	return failures != 0;
}
