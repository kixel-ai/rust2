// moq.c's script through the generated Go: a broadcast's track, published and subscribed
// to in one process, with every read a blocking call taking a context, and an origin, with
// moq-net, kio, moq-tokio, hang, and moq-mux exported into the same library, and
// the catalog lent to Go for a call.
//
// The local reads need no runtime: each read that must wait blocks its goroutine until the
// write that wakes it. The origin's driver runs on a goroutine of its own, as long as the
// origin lives. A session over QUIC runs on moq-tokio's fallback runtime, whose threads wake
// Go's.
package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"net/netip"
	"os"
	"slices"
	"strings"
	"sync"
	"time"

	"moq/hang"
	"moq/kio"
	"moq/mux"
	"moq/net"
	"moq/rt"
	"moq/serdejson"
	"moq/tokio"
	"moq/url"

	"rust2.kixel.ai/std/v2"
)

var failures = 0

func expect(ok bool, what string) {
	if !ok {
		fmt.Fprintf(os.Stderr, "failed: %s\n", what)
		failures++
	}
}

// must is v, failing the script on err.
func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

// str is text checked as Rust's, failing the script unless it is UTF-8.
func text(loan rt.Ref[std.Str]) string {
	return must(net.StrCloneRef(loan)).String()
}

// commas is texts joined as Rust's `join(",")` does.
func commas(texts []std.Str) string {
	parts := make([]string, len(texts))
	for i, t := range texts {
		parts[i] = t.String()
	}
	return strings.Join(parts, ",")
}

func view(s string) rt.Arg[std.Str] {
	return rt.View(str(s))
}

func str(s string) std.Str {
	return must(std.StrOf(s))
}

// check fails the script on err.
func check(err error) {
	if err != nil {
		panic(err)
	}
}

// pending is a context that reports a call waiting on it: a call takes Done only once a
// poll pends, so waiting closes once the call waits for a wake.
type pending struct {
	context.Context
	waiting chan struct{}
	once    sync.Once
}

func newPending() *pending {
	return &pending{Context: context.Background(), waiting: make(chan struct{})}
}

func (p *pending) Done() <-chan struct{} {
	p.once.Do(func() { close(p.waiting) })
	return p.Context.Done()
}

// result is what a call on a goroutine of its own returns, once it has.
func result[T any](call func() T) <-chan T {
	out := make(chan T, 1)
	go func() { out <- call() }()
	return out
}

// within is what out yields, or fails the script after a while.
func within[T any](out <-chan T, what string) T {
	select {
	case v := <-out:
		return v
	case <-time.After(10 * time.Second):
		panic("stalled: " + what)
	}
}

// drive runs an origin's driver on a goroutine that lives as long as the origin: it polls
// at the time with a waiter made from a waker, held across polls, since what a poll
// registers lives only as long as its waiter, and again on each wake and at the deadline
// the poll returns. Its result is the error the driver finished with.
func drive(driver *net.OriginDriver) <-chan error {
	finished := make(chan error, 1)
	woken := make(chan struct{}, 1)
	waiter := kio.NewWaiter(func() {
		select {
		case woken <- struct{}{}:
		default:
		}
	})
	go func() {
		defer driver.Close()
		defer waiter.Close()
		for {
			next, err := driver.Poll(kio.ClockNow(), waiter.AsRef())
			if err != nil {
				finished <- err
				return
			}
			var deadline <-chan time.Time
			// A wait past time.Duration's 292 years waits for a wake alone.
			if next != nil {
				if wait, err := next.SaturatingDurationSince(kio.ClockNow()).Std(); err == nil {
					deadline = time.After(wait)
				}
			}
			select {
			case <-woken:
			case <-deadline:
			}
		}
	}()
	return finished
}

