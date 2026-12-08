// rust2-std's Dart types: what every rust2 export's Dart binding shares, whatever its
// library, so two exports in one program agree on them. `rust2_std.dart` exports what an
// app uses, and `ffi.dart` the C layouts and conversions a generated binding uses.

import 'dart:convert' as convert;
import 'dart:ffi' as ffi;
import 'dart:io' as io;
import 'dart:typed_data' as typed;

/// The std ABI these layouts are, `STD_ABI` in `rust2/std.h`: a binding checks its library
/// was built with it.
const stdAbi = 2;

/// Rust's `u64` or `usize`: an `int`'s 64 bits read unsigned, so it holds every value
/// exactly, at no cost over the `int`. Its operators compare unsigned, but as an extension
/// type it has the `int`'s own `toString`, signed: print [toBigInt] or [toRadixString].
extension type const U64.fromBits(int bits) {
  /// `value`, throwing a [RangeError] if negative.
  U64(int value) : bits = value {
    if (value < 0) throw RangeError.range(value, 0, null, 'value');
  }

  /// `value`, throwing a [RangeError] outside `u64`'s range.
  factory U64.fromBigInt(BigInt value) {
    if (value.isNegative || value.bitLength > 64) {
      throw RangeError("$value is out of range for Rust's u64");
    }
    return U64.fromBits(value.toSigned(64).toInt());
  }

  /// `u64::MAX`.
  static const max = U64.fromBits(-1);

  /// As an `int`, throwing a [RangeError] past its largest.
  int toInt() => bits >= 0 ? bits : throw RangeError("${toBigInt()} is past int's largest");

  BigInt toBigInt() => bits >= 0 ? BigInt.from(bits) : BigInt.from(bits).toUnsigned(64);

  /// Its digits in `radix`, unsigned.
  String toRadixString(int radix) {
    RangeError.checkValueInInterval(radix, 2, 36, 'radix');
    if (bits >= 0) return bits.toRadixString(radix);
    // Halved to fit `int`, so the quotient is at most one short.
    var q = ((bits >>> 1) ~/ radix) << 1;
    var r = bits - q * radix;
    if (r >= radix) {
      q++;
      r -= radix;
    }
    return '${q.toRadixString(radix)}${r.toRadixString(radix)}';
  }

  int compareTo(U64 other) => (bits ^ _sign).compareTo(other.bits ^ _sign);

  bool operator <(U64 other) => (bits ^ _sign) < (other.bits ^ _sign);
  bool operator <=(U64 other) => (bits ^ _sign) <= (other.bits ^ _sign);
  bool operator >(U64 other) => (bits ^ _sign) > (other.bits ^ _sign);
  bool operator >=(U64 other) => (bits ^ _sign) >= (other.bits ^ _sign);

  /// The sign bit, flipped to compare the bits unsigned as signed.
  static const _sign = -0x8000000000000000;
}

/// Rust's `Duration`: whole seconds, a `u64`, and the nanoseconds below one, so it holds
/// every value exactly, which a [Duration], of microseconds within `int`'s range, does not.
final class RustDuration implements Comparable<RustDuration> {
  final U64 secs;

  /// From 0 through 999999999.
  final int nanos;

  /// `secs` and `nanos`, throwing a [RangeError] unless `nanos` is below a second.
  RustDuration(this.secs, [this.nanos = 0]) {
    RangeError.checkValueInInterval(nanos, 0, 999999999, 'nanos');
  }

  const RustDuration._(this.secs, this.nanos);

  static const zero = RustDuration._(U64.fromBits(0), 0);

  /// `duration`, throwing an [ArgumentError] if negative.
  factory RustDuration.from(Duration duration) {
    final us = duration.inMicroseconds;
    if (us < 0) throw ArgumentError.value(duration, 'duration', 'is negative');
    return RustDuration._(U64.fromBits(us ~/ 1000000), us % 1000000 * 1000);
  }

