package std

import (
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"math"
	"math/big"
	"net"
	"net/netip"
	"runtime"
	"strconv"
	"time"
	"unicode/utf8"
)

// StartSeeker is an io.ReadSeeker that also seeks to any offset from its start, as Rust's
// SeekFrom::Start takes a uint64, past the int64 an io.Seeker takes. Rust calls SeekStart
// only for an offset past math.MaxInt64; a reader without it fails that seek.
type StartSeeker interface {
	io.ReadSeeker
	SeekStart(offset uint64) (uint64, error)
}

// ErrInvalid is what a checked conversion returns, wrapped with what failed, for a value one
// type holds and the other does not: text that is not UTF-8, a rune that is not a Unicode
// scalar value, a zero for a NonZero, a Windows path that is not WTF-8, or a value outside
// the type converted to.
var ErrInvalid = errors.New("invalid")

type invalidError_ string

func (e invalidError_) Error() string {
	return string(e)
}

func (e invalidError_) Is(target error) bool {
	return target == ErrInvalid
}

// Invalid_ is the error, matching ErrInvalid, that what says. For the generated packages.
func Invalid_(what string) error {
	return invalidError_(what)
}

// Duration is Rust's Duration: whole seconds, and the nanoseconds past them, below a
// second. The zero Duration is zero, and == compares two.
type Duration struct {
	secs  uint64
	nanos uint32
}

// NewDuration is secs seconds and nanos nanoseconds, nanoseconds past a second carrying into
// the seconds as Rust's Duration::new does, failing past Rust's longest.
func NewDuration(secs uint64, nanos uint32) (Duration, error) {
	carry := uint64(nanos / 1e9)
	if secs > math.MaxUint64-carry {
		return Duration{}, Invalid_("a duration past Rust's longest")
	}
	return Duration{secs: secs + carry, nanos: nanos % 1e9}, nil
}

// DurationOf is d as Rust's Duration, failing on a negative one, which Rust's has none of.
func DurationOf(d time.Duration) (Duration, error) {
	if d < 0 {
		return Duration{}, Invalid_("a negative duration has no Rust Duration")
	}
	return Duration{secs: uint64(d / time.Second), nanos: uint32(d % time.Second)}, nil
}

// Secs is d's whole seconds.
func (d Duration) Secs() uint64 {
	return d.secs
}

// Nanos is d's nanoseconds past its whole seconds, below a second.
func (d Duration) Nanos() uint32 {
	return d.nanos
}

// Std is d as a time.Duration, failing past its longest, about 292 years.
func (d Duration) Std() (time.Duration, error) {
	if d.secs > uint64((math.MaxInt64-time.Duration(d.nanos))/time.Second) {
		return 0, Invalid_("a duration past time.Duration's longest")
	}
	return time.Duration(d.secs)*time.Second + time.Duration(d.nanos), nil
}

// U128 is Rust's u128: its high and its low 64 bits.
type U128 struct {
	Hi, Lo uint64
}

// U128Of is v as a U128, failing outside 0 through 2^128 - 1.
func U128Of(v *big.Int) (U128, error) {
	if v.Sign() < 0 || v.BitLen() > 128 {
		return U128{}, Invalid_("an int outside Rust's u128")
	}
	var b [16]byte
	v.FillBytes(b[:])
	return U128{Hi: binary.BigEndian.Uint64(b[:8]), Lo: binary.BigEndian.Uint64(b[8:])}, nil
}

// Big is v as a big.Int.
func (v U128) Big() *big.Int {
	var b [16]byte
	binary.BigEndian.PutUint64(b[:8], v.Hi)
	binary.BigEndian.PutUint64(b[8:], v.Lo)
	return new(big.Int).SetBytes(b[:])
}

// I128 is Rust's i128: the high and the low 64 bits of its two's complement.
type I128 struct {
	Hi int64
	Lo uint64
}

// i128Least_ is -2^127, Rust's i128::MIN.
var i128Least_ = new(big.Int).Neg(new(big.Int).Lsh(big.NewInt(1), 127))

// I128Of is v as an I128, failing outside -2^127 through 2^127 - 1.
func I128Of(v *big.Int) (I128, error) {
	// Bounded by comparison, since BitLen and FillBytes read only the magnitude.
	if v.Cmp(i128Least_) < 0 || v.Sign() >= 0 && v.BitLen() > 127 {
		return I128{}, Invalid_("an int outside Rust's i128")
	}
	bits := v
	if v.Sign() < 0 {
		// Its two's complement, 2^128 + v, of 128 bits for any v in range.
		bits = new(big.Int).Add(new(big.Int).Lsh(big.NewInt(1), 128), v)
	}
	var b [16]byte
	bits.FillBytes(b[:])
	return I128{Hi: int64(binary.BigEndian.Uint64(b[:8])), Lo: binary.BigEndian.Uint64(b[8:])}, nil
}