func script() {
	ctx := context.Background()

	broadcast := must(net.NewBroadcastInfo().Produce())
	track := must(broadcast.CreateTrack(view("video"), nil))
	expect(text(must(track.Name())) == "video", "a track has its name")
	expect(must(broadcast.CreateTrack(view("video"), nil)) == nil, "a duplicate track returns None")
	fmt.Printf("track %s\n", text(must(track.Name())))
	fmt.Printf("duplicate %t\n", must(broadcast.CreateTrack(view("video"), nil)) == nil)

	var merr *net.Error

	subscriber := must(must(track.Consume()).Subscribe(ctx, nil))

	// A group's arrival wakes the subscriber's pending receive.
	waitGroup := newPending()
	group := result(func() *net.GroupConsumer { return must(subscriber.RecvGroup(waitGroup)) })
	<-waitGroup.waiting
	// The track is untimed, so its group's start is a bare key.
	firstFrame := must(track.AppendFrame(net.FrameInfo{Size: 5, Timestamp: net.TimestampUnscaled(0)}))
	first := within(group, "a group's arrival wakes the receive")
	expect(must(first.Index()) == 0, "the first group is 0")
	fmt.Printf("group %d\n", must(first.Index()))

	// So does a frame's.
	waitFrame := newPending()
	frame := result(func() *net.FrameFrame { return must(first.ReadFrame(waitFrame)) })
	<-waitFrame.waiting
	check(firstFrame.Write(rt.View(std.NewBytes([]byte("hello")))))
	writer := must(firstFrame.Finish())
	hello := within(frame, "a frame's arrival wakes the read")
	expect(string(hello.Payload.Copy()) == "hello", "a frame has its payload")
	expect(hello.Timestamp.Scale() == nil, "an untimed frame's timestamp has no scale")
	fmt.Printf("frame %x scaled %t\n", hello.Payload.Copy(), hello.Timestamp.Scale() != nil)
	expect(kio.ClockNow().CheckedDurationSince(hello.Created) != nil, "a frame was created before now")

	// A timestamp is a `Copy` value Go copies, which allocates nothing. The track is
	// untimed, so a timed frame is refused.
	at := must(net.TimestampFromMillis(1500))
	expect(must(at.AsSecs()) == 1, "1500 ms is 1 s")
	// Timestamps order in time across scales, and a scaled one and an unscaled key not at all.
	second := must(net.TimestampFromSecs(1))
	key := net.TimestampUnscaled(0)
	order, ordered := second.PartialCompare(at)
	expect(ordered && order == -1, "1 s is before 1500 ms")
	fmt.Printf("seconds %d\n", must(at.AsSecs()))
	fmt.Printf("order %d\n", order)
	_, ordered = key.PartialCompare(at)
	expect(!ordered, "an unscaled key is unordered against a time")
	fmt.Printf("ordered %t\n", ordered)
	err := writer.WriteFrame(must(net.NewFrameFrame(at, rt.View(std.NewBytes([]byte("late"))))))
	expect(errors.As(err, &merr) && err.Error() == "frame timestamp doesn't fit its track", "the late frame's error is Rust's")
	fmt.Printf("late %s\n", err)
	expect(must(at.AsSecs()) == 1, "a copied timestamp stays usable")

	// The last frame, bytes that are not UTF-8, then the group's end, which reads as nil.
	world := append([]byte{0xff}, "world"...)
	expect(writer.WriteFrame(must(net.NewFrameFrame(key, rt.View(std.NewBytes(world))))) == nil, "the last frame writes")
	// Finishing takes the writer, and closing the finished group it returns leaves it
	// finished.
	must(writer.Finish()).Close()
	last := must(first.ReadFrame(ctx))
	expect(last != nil && bytes.Equal(last.Payload.Copy(), world), "the last frame reads")
	fmt.Printf("last %x\n", last.Payload.Copy())
	ended := must(first.ReadFrame(ctx)) == nil
	expect(ended, "a finished group reads nil")
	fmt.Printf("end %t\n", ended)

	// An origin and the driver that runs it, a pair. The origin lends its root.
	origin, driver, err := net.NewOriginProducer(net.OriginConfigDefault())
	check(err)
	finished := drive(driver)
	expect(text(must(net.PathAsStrRef(must(origin.Root())))) == "", "an origin's root is empty")
	fmt.Printf("root %q\n", text(must(net.PathAsStrRef(must(origin.Root())))))

	// Scoped beneath a root to a set of path prefixes.
	prefixes := net.NewPrefixes()
	inserted := must(prefixes.Insert(must(net.PrefixAll().Rooted(view("alice")))))
	expect(inserted, "a prefix inserts")
	fmt.Printf("inserted %t\n", inserted)
	scoped := must(origin.Scope(str("room"), prefixes.AsRef()))
	expect(text(must(net.PathAsStrRef(must(scoped.Root())))) == "room", "a scope has its root")
	expect(text(must(must(scoped.Absolute(str("alice"))).AsStr())) == "room/alice", "a scope's paths are absolute")
	fmt.Printf("scope %s %s\n", text(must(net.PathAsStrRef(must(scoped.Root())))), text(must(must(scoped.Absolute(str("alice"))).AsStr())))
	allowed := must(scoped.Allowed())
	expect(must(allowed.Matches(view("alice/cam"))), "a scope allows its prefixes")
	expect(!must(allowed.Matches(view("bob"))), "a scope allows nothing else")
	fmt.Printf("allowed %t %t\n", must(allowed.Matches(view("alice/cam"))), must(allowed.Matches(view("bob"))))
	consumer := must(scoped.Consume())
	expect(text(must(must(consumer.Absolute(str("bob"))).AsStr())) == "room/bob", "a scope's consumer shares its root")
	fmt.Printf("consumer %s\n", text(must(must(consumer.Absolute(str("bob"))).AsStr())))
	consumer.Close()
	scoped.Close()
	prefixes.Close()

	// A broadcast the origin routes is stamped with its path, which its info lends. Each
	// handle to it is closed, since an open one keeps it, and so the origin, alive.
	publication := must(origin.Route(str("room/alice"), net.OriginRouteOptionsDefault()))
	// An origin's announcements, a stream Go ranges over: the route is the first, and
	// leaving the loop takes nothing past it.
	listing := must(origin.Consume())
	announced := must(listing.Announced())
	waitAnnounce, stop := context.WithTimeout(ctx, 10*time.Second)
	for event, err := range announced.All(waitAnnounce) {
		check(err)
		expect(strings.Contains(event.GoString(), "room/alice"), "a route is announced present")
		check(event.Close())
		break
	}
	stop()
	expect(must(announced.TryNext()) == nil, "a loop left early reads nothing ahead")
	check(announced.Close())
	check(listing.Close())
	created := must(publication.Broadcast())
	path := must(net.PathCloneRef(must(net.BroadcastInfoPathGetRef(must(net.BroadcastProducerInfoRef(created))))))
	publication.Close()
	expect(text(must(path.AsStr())) == "room/alice", "a broadcast has its path")
	fmt.Printf("path %s\n", text(must(path.AsStr())))

	// Paths own their segments, so Go builds them, and relative ones, from a string.
	_, err = net.NewPath(view("/cam/"))
	var pathErr net.PathError
	expect(errors.As(err, &pathErr) && pathErr == net.PathErrorEmptySegment, "an empty segment is its own error")
	fmt.Printf("empty %s\n", err)
	cam := must(net.NewPath(view("cam")))
	expect(text(must(cam.AsStr())) == "cam", "a path builds from its segments")
	joined := must(path.Join(cam.AsRef()))
	expect(text(must(joined.AsStr())) == "room/alice/cam", "paths join")
	fmt.Printf("joined %s\n", text(must(joined.AsStr())))
	expect(must(must(joined.StripPrefix(path.AsRef())).Equal(cam)), "a path strips its prefix")
	expect(must(path.StripPrefix(joined.AsRef())) == nil, "a path strips no longer prefix")
	fmt.Printf("stripped %s %t\n", text(must(must(joined.StripPrefix(path.AsRef())).AsStr())), must(path.StripPrefix(joined.AsRef())) == nil)
	expect(text(must(must(joined.Resolve(must(net.NewPathRelative(view("../bob"))).AsRef())).AsStr())) == "room/bob", "a relative path resolves")
	fmt.Printf("resolved %s\n", text(must(must(joined.Resolve(must(net.NewPathRelative(view("../bob"))).AsRef())).AsStr())))

	// A client publishes the origin through moq-net's generic `with_publisher`, at each
	// type that implements its bound, by reference, so Go keeps its handle.
	must(net.NewClient().WithPublisherProducer(origin.AsRef())).Close()
	select {
	case err := <-finished:
		expect(false, "a driver runs while its origin lives: "+err.Error())
	default:
	}
	// The last owner's close wakes the driver, which then finishes, cleanly.
	origin.Close()
	err = within(finished, "the last owner's close wakes the driver")
	expect(errors.As(err, &merr) && err.Error() == "closed", "a finished driver's error is Rust's")
	fmt.Printf("driver %s\n", err)

	// moq-mux reads an OpusHead into hang's catalog config: 44.1 kHz in, stereo, which the
	// catalog lists at the decoder's 48 kHz, keeping the head as its description.
	head := append([]byte("OpusHead"), 1, 2, 0x38, 0x01, 0x44, 0xac, 0, 0, 0, 0, 0)
	audio := must(mux.CodecOpusConfig_(rt.View(std.NewBytes(head))))
	expect(must(audio.SampleRateGet()) == 48000, "Opus decodes at 48 kHz")
	expect(must(audio.ChannelCountGet()) == 2, "the head is stereo")
	expect(must(hang.HangCatalogAudioCodecCloneRef(must(audio.CodecGet()))) == hang.CatalogAudioCodecOpus{}, "the codec is Opus")
	description := must(hang.OptionBytesCloneRef(must(audio.DescriptionGet())))
	expect(description != nil && bytes.Equal(description.Copy(), head), "the head is the description")
	fmt.Printf("opus %d %d %x\n", must(audio.SampleRateGet()), must(audio.ChannelCountGet()), description.Copy())
	// A truncated head is moq-mux's error.
	_, err = mux.CodecOpusConfig_(rt.View(std.NewBytes(head[:8])))
	var muxErr *mux.Error
	expect(errors.As(err, &muxErr) && err.Error() != "", "a truncated head's error has a message")
	fmt.Printf("truncated %s\n", err)

	// A subscription's ranges, from any iterable of them: a slice.
	end := uint64(6)
	ranges := []net.TrackRange{net.TrackRangeDefault(), {Start: net.TrackStartTime{V0: 2}, End: &end, Order: net.TrackOrderAscending}}
	ranged := must(net.VecTrackRangeCloneRef(must(must(net.TrackSubscriptionDefault().WithRanges(ranges)).RangesGet())))
	expect(slices.EqualFunc(ranged, ranges, func(a, b net.TrackRange) bool { return a.Equal(b) }), "a subscription keeps its ranges")
	expect(len(ranged) == 2 && ranged[1].Start == net.TrackStartTime{V0: 2}, "a range starts at its first time")
	expect(len(ranged) == 2 && ranged[1].End != nil && *ranged[1].End == 6, "a range ends at its last time")

	// A catalog at moq-mux's untyped extension, from the config Go builds, whose generic
	// `is_claimed` is named by the last segment of its argument, and whose `mutate` lends
	// the catalog to Go.
	publisher := must(net.NewBroadcastInfo().Produce())
	extra := must(mux.CatalogConfigDefault().WithCatalogExtra(hang.HangCatalog_ExtraDefault()))
	catalog := must(mux.NewCatalogProducerExtra(publisher.AsMut(), extra))
	expect(!must(catalog.IsClaimedBinaryConfig(view("state"))), "an unclaimed name is not claimed")
	fmt.Printf("claimed %t\n", must(catalog.IsClaimedJsonConfig(view("status"))))
	read := 0
	expect(catalog.Mutate(func(lent *hang.HangCatalog_Extra) {
		if strings.HasPrefix(must(lent.ToJson()).String(), "{") {
			read++
		}
	}, must(catalog.NextTimestamp())) == nil, "mutate succeeds")
	expect(read == 1, "mutate lends the catalog once")

	// A JSON track the catalog lists, published through moq-mux's generic `json_snapshot` at
	// a JSON document, and a section Go parses from text, set in the lent catalog and read
	// back as text.
	milli := net.TimescaleMILLI()
	status := must(catalog.JsonSnapshotConfig(must(publisher.CreateTrack(view("status"), must(net.TrackInfoDefault().WithTimescale(&milli)))), mux.JsonConfigDefault(), mux.JsonOptionsDefault()))
	expect(text(must(status.Name())) == "status", "a JSON snapshot has its track's name")
	expect(must(catalog.IsClaimedJsonConfig(view("status"))), "the JSON snapshot claims its name")
	fmt.Printf("claimed %t\n", must(catalog.IsClaimedJsonConfig(view("status"))))
	// A value Go parses is published as the track's latest, which a subscriber reads back
	// as JSON text.
	on := must(serdejson.JsonParse(view(`{"on": true}`)))
	expect(status.Update(on.AsRef(), must(net.TimestampFromMillis(1))) == nil, "a JSON snapshot updates")
	on.Close()
	latest := must(must(must(status.Consume()).RecvGroup(ctx)).ReadFrame(ctx))
	expect(latest != nil && string(latest.Payload.Copy()) == `{"on":true}`, "a subscriber reads the latest value")
	fmt.Printf("snapshot %s\n", latest.Payload.Copy())
	expect(catalog.Mutate(func(lent *hang.HangCatalog_Extra) {
		sections := must(hang.HangCatalogExtraCloneRef_(must(lent.ExtGet())))
		expect(sections.Set(str("app"), must(serdejson.JsonParse(view(`{"v": [1, true]}`)))) == nil, "a section sets")
		check(lent.ExtSet(sections))
	}, must(catalog.NextTimestamp())) == nil, "mutate sets a section")
	var app *string
	expect(catalog.Mutate(func(lent *hang.HangCatalog_Extra) {
		expect(strings.Contains(must(lent.ToJson()).String(), `"status"`), "the catalog lists the JSON track")
		fmt.Printf("lists %t\n", strings.Contains(must(lent.ToJson()).String(), `"status"`))
		if section := must(hang.HangCatalog_Extra_GetRef(must(lent.ExtGet()), view("app"))); section != nil {
			text := must(serdejson.JsonToTextRef(*section)).String()
			app = &text
		}
	}, must(catalog.NextTimestamp())) == nil, "mutate reads a section")
	expect(app != nil && *app == `{"v":[1,true]}`, "the catalog reads its section back as text")
	fmt.Printf("section %s\n", *app)
	// Malformed text fails to parse, and a reserved section is hang's error.
	_, err = serdejson.JsonParse(view(`{"v":`))
	var parse rt.StringError
	expect(errors.As(err, &parse) && parse.Value.String() == "EOF while parsing a value at line 1 column 5", "a parse error is serde_json's")
	fmt.Printf("malformed %s\n", parse.Value.String())
	err = hang.HangCatalog_Extra_Default().Set(str("json"), must(serdejson.JsonParse(view("1"))))
	var hangErr *hang.Error
	expect(errors.As(err, &hangErr) && err.Error() == "reserved catalog section: json", "a reserved section is hang's error")
	fmt.Printf("reserved %s\n", err)

	// moq-tokio's terminal connect errors, which moq-net's `Error` shares no names with.
	expect(tokio.ConnectErrorUnauthorized.IsAuth(), "unauthorized is an auth error")
	expect(tokio.ConnectErrorUnauthorized.String() == "unauthorized", "a connect error prints as Rust's")
	fmt.Printf("connect %s\n", tokio.ConnectErrorUnauthorized)

	// Session config's foreign types. A URL is parsed from text, failing with why.
	_, err = url.UrlParse(view("relay.example"))
	expect(errors.As(err, &parse) && parse.Value.String() == "relative URL without a base", "a URL's parse error is Rust's")
	fmt.Printf("relative %s\n", parse.Value.String())
	// A session's config, its URL and pinned fingerprints set as Rust assigns them.
	connect := tokio.ConnectConfigDefault()
	tls := must(tokio.TokioTlsConnectCloneRef(must(connect.TlsGet())))
	check(tls.FingerprintSet([]std.Str{str("ab:cd")}))
	check(connect.TlsSet(tls))
	tls.Close()
	check(connect.UrlSet(must(url.UrlParse(view("https://relay.example:4443/demo")))))
	expect(slices.Equal(must(tokio.VecStringCloneRef(must(tokio.TlsConnectFingerprintGetRef(must(connect.TlsGet()))))), []std.Str{str("ab:cd")}), "a TLS config keeps its fingerprints")
	home := must(tokio.OptionUrlCloneRef(must(connect.UrlGet())))
	connect.Close()
	// A client dialing it, which takes the URL by value, so Go hands it a clone.
	dialing := must(net.NewClient().WithUrl(must(home.Clone())))
	dialed := must(net.UrlCloneRef(*must(dialing.Url())))
	expect(dialed != nil && must(dialed.Equal(home)), "a client keeps its URL")
	expect(dialed != nil && dialed.String() == "https://relay.example:4443/demo", "a URL prints as Rust's")
	fmt.Printf("url %s\n", dialed)
	dialed.Close()
	dialing.Close()
	home.Close()
	versions := net.VersionsDefault()
	// A `Vec<String>`, as a slice.
	expect(len(net.ALPNS()) > 0, "a constant slice crosses as a slice")
	alpns := must(versions.Alpns())
	expect(len(alpns) > 0 && !slices.Contains(alpns, str("")), "each version has an ALPN")
	fmt.Printf("alpns %s\n", commas(net.ALPNS()))
	fmt.Printf("versions %s\n", commas(alpns))
	versions.Close()
	// A socket address, crossing in a listener's bind.
	bind := tokio.Bind(tokio.BindAddr{V0: must(std.SocketAddrOf(netip.MustParseAddrPort("[::1]:4443")))})
	expect(fmt.Sprint(bind) == "[::1]:4443", "an IPv6 bind prints as Rust's")
	fmt.Printf("bind %s\n", bind)
	v4 := must(std.SocketAddrV4Of(netip.MustParseAddrPort("127.0.0.1:0")))
	expect(tokio.BindAddr{V0: std.SocketAddrFromV4(v4)}.String() == "127.0.0.1:0", "an IPv4 bind prints as Rust's")
	fmt.Printf("bind %s\n", tokio.BindAddr{V0: std.SocketAddrFromV4(v4)})
	listen := tokio.ListenConfigDefault()
	check(listen.BindSet(&bind))
	// The preferred address of each family, which takes only that family.
	check(listen.PreferredV4Set(&v4))
	preferred := must(listen.PreferredV4Get())
	expect(preferred != nil && *preferred == v4 && must(listen.PreferredV6Get()) == nil, "a listener keeps its preferred IPv4 address")
	kept := must(tokio.OptionTokioListenBindCloneRef(must(listen.BindGet())))
	expect(kept != nil && *kept == bind, "a listener's config keeps its bind")
	listen.Close()
	// TLS files, as OS paths, and fingerprints, as strings: none by default.
	defaults := tokio.TlsConnectDefault()
	expect(len(must(tokio.VecPathCloneRef(must(defaults.RootGet())))) == 0 && len(must(tokio.VecStringCloneRef(must(defaults.FingerprintGet())))) == 0, "a default TLS config lists none")
	defaults.Close()

	session()
}

