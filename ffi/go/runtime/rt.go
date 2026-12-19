// The runtime the generated packages share, after the generated code names the export's
// buffer as cBuf, its free as cBufFree, its waker as cWaker, woken and dropped by cWakerWake
// and cWakerDrop, and its callbacks into Go as goCall, goRelease, and goPoll: the handles
// objects own, the wakers Rust returns, and what Rust keeps of Go's. What every export
// shares, such as the bytes Rust returns, is the std package's, imported as std. Each
// generated package keeps its own copy of what converts its C types, which cgo makes its
// own, in ffi_cgo.go; it reaches this through Go's types alone.

// The holds a handle counts, one for its owner until closed and one per call, shifted
// past a bit set once closed, one set while a Close that may yet fail decides, and one set once
// calls contended for them, after which they hold it in slots_: in one word, so a call
// reads them all at once, and the count is below held_ only once no hold is left.
const (
	closed_  = 1
	bias_    = 2
	closing_ = 4
	held_    = 8
)

// Once calls contend for a handle's count, each holds it in a slot of slots_ instead, so
// goroutines sharing a handle write nothing in common. A close that would free the handle
// claims it closed first, then counts each hold it finds there, which lets go through the
// count, so the last to let go frees it: ffi/tests/hold.rs models this under loom.
const (
	// Set in a slot whose hold a close counted.
	revoked_ = 1
	// A cache line of slots to a column, which a goroutine's stack address picks, and a
	// row, which the handle's address picks: two goroutines in one column, or two handles
	// in one row on one goroutine, fall back to the count.
	slotRows_    = 8
	slotColumns_ = 256
)

// slots_ is the table, its columns on cache lines of their own.
var slots_ = func() []atomic.Uintptr {
	s := make([]atomic.Uintptr, (slotColumns_+1)*slotRows_)
	skip := (64 - uintptr(unsafe.Pointer(&s[0]))%64) % 64 / 8
	return s[skip : skip+slotColumns_*slotRows_]
}()

// fibonacci_ spreads an address's bits into a hash's top ones.
const fibonacci_ = 0x9E3779B97F4A7C15

// Slot_ is where a hold went: a slot of slots_, or nil for the count.
type Slot_ struct {
	p *atomic.Uintptr
}

// Handle_ is what an object owns, or is lent for a call: each call holds it, so it is
// freed only once no call does, and a call after Close returns std.ErrClosed. Close of one
// whose value Rust checks, which drop drops, drops the value as Rust's own drop does,
// failing while a call borrows it in Rust; of any other, it fails while a call holds it.
// For the generated packages, which share it: use none of it.
type Handle_ struct {
	root  Roots_
	raw   unsafe.Pointer
	state atomic.Int64
	// Nil for a handle Rust lends, which it frees itself.
	free func(unsafe.Pointer)
	// Non-nil for an owned one of a value Rust checks: it drops the value, then, given a
	// state, frees the handle too if the drop passed, storing closed_ to the state once the
	// drop can no longer fail.
	drop func(raw, state unsafe.Pointer) error
	name string
	// The nursery an owned handle was returned into, and its slot there.
	nursery *nursery_
	slot    int
	// What frees an owned handle once the GC collects its object, from when it leaves its
	// nursery still open.
	cleanup runtime.Cleanup
}

// Init makes h a handle of raw, which free frees, or nil for one Rust lends, and drop
// drops the value of, or nil for one Rust does not check. The generated packages allocate
// it with the object owning it, which each call holding it then keeps reachable: so once
// the GC collects the object, no call holds the handle, and its cleanup frees it at once.
func (h *Handle_) Init(raw unsafe.Pointer, free func(unsafe.Pointer), drop func(raw, state unsafe.Pointer) error, name string) {
	h.raw, h.free, h.drop, h.name = raw, free, drop, name
	h.root.handle = h
	h.state.Store(held_)
}

// Own puts h, which Rust returned and its object owns, in a nursery of the latest
// returned, where a Close frees it without the GC's registration, which costs more than
// the rest of a return and close together. One that leaves it open, pushed out by later
// returns or with its nursery once the pool drops that, is registered then. For the
// generated packages.
func (h *Handle_) Own() {
	r, _ := nurseries_.Get().(*ring_)
	if r == nil {
		r = &ring_{n: new(nursery_)}
		runtime.AddCleanup(r, (*nursery_).flush, r.n)
	}
	r.n.push(h)
	nurseries_.Put(r)
}

