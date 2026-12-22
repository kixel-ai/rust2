package std

import (
	"io"
	"runtime"
	"sync"
	"sync/atomic"
	"unsafe"
)

// view_ is the bytes buf points at, which C keeps.
func view_(buf buf_) []byte {
	if buf.len == 0 {
		return nil
	}
	return unsafe.Slice((*byte)(buf.ptr), int(buf.len))
}

// Bytes is bytes Rust returned, or a record holds. From lendFrom_ bytes they are Rust's
// buffer, read in place and freed only once the GC finds no Bytes, sub-view, or reader of
// it or of the buffers lent in its batch, so none reads freed memory; below it, a copy in
// Go's memory. No
// method lets Rust's memory out as a []byte but for a call of an io.Writer, which must not
// keep it. Read and WriteTo consume what they read, as bytes.Buffer's do; the rest leave
// it. The zero Bytes is empty.
type Bytes struct {
	// What frees Rust's buffer once unreachable, or nil for Go's memory or none.
	owner *bytesOwner_
	// Nil once empty, since Go's memory may not be pointed past its end.
	ptr unsafe.Pointer
	len int
}

// bytesOwner_ is what owns a batch of buffers Rust returned, freed once the GC collects it.
type bytesOwner_ struct {
	batch *lentBatch_
}

// lentBatch_ is buffers lent one after another, freed together by one cleanup, which costs
// far less than one each: up to 16, within lentBatchMax_ bytes but for one larger alone.
type lentBatch_ struct {
	bufs [16]buf_
	held int
	// How many of bufs are lent, stored after each so the cleanup reads them all.
	n atomic.Int32
}

// lentBatchMax_ is the most bytes a batch lends, which bounds what a Bytes kept long keeps
// of the others in its batch.
const lentBatchMax_ = 64 << 10

// lending_ holds the owner of the batch each P's lends join until it fills; a GC drops it.
var lending_ sync.Pool

// lentFreeing_ frees one batch at a time: Go runs cleanups on several goroutines, and all of
// them freeing at once contend for the C allocator's lock, which costs a lent buffer
// several times more.
var lentFreeing_ sync.Mutex

// NewBytes is b as Bytes, for a record passed in, holding b itself without a copy.
func NewBytes(b []byte) Bytes {
	if len(b) == 0 {
		return Bytes{}
	}
	return Bytes{ptr: unsafe.Pointer(unsafe.SliceData(b)), len: len(b)}
}

// view is what b reads, valid only while b's owner is reachable.
func (b Bytes) view() []byte {
	if b.len == 0 {
		return nil
	}
	return unsafe.Slice((*byte)(b.ptr), b.len)
}

// Len is how many bytes b holds.
func (b Bytes) Len() int {
	return b.len
}

// At is the byte at i, panicking out of range as a slice does.
func (b Bytes) At(i int) byte {
	v := b.view()[i]
	runtime.KeepAlive(b.owner)
	return v
}

// Slice is the bytes from i up to j, without a copy, keeping b's buffer alive while
// reachable; it panics out of range as a slice does.
func (b Bytes) Slice(i, j int) Bytes {
	_ = b.view()[i:j]
	if i == j {
		return Bytes{}
	}
	return Bytes{owner: b.owner, ptr: unsafe.Add(b.ptr, i), len: j - i}
}

// CopyTo copies b into dst, as copy does, returning how many bytes it copied.
func (b Bytes) CopyTo(dst []byte) int {
	n := copy(dst, b.view())
	runtime.KeepAlive(b.owner)
	return n
}

// Copy is a copy of b in Go's memory.
func (b Bytes) Copy() []byte {
	v := make([]byte, b.len)
	copy(v, b.view())
	runtime.KeepAlive(b.owner)
	return v
}

// Read reads into p what b holds, consuming it, and io.EOF once b is empty.
func (b *Bytes) Read(p []byte) (int, error) {
	if b.len == 0 {
		if len(p) == 0 {
			return 0, nil
		}
		return 0, io.EOF
	}
	n := copy(p, b.view())
	runtime.KeepAlive(b.owner)
	b.consume(n)
	return n, nil
}

// WriteTo writes w what b holds, without a copy, consuming what w took.
func (b *Bytes) WriteTo(w io.Writer) (int64, error) {
	if b.len == 0 {
		return 0, nil
	}
	n, err := w.Write(b.view())
	runtime.KeepAlive(b.owner)
	if n > b.len {
		panic("an io.Writer wrote more than it was given")
	}
	b.consume(n)
	if err == nil && b.len != 0 {
		err = io.ErrShortWrite
	}
	return int64(n), err
}

func (b *Bytes) consume(n int) {
	if n == b.len {
		*b = Bytes{}
		return
	}
	b.ptr = unsafe.Add(b.ptr, n)
	b.len -= n
}