  /// As a [Duration], throwing a [RangeError] where it holds part of a microsecond or is
  /// past the longest, 9223372036854.775807 seconds.
  Duration toDuration() {
    final s = secs.bits;
    if (nanos % 1000 != 0 || s < 0 || s > 9223372036854 || s == 9223372036854 && nanos > 775807000) {
      throw RangeError('$this is no Duration');
    }
    return Duration(microseconds: s * 1000000 + nanos ~/ 1000);
  }

  @override
  bool operator ==(Object other) => other is RustDuration && other.secs == secs && other.nanos == nanos;

  @override
  int get hashCode => Object.hash(secs.bits, nanos);

  @override
  int compareTo(RustDuration other) {
    final bySecs = secs.compareTo(other.secs);
    return bySecs != 0 ? bySecs : nanos.compareTo(other.nanos);
  }

  @override
  String toString() => '${secs.toRadixString(10)}.${nanos.toString().padLeft(9, '0')}s';

  void _put(StdDuration c) {
    c.secs = secs.bits;
    c.nanos = nanos;
  }

  static RustDuration _of(StdDuration c) => RustDuration._(U64.fromBits(c.secs), c.nanos);
}

/// Rust's `PathBuf`: the path's bytes as the OS holds them, which on Unix may be any, so
/// it holds every path exactly, which a [String] does not. On Windows they are WTF-8.
final class PathBuf {
  final typed.Uint8List _bytes;

  /// `path`'s UTF-8, throwing an [ArgumentError] where it holds a lone surrogate.
  PathBuf(String path) : _bytes = _utf8(path);

  /// The path of the OS's [bytes], copied, throwing an [ArgumentError] where one is not a
  /// byte or, on Windows, they are not WTF-8.
  PathBuf.fromBytes(List<int> bytes) : _bytes = _osPath(bytes);

  PathBuf._(this._bytes);

  /// Its bytes, which never change.
  typed.Uint8List get bytes => _bytes.asUnmodifiableView();

  /// As a [String], throwing a [FormatException] where it is not UTF-8.
  String toFilePath() => convert.utf8.decode(_bytes);

  @override
  bool operator ==(Object other) {
    if (other is! PathBuf || other._bytes.length != _bytes.length) return false;
    for (var i = 0; i < _bytes.length; i++) {
      if (other._bytes[i] != _bytes[i]) return false;
    }
    return true;
  }

  @override
  int get hashCode => Object.hashAll(_bytes);

  /// Its text, as Rust's `Path::display` shows it: what is not UTF-8 is replaced.
  @override
  String toString() => convert.utf8.decode(_bytes, allowMalformed: true);
}

/// Rust's `IpAddr`: an [Ipv4Addr] or an [Ipv6Addr].
sealed class IpAddr {
  const IpAddr._();

  /// `address`'s IP, throwing an [ArgumentError] for a Unix address, or an IPv6 one with a
  /// scope, which Rust's has none of.
  factory IpAddr.from(io.InternetAddress address) => switch (address.type) {
    io.InternetAddressType.IPv4 => Ipv4Addr.from(address),
    io.InternetAddressType.IPv6 => Ipv6Addr.from(address),
    _ => throw ArgumentError.value(address, 'address', 'is no IP address'),
  };

  /// Its bytes in network order: 4 of IPv4, or 16 of IPv6.
  typed.Uint8List get octets;

  io.InternetAddress toInternetAddress() => io.InternetAddress.fromRawAddress(octets);

  @override
  String toString() => toInternetAddress().address;

  static void _put(StdIpAddr c, IpAddr v) {
    switch (v) {
      case Ipv4Addr():
        c.v6 = false;
        v._put(c.ip.v4);
      case Ipv6Addr():
        c.v6 = true;
        v._put(c.ip.v6);
    }
  }

  static IpAddr _of(StdIpAddr c) => c.v6 ? Ipv6Addr._of(c.ip.v6) : Ipv4Addr._of(c.ip.v4);
}

/// The octets of `list`, which must be `n`, each from 0 through 255.
typed.Uint8List _ipOctets(List<int> list, int n) {
  if (list.length != n || list.any((b) => b < 0 || b > 255)) {
    throw ArgumentError.value(list, 'octets', 'are not $n bytes');
  }
  return typed.Uint8List.fromList(list);
}