// nurseries_ holds the ring each P returns its objects into; a GC drops an idle one.
var nurseries_ sync.Pool

// ring_ is what the pool holds of a nursery, which its handles point at: so its cleanup
// runs once the pool dropped it, whatever its handles do.
type ring_ struct {
	n *nursery_
}

// nurseryLen_ is how many of the latest objects returned a nursery holds: an object
// dropped unclosed is freed only once this many more were returned on its P, or the pool
// dropped its nursery, so it bounds what a dropped object keeps of Rust's.
const nurseryLen_ = 64

// nursery_ is the latest handles returned, oldest at next once full. Whichever comes first
// of a handle's Close and its eviction takes its slot, with a compare-and-swap.
type nursery_ struct {
	// Kept reachable while here, so an eviction can register them. Only the ring's holder
	// touches these two.
	held [nurseryLen_]*Handle_
	next int
	// Each slot's raw handle until closed or evicted, evicting_ while an eviction registers
	// it, else nil.
	raw [nurseryLen_]unsafe.Pointer
}

// evicting_ marks a slot whose eviction is registering its handle, which no raw handle is.
var evicting_ = unsafe.Pointer(new(byte))

func (n *nursery_) push(h *Handle_) {
	i := n.next
	n.next = (i + 1) % nurseryLen_
	if old := n.held[i]; old != nil {
		n.evict(i, old)
	}
	n.held[i] = h
	h.nursery, h.slot = n, i
	atomic.StorePointer(&n.raw[i], h.raw)
}

// evict registers h, in slot i, with the GC, unless a Close took the slot first. A Close
// meanwhile waits until it is registered, so it stops the cleanup.
func (n *nursery_) evict(i int, h *Handle_) {
	if !atomic.CompareAndSwapPointer(&n.raw[i], h.raw, evicting_) {
		return
	}
	h.cleanup = runtime.AddCleanup(h, h.free, h.raw)
	atomic.StorePointer(&n.raw[i], nil)
}

// flush registers each handle still open in n, once the pool dropped its ring, and lets go
// of them all, so none waits on the others to be collected while any keeps n.
func (n *nursery_) flush() {
	for i := range n.raw {
		// Loaded first, as push stores it after the handle.
		if raw := atomic.LoadPointer(&n.raw[i]); raw != nil && raw != evicting_ {
			n.evict(i, n.held[i])
		}
		n.held[i] = nil
	}
}

// leave takes h out of its nursery as it closes, before anything frees it, or else stops
// the cleanup its eviction registered: once, as only a close claims h.
func (h *Handle_) leave() {
	if n := h.nursery; n != nil {
		slot := &n.raw[h.slot]
		for {
			raw := atomic.LoadPointer(slot)
			if raw == h.raw && atomic.CompareAndSwapPointer(slot, raw, nil) {
				return
			}
			if raw != evicting_ && raw != h.raw {
				break
			}
			runtime.Gosched()
		}
	}
	h.cleanup.Stop()
}

// own registers h with the GC, as an eviction does, once a close that took it out of its
// nursery failed, leaving it open.
func (h *Handle_) own() {
	h.nursery = nil
	h.cleanup = runtime.AddCleanup(h, h.free, h.raw)
}

// Hold is the handle, held until Release takes the Slot_, or nil once closed.
func (h *Handle_) Hold() (unsafe.Pointer, Slot_) {
	if raw := h.Count(); raw != nil {
		return raw, Slot_{}
	}
	return h.Contend()
}

// Count is Hold's fast path, inlined into each call: the handle, held in the count until
// Uncount, unless calls contend for it or it is closed, when it is nil and Contend holds
// it instead.
func (h *Handle_) Count() unsafe.Pointer {
	if n := h.state.Load(); n&(closed_|bias_) == 0 && h.state.CompareAndSwap(n, n+held_) {
		return h.raw
	}
	return nil
}