// session runs a session as moq.c does: a server bound to port 0 reads back the port it got
// and serves with one call, on a goroutine of its own, and a client dials it with one call
// and reads a frame back, each call blocking until moq-tokio's fallback runtime wakes it
// from its threads. A stall fails with the context's deadline.
func session() {
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()

	served := tokio.Spawn()
	live := must(served.Route(str("live"), net.OriginRouteOptionsDefault()))
	liveTrack := must(net.BroadcastProducerCreateTrackRef(must(live.Broadcast()), view("video"), nil))
	check(liveTrack.WriteFrame(must(net.NewFrameFrame(net.TimestampUnscaled(0), rt.View(std.NewBytes([]byte("hello")))))))

	serverConfig := tokio.ServerConfigDefault()
	listen := must(tokio.TokioListenConfigCloneRef(must(serverConfig.ListenGet())))
	var bind tokio.Bind = tokio.BindAddr{V0: std.SocketAddrFromV6(std.SocketAddrV6{})}
	check(listen.BindSet(&bind))
	tls := must(tokio.TokioTlsListenCloneRef(must(listen.TlsGet())))
	check(tls.GenerateSet([]std.Str{str("localhost")}))
	check(listen.TlsSet(tls))
	check(serverConfig.ListenSet(listen))
	server := must(serverConfig.Init())
	local := must(must(server.LocalAddr()).Netip())
	expect(local.Port() != 0, "a server bound to port 0 reads back the port it got")
	serving, stop := context.WithCancel(ctx)
	defer stop()
	go server.ServePublish(serving, must(served.Consume()))

	connect := tokio.ConnectConfigDefault()
	check(connect.UrlSet(must(url.UrlParse(view(fmt.Sprintf("moqt://localhost:%d", local.Port()))))))
	insecure := must(tokio.TokioTlsConnectCloneRef(must(connect.TlsGet())))
	yes := true
	check(insecure.InsecureSet(&yes))
	check(connect.TlsSet(insecure))
	clientConfig := tokio.ClientConfigDefault()
	check(clientConfig.ConnectSet(connect))
	client := must(clientConfig.Init())
	received := tokio.Spawn()
	remote := must(received.Consume())
	connection := must(must(must(client.Clone()).WithReconnect(false)).Consume(received))
	expect(connection != nil, "a client with a URL dials it")
	established := must(connection.PollEstablished(ctx))

	subscriber := must(must(must(remote.Request(ctx, str("live"), nil)).Track(view("video"))).Subscribe(ctx, nil))
	frame := must(must(subscriber.RecvGroup(ctx)).ReadFrame(ctx))
	expect(frame != nil && string(frame.Payload.Copy()) == "hello", "a session reads the frame the server serves")
	fmt.Printf("session %x\n", frame.Payload.Copy())

	closed := established.Close_(ctx) == nil
	expect(closed, "a connection closes")
	fmt.Printf("closed %t\n", closed)
	expect(client.Close_(ctx) == nil, "a client closes")
}

func main() {
	script()
	if failures != 0 {
		os.Exit(1)
	}
	fmt.Println("ok")
}