/// The IP of `address` of the family `type`, throwing an [ArgumentError] for another.
typed.Uint8List _ipRaw(io.InternetAddress address, io.InternetAddressType type) {
  if (address.type != type) throw ArgumentError.value(address, 'address', 'is no $type address');
  // A scope shows only in its text.
  if (address.address.contains('%')) {
    throw ArgumentError.value(address, 'address', "has a scope, which Rust's IPv6 address has none of");
  }
  return address.rawAddress;
}

/// Rust's `Ipv4Addr`.
final class Ipv4Addr extends IpAddr {
  /// Its octets, the first highest.
  final int _bits;

  const Ipv4Addr._(this._bits) : super._();

  /// The address of `octets`, throwing an [ArgumentError] unless they are 4 bytes.
  factory Ipv4Addr.fromOctets(List<int> octets) => Ipv4Addr._(_ipWord(_ipOctets(octets, 4), 0, 4));

  /// `address`, throwing an [ArgumentError] unless it is IPv4.
  factory Ipv4Addr.from(io.InternetAddress address) =>
      Ipv4Addr._(_ipWord(_ipRaw(address, io.InternetAddressType.IPv4), 0, 4));

  @override
  typed.Uint8List get octets => typed.Uint8List(4)..buffer.asByteData().setUint32(0, _bits);

  @override
  bool operator ==(Object other) => other is Ipv4Addr && other._bits == _bits;

  @override
  int get hashCode => _bits.hashCode;

  void _put(StdIpv4Addr c) {
    final o = c.octets;
    for (var i = 0; i < 4; i++) {
      o[i] = _bits >>> (24 - 8 * i) & 0xff;
    }
  }

  static Ipv4Addr _of(StdIpv4Addr c) {
    final o = c.octets;
    return Ipv4Addr._(o[0] << 24 | o[1] << 16 | o[2] << 8 | o[3]);
  }
}

/// The big-endian word of `bytes`' `n` from `at`.
int _ipWord(typed.Uint8List bytes, int at, int n) {
  var word = 0;
  for (var i = at; i < at + n; i++) {
    word = word << 8 | bytes[i];
  }
  return word;
}

/// Rust's `Ipv6Addr`.
final class Ipv6Addr extends IpAddr {
  /// Its first 8 octets and its last, each word's first highest.
  final int _hi, _lo;

  const Ipv6Addr._(this._hi, this._lo) : super._();

  factory Ipv6Addr._bytes(typed.Uint8List bytes) => Ipv6Addr._(_ipWord(bytes, 0, 8), _ipWord(bytes, 8, 8));

  /// The address of `octets`, throwing an [ArgumentError] unless they are 16 bytes.
  factory Ipv6Addr.fromOctets(List<int> octets) => Ipv6Addr._bytes(_ipOctets(octets, 16));

  /// `address`, throwing an [ArgumentError] unless it is IPv6 with no scope.
  factory Ipv6Addr.from(io.InternetAddress address) => Ipv6Addr._bytes(_ipRaw(address, io.InternetAddressType.IPv6));

  @override
  typed.Uint8List get octets => typed.Uint8List(16)
    ..buffer.asByteData().setUint64(0, _hi)
    ..buffer.asByteData().setUint64(8, _lo);

  @override
  bool operator ==(Object other) => other is Ipv6Addr && other._hi == _hi && other._lo == _lo;

  @override
  int get hashCode => Object.hash(_hi, _lo);

  void _put(StdIpv6Addr c) {
    final o = c.octets;
    for (var i = 0; i < 8; i++) {
      o[i] = _hi >>> (56 - 8 * i) & 0xff;
      o[i + 8] = _lo >>> (56 - 8 * i) & 0xff;
    }
  }

  static Ipv6Addr _of(StdIpv6Addr c) {
    final o = c.octets;
    var hi = 0, lo = 0;
    for (var i = 0; i < 8; i++) {
      hi = hi << 8 | o[i];
      lo = lo << 8 | o[i + 8];
    }
    return Ipv6Addr._(hi, lo);
  }
}

