// bench/export.c's cases through the generated Go, so the two differ by what cgo and the
// Go wrapper add. Each round runs twice, the first to warm up. Each case prints its wall
// time and the process's CPU time, the GC's threads included, or under Valgrind, runs once
// for swole to count.
package main

// #include <stdlib.h>
// #include "hooks.h"
import "C"

import (
	"context"
	"fmt"
	"io"
	"runtime"
	"sync"
	"syscall"
	"time"
	"unsafe"

	"moq/net"
	"moq/rt"
)

const (
	frames  = 100
	threads = 4
)

// groups is a tenth under Valgrind, which counts every call exactly, and n the
// calls a case makes.
var (
	groups = 10000
	n      = groups * frames
)

var sizes = []int{100, 1024, 16384, 65536, 1048576}

// span is wall and CPU nanoseconds: a point, or a span per call.
type span struct {
	wall, cpu float64
}

// epoch is where now's wall clock counts from, monotonic and small enough to keep float64's
// precision.
var epoch = time.Now()

// now is the wall clock and the process's CPU time, user and system.
func now() span {
	var usage syscall.Rusage
	check(syscall.Getrusage(syscall.RUSAGE_SELF, &usage))
	cpu := usage.Utime.Nano() + usage.Stime.Nano()
	return span{float64(time.Since(epoch).Nanoseconds()), float64(cpu)}
}

// per is the nanoseconds per call since start, over calls calls.
func per(start span, calls float64) span {
	end := now()
	return span{(end.wall - start.wall) / calls, (end.cpu - start.cpu) / calls}
}

// begin is a case's start: now, and Valgrind counting from here.
func begin() span {
	start := now()
	C.hooks_start()
	return start
}

// end is the case name's nanoseconds per call since start, over calls calls.
func end(start span, name string, calls int) span {
	c := C.CString(name)
	C.hooks_stop(c)
	C.free(unsafe.Pointer(c))
	return per(start, float64(calls))
}

// must is v, failing the bench on err.
func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

// check fails the bench on err.
func check(err error) {
	if err != nil {
		panic(err)
	}
}

// sink holds what the loops sum, so the compiler cannot drop the calls.
var sink int

// createTrack makes a timed track named name on broadcast. It caches every group written to
// it until it closes, as the broadcast's pool, which nothing polls, evicts none, so each case
// that writes groups writes them to a track of its own, closed once it ends: a round holds
// one case's frames at a time instead of every case's, about 2 GB.
func createTrack(broadcast *net.BroadcastProducer, name string) *net.TrackProducer {
	micro := net.TimescaleMICRO()
	return must(broadcast.CreateTrack(name, must(net.TrackInfoDefault().WithTimescale(&micro))))
}

// subscribe subscribes to track.
func subscribe(ctx context.Context, track *net.TrackProducer) *net.TrackSubscriber {
	consumer := must(track.Consume())
	defer consumer.Close()
	return must(consumer.Subscribe(ctx, nil))
}

// throughput writes groups of 100 frames of size bytes, reading each back and touching its
// payload's first byte, in about 64 MiB and at least 300 frames: megabytes a wall and a
// CPU second. Each group starts at the next of micros, which stamps its frames.
func throughput(ctx context.Context, broadcast *net.BroadcastProducer, micros *uint64, size int) span {
	count := min(max((64<<20)/(size*frames), 3), 2000)
	frame := rt.NewBytes(make([]byte, size))
	name := fmt.Sprintf("throughput[%d]", size)
	track := createTrack(broadcast, name)
	defer track.Close()
	subscriber := subscribe(ctx, track)
	defer subscriber.Close()
	start := begin()
	for range count {
		at := must(net.TimestampFromMicros(*micros))
		*micros++
		group := must(track.AppendGroup(at))
		reader := must(subscriber.RecvGroup(ctx))
		for range frames {
			check(group.WriteFrame(at, frame))
			read := must(reader.ReadFrame(ctx))
			sink += int(must(read.PayloadGet()).At(0))
			read.Close()
		}
		reader.Close()
		must(group.Finish()).Close()
	}
	ns := end(start, name, count*frames*size)
	return span{1e3 / ns.wall, 1e3 / ns.cpu}
}

// pendingContext reports only after the binding polls pending with a real waker,
// like the watched context in the future correctness tests. The writer cannot
// race the initial poll. It is never cancelled, so Done still returns nil.
type pendingContext struct {
	context.Context
	parked chan struct{}
	waits  int
}