// lendFrom_ is the size from which bytes Rust returns are lent rather than copied: below
// it, a copy with Rust's buffer freed at once costs less than a lent buffer, about 200 ns
// at any size.
const lendFrom_ = 512

// lentMax_ is the most bytes lent from Rust at once, freed or not. The GC sees none of
// them, so a program making little garbage of its own would never collect the Bytes
// holding them; past this, bytes are copied into Go's heap, whose garbage the GC does see.
const lentMax_ = 64 << 20

// lentHeld_ is the bytes lent from Rust and not yet freed.
var lentHeld_ atomic.Int64

// lends_ is whether n bytes Rust returned are lent rather than copied: from lendFrom_, and
// within lentMax_, which they then count against until freed. A call racing another past
// the limit may copy where it could have lent, never the reverse.
func lends_(n int64) bool {
	if n < lendFrom_ {
		return false
	}
	if lentHeld_.Add(n) <= lentMax_ {
		return true
	}
	lentHeld_.Add(-n)
	return false
}

// lend_ is the owner of the batch buf joins, which keeps it until the GC collects them.
func lend_(buf buf_) *bytesOwner_ {
	o, _ := lending_.Get().(*bytesOwner_)
	if o == nil || o.batch.held+int(buf.len) > lentBatchMax_ {
		o = &bytesOwner_{batch: new(lentBatch_)}
		runtime.AddCleanup(o, freeLent_, o.batch)
	}
	b := o.batch
	n := b.n.Load()
	b.bufs[n] = buf
	b.held += int(buf.len)
	b.n.Store(n + 1)
	if int(n)+1 < len(b.bufs) && b.held < lentBatchMax_ {
		lending_.Put(o)
	}
	return o
}

// freeLent_ frees a batch of buffers lends_ counted, uncounted first so none Rust dropped
// counts.
func freeLent_(b *lentBatch_) {
	n := b.n.Load()
	lentHeld_.Add(-int64(b.held))
	lentFreeing_.Lock()
	owners().free(unsafe.Pointer(&b.bufs[0]), int(n))
	lentFreeing_.Unlock()
}

// LiftBytes_ is the bytes of the std_buf at p, which Rust returned: copied, and whether the
// caller now frees Rust's buffer, unless it lends_ them in place until the GC frees their batch. A
// buffer with no owner is a view Rust lent a callback for its call, such as bytes inside
// an option inside another, which it frees once the call returns: always copied. For the
// generated packages, whose std_buf is each package's C type.
func LiftBytes_(p unsafe.Pointer) (Bytes, bool) {
	buf := *(*buf_)(p)
	if buf.owner == nil || !lends_(int64(buf.len)) {
		return NewBytes(append([]byte(nil), view_(buf)...)), buf.owner != nil
	}
	return Bytes{owner: lend_(buf), ptr: buf.ptr, len: int(buf.len)}, false
}

// BytesTake_ is what b reads as a buffer Rust takes: a second owner of Rust's buffer,
// sharing it without a copy, narrowed to b, or a nil owner for Go's memory, which C reads
// during the call and Rust copies. For the generated packages.
func BytesTake_(b Bytes) (unsafe.Pointer, int, unsafe.Pointer) {
	if b.owner == nil {
		return b.ptr, b.len, nil
	}
	owner := owners().share(b.raw())
	runtime.KeepAlive(b.owner)
	return b.ptr, b.len, owner
}

// raw is the owner of the buffer of Rust's that b reads, which b.owner keeps.
func (b Bytes) raw() unsafe.Pointer {
	// A Bytes of Rust's is one of its batch's buffers, or a range of one.
	batch := b.owner.batch
	p := uintptr(b.ptr)
	for _, buf := range batch.bufs[:batch.n.Load()] {
		start := uintptr(buf.ptr)
		if p >= start && p+uintptr(b.len) <= start+uintptr(buf.len) {
			return buf.owner
		}
	}
	panic("a Bytes of Rust's is in none of its batch's buffers")
}

// BytesLend_ is what b reads as a buffer Rust only reads during the call, sharing the owner
// it finds there itself, and what keeps that owner alive: both nil for Go's memory, which
// a call pins instead. For the generated packages.
func BytesLend_(b Bytes) (unsafe.Pointer, int, unsafe.Pointer, any) {
	if b.owner == nil {
		return b.ptr, b.len, nil, nil
	}
	return b.ptr, b.len, b.raw(), b.owner
}

// BytesBuf_ is what b reads, and what keeps it alive, nil for Go's memory, which a call
// pins instead. For the generated packages.
func BytesBuf_(b Bytes) (unsafe.Pointer, int, any) {
	if b.owner == nil {
		return b.ptr, b.len, nil
	}
	return b.ptr, b.len, b.owner
}