// Contend is Hold once Count failed: in the table, unless another handle or goroutine has
// its slot, then in the count, after which later calls go to the table.
func (h *Handle_) Contend() (unsafe.Pointer, Slot_) {
	if h.state.Load()&bias_ != 0 {
		var here byte
		column := (uint64(uintptr(unsafe.Pointer(&here))) >> 11) * fibonacci_ >> 56
		s := &slots_[uintptr(column)*slotRows_+h.row()]
		key := h.key()
		if s.CompareAndSwap(0, key) {
			if h.state.Load()&closed_ == 0 {
				return h.raw, Slot_{s}
			}
			// A close claimed it meanwhile, and may have counted this hold.
			if !s.CompareAndSwap(key, 0) {
				s.Store(0)
				h.Uncount()
			}
			return nil, Slot_{}
		}
	}
	for {
		n := h.state.Load()
		if n&closed_ != 0 {
			return nil, Slot_{}
		}
		if h.state.CompareAndSwap(n, n+held_) {
			break
		}
	}
	// Count failed on an unbiased handle only as another call changed the count
	// meanwhile: later ones go to the table.
	if h.state.Load()&bias_ == 0 {
		h.state.Or(bias_)
	}
	return h.raw, Slot_{}
}

// key is what a slot holds for h: its address, which no other live handle has, and
// whose low bit is clear for revoked_.
func (h *Handle_) key() uintptr {
	return uintptr(unsafe.Pointer(h))
}

// row is h's row of slots_.
func (h *Handle_) row() uintptr {
	return uintptr((uint64(h.key()) >> 4) * fibonacci_ >> 61)
}

// Closed is the error a call returns once h is closed.
func (h *Handle_) Closed() error {
	return std.Closed_(h.name)
}

// Release gives up a call's hold, wherever Hold put it.
func (h *Handle_) Release(s Slot_) {
	if s.Counted() {
		h.Uncount()
	} else {
		h.Unlist(s)
	}
}

// Counted is whether a hold is in the count, for Uncount, or a slot, for Unlist.
func (s Slot_) Counted() bool {
	return s.p == nil
}

// Uncount gives up a hold in the count, small enough to inline.
func (h *Handle_) Uncount() {
	if h.state.Add(-held_) < held_ && h.free != nil {
		h.free(h.raw)
	}
}

// Unlist gives up a hold in a slot, or in the count once a close counted it.
func (h *Handle_) Unlist(s Slot_) {
	if s.p.Swap(0) != h.key() {
		h.Uncount()
	}
}

// Close closes h as Handle_ says; again, it does nothing.
func (h *Handle_) Close() error {
	if h.drop != nil {
		return h.closeChecked()
	}
	for {
		n := h.state.Load()
		// Another Close is deciding: wait for its outcome, which may leave h open.
		if n&closing_ != 0 {
			runtime.Gosched()
			continue
		}
		if n&closed_ != 0 {
			return nil
		}
		if n&^bias_ != held_ {
			return std.Check_(h.name, "a handle is already borrowed", 3)
		}
		if h.state.CompareAndSwap(n, n|closed_|closing_) {
			break
		}
	}
	// Claimed closed, so a call holding it in the table after this finds it closed, and
	// one before is in the table. A call that left the table finding it closed held
	// nothing, so the count is still the owner's alone.
	if h.listed() {
		h.state.And(^(closed_ | closing_))
		return std.Check_(h.name, "a handle is already borrowed", 3)
	}
	h.state.Store(closed_)
	h.leave()
	if h.free != nil {
		h.free(h.raw)
	}
	return nil
}