/// Rust's `SocketAddr`: a [SocketAddrV4] or a [SocketAddrV6].
sealed class SocketAddr {
  const SocketAddr._();

  /// `ip` at `port`, which IPv6 has with no flow label or scope, throwing a [RangeError]
  /// for a port past 65535.
  factory SocketAddr(IpAddr ip, int port) => switch (ip) {
    Ipv4Addr() => SocketAddrV4(ip, port),
    Ipv6Addr() => SocketAddrV6(ip, port),
  };

  IpAddr get ip;
  int get port;

  static void _put(StdSocketAddr c, SocketAddr v) {
    switch (v) {
      case SocketAddrV4():
        c.v6 = false;
        v._put(c.addr.v4);
      case SocketAddrV6():
        c.v6 = true;
        v._put(c.addr.v6);
    }
  }

  static SocketAddr _of(StdSocketAddr c) => c.v6 ? SocketAddrV6._of(c.addr.v6) : SocketAddrV4._of(c.addr.v4);
}

/// Rust's `SocketAddrV4`.
final class SocketAddrV4 extends SocketAddr {
  @override
  final Ipv4Addr ip;
  @override
  final int port;

  /// `ip` at `port`, throwing a [RangeError] for a port past 65535.
  SocketAddrV4(this.ip, this.port) : super._() {
    RangeError.checkValueInInterval(port, 0, 0xffff, 'port');
  }

  const SocketAddrV4._(this.ip, this.port) : super._();

  @override
  bool operator ==(Object other) => other is SocketAddrV4 && other.ip == ip && other.port == port;

  @override
  int get hashCode => Object.hash(ip, port);

  @override
  String toString() => '$ip:$port';

  void _put(StdSocketAddrV4 c) {
    ip._put(c.ip);
    c.port = port;
  }

  static SocketAddrV4 _of(StdSocketAddrV4 c) => SocketAddrV4._(Ipv4Addr._of(c.ip), c.port);
}

/// Rust's `SocketAddrV6`.
final class SocketAddrV6 extends SocketAddr {
  @override
  final Ipv6Addr ip;
  @override
  final int port;

  /// Its flow label.
  final int flowinfo;
  final int scopeId;

  /// `ip` at `port`, throwing a [RangeError] for a port past 65535, or a flow label or
  /// scope past `u32`'s range.
  SocketAddrV6(this.ip, this.port, {this.flowinfo = 0, this.scopeId = 0}) : super._() {
    RangeError.checkValueInInterval(port, 0, 0xffff, 'port');
    RangeError.checkValueInInterval(flowinfo, 0, 0xffffffff, 'flowinfo');
    RangeError.checkValueInInterval(scopeId, 0, 0xffffffff, 'scopeId');
  }

  const SocketAddrV6._(this.ip, this.port, this.flowinfo, this.scopeId) : super._();

  @override
  bool operator ==(Object other) =>
      other is SocketAddrV6 &&
      other.ip == ip &&
      other.port == port &&
      other.flowinfo == flowinfo &&
      other.scopeId == scopeId;

  @override
  int get hashCode => Object.hash(ip, port, flowinfo, scopeId);

  @override
  String toString() => scopeId == 0 ? '[$ip]:$port' : '[$ip%$scopeId]:$port';

  void _put(StdSocketAddrV6 c) {
    ip._put(c.ip);
    c.port = port;
    c.flowinfo = flowinfo;
    c.scopeId = scopeId;
  }

  static SocketAddrV6 _of(StdSocketAddrV6 c) => SocketAddrV6._(Ipv6Addr._of(c.ip), c.port, c.flowinfo, c.scopeId);
}

/// A copy of `bytes`, throwing an [ArgumentError] where one is not a byte or, on Windows,
/// they are not WTF-8.
typed.Uint8List _osPath(List<int> bytes) {
  if (bytes is! typed.Uint8List && bytes.any((b) => b < 0 || b > 255)) {
    throw ArgumentError.value(bytes, 'bytes', 'are not all bytes');
  }
  final copy = typed.Uint8List.fromList(bytes);
  if (io.Platform.isWindows && !_wtf8(copy)) {
    throw ArgumentError.value(bytes, 'bytes', 'is not WTF-8, so names no Windows path');
  }
  return copy;
}