// Big is v as a big.Int.
func (v I128) Big() *big.Int {
	n := U128{Hi: uint64(v.Hi), Lo: v.Lo}.Big()
	if v.Hi < 0 {
		n.Sub(n, new(big.Int).Lsh(big.NewInt(1), 128))
	}
	return n
}

// NonZeroU128 is Rust's NonZero<u128>: a U128 that is never zero, which NonZeroU128Of
// checks. Its zero value is one, and == compares two.
type NonZeroU128 struct {
	// One less than the value, so the zero value is one.
	less U128
}

// NonZeroU128Of is v as a NonZeroU128, failing for zero.
func NonZeroU128Of(v U128) (NonZeroU128, error) {
	if v == (U128{}) {
		return NonZeroU128{}, Invalid_("a NonZero is zero")
	}
	return NonZeroU128Unchecked_(v), nil
}

// NonZeroU128Unchecked_ is v, which Rust made, so it is not zero. For the generated
// packages.
func NonZeroU128Unchecked_(v U128) NonZeroU128 {
	if v.Lo == 0 {
		v.Hi--
	}
	v.Lo--
	return NonZeroU128{v}
}

// Get is n's value.
func (n NonZeroU128) Get() U128 {
	v := n.less
	v.Lo++
	if v.Lo == 0 {
		v.Hi++
	}
	return v
}

// NonZeroI128 is Rust's NonZero<i128>: an I128 that is never zero, which NonZeroI128Of
// checks. Its zero value is one, and == compares two.
type NonZeroI128 struct {
	// One less than the value, wrapping, so the zero value is one.
	less U128
}

// NonZeroI128Of is v as a NonZeroI128, failing for zero.
func NonZeroI128Of(v I128) (NonZeroI128, error) {
	if v == (I128{}) {
		return NonZeroI128{}, Invalid_("a NonZero is zero")
	}
	return NonZeroI128Unchecked_(v), nil
}

// NonZeroI128Unchecked_ is v, which Rust made, so it is not zero. For the generated
// packages.
func NonZeroI128Unchecked_(v I128) NonZeroI128 {
	return NonZeroI128{NonZeroU128Unchecked_(U128{Hi: uint64(v.Hi), Lo: v.Lo}).less}
}

// Get is n's value.
func (n NonZeroI128) Get() I128 {
	v := NonZeroU128{n.less}.Get()
	return I128{Hi: int64(v.Hi), Lo: v.Lo}
}

// Option is Rust's Option<T> where Go's *T cannot stand in alone: inside another
// Option, as Option<Option<T>> is a *Option[T]. Its zero value is None.
type Option[T any] struct {
	value T
	some  bool
}

// Some is an Option holding v.
func Some[T any](v T) Option[T] {
	return Option[T]{value: v, some: true}
}

// None is an Option holding nothing.
func None[T any]() Option[T] {
	return Option[T]{}
}

// Get is o's value, and whether it holds one.
func (o Option[T]) Get() (T, bool) {
	return o.value, o.some
}

// IsSome is whether o holds a value.
func (o Option[T]) IsSome() bool {
	return o.some
}

// Result is Rust's Result<T, E> inside another value, which a call's own Result returns as
// an error instead; a () is a struct{}. Its zero value is an error of E's zero value.
type Result[T, E any] struct {
	value T
	err   E
	ok    bool
}

// Ok is a Result holding the value v.
func Ok[T, E any](v T) Result[T, E] {
	return Result[T, E]{value: v, ok: true}
}

// Err is a Result holding the error e.
func Err[T, E any](e E) Result[T, E] {
	return Result[T, E]{err: e}
}

// Value is r's value, and whether it holds one rather than an error.
func (r Result[T, E]) Value() (T, bool) {
	return r.value, r.ok
}

// Err is r's error, and whether it holds one rather than a value.
func (r Result[T, E]) Err() (E, bool) {
	return r.err, !r.ok
}

// IsOk is whether r holds a value rather than an error.
func (r Result[T, E]) IsOk() bool {
	return r.ok
}

// ErrUnit is the error a call returns once Rust returned the error (), which holds nothing
// more: Result<T, ()>'s.
var ErrUnit = errors.New("()")