// closeChecked is Close of a handle whose value Rust checks.
func (h *Handle_) closeChecked() error {
	for {
		// Held by no call, as soon after its return: claimed closed so none starts, then the
		// value dropped and the handle freed in one crossing. A call meanwhile fails as
		// closed, as one racing any Close may. A drop that passed stored closed_ itself.
		if h.state.CompareAndSwap(held_, closed_|closing_) {
			h.leave()
			if err := h.drop(h.raw, unsafe.Pointer(&h.state)); err != nil {
				h.own()
				h.state.Store(held_)
				// Rust refused before draining what other threads left this one, which
				// may end the borrow that refused it: drained, it tries again.
				if cCloseDrain(h.raw) {
					continue
				}
				return err
			}
			return nil
		}
		n := h.state.Load()
		// Another Close is deciding: wait for its outcome, which may leave h open. Rust
		// clears closing_ once the drop can no longer fail, and runs none of the program's
		// code on the deciding thread before then, so a Close a Drop makes, from any
		// goroutine, finds h closed rather than waiting on itself. A home runs one queued
		// there only as it drains, which the wait does, for a callback on that home.
		if n&closing_ != 0 {
			cCloseDrain(nil)
			runtime.Gosched()
			continue
		}
		if n&closed_ != 0 {
			return nil
		}
		raw, s := h.Hold()
		if raw == nil {
			continue
		}
		err := h.drop(raw, nil)
		h.Release(s)
		if err != nil {
			return err
		}
		h.Moved()
		return nil
	}
}

// listed is whether a call holds h in the table.
func (h *Handle_) listed() bool {
	if h.state.Load()&bias_ == 0 {
		return false
	}
	key := h.key()
	for i := h.row(); i < uintptr(len(slots_)); i += slotRows_ {
		if slots_[i].Load() == key {
			return true
		}
	}
	return false
}

// Moved closes an owned handle a call moved the value out of, or Close dropped, freeing it
// once no call holds it.
func (h *Handle_) Moved() {
	h.abandon()
}

// abandon gives up the owner's hold, freeing it once no call holds it.
func (h *Handle_) abandon() {
	for {
		n := h.state.Load()
		// A Close is deciding: wait for its outcome, which may leave h open.
		if n&closing_ != 0 {
			runtime.Gosched()
			continue
		}
		if n&closed_ != 0 {
			return
		}
		if h.state.CompareAndSwap(n, n|closed_) {
			break
		}
	}
	h.leave()
	// Claimed closed, so each call holding it in the table did so before: count them.
	if h.state.Load()&bias_ != 0 {
		key := h.key()
		for i := h.row(); i < uintptr(len(slots_)); i += slotRows_ {
			if s := &slots_[i]; s.Load() == key {
				h.state.Add(held_)
				if !s.CompareAndSwap(key, key|revoked_) {
					h.state.Add(-held_)
				}
			}
		}
	}
	h.Uncount()
}

// End ends a lend, closing the handle, which Rust frees next: a call still holding it
// would reach the freed handle, so it panics, as Rust's own check fails once a call
// borrowed.
func (h *Handle_) End() {
	h.abandon()
	if h.state.Load()&^bias_ != closed_ {
		panic(h.name + ": a call still holds it when its lend ends")
	}
}

// returned_ holds a waker Rust returned, which it drops once the GC collects this.
type returned_ struct {
	raw cWaker
}

// LiftWaker_ is the waker at p, which Rust returned, as a func waking it through Rust
// until the GC collects the func. For the generated packages, whose wakers are each
// package's C type.
func LiftWaker_(p unsafe.Pointer) func() {
	r := &returned_{raw: *(*cWaker)(p)}
	runtime.AddCleanup(r, cWakerDrop, r.raw)
	return func() {
		cWakerWake(r.raw)
		// Not dropped while it wakes.
		runtime.KeepAlive(r)
	}
}

// give_ is v, kept for Rust in C memory until goRelease releases it.
func give_(v any) unsafe.Pointer {
	p := C.malloc(C.size_t(unsafe.Sizeof(cgo.Handle(0))))
	*(*cgo.Handle)(p) = cgo.NewHandle(v)
	return p
}

// given_ is what give_ kept.
func given_(p unsafe.Pointer) any {
	return (*(*cgo.Handle)(p)).Value()
}

// release_ lets go of what give_ kept, closing it if it is an io.Closer.
func release_(p unsafe.Pointer) {
	h := *(*cgo.Handle)(p)
	v := h.Value()
	h.Delete()
	C.free(p)
	if closer, ok := v.(io.Closer); ok {
		closer.Close()
	}
}

// GoCall_ is the C function calling what give_ kept as a func(), GoRelease_ the one
// releasing it, and GoPoll_ the one polling what Pollable_ made, for the generated
// packages' wakers, tables, and futures.
func GoCall_() unsafe.Pointer {
	return unsafe.Pointer(goCall)
}