/// Whether `bytes` are WTF-8, as Rust encodes a Windows path: UTF-8, but for a surrogate
/// alone, encoded as a scalar would be, though never a lead then a trail.
bool _wtf8(typed.Uint8List bytes) {
  var at = 0;
  var lead = false;
  while (at < bytes.length) {
    final b = bytes[at];
    final (n, min) = switch (b) {
      < 0x80 => (1, 0),
      >= 0xc2 && <= 0xdf => (2, 0x80),
      >= 0xe0 && <= 0xef => (3, 0x800),
      >= 0xf0 && <= 0xf4 => (4, 0x10000),
      _ => (0, 0),
    };
    if (n == 0) return false;
    if (at + n > bytes.length) return false;
    var c = n == 1 ? b : b & (0x7f >> n);
    for (var k = 1; k < n; k++) {
      final next = bytes[at + k];
      if (next & 0xc0 != 0x80) return false;
      c = (c << 6) | (next & 0x3f);
    }
    if (c < min || c > 0x10ffff) return false;
    final surrogate = c >= 0xd800 && c <= 0xdfff;
    if (surrogate && c >= 0xdc00 && lead) return false;
    lead = surrogate && c < 0xdc00;
    at += n;
  }
  return true;
}

/// `text`'s UTF-8, throwing an [ArgumentError] where it holds a lone surrogate, which no
/// Rust string does: Dart's encoder would replace it.
typed.Uint8List _utf8(String text) {
  final n = text.length;
  for (var i = 0; i < n; i++) {
    final unit = text.codeUnitAt(i);
    if (unit & 0xf800 != 0xd800) continue;
    // A lead followed by a trail is one scalar.
    if (unit < 0xdc00 && i + 1 < n && text.codeUnitAt(i + 1) & 0xfc00 == 0xdc00) {
      i++;
      continue;
    }
    throw ArgumentError.value(text, 'text', 'holds a lone surrogate at $i, which no Rust string does');
  }
  return convert.utf8.encode(text);
}

/// A value a call reads and writes back, as Rust's `&mut` of a value: the call leaves
/// what Rust left in it, whether it returns or throws.
final class Mut<T> {
  T value;

  Mut(this.value);
}

/// Rust's `Option<T>` where Dart's one null cannot say it: the inner one of an `Option` in
/// another, whose outer one is nullable, so `Option<Option<int>>` is `Option<int>?`.
sealed class Option<T> {
  const Option();
}

/// Rust's `Some`.
final class Some<T> extends Option<T> {
  final T value;

  const Some(this.value);

  @override
  bool operator ==(Object other) => other is Some<T> && other.value == value;

  @override
  int get hashCode => Object.hash(Some, value);

  @override
  String toString() => 'Some($value)';
}

/// Rust's `None`.
final class None<T> extends Option<T> {
  const None();

  @override
  bool operator ==(Object other) => other is None<T>;

  @override
  int get hashCode => (None).hashCode;

  @override
  String toString() => 'None';
}

/// Rust's `Result<T, E>` inside another value, such as a list: a function's own error is
/// thrown instead.
sealed class Result<T, E> {
  const Result();
}

/// Rust's `Ok`.
final class Ok<T, E> extends Result<T, E> {
  final T value;

  const Ok(this.value);

  @override
  bool operator ==(Object other) => other is Ok<T, E> && other.value == value;

  @override
  int get hashCode => Object.hash(Ok, value);

  @override
  String toString() => 'Ok($value)';
}

/// Rust's `Err`.
final class Err<T, E> extends Result<T, E> {
  final E error;

  const Err(this.error);

  @override
  bool operator ==(Object other) => other is Err<T, E> && other.error == error;

  @override
  int get hashCode => Object.hash(Err, error);

  @override
  String toString() => 'Err($error)';
}

/// What a function whose Rust returns `Result<T, ()>` throws for its `Err(())`, an error
/// holding no value.
final class UnitException implements Exception {
  const UnitException();

