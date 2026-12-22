# moq.c's script through the generated Python: a broadcast's track, published and
# subscribed to in one process, with every read awaited, and an origin, its driver run on
# asyncio's loop, with moq-net, kio, moq-tokio, hang, and moq-mux exported into
# the same library, and the catalog lent to Python for a call.
#
# A local read that must wait resumes once the write that wakes it lands, on the loop the
# script steps. A session over QUIC runs on moq-tokio's fallback runtime, whose threads
# wake the loop's.

import asyncio
import sys

import moq

failures = 0


def expect(ok, what):
	global failures
	if not ok:
		print(f"failed: {what}", file=sys.stderr)
		failures += 1


def step(loop):
	"""Run the loop until what is ready has run."""
	loop.run_until_complete(asyncio.sleep(0))


async def drive(driver):
	"""Poll `driver` as asyncio's loop would: on each wake, and at the deadline each poll
	returns, with one waiter held across polls, since what a poll registers lives only as
	long as its waiter. It returns once the driver finishes, raising its error."""
	woken = asyncio.Event()
	waiter = moq.Waiter.new(moq.Waker(woken.set))
	while True:
		woken.clear()
		deadline = driver.poll(moq.clock_now(), waiter)
		left = None if deadline is None else deadline.saturating_duration_since(moq.clock_now())
		timeout = None if left is None else left.secs + left.nanos / 1e9
		try:
			await asyncio.wait_for(woken.wait(), timeout)
		except TimeoutError:
			pass


def local(loop):
	broadcast = moq.BroadcastInfo.new().produce()
	track = broadcast.create_track(moq.Str("video"), None)
	expect(track is not None, "the first track is created")
	expect(track.name() == "video", "a track has its name")

	expect(broadcast.create_track(moq.Str("video"), None) is None, "a duplicate track returns None")

	subscriber = loop.run_until_complete(track.consume().subscribe(None))

	# A group's arrival wakes the subscriber's pending receive.
	recv = loop.create_task(subscriber.recv_group())
	step(loop)
	expect(not recv.done(), "a receive waits for a group")
	# The track is untimed, so its group's start is a bare key.
	first_frame = track.append_frame(moq.FrameInfo(size=5, timestamp=moq.Timestamp.unscaled(0)))
	expect(not recv.done(), "a receive never resumes inside the wake")
	first = loop.run_until_complete(asyncio.wait_for(recv, 5))
	expect(first.index() == 0, "the first group is 0")

	# So does a frame's.
	read = loop.create_task(first.read_frame())
	step(loop)
	expect(not read.done(), "a read waits for a frame")
	first_frame.write(b"hello")
	writer = first_frame.finish()
	hello = loop.run_until_complete(asyncio.wait_for(read, 5))
	expect(bytes(hello.payload) == b"hello", "a frame has its payload")
	expect(hello.timestamp.scale() is None, "an untimed frame's timestamp has no scale")
	expect(moq.clock_now().checked_duration_since(hello.created) is not None, "a frame was created before now")

	# A timestamp is a `Copy` value copied across, which allocates nothing. The track is
	# untimed, so a timed frame is refused.
	at = moq.Timestamp.from_millis(1500)
	expect(at.as_secs() == 1, "1500 ms is 1 s")
	# Timestamps order in time across scales, and a scaled one and an unscaled key not at all.
	second = moq.Timestamp.from_secs(1)
	key = moq.Timestamp.unscaled(0)
	expect(second < at and at > second, "1 s is before 1500 ms")
	expect(not key < at and not key >= at, "an unscaled key is unordered against a time")
	try:
		writer.write_frame(moq.FrameFrame.new(at, b"late"))
		expect(False, "a timed frame on an untimed track is an error")
	except moq.ErrorException as e:
		expect(str(e) == "frame timestamp doesn't fit its track", "the late frame's error is Rust's")
	expect(at.as_secs() == 1, "a copied timestamp stays usable")

	# The last frame, bytes that are not UTF-8, then the group's end, which reads as None.
	world = b"\xffworld"
	writer.write_frame(moq.FrameFrame.new(key, world))
	writer.finish()
	last = loop.run_until_complete(first.read_frame())
	expect(last is not None and bytes(last.payload) == world, "the last frame reads")
	expect(loop.run_until_complete(first.read_frame()) is None, "a finished group reads None")