func GoRelease_() unsafe.Pointer {
	return unsafe.Pointer(goRelease)
}

func GoPoll_() unsafe.Pointer {
	return unsafe.Pointer(goPoll)
}

// GoRead_ and GoSeek_ are the C functions reading and seeking what Reader_ made.
func GoRead_() unsafe.Pointer {
	return unsafe.Pointer(goRead)
}

func GoSeek_() unsafe.Pointer {
	return unsafe.Pointer(goSeek)
}

// Reader_ is r as a reader Rust reads and seeks during a call. For the generated packages:
// use none of it.
func Reader_(r io.ReadSeeker) any {
	if r == nil {
		panic("a nil io.ReadSeeker")
	}
	return &reader_{r: r}
}

// reader_ is a Go reader Rust reads and seeks one call at a time, as Rust's Read and Seek.
type reader_ struct {
	r io.ReadSeeker
	// What a read returned beside bytes, which the next read returns: Rust takes a read's
	// bytes or its error, never both.
	err error
}

// read is a read as Rust's: none only at the end, which a Go read marks with io.EOF.
func (r *reader_) read(p []byte) (int, error) {
	if err := r.err; err != nil {
		r.err = nil
		return 0, err
	}
	if len(p) == 0 {
		return 0, nil
	}
	// A Go read of none without an error did nothing, so it reads again, as bufio does,
	// until it gives up.
	for range 100 {
		n, err := r.r.Read(p)
		switch {
		case n > 0:
			if err != io.EOF {
				r.err = err
			}
			return n, nil
		case err == io.EOF:
			return 0, nil
		case err != nil:
			return 0, err
		}
	}
	return 0, io.ErrNoProgress
}

// seek is a seek as Rust's, whose offset from the start is offset's bits, unsigned.
func (r *reader_) seek(offset int64, whence int) (uint64, error) {
	if whence == io.SeekStart && offset < 0 {
		s, ok := r.r.(std.StartSeeker)
		if !ok {
			return 0, errors.New("a seek past math.MaxInt64 of a reader that is no StartSeeker")
		}
		at, err := s.SeekStart(uint64(offset))
		if err != nil {
			return 0, err
		}
		r.err = nil
		return at, nil
	}
	at, err := r.r.Seek(offset, whence)
	if err != nil {
		return 0, err
	}
	if at < 0 {
		return 0, errors.New("a Go reader sought before its start")
	}
	// What a read returned beside bytes was where it read, which a seek leaves.
	r.err = nil
	return uint64(at), nil
}

// Pollable_ is run as a future Rust polls, under a context derived from parent, which
// closing also cancels. For the generated packages: use none of it.
func Pollable_(parent context.Context, run func(context.Context)) io.Closer {
	ctx, cancel := context.WithCancel(parent)
	return &pollable_{run: run, ctx: ctx, cancel: cancel}
}

// pollable_ is a Go function Rust polls as a future, one poll at a time from any thread:
// its first poll runs it on a goroutine of its own, and once it returns, the waker of the
// latest poll is woken.
type pollable_ struct {
	run    func(context.Context)
	ctx    context.Context
	cancel context.CancelFunc
	mu     sync.Mutex
	// Whether a poll ran it, whether it returned, and whether the latest poll's waker is held.
	started, done, held bool
	waker               cWaker
	// For one PayloadPollable_ made, its outcome_, which its payload holds once done.
	outcome any
	// For one SlotPollable_ made, what sets its result in the slot a ready poll was lent.
	deliver func(slot unsafe.Pointer)
}

// SlotPollable_ is run as a future Rust polls, as Pollable_ makes it, whose ready poll hands
// its result and error to set, with the slot that poll was lent, which sets it there. A
// panic in run ends the program, as nothing awaits the poll to raise it in. For the
// generated packages: use none of it.
func SlotPollable_[T any](parent context.Context, run func(context.Context) (T, error), set func(unsafe.Pointer, T, error)) io.Closer {
	var value T
	var err error
	p := Pollable_(parent, func(ctx context.Context) {
		value, err = run(ctx)
	}).(*pollable_)
	p.deliver = func(slot unsafe.Pointer) {
		set(slot, value, err)
	}
	return p
}