  @override
  String toString() => '()';
}

/// What a [Cancelable] completes with once cancelled.
final class Cancelled implements Exception {
  const Cancelled();

  @override
  String toString() => 'Cancelled';
}

final class StdBuf extends ffi.Struct {
  external ffi.Pointer<ffi.Uint8> ptr;
  @ffi.Size()
  external int len;
  external ffi.Pointer<ffi.Void> owner;
}

final class StdU128 extends ffi.Struct {
  @ffi.Uint64()
  external int lo;
  @ffi.Uint64()
  external int hi;
}

final class StdDuration extends ffi.Struct {
  @ffi.Uint64()
  external int secs;
  @ffi.Uint32()
  external int nanos;
}

final class StdIpv4Addr extends ffi.Struct {
  @ffi.Array(4)
  external ffi.Array<ffi.Uint8> octets;
}

final class StdIpv6Addr extends ffi.Struct {
  @ffi.Array(16)
  external ffi.Array<ffi.Uint8> octets;
}

final class StdIp extends ffi.Union {
  external StdIpv4Addr v4;
  external StdIpv6Addr v6;
}

final class StdIpAddr extends ffi.Struct {
  @ffi.Bool()
  external bool v6;
  external StdIp ip;
}

final class StdSocketAddrV4 extends ffi.Struct {
  external StdIpv4Addr ip;
  @ffi.Uint16()
  external int port;
}

final class StdSocketAddrV6 extends ffi.Struct {
  external StdIpv6Addr ip;
  @ffi.Uint16()
  external int port;
  @ffi.Uint32()
  external int flowinfo;
  @ffi.Uint32()
  external int scopeId;
}

final class StdSocket extends ffi.Union {
  external StdSocketAddrV4 v4;
  external StdSocketAddrV6 v6;
}

final class StdSocketAddr extends ffi.Struct {
  @ffi.Bool()
  external bool v6;
  external StdSocket addr;
}

final class StdWaker extends ffi.Struct {
  external ffi.Pointer<ffi.Void> wake;
  external ffi.Pointer<ffi.Void> drop;
  external ffi.Pointer<ffi.Void> data;
}

/// A future Rust polls, which Dart runs.
final class StdForeignFuture extends ffi.Struct {
  external ffi.Pointer<ffi.Void> poll;
  external ffi.Pointer<ffi.Void> free;
  external ffi.Pointer<ffi.Void> data;
}

/// A reader Rust reads and seeks during a call, which Dart implements.
final class StdForeignReader extends ffi.Struct {
  external ffi.Pointer<ffi.Void> read;
  external ffi.Pointer<ffi.Void> seek;
  external ffi.Pointer<ffi.Void> data;
}

/// Where a [SeekableReader.seek] counts its offset from, as Rust's `SeekFrom` does.
enum SeekFrom { start, current, end }

/// Bytes Rust reads and seeks, as its `Read + Seek`: lent for the call it is passed to,
/// which Rust calls only during that call, on the isolate's thread. An [Exception] either
/// method throws reaches Rust as an `io::Error` of its text; anything else it throws
/// aborts.
abstract interface class SeekableReader {
  /// `file`, read and seeked through its synchronous methods.
  factory SeekableReader.file(io.RandomAccessFile file) = _FileReader;

  /// Read up to `buffer.length` bytes into `buffer`, returning how many: 0 only at the end.
  int readInto(typed.Uint8List buffer);

  /// Move to `offset` from `from`, returning the position from the start. From
  /// [SeekFrom.start], `offset` and the position are a `u64`'s 64 bits, as [U64.bits] holds
  /// them, so one past `i64`'s range is negative.
  int seek(int offset, SeekFrom from);
}

final class _FileReader implements SeekableReader {
  final io.RandomAccessFile _file;

  _FileReader(this._file);

  @override
  int readInto(typed.Uint8List buffer) => _file.readIntoSync(buffer);