def origin(loop):
	# An origin and the driver that runs it, a pair. Its root, which it lends, is returned
	# as a new object of a clone.
	origin, driver = moq.OriginProducer.new(moq.OriginConfig.default())
	expect(origin.root().as_str() == "", "an origin's root is empty")

	# Scoped beneath a root to a set of path prefixes.
	prefixes = moq.Prefixes.new()
	expect(prefixes.insert(moq.Prefix.all().rooted(moq.Str("alice"))), "a prefix inserts")
	scoped = origin.scope(moq.Str("room"), prefixes)
	expect(scoped.root().as_str() == "room", "a scope has its root")
	expect(scoped.absolute(moq.Str("alice")).as_str() == "room/alice", "a scope's paths are absolute")
	allowed = scoped.allowed()
	expect(allowed.matches(moq.Str("alice/cam")), "a scope allows its prefixes")
	expect(not allowed.matches(moq.Str("bob")), "a scope allows nothing else")
	consumer = scoped.consume()
	expect(consumer.absolute(moq.Str("bob")).as_str() == "room/bob", "a scope's consumer shares its root")

	# A broadcast the origin routes is stamped with its path, which its info lends: a copy, as
	# a borrow would keep the publication alive.
	publication = origin.route(moq.Str("room/alice"), moq.OriginRouteOptions.default())
	path = publication.broadcast().info().path_get.clone()
	expect(path.as_str() == "room/alice", "a broadcast has its path")

	# Paths own their segments, so Python builds them, and relative ones, from a string.
	try:
		moq.Path.new(moq.Str("/cam/"))
		expect(False, "a path with an empty segment is an error")
	except moq.PathErrorException as e:
		expect(e.error == moq.PathError.EMPTY_SEGMENT, "an empty segment is its own error")
	cam = moq.Path.new(moq.Str("cam"))
	expect(cam.as_str() == "cam", "a path builds from its segments")
	joined = path.join(cam)
	expect(joined.as_str() == "room/alice/cam", "paths join")
	expect(joined.strip_prefix(path) == cam, "a path strips its prefix")
	expect(path.strip_prefix(joined) is None, "a path strips no longer prefix")
	expect(joined.resolve(moq.PathRelative.new(moq.Str("../bob"))).as_str() == "room/bob", "a relative path resolves")
	# Each object of the origin is released, since a live one keeps it alive.
	del scoped, consumer, publication

	# The driver, run on asyncio's loop until every owner of the origin is gone.
	driving = loop.create_task(drive(driver))
	step(loop)
	# A client publishes the origin through moq-net's generic `with_publisher`, at each
	# type that implements its bound, by reference, so Python keeps its object.
	moq.Client.new().with_publisher_producer(origin)
	expect(not driving.done(), "a driver runs while its origin has an owner")
	del origin
	# The last owner's release wakes the driver, which then finishes, cleanly.
	try:
		loop.run_until_complete(asyncio.wait_for(driving, 5))
		expect(False, "a driver whose origin is gone finishes")
	except moq.ErrorException as e:
		expect(str(e) == "closed", "a finished driver's error is Rust's")