// Str is Rust's text: a string that is UTF-8, which only StrOf makes of a Go string, so a
// call taking one checks nothing. The zero Str is empty, == compares two, and their bytes
// order them as Rust's does.
type Str struct {
	s string
}

// StrOf is s as Rust's text, failing unless it is UTF-8.
func StrOf(s string) (Str, error) {
	if !utf8.ValidString(s) {
		return Str{}, Invalid_("a string is not UTF-8")
	}
	return Str{s}, nil
}

// String is the text, which a Go string holds whole.
func (s Str) String() string {
	return s.s
}

// Str_ is s unchecked, as the generated packages lift text Rust made; use none of it. A Str
// that is not UTF-8 aborts the call that takes it.
func Str_(s string) Str {
	return Str{s}
}

// Path is a Rust path: a string of any bytes, but on Windows only WTF-8, which only PathOf
// makes of a Go string, so a call taking one checks nothing. The zero Path is empty, and ==
// compares two by their bytes, where Rust's compares their components.
type Path struct {
	// Named apart from Str's, or Go would convert one to the other unchecked.
	path string
}

// PathOf is s as a Rust path, failing on Windows unless it is WTF-8, which any path the os
// package returns is, and nowhere else.
func PathOf(s string) (Path, error) {
	if runtime.GOOS == "windows" && !wtf8_(s) {
		return Path{}, Invalid_("a path is not WTF-8, as a Windows path is")
	}
	return Path{s}, nil
}

// String is the path, which a Go string holds whole.
func (p Path) String() string {
	return p.path
}

// Path_ is s unchecked, as the generated packages lift a path Rust made; use none of it. A
// Windows Path that is not WTF-8 aborts the call that takes it.
func Path_(s string) Path {
	return Path{s}
}

// wtf8_ is whether s is WTF-8: UTF-8 but for a surrogate alone, never a lead and a trail
// together, which WTF-8 writes as the scalar they make.
func wtf8_(s string) bool {
	if utf8.ValidString(s) {
		return true
	}
	lead := false
	for i := 0; i < len(s); {
		if r, n := utf8.DecodeRuneInString(s[i:]); r != utf8.RuneError || n != 1 {
			i, lead = i+n, false
			continue
		}
		if i+3 > len(s) || s[i] != 0xED || s[i+1] < 0xA0 || s[i+1] > 0xBF || s[i+2] < 0x80 || s[i+2] > 0xBF {
			return false
		}
		trail := s[i+1] >= 0xB0
		if trail && lead {
			return false
		}
		i, lead = i+3, !trail
	}
	return true
}

// StaticStr opts into permanent interning in each receiving library.
type StaticStr struct{ text Str }

// NewStaticStr wraps checked text for interning.
func NewStaticStr(text Str) StaticStr { return StaticStr{text} }

// StaticStrOf checks UTF-8 before opting into interning.
func StaticStrOf(text string) (StaticStr, error) {
	s, err := StrOf(text)
	return NewStaticStr(s), err
}

// String returns the immutable text.
func (s StaticStr) String() string { return s.text.String() }

// StaticBytes holds an immutable snapshot for permanent interning.
type StaticBytes struct{ data string }

// NewStaticBytes copies data before any library sees it.
func NewStaticBytes(data []byte) StaticBytes { return StaticBytes{string(data)} }

// Data returns the snapshot as an immutable byte string.
func (b StaticBytes) Data() string { return b.data }

// Scalar is Rust's char: a Unicode scalar value, which only ScalarOf makes of a rune. The
// zero Scalar is U+0000.
type Scalar struct {
	r rune
}

// ScalarOf is r as Rust's char, failing unless it is a Unicode scalar value.
func ScalarOf(r rune) (Scalar, error) {
	if !utf8.ValidRune(r) {
		return Scalar{}, Invalid_("a rune is not a Unicode scalar value")
	}
	return Scalar{r}, nil
}

// Rune is the scalar's rune.
func (c Scalar) Rune() rune {
	return c.r
}

func (c Scalar) String() string {
	return string(c.r)
}

// Scalar_ is r unchecked, as the generated packages lift a char Rust made; use none of it. A
// Scalar that is no Unicode scalar value aborts the call that takes it.
func Scalar_(r rune) Scalar {
	return Scalar{r}
}

// Integer is each Go integer a Rust NonZero holds.
type Integer interface {
	~uint8 | ~uint16 | ~uint32 | ~uint64 | ~uint | ~int8 | ~int16 | ~int32 | ~int64 | ~int
}