func (c *pendingContext) Done() <-chan struct{} {
	c.waits++
	c.parked <- struct{}{}
	return nil
}

// concurrent makes each of calls n times on a goroutine of its own, all at once: wall
// nanoseconds per call on one goroutine, and CPU nanoseconds per call.
func concurrent(calls []func() int) span {
	var ready, done sync.WaitGroup
	gate := make(chan struct{})
	sums := make([]int, len(calls))
	for i, call := range calls {
		ready.Add(1)
		done.Add(1)
		go func() {
			defer done.Done()
			sum := 0
			ready.Done()
			<-gate
			for range n {
				sum += call()
			}
			sums[i] = sum
		}()
	}
	ready.Wait()
	start := now()
	close(gate)
	done.Wait()
	ns := per(start, float64(n))
	for _, sum := range sums {
		sink += sum
	}
	return span{ns.wall, ns.cpu / float64(len(calls))}
}

type result struct {
	name  string
	value span
}

func round(measured bool) []result {
	var out []result
	broadcast := must(net.NewBroadcastInfo().Produce())
	track := createTrack(broadcast, "bench")
	frame := rt.NewBytes(make([]byte, 100))

	start := begin()
	for range n {
		if must(track.IsClosed()) {
			sink++
		}
	}
	out = append(out, result{"call", end(start, "call", n)})

	// Groups are keyed by their start, which must rise, so each starts at the next of
	// micros, the time its frames are stamped at.
	var micros uint64
	demanded := must(track.AppendGroup(must(net.TimestampFromMicros(micros))))
	micros++
	demand := must(demanded.Demand())
	start = begin()
	for range n {
		sink += int(must(demand.Start()))
	}
	out = append(out, result{"getter", end(start, "getter", n)})

	// The handle call and the getter from threads goroutines: on one shared handle, then on
	// a clone each, a handle of its own to the same value. Valgrind runs one
	// thread at a time, which contends for nothing, so it skips them.
	if !measured {
		isClosed := func(t *net.TrackProducer) func() int {
			return func() int {
				if must(t.IsClosed()) {
					return 1
				}
				return 0
			}
		}
		sequence := func(d *net.GroupDemand) func() int {
			return func() int { return int(must(d.Start())) }
		}
		var sharedCalls, ownCalls, sharedGetters, ownGetters []func() int
		var clones []io.Closer
		for range threads {
			t := must(track.Clone())
			d := must(demand.Clone())
			clones = append(clones, t, d)
			sharedCalls = append(sharedCalls, isClosed(track))
			ownCalls = append(ownCalls, isClosed(t))
			sharedGetters = append(sharedGetters, sequence(demand))
			ownGetters = append(ownGetters, sequence(d))
		}
		out = append(out, result{"shared:call", concurrent(sharedCalls)})
		out = append(out, result{"own:call", concurrent(ownCalls)})
		out = append(out, result{"shared:getter", concurrent(sharedGetters)})
		out = append(out, result{"own:getter", concurrent(ownGetters)})
		for _, clone := range clones {
			clone.Close()
		}
	}
	demand.Close()
	must(demanded.Finish()).Close()

	start = begin()
	for range n {
		if must(track.Largest()) != nil {
			sink++
		}
	}
	out = append(out, result{"record", end(start, "record", n)})

	start = begin()
	for range n {
		must(track.Info()).Close()
	}
	out = append(out, result{"object", end(start, "object", n)})

	// Each frame stamped through a fresh timestamp, as a caller holding a u64 must.
	track.Close()
	track = createTrack(broadcast, "stamped")
	start = begin()
	for range groups {
		group := must(track.AppendGroup(must(net.TimestampFromMicros(micros))))
		for range frames {
			check(group.WriteFrame(must(net.TimestampFromMicros(micros)), frame))
			micros++
		}
		must(group.Finish()).Close()
	}
	out = append(out, result{"stamped", end(start, "stamped", n)})

	track.Close()
	track = createTrack(broadcast, "write")
	start = begin()
	for range groups {
		at := must(net.TimestampFromMicros(micros))
		micros++
		group := must(track.AppendGroup(at))
		for range frames {
			check(group.WriteFrame(at, frame))
		}
		must(group.Finish()).Close()
	}
	out = append(out, result{"write", end(start, "write", n)})

	ctx := context.Background()

	// Each frame written, then read through a call whose future is ready at its first poll,
	// so it never waits.
	track.Close()
	track = createTrack(broadcast, "ready")
	subscriber := subscribe(ctx, track)
	var last *net.FrameFrame
	start = begin()
	for range groups {
		at := must(net.TimestampFromMicros(micros))
		micros++
		group := must(track.AppendGroup(at))
		reader := must(subscriber.RecvGroup(ctx))
		for range frames {
			check(group.WriteFrame(at, frame))
			if last != nil {
				last.Close()
			}
			last = must(reader.ReadFrame(ctx))
		}
		reader.Close()
		must(group.Finish()).Close()
	}
	out = append(out, result{"ready", end(start, "ready", n)})

	// Each read started on a goroutine before its frame is written, which the yield lets
	// block, and the write's wake resumes it.
	subscriber.Close()
	track.Close()
	track = createTrack(broadcast, "woken")
	subscriber = subscribe(ctx, track)
	start = begin()
	read := make(chan *net.FrameFrame)
	for range groups {
		at := must(net.TimestampFromMicros(micros))
		micros++
		group := must(track.AppendGroup(at))
		reader := must(subscriber.RecvGroup(ctx))
		for range frames {
			go func() { read <- must(reader.ReadFrame(ctx)) }()
			runtime.Gosched()
			check(group.WriteFrame(at, frame))
			(<-read).Close()
		}
		reader.Close()
		must(group.Finish()).Close()
	}
	out = append(out, result{"woken", end(start, "woken", n)})

	// One writer and the calling reader live for the whole case. Each write
	// waits until the read has pended with its waker registered.
	subscriber.Close()
	track.Close()
	track = createTrack(broadcast, "loop")
	subscriber = subscribe(ctx, track)
	start = begin()
	permits := make(chan struct{})
	pending := &pendingContext{Context: ctx, parked: permits}
	done := make(chan struct{})
	go func() {
		defer close(done)
		for range groups {
			at := must(net.TimestampFromMicros(micros))
			micros++
			group := must(track.AppendGroup(at))
			for range frames {
				<-permits
				check(group.WriteFrame(at, frame))
			}
			<-permits // Keep this group until its reader has consumed every frame.
			must(group.Finish()).Close()
		}
	}()
	for range groups {
		reader := must(subscriber.RecvGroup(ctx))
		for range frames {
			must(reader.ReadFrame(pending)).Close()
		}
		reader.Close()
		permits <- struct{}{}
	}
	<-done
	if pending.waits != n {
		panic("each loop read must pend exactly once")
	}
	out = append(out, result{"loop", end(start, "loop", n)})
	subscriber.Close()
	track.Close()

	for _, size := range sizes {
		out = append(out, result{fmt.Sprintf("mbps:%d", size), throughput(ctx, broadcast, &micros, size)})
	}

	// The last frame's 100 bytes, as a Bytes, and one of them read.
	start = begin()
	for range n {
		sink += int(must(last.PayloadGet()).At(0))
	}
	out = append(out, result{"payload", end(start, "payload", n)})
	last.Close()
	broadcast.Close()
	return out
}

