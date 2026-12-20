// moq.c's script through the generated Kotlin: a broadcast's track, published and
// subscribed to in one process, with every read a suspend fun, and an origin, with
// moq-net, kio, moq-tokio, hang, and moq-mux exported into the same library,
// and the catalog lent to Kotlin for a call.
//
// The local reads need no runtime: each read that must wait resumes on a dispatcher the
// script drains, after the write that wakes it. A session over QUIC runs on moq-tokio's
// fallback runtime, whose threads resume Kotlin's.

import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executor
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import moq.*
import rust2.std.*

var failures = 0

fun expect(ok: Boolean, what: String) {
	if (!ok) {
		System.err.println("failed: $what")
		failures++
	}
}

// The jobs coroutines resume with, run when the script drains them.
class Queue : Executor {
	private val jobs = ConcurrentLinkedQueue<Runnable>()

	override fun execute(job: Runnable) {
		jobs.add(job)
	}

	val size: Int
		get() = jobs.size

	fun drain() {
		while (true) {
			(jobs.poll() ?: return).run()
		}
	}
}

fun main() {
	val q = Queue()
	val scope = CoroutineScope(q.asCoroutineDispatcher())

	val broadcast = BroadcastInfo.new().produce()
	val track = broadcast.createTrack(Str("video"), null)!!
	expect(track.name().toString() == "video", "a track has its name")

	expect(broadcast.createTrack(Str("video"), null) == null, "a duplicate track returns None")

	val subscriber = runBlocking { track.consume().subscribe(null) }

	// A group's arrival wakes the subscriber's pending receive.
	var group: GroupConsumer? = null
	scope.launch { group = subscriber.recvGroup() }
	q.drain()
	expect(group == null, "a receive waits for a group")
	// The track is untimed, so its group's start is a bare key.
	val firstFrame = track.appendFrame(FrameInfo(5u, Timestamp.unscaled(0u)))
	expect(q.size == 1, "a group's arrival wakes the receive")
	q.drain()
	val first = group!!
	expect(first.index() == 0uL, "the first group is 0")

	// So does a frame's.
	var frame: FrameFrame? = null
	scope.launch { frame = first.readFrame() }
	q.drain()
	expect(frame == null, "a read waits for a frame")
	firstFrame.write(Bytes("hello".encodeToByteArray()))
	val writer = firstFrame.finish()
	expect(q.size == 1, "a frame's arrival wakes the read")
	q.drain()
	val hello = frame!!
	expect(hello.payload.toByteArray().decodeToString() == "hello", "a frame has its payload")
	expect(hello.timestamp.scale() == null, "an untimed frame's timestamp has no scale")
	expect(clockNow().checkedDurationSince(hello.created) != null, "a frame was created before now")

	// A timestamp is a `Copy` value copied across, which allocates nothing. The track is
	// untimed, so a timed frame is refused.
	val at = Timestamp.fromMillis(1500u)
	expect(at.asSecs() == 1uL, "1500 ms is 1 s")
	// Timestamps order in time across scales, and a scaled one and an unscaled key not at all.
	val second = Timestamp.fromSecs(1u)
	val key = Timestamp.unscaled(0u)
	expect(second.partialCompareTo(at) == -1 && at.partialCompareTo(second) == 1, "1 s is before 1500 ms")
	expect(key.partialCompareTo(at) == null, "an unscaled key is unordered against a time")
	try {
		writer.writeFrame(FrameFrame.new(at, Bytes("late".encodeToByteArray())))
		expect(false, "a timed frame on an untimed track is an error")
	} catch (e: ErrorException) {
		expect(e.message == "frame timestamp doesn't fit its track", "the late frame's error is Rust's")
	}
	expect(at.asSecs() == 1uL, "a copied timestamp stays usable")

	// The last frame, bytes that are not UTF-8, then the group's end, which reads as null.
	val world = byteArrayOf(0xff.toByte()) + "world".encodeToByteArray()
	writer.writeFrame(FrameFrame.new(key, Bytes(world)))
	writer.finish()
	runBlocking {
		expect(first.readFrame()?.payload?.toByteArray()?.contentEquals(world) == true, "the last frame reads")
		expect(first.readFrame() == null, "a finished group reads null")
	}

	// An origin and the driver that runs it, a pair. Its root, which it lends, is returned
	// as a new handle to a clone.
	val (origin, driver) = OriginProducer.new(OriginConfig.default())
	expect(origin.root().asStr().toString() == "", "an origin's root is empty")

	// Scoped beneath a root to a set of path prefixes.
	Prefixes.new().use { prefixes ->
		expect(prefixes.insert(Prefix.all().rooted(Str("alice"))), "a prefix inserts")
		origin.scope(Str("room"), prefixes).use { scoped ->
			expect(scoped.root().asStr().toString() == "room", "a scope has its root")
			expect(scoped.absolute(Str("alice")).asStr().toString() == "room/alice", "a scope's paths are absolute")
			val allowed = scoped.allowed()
			expect(allowed.matches(Str("alice/cam")), "a scope allows its prefixes")
			expect(!allowed.matches(Str("bob")), "a scope allows nothing else")
			scoped.consume().use { consumer ->
				expect(consumer.absolute(Str("bob")).asStr().toString() == "room/bob", "a scope's consumer shares its root")
			}
		}
	}

	// A broadcast the origin routes is stamped with its path, which its info lends. Each
	// handle to it is closed, since an open one keeps it, and so the origin, alive.
	origin.route(Str("room/alice"), OriginRouteOptions.default()).use { publication ->
		val path = publication.broadcast().use { it.info().pathGet }
		expect(path.asStr().toString() == "room/alice", "a broadcast has its path")

		// Paths own their segments, so Kotlin builds them, and relative ones, from a string.
		try {
			Path.new(Str("/cam/"))
			expect(false, "a path with an empty segment is an error")
		} catch (e: PathErrorException) {
			expect(e.error == PathError.EMPTY_SEGMENT, "an empty segment is its own error")
		}
		val cam = Path.new(Str("cam"))
		expect(cam.asStr().toString() == "cam", "a path builds from its segments")
		val joined = path.join(cam)
		expect(joined.asStr().toString() == "room/alice/cam", "paths join")
		expect(joined.stripPrefix(path) == cam, "a path strips its prefix")
		expect(path.stripPrefix(joined) == null, "a path strips no longer prefix")
		expect(joined.resolve(PathRelative.new(Str("../bob"))).asStr().toString() == "room/bob", "a relative path resolves")
	}

	// The driver, polled as a language's event loop would: at the time, and with a waiter
	// made from the waker and held across polls, since what a poll registers lives only as
	// long as its waiter. It runs until every owner of the origin is gone.
	var wakes = 0
	val waiter = Waiter.new(Waker { wakes++ })
	driver.poll(clockNow(), waiter)
	// A client publishes the origin through moq-net's generic `with_publisher`, at each
	// type that implements its bound, by reference, so Kotlin keeps its handle.
	Client.new().withPublisherProducer(origin).close()
	val before = wakes
	origin.close()
	// The last owner's close wakes the driver, which then finishes, cleanly.
	expect(wakes > before, "the last owner's close wakes the driver")
	try {
		driver.poll(clockNow(), waiter)
		expect(false, "a driver whose origin is gone finishes")
	} catch (e: ErrorException) {
		expect(e.message == "closed", "a finished driver's error is Rust's")
	}

	// moq-mux reads an OpusHead into hang's catalog config: 44.1 kHz in, stereo, which the
	// catalog lists at the decoder's 48 kHz, keeping the head as its description.
	val head = "OpusHead".encodeToByteArray() + byteArrayOf(1, 2, 0x38, 0x01, 0x44, 0xac.toByte(), 0, 0, 0, 0, 0)
	val audio = muxCodecOpusConfig(Bytes(head))
	expect(audio.sampleRateGet == 48000u, "Opus decodes at 48 kHz")
	expect(audio.channelCountGet == 2u, "the head is stereo")
	expect(audio.codecGet.copy() == HangCatalogAudioCodec.Opus, "the codec is Opus")
	expect(audio.descriptionGet.copy()?.toByteArray()?.contentEquals(head) == true, "the head is the description")
	// A truncated head is moq-mux's error.
	try {
		muxCodecOpusConfig(Bytes(head.copyOf(8)))
		expect(false, "a truncated head is an error")
	} catch (e: MuxErrorException) {
		expect(e.message.isNotEmpty(), "a truncated head's error has a message")
	}

	// A subscription's ranges, from any iterable of them: a list.
	val times = TrackRange(TrackStart.Time(2u), 6u, 0, TrackOrder.ASCENDING)
	val ranges = listOf(TrackRange.default(), times)
	val ranged = TrackSubscription.default().withRanges(ranges).rangesGet.copy()
	expect(ranged == ranges, "a subscription keeps its ranges")
	expect(ranged[1].start == TrackStart.Time(2u), "a range starts at its first time")
	expect(ranged[1].end == 6uL, "a range ends at its last time, included")

	// A catalog at moq-mux's untyped extension, from the config Kotlin builds, whose generic
	// `is_claimed` is named by the last segment of its argument, and whose `mutate` lends
	// the catalog to Kotlin.
	val publisher = BroadcastInfo.new().produce()
	val extra = MuxCatalogConfig.default().withCatalogExtra(HangCatalog_Extra.default())
	val catalog = MuxCatalogProducerExtra.new(publisher, extra)
	expect(!catalog.isClaimedBinaryConfig(Str("state")), "an unclaimed name is not claimed")
	var read = 0
	catalog.mutate({ lent ->
		if (lent.toJson().toString().startsWith("{")) read++
	}, catalog.nextTimestamp())
	expect(read == 1, "mutate lends the catalog once")

	// A JSON track the catalog lists, published through moq-mux's generic `json_snapshot` at
	// a JSON document, and a section Kotlin parses from text, set in the lent catalog and
	// read back as text.
	val status = catalog.jsonSnapshotConfig(publisher.createTrack(Str("status"), TrackInfo.default().withTimescale(Timescale.MILLI))!!, MuxJsonConfig.default(), MuxJsonOptions.default())
	expect(status.name().toString() == "status", "a JSON snapshot has its track's name")
	expect(catalog.isClaimedJsonConfig(Str("status")), "the JSON snapshot claims its name")
	// A value Kotlin parses is published as the track's latest, which a subscriber reads
	// back as JSON text.
	Json.parse(Str("""{"on": true}""")).use { status.update(it, Timestamp.fromMillis(1u)) }
	runBlocking {
		val frame = status.consume().recvGroup()?.readFrame()
		expect(frame?.payload?.toByteArray()?.decodeToString() == """{"on":true}""", "a subscriber reads the latest value")
	}
	catalog.mutate({ lent ->
		val sections = lent.extGet.clone()
		sections.set(Str("app"), Json.parse(Str("""{"v": [1, true]}""")))
		lent.extSet(sections)
	}, catalog.nextTimestamp())
	var app: String? = null
	catalog.mutate({ lent ->
		expect(lent.toJson().toString().contains("\"status\""), "the catalog lists the JSON track")
		app = lent.extGet.get(Str("app"))?.use { it.toText().toString() }
	}, catalog.nextTimestamp())
	expect(app == """{"v":[1,true]}""", "the catalog reads its section back as text")
	// Malformed text fails to parse, and a reserved section is hang's error.
	try {
		Json.parse(Str("""{"v":""")).close()
		expect(false, "malformed JSON fails to parse")
	} catch (e: StringException) {
		expect(e.error.toString() == "EOF while parsing a value at line 1 column 5", "a parse error is serde_json's")
	}
	try {
		HangCatalog_Extra_.default().use { it.set(Str("json"), Json.parse(Str("1"))) }
		expect(false, "a reserved section is an error")
	} catch (e: HangErrorException) {
		expect(e.message == "reserved catalog section: json", "a reserved section is hang's error")
	}

	// moq-tokio's terminal connect errors, which moq-net's `Error` shares no names with.
	expect(TokioConnectError.UNAUTHORIZED.isAuth(), "unauthorized is an auth error")
	expect(TokioConnectError.UNAUTHORIZED.toString() == "unauthorized", "a connect error prints as Rust's")

	// Session config's foreign types. A URL is parsed from text, failing with why.
	try {
		Url.parse(Str("relay.example")).close()
		expect(false, "a relative URL is an error")
	} catch (e: StringException) {
		expect(e.message == "relative URL without a base", "a URL's parse error is Rust's")
	}
	// A session's config, its URL and pinned fingerprints set as Rust assigns them.
	val connect = TokioConnectConfig.default()
	connect.tlsGet.clone().use { tls ->
		tls.fingerprintSet(listOf(Str("ab:cd")))
		connect.tlsSet(tls)
	}
	connect.urlSet(Url.parse(Str("https://relay.example:4443/demo")))
	connect.tlsGet.clone().use { tls -> expect(tls.fingerprintGet.copy() == listOf(Str("ab:cd")), "a TLS config keeps its fingerprints") }
	val url = connect.urlGet.copy()
	connect.close()
	expect(url?.toString() == "https://relay.example:4443/demo", "a URL prints as Rust's")
	url?.close()
	val versions = Versions.default()
	// A `Vec<String>`, as a List.
	expect(ALPNS.isNotEmpty(), "a constant slice crosses as a List")
	val alpns = versions.alpns()
	expect(alpns.isNotEmpty() && alpns.all { it.size > 0 }, "each version has an ALPN")
	versions.close()
	// A socket address, crossing in a listener's bind.
	val loopback = ByteArray(16).also { it[15] = 1 }
	val bind = TokioListenBind.Addr(SocketAddrV6(Ipv6Addr(loopback), 4443u))
	expect(bind.toString() == "[::1]:4443", "an IPv6 bind prints as Rust's")
	val preferred = SocketAddrV4(Ipv4Addr(127u, 0u, 0u, 1u), 0u)
	val v4 = TokioListenBind.Addr(preferred)
	expect(v4.toString() == "127.0.0.1:0", "an IPv4 bind prints as Rust's")
	TokioListenConfig.default().use { listen ->
		listen.bindSet(bind)
		// The preferred address of each family, which takes only that family.
		listen.preferredV4Set(preferred)
		expect(listen.preferredV4Get == preferred && listen.preferredV6Get == null, "a listener keeps its preferred IPv4 address")
		expect(listen.bindGet.copy() == bind, "a listener's config keeps its bind")
	}
	// TLS files, as OS paths, and fingerprints, as strings: none by default.
	TokioTlsConnect.default().use { tls ->
		expect(tls.rootGet.copy().isEmpty() && tls.fingerprintGet.copy().isEmpty(), "a default TLS config lists none")
	}

	// A session, as moq.c runs it: a server bound to port 0 reads back the port it got and
	// serves with one call, in a coroutine of its own, and a client dials it with one call
	// and reads a frame back, each suspend fun resuming once moq-tokio's fallback runtime
	// wakes it from its threads. A stall fails with the timeout's exception.
	runBlocking {
		withTimeout(30.seconds) {
			val served = tokioOriginSpawn()
			val live = served.route(Str("live"), OriginRouteOptions.default())
			val liveTrack = live.broadcast().createTrack(Str("video"), null)!!
			liveTrack.writeFrame(FrameFrame.new(Timestamp.unscaled(0u), Bytes("hello".encodeToByteArray())))

			val serverConfig = TokioServerConfig.default()
			val listen = serverConfig.listenGet.clone()
			listen.bindSet(TokioListenBind.Addr(SocketAddrV6(Ipv6Addr(ByteArray(16)), 0u)))
			val tls = listen.tlsGet.clone()
			tls.generateSet(listOf(Str("localhost")))
			listen.tlsSet(tls)
			serverConfig.listenSet(listen)
			val server = serverConfig.init()
			val local = server.localAddr()!!
			expect(local.port.toInt() != 0, "a server bound to port 0 reads back the port it got")
			val serving = launch { server.servePublish(served.consume()) }

			val connect = TokioConnectConfig.default()
			connect.urlSet(Url.parse(Str("moqt://localhost:${local.port}")))
			val insecure = connect.tlsGet.clone()
			insecure.insecureSet(true)
			connect.tlsSet(insecure)
			val clientConfig = TokioClientConfig.default()
			clientConfig.connectSet(connect)
			val client = clientConfig.init()
			val received = tokioOriginSpawn()
			val remote = received.consume()
			val connection = client.clone().withReconnect(false).consume(received)
			expect(connection != null, "a client with a URL dials it")
			val established = connection!!.pollEstablished()

			val subscriber = remote.request(Str("live"), null).track(Str("video")).subscribe(null)
			val frame = subscriber.recvGroup()?.readFrame()
			expect(frame?.payload?.toByteArray()?.decodeToString() == "hello", "a session reads the frame the server serves")

			established.close_()
			client.close_()
			serving.cancel()
		}
	}

	if (failures == 0) println("ok")
	kotlin.system.exitProcess(if (failures == 0) 0 else 1)
}