def catalog(loop):
	# moq-mux reads an OpusHead into hang's catalog config: 44.1 kHz in, stereo, which the
	# catalog lists at the decoder's 48 kHz, keeping the head as its description.
	head = b"OpusHead" + bytes([1, 2, 0x38, 0x01, 0x44, 0xAC, 0, 0, 0, 0, 0])
	audio = moq.mux_codec_opus_config(head)
	expect(audio.sample_rate_get == 48000, "Opus decodes at 48 kHz")
	expect(audio.channel_count_get == 2, "the head is stereo")
	expect(audio.codec_get == moq.HangCatalogAudioCodec.Opus(), "the codec is Opus")
	description = audio.description_get.clone()
	expect(description is not None and bytes(description) == head, "the head is the description")
	# A truncated head is moq-mux's error.
	try:
		moq.mux_codec_opus_config(head[:8])
		expect(False, "a truncated head is an error")
	except moq.MuxErrorException as e:
		expect(str(e) != "", "a truncated head's error has a message")

	# A subscription's ranges, from any iterable of them: a list.
	times = moq.TrackRange(moq.TrackStart.Time(2), 6, 0, moq.TrackOrder.ASCENDING)
	ranges = [moq.TrackRange.default(), times]
	ranged = moq.TrackSubscription.default().with_ranges(ranges).ranges_get.clone()
	expect(ranged == ranges, "a subscription keeps its ranges")
	expect(len(ranged) == 2 and ranged[1].start == moq.TrackStart.Time(2), "a range starts at its time")
	expect(len(ranged) == 2 and ranged[1].end == 6, "a range ends at its time")

	# A catalog at moq-mux's untyped extension, from the config Python builds, whose generic
	# `is_claimed` is named by the last segment of its argument, and whose `mutate` lends
	# the catalog to Python.
	publisher = moq.BroadcastInfo.new().produce()
	extra = moq.MuxCatalogConfig.default().with_catalog_extra(moq.HangCatalog_Extra.default())
	producer = moq.MuxCatalogProducerExtra.new(publisher, extra)
	expect(not producer.is_claimed_binary_config(moq.Str("state")), "an unclaimed name is not claimed")
	read = 0

	def count(lent):
		nonlocal read
		if lent.to_json().startswith("{"):
			read += 1

	producer.mutate(count, producer.next_timestamp())
	expect(read == 1, "mutate lends the catalog once")
	# The same catalog through `modify`'s guard, a handle holding the producer borrowed
	# exclusively until it commits: a call on the producer meanwhile raises before any Rust
	# code runs.
	edit_at = producer.next_timestamp()
	with producer.modify(edit_at) as guard:
		expect(guard.to_json().startswith("{"), "a guard reads the catalog it derefs to")
		try:
			producer.mutate(count, edit_at)
			expect(False, "a call on a producer its guard borrows raises")
		except RuntimeError:
			pass
		guard.commit()
	producer.mutate(count, producer.next_timestamp())
	expect(read == 2, "a committed guard gives its producer back")

	# A JSON track the catalog lists, published through moq-mux's generic `json_snapshot` at
	# a JSON document, and a section Python parses from text, set in the lent catalog and
	# read back as text.
	status = producer.json_snapshot_config(
		publisher.create_track(moq.Str("status"), moq.TrackInfo.default().with_timescale(moq.Timescale.MILLI)), moq.MuxJsonConfig.default(), moq.MuxJsonOptions.default()
	)
	expect(status.name() == "status", "a JSON snapshot has its track's name")
	expect(producer.is_claimed_json_config(moq.Str("status")), "the JSON snapshot claims its name")
	# A value Python parses is published as the track's latest, which a subscriber reads
	# back as JSON text.
	status.update(moq.Json.parse(moq.Str('{"on": true}')), moq.Timestamp.from_millis(1))

	async def latest():
		group = await status.consume().recv_group()
		return None if group is None else await group.read_frame()

	frame = loop.run_until_complete(latest())
	expect(frame is not None and bytes(frame.payload) == b'{"on":true}', "a subscriber reads the latest value")

	def section(lent):
		sections = lent.ext_get.clone()
		sections.set(moq.Str("app"), moq.Json.parse(moq.Str('{"v": [1, true]}')))
		lent.ext_set(sections)

	producer.mutate(section, producer.next_timestamp())
	app = None

	def back(lent):
		nonlocal app
		expect('"status"' in lent.to_json(), "the catalog lists the JSON track")
		value = lent.ext_get.get(moq.Str("app"))
		app = None if value is None else value.to_text()

	producer.mutate(back, producer.next_timestamp())
	expect(app == '{"v":[1,true]}', "the catalog reads its section back as text")
	# Malformed text fails to parse, and a reserved section is hang's error.
	try:
		moq.Json.parse(moq.Str('{"v":'))
		expect(False, "malformed JSON fails to parse")
	except moq.StringException as e:
		expect(e.error == "EOF while parsing a value at line 1 column 5", "a parse error is serde_json's")
	try:
		moq.HangCatalog_Extra_.default().set(moq.Str("json"), moq.Json.parse(moq.Str("1")))
		expect(False, "a reserved section is an error")
	except moq.HangErrorException as e:
		expect(str(e) == "reserved catalog section: json", "a reserved section is hang's error")