  @override
  int seek(int offset, SeekFrom from) {
    // A `u64` past `i64`'s range, as a file takes no position past it.
    if (from == SeekFrom.start && offset < 0) {
      throw io.FileSystemException('a seek past the largest position a file takes', _file.path);
    }
    final base = switch (from) {
      SeekFrom.start => 0,
      SeekFrom.current => _file.positionSync(),
      SeekFrom.end => _file.lengthSync(),
    };
    final at = base + offset;
    // As Rust's `File` refuses one.
    if (at < 0) throw io.FileSystemException('a seek before the start', _file.path);
    _file.setPositionSync(at);
    return at;
  }
}

/// A call into Rust's async API: a [Future] of its result, which [cancel] cancels.
///
/// The call polls Rust's future at once, and again on the isolate's event loop each time
/// Rust wakes it, from any thread: a wake is a message to the isolate, so none is lost.
/// It is the platform's own future, which an `await` takes the shortest path through,
/// and one ready at its first poll is complete already.
extension type Cancelable<T>._(Future<T> _future) implements Future<T> {
  /// Cancel the call in Rust unless it finished, which loses nothing: it then completes
  /// with [Cancelled].
  void cancel() => _cancels[_future]?.call();
}

/// How each pending [Cancelable] of any binding cancels, by its future.
final _cancels = Expando<void Function()>('cancel');

/// `future`, which `cancel` cancels until [settled] forgets it, or none if null.
Cancelable<T> cancelable<T>(Future<T> future, [void Function()? cancel]) {
  if (cancel != null) _cancels[future] = cancel;
  return Cancelable._(future);
}

/// Forget how `future` cancels, once it finished.
void settled(Future<Object?> future) => _cancels[future] = null;

/// Cancel `future` if it is a [Cancelable] still running.
void cancel(Future<Object?> future) => _cancels[future]?.call();

/// A waker Rust returned: calling it wakes through Rust, and [close] drops it, rather than
/// the garbage collector once it finds this unreachable.
abstract interface class Waker {
  /// Wake the task through Rust: a call after [close] throws [StateError].
  void call();

  /// Drop it; again, it does nothing.
  void close();
}

/// `c`'s duration.
RustDuration durationOf(StdDuration c) => RustDuration._of(c);

/// Write `v` into `c`.
void putDuration(StdDuration c, RustDuration v) => v._put(c);

/// The path of the OS's `bytes`, which it takes without a copy or check: they came from Rust.
PathBuf pathOf(typed.Uint8List bytes) => PathBuf._(bytes);

/// `text`'s UTF-8, throwing an [ArgumentError] where it holds a lone surrogate.
typed.Uint8List utf8Of(String text) => _utf8(text);

IpAddr ipAddrOf(StdIpAddr c) => IpAddr._of(c);
Ipv4Addr ipv4AddrOf(StdIpv4Addr c) => Ipv4Addr._of(c);
Ipv6Addr ipv6AddrOf(StdIpv6Addr c) => Ipv6Addr._of(c);
SocketAddr socketAddrOf(StdSocketAddr c) => SocketAddr._of(c);
SocketAddrV4 socketAddrV4Of(StdSocketAddrV4 c) => SocketAddrV4._of(c);
SocketAddrV6 socketAddrV6Of(StdSocketAddrV6 c) => SocketAddrV6._of(c);

void putIpAddr(StdIpAddr c, IpAddr v) => IpAddr._put(c, v);
void putIpv4Addr(StdIpv4Addr c, Ipv4Addr v) => v._put(c);
void putIpv6Addr(StdIpv6Addr c, Ipv6Addr v) => v._put(c);
void putSocketAddr(StdSocketAddr c, SocketAddr v) => SocketAddr._put(c, v);
void putSocketAddrV4(StdSocketAddrV4 c, SocketAddrV4 v) => v._put(c);
void putSocketAddrV6(StdSocketAddrV6 c, SocketAddrV6 v) => v._put(c);

/// `path`'s bytes, which the binding never changes.
typed.Uint8List pathBytes(PathBuf path) => path._bytes;

/// `path`'s bytes, or null for none.
typed.Uint8List? pathBytesOrNull(PathBuf? path) => path?._bytes;