// PayloadPollable_ is run as a future Rust polls, as Pollable_ makes it, whose payload is
// its result, or the panic that took its place, which PayloadOut_ raises again where Rust
// hands it back. For the generated packages: use none of it.
func PayloadPollable_[T any](parent context.Context, run func(context.Context) T) io.Closer {
	outcome := &outcome_[T]{}
	p := Pollable_(parent, func(ctx context.Context) {
		defer func() {
			// Nil only for runtime.Goexit, which never finishes the future, as before.
			if r := recover(); r != nil {
				outcome.panicked, outcome.panic = true, r
			}
		}()
		outcome.value = run(ctx)
	}).(*pollable_)
	p.outcome = outcome
	return p
}

// outcome_ is what a Go function Rust polls as a future of a payload produced: its value, or
// the panic that took its place. Its poll's mutex orders the goroutine's write before the
// poll that reads it.
type outcome_[T any] struct {
	value    T
	panicked bool
	panic    any
}

// result is its value, or its panic raised again.
func (o *outcome_[T]) result() T {
	if o.panicked {
		panic(o.panic)
	}
	return o.value
}

func (p *pollable_) poll(waker cWaker) bool {
	p.mu.Lock()
	if p.done {
		p.mu.Unlock()
		cWakerDrop(waker)
		return true
	}
	old, had := p.waker, p.held
	p.waker, p.held = waker, true
	if !p.started {
		p.started = true
		go p.finish()
	}
	p.mu.Unlock()
	if had {
		cWakerDrop(old)
	}
	return false
}

// finish runs it, unless its context is done first, then wakes the latest poll's waker.
// Once its context is done, by the caller or by Rust dropping it, it ends unfinished:
// Rust never sees it done, so a call the caller cancelled reports the caller's error.
func (p *pollable_) finish() {
	if p.ctx.Err() == nil {
		p.run(p.ctx)
	}
	if p.ctx.Err() != nil {
		return
	}
	p.mu.Lock()
	p.done = true
	waker, had := p.waker, p.held
	p.held = false
	p.mu.Unlock()
	if had {
		cWakerWake(waker)
		cWakerDrop(waker)
	}
}

// Close cancels its context, once Rust drops it, and drops the waker it holds.
func (p *pollable_) Close() error {
	p.cancel()
	p.mu.Lock()
	waker, had := p.waker, p.held
	p.held = false
	p.mu.Unlock()
	if had {
		cWakerDrop(waker)
	}
	return nil
}

// Raw_ carries std_ref across cgo packages. Addresses stay opaque, including
// dangling pointers Rust uses for empty slices.
type Raw_ struct {
	Ptr, Len, Node uintptr
	Epoch          uint64
}

// Roots_ keeps the owners of a derived loan reachable until its last use.
type Roots_ struct {
	handle  *Handle_
	parents []*Roots_
}

// Join_ shares the common single lender without allocating.
func Join_(roots ...*Roots_) *Roots_ {
	if len(roots) == 1 {
		return roots[0]
	}
	if len(roots) == 0 {
		return nil
	}
	return &Roots_{parents: roots}
}

// Rust checks object drops itself. Conversion storage has only a free
// function, so count each call through a derived loan against its Close.
// Use the count even under contention to release a tree without a slot list.
func (r *Roots_) hold() error {
	if r == nil {
		return nil
	}
	if h := r.handle; h != nil && h.drop == nil {
		for {
			n := h.state.Load()
			if n&closed_ != 0 {
				return h.Closed()
			}
			if h.state.CompareAndSwap(n, n+held_) {
				return nil
			}
		}
	}
	for i, parent := range r.parents {
		if err := parent.hold(); err != nil {
			for _, held := range r.parents[:i] {
				held.release()
			}
			return err
		}
	}
	return nil
}

func (r *Roots_) release() {
	if r == nil {
		return
	}
	if h := r.handle; h != nil && h.drop == nil {
		h.Uncount()
	}
	for _, parent := range r.parents {
		parent.release()
	}
}

// Ref is a checked shared Rust borrow. Copies refer to the same loan.
type Ref[T any] struct {
	_     [0]*T
	raw   Raw_
	owner *Handle_
	roots *Roots_
}