// NonZero is Rust's NonZero: an integer that is never zero, which only NonZeroOf makes. It
// holds the integer's complement, so the zero NonZero, as a declared one is, holds T's every
// bit set, its maximum unsigned and -1 signed, and no NonZero holds zero. == compares two.
type NonZero[T Integer] struct {
	not T
}

// NonZeroOf is v as a NonZero, failing if it is zero.
func NonZeroOf[T Integer](v T) (NonZero[T], error) {
	if v == 0 {
		return NonZero[T]{}, Invalid_("a NonZero is zero")
	}
	return NonZero[T]{^v}, nil
}

// Get is the integer, never zero.
func (n NonZero[T]) Get() T {
	return ^n.not
}

func (n NonZero[T]) String() string {
	return fmt.Sprint(n.Get())
}

// Format formats the integer rather than the complement held: as text for %s and %q, and
// as any verb fmt has for an integer otherwise.
func (n NonZero[T]) Format(f fmt.State, verb rune) {
	switch verb {
	case 's', 'q':
		fmt.Fprintf(f, fmt.FormatString(f, verb), n.String())
	default:
		fmt.Fprintf(f, fmt.FormatString(f, verb), n.Get())
	}
}

// NonZero_ is v unchecked, as the generated packages lift a NonZero Rust made; use none of
// it. A NonZero of zero aborts the call that takes it.
func NonZero_[T Integer](v T) NonZero[T] {
	return NonZero[T]{^v}
}

// Ipv4Addr is Rust's Ipv4Addr: its octets, in network order.
type Ipv4Addr [4]byte

// Ipv4AddrOf is ip as an Ipv4Addr, failing unless it is IPv4.
func Ipv4AddrOf(ip netip.Addr) (Ipv4Addr, error) {
	if !ip.Is4() {
		return Ipv4Addr{}, Invalid_("an address that is not IPv4 has no Rust Ipv4Addr")
	}
	return ip.As4(), nil
}

// Netip is ip as a netip.Addr.
func (ip Ipv4Addr) Netip() netip.Addr {
	return netip.AddrFrom4(ip)
}

// Ipv6Addr is Rust's Ipv6Addr: its octets, in network order.
type Ipv6Addr [16]byte

// Ipv6AddrOf is ip as an Ipv6Addr, failing unless it is IPv6 without a zone, which Rust's
// has no room for.
func Ipv6AddrOf(ip netip.Addr) (Ipv6Addr, error) {
	if !ip.Is6() {
		return Ipv6Addr{}, Invalid_("an address that is not IPv6 has no Rust Ipv6Addr")
	}
	if ip.Zone() != "" {
		return Ipv6Addr{}, Invalid_("an IPv6 address with a zone has no Rust Ipv6Addr")
	}
	return ip.As16(), nil
}

// Netip is ip as a netip.Addr, IPv6 even where it maps IPv4.
func (ip Ipv6Addr) Netip() netip.Addr {
	return netip.AddrFrom16(ip)
}

// IpAddr is Rust's IpAddr: an Ipv4Addr or an Ipv6Addr. The zero IpAddr is IPv4's 0.0.0.0,
// and == compares two.
type IpAddr struct {
	v4  Ipv4Addr
	v6  Ipv6Addr
	is6 bool
}

// IpAddrFromV4 is ip as an IpAddr.
func IpAddrFromV4(ip Ipv4Addr) IpAddr {
	return IpAddr{v4: ip}
}

// IpAddrFromV6 is ip as an IpAddr.
func IpAddrFromV6(ip Ipv6Addr) IpAddr {
	return IpAddr{v6: ip, is6: true}
}

// IpAddrOf is ip as an IpAddr, of its family, failing on an invalid one or a zone, which
// Rust's has no room for.
func IpAddrOf(ip netip.Addr) (IpAddr, error) {
	if ip.Is4() {
		return IpAddrFromV4(ip.As4()), nil
	}
	if !ip.IsValid() {
		return IpAddr{}, Invalid_("an invalid address has no Rust IpAddr")
	}
	v6, err := Ipv6AddrOf(ip)
	if err != nil {
		return IpAddr{}, err
	}
	return IpAddrFromV6(v6), nil
}

// V4 is a's IPv4 address, if it is one.
func (a IpAddr) V4() (Ipv4Addr, bool) {
	return a.v4, !a.is6
}

// V6 is a's IPv6 address, if it is one.
func (a IpAddr) V6() (Ipv6Addr, bool) {
	return a.v6, a.is6
}

// Netip is a as a netip.Addr.
func (a IpAddr) Netip() netip.Addr {
	if a.is6 {
		return a.v6.Netip()
	}
	return a.v4.Netip()
}