// spike is bench/ffi/README.md's rs.* spike: each container as today's copied value, then
// as a handle a newtype object stands in for, in ns per op, per element for the sized cases.
func spike() []result {
	var out []result
	sum := 0
	record := func(name string, start span, calls int) {
		out = append(out, result{name, end(start, name, calls)})
	}

	var cur8 rt.Bytes
	start := begin()
	for i := 0; i < n; i++ {
		net.SpikeFillU8(&cur8, 100)
		sum += int(cur8.At(0))
	}
	record("rs:fill8:copy", start, n)
	v8 := net.NewSpikeVecU8()
	start = begin()
	for i := 0; i < n; i++ {
		check(net.SpikeFillU8In(v8, 100))
		sum += int(must(v8.Get(0)))
	}
	record("rs:fill8:handle", start, n)
	start = begin()
	for i := 0; i < n; i++ {
		check(net.SpikeFillU8In(v8, 100))
		sum += int(must(v8.ToVec()).At(0))
	}
	record("rs:fill8:bulk", start, n)
	v8.Close()

	var cur32 []uint32
	start = begin()
	for i := 0; i < n; i++ {
		net.SpikeFillU32(&cur32, 100)
		sum += int(cur32[0])
	}
	record("rs:fill32:copy", start, n)
	v32 := net.NewSpikeVecU32()
	start = begin()
	for i := 0; i < n; i++ {
		check(net.SpikeFillU32In(v32, 100))
		sum += int(must(v32.Get(0)))
	}
	record("rs:fill32:handle", start, n)
	start = begin()
	for i := 0; i < n; i++ {
		check(net.SpikeFillU32In(v32, 100))
		sum += int(must(v32.ToVec())[0])
	}
	record("rs:fill32:bulk", start, n)
	v32.Close()

	for _, l := range []int{10, 100, 10000} {
		reps := n / l
		prefix := fmt.Sprintf("rs:iter:%d", l)
		start = begin()
		for r := 0; r < reps; r++ {
			for _, x := range net.SpikeMakeU32(uint(l)) {
				sum += int(x)
			}
		}
		record(prefix+":list", start, reps*l)
		start = begin()
		for r := 0; r < reps; r++ {
			h := net.SpikeMakeU32Vec(uint(l))
			size := must(h.Len())
			for i := uint(0); i < size; i++ {
				sum += int(must(h.Get(i)))
			}
			h.Close()
		}
		record(prefix+":get", start, reps*l)
		start = begin()
		for r := 0; r < reps; r++ {
			h := net.SpikeMakeU32Vec(uint(l))
			for _, x := range must(h.ToVec()) {
				sum += int(x)
			}
			h.Close()
		}
		record(prefix+":bulk", start, reps*l)
	}

	for _, l := range []int{100, 10000} {
		reps := n / l
		start = begin()
		for r := 0; r < reps; r++ {
			v := net.SpikeMakeU32(uint(l))
			net.SpikeBumpU32(&v)
			sum += int(net.SpikeSumU32(v))
		}
		record(fmt.Sprintf("rs:pass:vec:%d:copy", l), start, reps*l)
		start = begin()
		for r := 0; r < reps; r++ {
			h := net.SpikeMakeU32Vec(uint(l))
			check(net.SpikeBumpU32Vec(h))
			sum += int(must(net.SpikeSumU32Vec(h)))
			h.Close()
		}
		record(fmt.Sprintf("rs:pass:vec:%d:handle", l), start, reps*l)
		start = begin()
		for r := 0; r < reps; r++ {
			m := net.SpikeMakeMap(uint(l))
			net.SpikeBumpMap(&m)
			sum += int(net.SpikeSumMap(m))
		}
		record(fmt.Sprintf("rs:pass:map:%d:copy", l), start, reps*l)
		start = begin()
		for r := 0; r < reps; r++ {
			h := net.SpikeMakeMapHandle(uint(l))
			check(net.SpikeBumpMapHandle(h))
			sum += int(must(net.SpikeSumMapHandle(h)))
			h.Close()
		}
		record(fmt.Sprintf("rs:pass:map:%d:handle", l), start, reps*l)
	}

	ctx := context.Background()
	batches := n / 32
	reader := net.NewSpikeReader(100)
	start = begin()
	for b := 0; b < batches; b++ {
		for _, f := range must(reader.ReadBatch(ctx, 32)) {
			sum += int(f.V1.At(0))
		}
	}
	record("rs:batch:owned", start, batches*32)
	batch := net.NewSpikeBatch()
	start = begin()
	for b := 0; b < batches; b++ {
		check(reader.ReadBatchInto(ctx, batch, 32))
		size := must(batch.Len())
		for i := uint(0); i < size; i++ {
			must(batch.Timestamp(i))
			sum += int(must(batch.Payload(i)).At(0))
		}
	}
	record("rs:batch:get", start, batches*32)
	start = begin()
	for b := 0; b < batches; b++ {
		check(reader.ReadBatchInto(ctx, batch, 32))
		for _, f := range must(batch.ToVec()) {
			sum += int(f.V1.At(0))
		}
	}
	record("rs:batch:bulk", start, batches*32)
	batch.Close()
	reader.Close()
	sink += sum
	return out
}

func main() {
	bench := C.CString("ffi/moq/bench/export.go::go")
	measured := bool(C.hooks_init(bench))
	C.free(unsafe.Pointer(bench))
	// Under Valgrind, one round, which prints nothing: swole counts each case.
	if measured {
		groups /= 10
		n = groups * frames
		round(true)
		spike()
		return
	}
	round(false)
	spike()
	for _, r := range append(round(false), spike()...) {
		fmt.Printf("%s\t%f\t%f\n", r.name, r.value.wall, r.value.cpu)
	}
}