// RefMut is a checked exclusive Rust borrow. Rust rejects overlapping uses.
type RefMut[T any] struct{ ref Ref[T] }

// AsRef reborrows the same loan for a shared call.
func (r RefMut[T]) AsRef() Ref[T] {
	v := r.ref
	if v.owner != nil {
		v.raw.Epoch = 0
	}
	return v
}

// Roots_ returns the owners a derived borrow must keep alive.
func (r Ref[T]) Roots_() *Roots_ { return r.roots }

// Borrow_ wraps a loan returned by Rust.
func Borrow_[T any](raw Raw_, roots *Roots_) Ref[T] {
	return Ref[T]{raw: raw, roots: roots}
}

// Exclusive_ wraps an exclusive loan returned by Rust.
func Exclusive_[T any](r Ref[T]) RefMut[T] { return RefMut[T]{ref: r} }

// Owner_ keeps the managed handle itself until each call acquires a hold.
func Owner_[T any](h *Handle_) Ref[T] {
	return Ref[T]{owner: h, roots: &h.root}
}

// Acquire_ checks a managed owner before constructing its call-scoped std_ref.
func (r Ref[T]) Acquire_() (Raw_, Slot_, error) {
	if r.owner == nil {
		if r.raw.Ptr == 0 {
			return Raw_{}, Slot_{}, std.ErrClosed
		}
		return r.raw, Slot_{}, r.roots.hold()
	}
	p, s := r.owner.Hold()
	if p == nil {
		return Raw_{}, s, r.owner.Closed()
	}
	if r.raw.Ptr != 0 {
		return r.raw, s, nil
	}
	return Raw_{Ptr: uintptr(p)}, s, nil
}

// Acquire_ preserves the kind of a derived loan.
func (r RefMut[T]) Acquire_() (Raw_, Slot_, error) {
	raw, s, err := r.ref.Acquire_()
	if r.ref.owner != nil {
		raw.Epoch = 1
	}
	return raw, s, err
}

// Release_ ends a call's hold and keeps all lenders reachable through it.
func (r Ref[T]) Release_(s Slot_) {
	if r.owner != nil {
		r.owner.Release(s)
	} else {
		r.roots.release()
	}
	runtime.KeepAlive(r.roots)
}

// Release_ ends a mutable call's hold.
func (r RefMut[T]) Release_(s Slot_) { r.ref.Release_(s) }

// Roots_ keeps the mutable loan's lenders reachable.
func (r RefMut[T]) Roots_() *Roots_ { return r.ref.roots }

// Slice distinguishes loans of Rust slices whose elements share one Go type.
type Slice[T, Target any] []T

// Arg is either a call-scoped view or a reusable Rust loan.
type Arg[T any] struct {
	view   T
	loan   Ref[T]
	isView bool
}

// View lends v for one synchronous call. Keep its storage unchanged through return.
func View[T any](v T) Arg[T] { return Arg[T]{view: v, isView: true} }

// Loan passes a checked shared reference in a view position.
func Loan[T any](r Ref[T]) Arg[T] { return Arg[T]{loan: r} }

// Parts_ exposes the two alternatives to generated code.
func (a Arg[T]) Parts_() (T, Ref[T], bool) { return a.view, a.loan, a.isView }

// LoanError carries Rust's borrowed Err without cloning it.
type LoanError[T any] struct{ Value T }

// Error identifies a borrowed Rust error.
func (LoanError[T]) Error() string { return "borrowed Rust error" }

// Storage_ owns a conversion into stable Rust storage.
func Storage_[T any](raw Raw_, p unsafe.Pointer, free func(unsafe.Pointer)) Ref[T] {
	h := new(Handle_)
	h.Init(p, free, nil, "loan")
	h.Own()
	return Ref[T]{raw: raw, owner: h, roots: &h.root}
}

// Close releases an owning conversion. Returned loans and object adapters own nothing.
func (r Ref[T]) Close() error {
	if r.owner != nil && r.raw.Ptr != 0 {
		return r.owner.Close()
	}
	return nil
}

// Close releases a mutable owning conversion.
func (r RefMut[T]) Close() error { return r.ref.Close() }