// SocketAddrV4 is Rust's SocketAddrV4: an IPv4 address and a port.
type SocketAddrV4 struct {
	IP   Ipv4Addr
	Port uint16
}

// SocketAddrV4Of is a as a SocketAddrV4, failing unless it is IPv4.
func SocketAddrV4Of(a netip.AddrPort) (SocketAddrV4, error) {
	ip, err := Ipv4AddrOf(a.Addr())
	if err != nil {
		return SocketAddrV4{}, Invalid_("an address that is not IPv4 has no Rust SocketAddrV4")
	}
	return SocketAddrV4{IP: ip, Port: a.Port()}, nil
}

// Netip is a as a netip.AddrPort.
func (a SocketAddrV4) Netip() netip.AddrPort {
	return netip.AddrPortFrom(a.IP.Netip(), a.Port)
}

// SocketAddrV6 is Rust's SocketAddrV6: an IPv6 address, a port, a flow label, and the scope
// a link-local address is in, a zone's interface number, or 0 for none.
type SocketAddrV6 struct {
	IP       Ipv6Addr
	Port     uint16
	FlowInfo uint32
	ScopeID  uint32
}

// SocketAddrV6Of is a as a SocketAddrV6, failing unless it is IPv6 with no zone or one naming
// an interface, by its number or its name, which it holds as that interface's number.
func SocketAddrV6Of(a netip.AddrPort) (SocketAddrV6, error) {
	ip := a.Addr()
	if !ip.Is6() {
		return SocketAddrV6{}, Invalid_("an address that is not IPv6 has no Rust SocketAddrV6")
	}
	v := SocketAddrV6{IP: ip.As16(), Port: a.Port()}
	if zone := ip.Zone(); zone != "" {
		if id, err := strconv.ParseUint(zone, 10, 32); err == nil {
			v.ScopeID = uint32(id)
		} else if iface, err := net.InterfaceByName(zone); err == nil {
			v.ScopeID = uint32(iface.Index)
		} else {
			return SocketAddrV6{}, Invalid_("an IPv6 zone that names no interface: " + zone)
		}
	}
	return v, nil
}

// Netip is a as a netip.AddrPort, its scope a zone of its number, failing on a flow label,
// which netip has no room for.
func (a SocketAddrV6) Netip() (netip.AddrPort, error) {
	if a.FlowInfo != 0 {
		return netip.AddrPort{}, Invalid_("an IPv6 flow label has no netip form")
	}
	ip := a.IP.Netip()
	if a.ScopeID != 0 {
		ip = ip.WithZone(strconv.FormatUint(uint64(a.ScopeID), 10))
	}
	return netip.AddrPortFrom(ip, a.Port), nil
}

// SocketAddr is Rust's SocketAddr: a SocketAddrV4 or a SocketAddrV6. The zero SocketAddr is
// IPv4's 0.0.0.0, port 0, and == compares two.
type SocketAddr struct {
	v4  SocketAddrV4
	v6  SocketAddrV6
	is6 bool
}

// SocketAddrFromV4 is a as a SocketAddr.
func SocketAddrFromV4(a SocketAddrV4) SocketAddr {
	return SocketAddr{v4: a}
}

// SocketAddrFromV6 is a as a SocketAddr.
func SocketAddrFromV6(a SocketAddrV6) SocketAddr {
	return SocketAddr{v6: a, is6: true}
}

// SocketAddrOf is a as a SocketAddr, of its family, failing on an invalid one or a zone
// SocketAddrV6Of fails on.
func SocketAddrOf(a netip.AddrPort) (SocketAddr, error) {
	if a.Addr().Is4() {
		return SocketAddrFromV4(SocketAddrV4{IP: a.Addr().As4(), Port: a.Port()}), nil
	}
	if !a.Addr().IsValid() {
		return SocketAddr{}, Invalid_("an invalid address has no Rust SocketAddr")
	}
	v6, err := SocketAddrV6Of(a)
	if err != nil {
		return SocketAddr{}, err
	}
	return SocketAddrFromV6(v6), nil
}

// V4 is a's IPv4 socket address, if it is one.
func (a SocketAddr) V4() (SocketAddrV4, bool) {
	return a.v4, !a.is6
}

// V6 is a's IPv6 socket address, if it is one.
func (a SocketAddr) V6() (SocketAddrV6, bool) {
	return a.v6, a.is6
}

// Netip is a as a netip.AddrPort, failing as SocketAddrV6's does.
func (a SocketAddr) Netip() (netip.AddrPort, error) {
	if a.is6 {
		return a.v6.Netip()
	}
	return a.v4.Netip(), nil
}