def config():
	# moq-tokio's terminal connect errors, which moq-net's `Error` shares no names with.
	expect(moq.TokioConnectError.UNAUTHORIZED.is_auth(), "unauthorized is an auth error")
	expect(str(moq.TokioConnectError.UNAUTHORIZED) == "unauthorized", "a connect error prints as Rust's")

	# Session config's foreign types. A URL is parsed from text, failing with why.
	try:
		moq.Url.parse(moq.Str("relay.example"))
		expect(False, "a relative URL is an error")
	except moq.StringException as e:
		expect(str(e) == "relative URL without a base", "a URL's parse error is Rust's")
	# A session's config, its URL and pinned fingerprints set as Rust assigns them.
	connect = moq.TokioConnectConfig.default()
	tls = connect.tls_get.clone()
	tls.fingerprint_set([moq.Str("ab:cd")])
	connect.tls_set(tls)
	connect.url_set(moq.Url.parse(moq.Str("https://relay.example:4443/demo")))
	expect(connect.tls_get.fingerprint_get == ["ab:cd"], "a TLS config keeps its fingerprints")
	url = connect.url_get.clone()
	versions = moq.Versions.default()
	# A URL crosses into a client and back.
	dialed = moq.Client.new().with_url(url.clone()).url()
	expect(dialed == url, "a client keeps its URL")
	expect(str(dialed) == "https://relay.example:4443/demo", "a URL prints as Rust's")
	# A `Vec<String>`, as a list.
	expect(len(moq.ALPNS) > 0, "a constant slice crosses as a list")
	alpns = versions.alpns()
	expect(len(alpns) > 0 and all(alpns), "each version has an ALPN")
	# A socket address, crossing in a listener's bind.
	bind = moq.TokioListenBind.Addr(("::1", 4443, 0, 0))
	expect(str(bind) == "[::1]:4443", "an IPv6 bind prints as Rust's")
	v4 = moq.TokioListenBind.Addr(("127.0.0.1", 0))
	expect(str(v4) == "127.0.0.1:0", "an IPv4 bind prints as Rust's")
	listen = moq.TokioListenConfig.default()
	listen.bind_set(bind)
	# The preferred address of each family, which takes only that family.
	listen.preferred_v4_set(v4._0)
	expect(listen.preferred_v4_get == v4._0 and listen.preferred_v6_get is None, "a listener keeps its preferred IPv4 address")
	expect(listen.bind_get == bind, "a listener's config keeps its bind")
	# TLS files, as OS paths, and fingerprints, as strings: none by default.
	tls = moq.TokioTlsConnect.default()
	expect(tls.root_get == [] and tls.fingerprint_get == [], "a default TLS config lists none")


async def session():
	"""A session, as moq.c runs it: a server bound to port 0 reads back the port it got
	and serves with one call, in a task of its own, and a client dials it with one call and
	reads a frame back, each await resuming once moq-tokio's fallback runtime wakes it from
	its threads."""
	served = moq.tokio_origin_spawn()
	live = served.route(moq.Str("live"), moq.OriginRouteOptions.default())
	live_track = live.broadcast().create_track(moq.Str("video"), None)
	live_track.write_frame(moq.FrameFrame.new(moq.Timestamp.unscaled(0), b"hello"))

	server_config = moq.TokioServerConfig.default()
	listen = server_config.listen_get.clone()
	listen.bind_set(moq.TokioListenBind.Addr(("::", 0, 0, 0)))
	tls = listen.tls_get.clone()
	tls.generate_set([moq.Str("localhost")])
	listen.tls_set(tls)
	server_config.listen_set(listen)
	server = server_config.init()
	local = server.local_addr()
	expect(local[1] != 0, "a server bound to port 0 reads back the port it got")
	serving = asyncio.create_task(server.serve_publish(served.consume()))

	connect = moq.TokioConnectConfig.default()
	connect.url_set(moq.Url.parse(moq.Str(f"moqt://localhost:{local[1]}")))
	insecure = connect.tls_get.clone()
	insecure.insecure_set(True)
	connect.tls_set(insecure)
	client_config = moq.TokioClientConfig.default()
	client_config.connect_set(connect)
	client = client_config.init()
	received = moq.tokio_origin_spawn()
	remote = received.consume()
	connection = client.clone().with_reconnect(False).consume(received)
	expect(connection is not None, "a client with a URL dials it")
	established = await connection.poll_established()

	broadcast = await remote.request(moq.Str("live"), None)
	subscriber = await broadcast.track(moq.Str("video")).subscribe(None)
	group = await subscriber.recv_group()
	frame = None if group is None else await group.read_frame()
	expect(frame is not None and bytes(frame.payload) == b"hello", "a session reads the frame the server serves")

	await established.close()
	await client.close()
	serving.cancel()
	try:
		await serving
	except asyncio.CancelledError:
		pass


loop = asyncio.new_event_loop()
local(loop)
origin(loop)
catalog(loop)
config()
# A stall fails with the timeout's exception.
loop.run_until_complete(asyncio.wait_for(session(), 30))
loop.close()

if failures == 0:
	print("ok")
sys.exit(0 if failures == 0 else 1)
