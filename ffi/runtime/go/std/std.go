// Package std is what every rust2 export's Go packages share, whatever its prefix, so two
// exports in one program agree on it: the errors a call returns, the bytes Rust returns,
// and Rust's standard types that Go has no lossless type for. It is pure Go: each export's
// runtime makes the cgo calls, and registers what frees and shares Rust's buffers through
// their owner's vtable, which serves a buffer of any export's library. Its module's major
// version is the std ABI, so no upgrade moves an export onto another ABI's.
package std

import (
	"errors"
	"sync/atomic"
	"unsafe"
)

// ABI is the number of the std ABI this package is, which each export's runtime checks its
// library against.
const ABI = 1

// buf_ is C's std_buf, as Rust returns it: its bytes, and its owner, which frees them.
type buf_ struct {
	ptr   unsafe.Pointer
	len   uintptr
	owner unsafe.Pointer
}

// owners_ is what an export's runtime registers to reach a buffer's owner's vtable, which
// only cgo can call.
type owners_ struct {
	// free frees the n std_bufs at bufs, each with an owner.
	free func(bufs unsafe.Pointer, n int)
	// share is a second owner of the bytes owner holds.
	share func(owner unsafe.Pointer) unsafe.Pointer
}

var registered_ atomic.Pointer[owners_]

// Owners_ registers how to free and share a buffer through its owner's vtable, which works
// for every export's buffers alike, so the first export's runtime to load serves them all.
// For the generated packages: use none of it.
func Owners_(free func(bufs unsafe.Pointer, n int), share func(owner unsafe.Pointer) unsafe.Pointer) {
	registered_.CompareAndSwap(nil, &owners_{free: free, share: share})
}

// owners is what a runtime registered, which it did as it loaded, before any call could
// return a buffer.
func owners() *owners_ {
	return registered_.Load()
}

// ErrClosed is what a call returns, wrapped with the object's type, once an object it takes
// is closed: by Close, by a call that moved it into Rust, or, for one Rust lent a callback,
// once that callback returned.
var ErrClosed = errors.New("closed")

// ErrBorrowed is what a call returns, wrapped with the function's name, once Rust's rules
// refuse a borrow it makes: of an object another call or future borrows in a way the
// borrow checker forbids beside it, or of one that is not Sync from a second thread.
var ErrBorrowed = errors.New("borrowed")

// Check_ is the error a call of what returns once Rust refuses it before running, saying
// message: given its std_status, or 0 for an item not on the library's target, which
// matches errors.ErrUnsupported. For the generated packages.
func Check_(what, message string, status int32) error {
	return checkError_{what, message, status}
}

type checkError_ struct {
	what    string
	message string
	status  int32
}

func (e checkError_) Error() string {
	return e.what + ": " + e.message
}

func (e checkError_) Is(target error) bool {
	switch e.status {
	case 0:
		return target == errors.ErrUnsupported
	// Moved out, or lent from a handle that since changed: closed either way.
	case 1, 6:
		return target == ErrClosed
	default:
		return target == ErrBorrowed
	}
}

// Closed_ is the error a call returns once the object name names is closed. For the
// generated packages.
func Closed_(name string) error {
	return closedError_{name}
}

type closedError_ struct {
	name string
}

func (e closedError_) Error() string {
	return e.name + " is closed"
}

func (e closedError_) Is(target error) bool {
	return target == ErrClosed
}
