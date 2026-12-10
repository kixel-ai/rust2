// The runtime every generated Dart file includes, after the declarations of its C
// functions, beside the types it shares with every export through rust2-std's package: the
// handles objects own, the stack a call lowers its values into, bytes and
// text across the C ABI, and the port that wakes, dropped wakers, and calls into Dart from
// other threads reach the isolate through.

// rust2-std's C layouts, by the names the binding gives them, which a small API may not use.
// ignore: unused_element
typedef _Buf = std$.StdBuf;
// ignore: unused_element
typedef _U128 = std$.StdU128;
// ignore: unused_element
typedef _Duration = std$.StdDuration;
// ignore: unused_element
typedef _Ipv4Addr = std$.StdIpv4Addr;
// ignore: unused_element
typedef _Ipv6Addr = std$.StdIpv6Addr;
// ignore: unused_element
typedef _IpAddr = std$.StdIpAddr;
// ignore: unused_element
typedef _SocketAddrV4 = std$.StdSocketAddrV4;
// ignore: unused_element
typedef _SocketAddrV6 = std$.StdSocketAddrV6;
// ignore: unused_element
typedef _SocketAddr = std$.StdSocketAddr;
// ignore: unused_element
typedef _Waker = std$.StdWaker;
// ignore: unused_element
typedef _ForeignFuture = std$.StdForeignFuture;
// ignore: unused_element
typedef _ForeignReader = std$.StdForeignReader;

/// The future of `call`, whose start left the future in Rust that pended: polled again
/// here with a waker, which its first poll had no use for.
// ignore: unused_element
Cancelable<T> _call<T>(_Call<T> call) {
  final future = call._done.future;
  final cancelable = std$.cancelable(future, call.cancel);
  call._begin();
  return cancelable;
}

/// What `next` yields, one item a call: a stream that calls `start` only while its one
/// listener listens and is not paused, and awaits each call before the next.
///
/// It reads nothing ahead, so a loop left early leaves the next item to the next call. A
/// pause or cancel drops the pending call's future in Rust, as dropping it there would, so
/// it loses an item only where `next` does when dropped. `None` ends it, and an error is
/// its last event before it ends.
// ignore: unused_element
dasync$.Stream<T> _stream<T extends Object>(_Call<T?>? Function(_Pull<T>) start) {
  final pull = _Pull<T>._(start);
  // Synchronous, so a pause or cancel in the listener's handler lands before the next
  // call: each event is added from the event loop, never inside a listener's own call.
  pull._out = dasync$.StreamController<T>(
    sync: true,
    onListen: pull._later,
    onPause: pull._drop,
    onResume: pull._later,
    onCancel: pull._drop,
  );
  return pull._out.stream;
}

/// What a [_Call]'s poll that finished hands its outcome to, once Rust freed its future.
abstract interface class _Sink<T> {
  void _settle(_Call<T> call);
}

/// A stream's calls of `next`, one at a time.
final class _Pull<T extends Object> implements _Sink<T?> {
  /// Its `next`: the call it left pending in Rust, or null once it finished, having
  /// handed this its outcome.
  final _Call<T?>? Function(_Pull<T>) _start;
  late final dasync$.StreamController<T> _out;

  /// The call pending in Rust, if any.
  _Call<T?>? _pending;

  /// Whether [_pull] runs, which then adds what a call that finished meanwhile left.
  bool _pulling = false;

  /// An outcome not yet added: 1 for a value, 2 for an error, as [_Call]'s.
  int _state = 0;
  Object? _value;
  StackTrace? _stack;

  _Pull._(this._start);

  /// A finished start's value, kept until the start returns.
  // ignore: unused_element
  void _ready(T? value) {
    _state = 1;
    _value = value;
  }

  /// A finished start's error, kept until the start returns.
  // ignore: unused_element
  void _error(Object error) {
    _state = 2;
    _value = error;
  }

  /// Pull from the event loop, not inside a listen or resume, which add no event.
  void _later() => dasync$.scheduleMicrotask(_pull);

  /// Drop the pending call's future, losing nothing of this stream's own.
  void _drop() {
    final pending = _pending;
    _pending = null;
    pending?.cancel();
  }

  @override
  void _settle(_Call<T?> call) {
    // A call a pause or cancel dropped while Rust polled it, as from a closure Rust called,
    // that finished in that poll: a pause keeps its outcome for the resume, and a cancel
    // leaves no listener to take it.
    final dropped = !identical(call, _pending);
    if (dropped && !_out.hasListener) return;
    _pending = null;
    _state = call._settled;
    _value = call._value;
    _stack = call._stack;
    if (!_pulling && !dropped && _add()) _pull();
  }

  void _pull() {
    if (_pulling) return;
    _pulling = true;
    try {
      while (_pending == null && _out.hasListener && !_out.isPaused && !_out.isClosed) {
        // An outcome left, by a start that finished or a call that finished as a pause
        // dropped it, which is added before the next call.
        if (_state != 0) {
          if (!_add()) return;
          continue;
        }
        final _Call<T?>? call;
        try {
          call = _start(this);
        } catch (e, s) {
          // A check that refused the call, before Rust ran.
          _end(e, s);
          return;
        }
        if (call != null) {
          // A pause or cancel from a callback Rust called in the start, before the call
          // was pending for it to drop.
          if (!_out.hasListener || _out.isPaused || _out.isClosed) {
            call.cancel();
            return;
          }
          _pending = call;
          call._sink = this;
          call._begin();
          // Still pending: its wake settles it.
          if (identical(call, _pending)) return;
        }
      }
    } finally {
      _pulling = false;
    }
  }

  /// Add the outcome left, if any: whether the stream goes on.
  bool _add() {
    final (state, value, stack) = (_state, _value, _stack);
    _state = 0;
    _value = null;
    _stack = null;
    switch (state) {
      case 0:
        return true;
      case 2:
        _end(value!, stack);
        return false;
      default:
        if (value == null) {
          _out.close().ignore();
          return false;
        }
        _out.add(value as T);
        return true;
    }
  }

  void _end(Object error, StackTrace? stack) {
    _out.addError(error, stack);
    _out.close().ignore();
  }
}

/// An error a future given to Rust completed with, which a poll throws again where it was
/// first: `Error.throwWithStackTrace` would do, but an export may name a type `Error`.
final class _Rethrown {
  final Object error;
  final StackTrace stack;

  const _Rethrown(this.error, this.stack);
}

/// A [Cancelable]'s future in Rust, from when its start pended until it finishes.
final class _Call<T> {
  /// The future in Rust, until it finishes.
  ffi$.Pointer<ffi$.Void> _f;
  final void Function(ffi$.Pointer<ffi$.Void>, ffi$.Pointer<ffi$.Void>) _free;

  /// Poll once, completing this if it finished: whether it did.
  final bool Function(ffi$.Pointer<ffi$.Void>, _Waker, _Call<T>) _poll;

  final _done = dasync$.Completer<T>();
  _Waker? _waker;
  int _token = 0;
  bool _polling = false;
  bool _cancelled = false;

  /// A stream's, which takes its outcome in place of [_done], once Rust freed the future:
  /// 1 for a value, 2 for an error, in [_value], with its [_stack].
  _Sink<T>? _sink;
  int _settled = 0;
  Object? _value;
  StackTrace? _stack;

  _Call._(this._free, this._poll, this._f);

  /// Poll it the first time with a waker, which its start had no use for.
  void _begin() {
    _token = _n.listen(_wake);
    _waker = _n.waker(_token);
    _step(_waker!);
  }

  void _wake() {
    if (_f != ffi$.nullptr) _step(_waker!);
  }

  void _step(_Waker waker) {
    _polling = true;
    final bool ready;
    try {
      ready = _poll(_f, waker, this);
    } on _Rethrown catch (e) {
      _polling = false;
      _finish();
      _error(e.error, e.stack);
      return;
    } catch (e, s) {
      _polling = false;
      _finish();
      _error(e, s);
      return;
    }
    _polling = false;
    if (ready) {
      _finish();
      _sink?._settle(this);
    } else if (_cancelled) {
      _cancel();
    }
  }

  /// Complete it with what Rust returned, from its poll.
  // ignore: unused_element
  void _ready(T value) {
    if (_sink == null) return _done.complete(value);
    _settled = 1;
    _value = value;
  }

  /// Complete it with the error Rust returned, from its poll, or the poll's own.
  void _error(Object error, [StackTrace? stack]) {
    final sink = _sink;
    if (sink == null) return _done.completeError(error, stack);
    _settled = 2;
    _value = error;
    _stack = stack;
    // A poll that threw freed the future already.
    if (_f == ffi$.nullptr) sink._settle(this);
  }

  void _finish() {
    _free(_n.home, _f);
    _f = ffi$.nullptr;
    std$.settled(_done.future);
    if (_token != 0) {
      _n.forget(_token);
      _token = 0;
    }
  }

  void _cancel() {
    _finish();
    // Awaiting it is optional once cancelled.
    _done.future.ignore();
    _done.completeError(const Cancelled());
  }

  void cancel() {
    if (_f == ffi$.nullptr || _cancelled) return;
    _cancelled = true;
    if (!_polling) _cancel();
  }
}


/// What Rust's read of a [SeekableReader] calls, on the isolate's thread. The reader fills
/// a list of Dart's own, copied into Rust's buffer after: a view of Rust's buffer would
/// outlive the read in a reader that kept it, and Rust frees the buffer when it likes.
bool _readerRead(
  ffi$.Pointer<ffi$.Void> data,
  ffi$.Pointer<ffi$.Uint8> buf,
  int len,
  ffi$.Pointer<ffi$.Size> n,
  ffi$.Pointer<_Buf> err,
) {
  try {
    final owned = typed$.Uint8List(len);
    final got = (_n.lent[data.address] as SeekableReader).readInto(owned);
    // Rust refuses a count past `len`, which no copy then reaches.
    if (got > 0 && got <= len) buf.asTypedList(len).setRange(0, got, owned);
    n.value = got;
    return true;
  } on Exception catch (e) {
    _n.setBuf(err, _n.copied(e.toString(), message: true));
    return false;
  } catch (e, s) {
    _n.abort("a reader's read", e, s);
  }
}

/// What Rust's seek of a [SeekableReader] calls, on the isolate's thread.
bool _readerSeek(
  ffi$.Pointer<ffi$.Void> data,
  int whence,
  int offset,
  ffi$.Pointer<ffi$.Uint64> position,
  ffi$.Pointer<_Buf> err,
) {
  try {
    position.value = (_n.lent[data.address] as SeekableReader).seek(offset, SeekFrom.values[whence]);
    return true;
  } on Exception catch (e) {
    _n.setBuf(err, _n.copied(e.toString(), message: true));
    return false;
  } catch (e, s) {
    _n.abort("a reader's seek", e, s);
  }
}

/// A waker Rust returned: calling it wakes through Rust, and `close()` drops it, rather
/// than the garbage collector once it finds this unreachable. Each serves the isolate
/// while it waits, as an object's call and free do, since either may run Rust that waits
/// on a thread calling into Dart.
// ignore: unused_element
final class _RustWaker extends _Object implements Waker {
  final ffi$.Pointer<ffi$.Void> _wake;
  final ffi$.Pointer<ffi$.Void> _dropFn;
  final ffi$.NativeFinalizer _finalizer;

  _RustWaker(_Waker raw)
      : _wake = raw.wake,
        _dropFn = raw.drop,
        _finalizer = _n.finalizer(raw.drop),
        super(raw.data, true, false) {
    _finalizer.attach(this, _raw, detach: this);
  }

  @override
  String get _type => 'Waker';

  @override
  void _free() {
    _finalizer.detach(this);
    _dartWakerCall(_n.home, _dropFn, _raw);
  }

  /// Wake the task through Rust: a call after [close] throws [StateError].
  void call() {
    _dartWakerCall(_n.home, _wake, _hold());
    _release();
  }
}

/// A callback's table and data, as each trait's struct is.
final class _Callback extends ffi$.Struct {
  external ffi$.Pointer<ffi$.Void> vtable;
  external ffi$.Pointer<ffi$.Void> data;
}

/// What an object owns: its handle, or one Rust lends for a call, which Rust frees. Each
/// call holds it, so the handle is freed only once no call does. An owned one of a value
/// Rust checks is Rust's to account: [close] drops the value as Rust's own drop does,
/// failing while a call borrows it, and frees the handle with it unless a call holds it.
/// Any other: [close] frees it then, throwing while a call holds it. A call after either
/// throws. One returned waits in the isolate's [_Nursery], where a close frees it without
/// the garbage collector, which frees it only once pushed out unclosed.
abstract base class _Object implements ffi$.Finalizable {
  final ffi$.Pointer<ffi$.Void> _raw;

  /// The owner's hold until closed, and one for each call.
  int _holds = 1;
  bool _closed = false;
  final bool _owned;

  /// Whether Rust checks its borrows, so its close drops the value through Rust.
  final bool _checked;

  /// The garbage collector's hold of an owned one's handle, from when the nursery pushed it
  /// out until freed.
  // ignore: unused_field
  ffi$.Pointer<ffi$.Void> _own = ffi$.nullptr;

  /// Its slot in the nursery while there, else -1.
  int _slot = -1;

  _Object(this._raw, bool owned, bool checked) : _owned = owned, _checked = owned && checked;

  String get _type;

  /// Free an owned one's handle, and take back the garbage collector's hold of it.
  void _free() {}

  /// Give the garbage collector a hold of the handle, as the nursery pushes it out open.
  void _register() {}

  /// Drop the value of one Rust checks, then, if `free`, free its handle and take back the
  /// garbage collector's hold of it, in one crossing: throwing [StateError], changing
  /// nothing, if a call borrows it.
  void _close(bool free) {}

  ffi$.Pointer<ffi$.Void> _hold() {
    if (_closed) throw StateError('$_type is closed');
    _holds++;
    return _raw;
  }

  /// The handle for a leaf call, which needs no hold: no Dart runs to close it meanwhile.
  // ignore: unused_element
  ffi$.Pointer<ffi$.Void> get _live {
    if (_closed) throw StateError('$_type is closed');
    return _raw;
  }

  void _release() {
    if (--_holds == 0 && _owned) {
      _leave();
      _free();
    }
  }

  /// Take it out of the nursery, returning whether it was there: before its free, which
  /// may run Dart that returns objects into the nursery meanwhile.
  bool _leave() {
    final slot = _slot;
    if (slot < 0) return false;
    _slot = -1;
    _n.nursery.leave(slot);
    return true;
  }

  /// Close it as [_Object] says; again, it does nothing.
  void close() {
    if (_closed) return;
    if (_checked) {
      // Closed before Rust drops the value, which may run Dart that reaches it meanwhile.
      _closed = true;
      // A call holding it, from a callback or one waiting on a worker, may not have
      // borrowed the value in Rust yet: the handle outlives its hold, so Rust's check
      // refuses it.
      final alone = _holds == 1;
      final nursed = alone && _leave();
      try {
        _close(alone);
      } catch (_) {
        _closed = false;
        // Still open, and out of the nursery, so the garbage collector's.
        if (nursed) _register();
        rethrow;
      }
      if (alone) {
        _holds = 0;
      } else {
        _release();
      }
      return;
    }
    if (_holds != 1) throw StateError('$_type: a handle is already borrowed');
    _closed = true;
    _release();
  }
}

/// How many of the latest objects returned the nursery holds: one dropped unclosed is freed
/// only once this many more were returned, so it bounds what a dropped object keeps of
/// Rust's.
const _nurseryLen = 64;

/// The latest objects returned, oldest at [_next] once full: a close takes one out without
/// the garbage collector's hold of its handle, which costs more than the rest of a return
/// and close together, and one pushed out still open takes that hold then. Rust keeps a copy
/// of each slot's handle and the C function freeing it, and frees what is still in them once
/// the garbage collector finds the nursery unreachable, as when the isolate exits.
final class _Nursery {
  final List<_Object?> _held = List<_Object?>.filled(_nurseryLen, null);
  int _next = 0;

  /// What Rust keeps: the length, then each slot's handle, then each one's free function,
  /// null while the slot is out.
  late final ffi$.Pointer<ffi$.Pointer<ffi$.Void>> _slots = _dartNursery(this, _nurseryLen);

  /// Hold `object`, owned, whose handle `free` frees.
  void push(_Object object, ffi$.Pointer<ffi$.Void> free) {
    final i = _next;
    _next = i + 1 == _nurseryLen ? 0 : i + 1;
    final old = _held[i];
    if (old != null) {
      old._slot = -1;
      old._register();
    }
    _held[i] = object;
    object._slot = i;
    final slots = _slots;
    slots[1 + i] = object._raw;
    slots[1 + _nurseryLen + i] = free;
  }

  void leave(int slot) {
    _held[slot] = null;
    _slots[1 + slot] = ffi$.nullptr;
  }
}

/// Native memory each call lowers its values into, as a stack: a call takes what it
/// needs from the top and gives it back once it returns, so a call Rust makes into Dart
/// meanwhile takes and gives back above it.
final class _Stack implements ffi$.Allocator {
  static const _size = 1 << 16;
  final ffi$.Pointer<ffi$.Uint8> _base = _dartAlloc(_size).cast();
  int _top = 0;

  /// What did not fit, freed as the stack falls back below it.
  final List<ffi$.Pointer<ffi$.Void>> _big = [];

  /// Where the stack stands, to [reset] it to.
  int mark() => _top | (_big.length << 32);

  void reset(int mark) {
    _top = mark & 0xffffffff;
    final big = mark >> 32;
    while (_big.length > big) {
      _dartFree(_big.removeLast());
    }
  }

  @override
  ffi$.Pointer<T> allocate<T extends ffi$.NativeType>(int byteCount, {int? alignment}) {
    final align = alignment ?? 8;
    final at = (_top + align - 1) & ~(align - 1);
    if (at + byteCount <= _size) {
      _top = at + byteCount;
      return (_base + at).cast();
    }
    final big = _dartAlloc(byteCount == 0 ? 1 : byteCount);
    _big.add(big);
    return big.cast();
  }

  @override
  void free(ffi$.Pointer<ffi$.NativeType> pointer) {}
}

/// What one call lowers into and holds: its share of the stack, the objects it holds,
/// and the closures it lends, all given back once it returns.
final class _Arena implements ffi$.Allocator {
  final _Stack _stack;
  final int _mark;
  _Object? _held;
  List<_Object>? _more;
  List<int>? _lent;

  /// The buffers it gave Rust to take, freed unless the call took them.
  List<_Buf>? _given;

  /// The lent bytes it passed a view of, kept reachable until the call returns.
  List<typed$.Uint8List>? _viewed;

  _Arena() : _stack = _n.stack, _mark = _n.stack.mark();

  @override
  ffi$.Pointer<T> allocate<T extends ffi$.NativeType>(int byteCount, {int? alignment}) =>
      _stack.allocate(byteCount, alignment: alignment);

  @override
  void free(ffi$.Pointer<ffi$.NativeType> pointer) {}

  /// `object`'s handle, held until the call returns: a closed one throws.
  ffi$.Pointer<ffi$.Void> hold(_Object object) {
    final raw = object._hold();
    if (_held == null) {
      _held = object;
    } else {
      (_more ??= []).add(object);
    }
    return raw;
  }

  ffi$.Pointer<ffi$.Void> holdOrNull(_Object? object) => object == null ? ffi$.nullptr : hold(object);

  /// `f` lent to Rust for the call as the relay data that calls `trampoline` with it.
  ffi$.Pointer<ffi$.Void> lend(Object f, ffi$.Pointer<ffi$.Void> trampoline) {
    final token = _n.next();
    _n.lent[token] = f;
    final relay = _dartRelay(_n.home, trampoline, token);
    (_lent ??= []).addAll([token, relay.address]);
    return relay;
  }

  /// Note that the call returned, so Rust took each buffer it was given.
  void took() => _given = null;

  /// Give back what the call took.
  void end() {
    final given = _given;
    if (given != null) {
      for (final buf in given) {
        _bufFree(buf);
      }
    }
    _viewed = null;
    final lent = _lent;
    if (lent != null) {
      for (var i = 0; i < lent.length; i += 2) {
        _n.lent.remove(lent[i]);
        _dartRelayFree(ffi$.Pointer.fromAddress(lent[i + 1]));
      }
    }
    _held?._release();
    final more = _more;
    if (more != null) {
      for (final object in more) {
        object._release();
      }
    }
    _stack.reset(_mark);
  }

  /// `bytes`, never a null pointer, so an empty one is told apart from none. Where Rust
  /// [take]s them, a buffer it owns: a second owner of bytes Rust lent, else from
  /// [_takeFrom] bytes a copy into a buffer of its own. Else a view: of bytes Rust lent, in
  /// place, else of a copy here, which Rust copies again where it keeps them.
  void bytes(_Buf dst, typed$.Uint8List? bytes, bool take) {
    if (bytes == null) {
      dst.ptr = ffi$.nullptr;
      dst.len = 0;
      dst.owner = ffi$.nullptr;
      return;
    }
    // Only a list longer than [_lend] can be Rust's.
    final lent = bytes.length > _lend ? _n.lentBytes[bytes] : null;
    if (lent != null) {
      dst.ptr = ffi$.Pointer.fromAddress(lent.ptr);
      dst.len = bytes.length;
      dst.owner = ffi$.nullptr;
      // Reachable through the call, so its finalizer cannot free the owner under Rust,
      // even while [_bufClone] shares it.
      (_viewed ??= []).add(bytes);
      if (take) {
        dst.owner = ffi$.Pointer.fromAddress(lent.owner);
        _give(dst, _bufClone(dst));
      }
      return;
    }
    if (take && bytes.length >= _takeFrom) {
      final buf = _dartBuf(bytes.length);
      buf.ptr.asTypedList(bytes.length).setAll(0, bytes);
      _give(dst, buf);
      return;
    }
    final ptr = this<ffi$.Uint8>(bytes.isEmpty ? 1 : bytes.length);
    ptr.asTypedList(bytes.length).setAll(0, bytes);
    dst.ptr = ptr;
    dst.len = bytes.length;
    dst.owner = ffi$.nullptr;
  }

  /// `text`'s UTF-8, copied: into a buffer Rust owns where it [take]s it, from [_takeFrom]
  /// bytes.
  void string(_Buf dst, String? text, bool take) {
    if (text == null) {
      bytes(dst, null, take);
      return;
    }
    final units = text.codeUnits;
    final n = units.length;
    // ASCII, the common case, needs no encoder.
    var ascii = true;
    for (var i = 0; i < n; i++) {
      if (units[i] >= 0x80) {
        ascii = false;
        break;
      }
    }
    if (!ascii) {
      bytes(dst, std$.utf8Of(text), take);
      return;
    }
    if (take && n >= _takeFrom) {
      final buf = _dartBuf(n);
      buf.ptr.asTypedList(n).setAll(0, units);
      _give(dst, buf);
      return;
    }
    final ptr = this<ffi$.Uint8>(n == 0 ? 1 : n);
    ptr.asTypedList(n).setAll(0, units);
    dst.ptr = ptr;
    dst.len = n;
    dst.owner = ffi$.nullptr;
  }
}

/// Dart's own bytes Rust takes from this long are copied into a buffer Rust allocates, and
/// shorter ones onto the arena's stack, which Rust copies again: on the binding benchmark,
/// the call to allocate Rust's buffer costs more than the second copy of 100 bytes, and
/// less than that of 1 KiB.
const _takeFrom = 1024;

extension on _Arena {
  /// Write `buf`, Rust's own, to `dst`, freed unless the call takes it.
  void _give(_Buf dst, _Buf buf) {
    dst.ptr = buf.ptr;
    dst.len = buf.len;
    dst.owner = buf.owner;
    (_given ??= []).add(dst);
  }
}

/// Where a list of bytes Rust lent reads them, and their owner.
final class _Lent {
  final int ptr;
  final int owner;

  _Lent(this.ptr, this.owner);
}

/// The isolate's share of the runtime: checked against the library before any other
/// call, then its stack, its port, and what Rust holds of its Dart values by token.
final _n = _Native();

final class _Native {
  late final _Stack stack = _Stack();

  /// Where a call that can fail a check writes the failure: one for the isolate, since the
  /// glue writes it on the isolate's thread as the call returns, once it served every call
  /// queued meanwhile, and the call reads it before any other can run, and a failure
  /// clears it.
  late final ffi$.Pointer<ffi$.Int32> status = _dartAlloc(4).cast<ffi$.Int32>()..value = 0;

  /// The latest objects returned.
  late final _Nursery nursery = _Nursery();
  late final isolate$.RawReceivePort _port;
  late final ffi$.Pointer<ffi$.Void> home;

  /// What a token's wake calls, and its drop.
  final Map<int, void Function()> _wakes = {};
  final Map<int, void Function()> _drops = {};

  /// The closures lent for a call, and the implementations Rust holds, by token.
  final Map<int, Object> lent = {};

  /// Each list of bytes Rust lent, which passes back to Rust in place.
  final lentBytes = Expando<_Lent>();

  int _token = 0;

  /// The futures pending and the wakers Rust holds, which keep the isolate alive.
  int _keep = 0;

  _Native() {
    if (!_contract()) {
      throw StateError('$_file and the library are from different builds');
    }
    if (!_stdAbi()) {
      throw StateError("$_file's library and package:rust2_std use different std ABIs");
    }
    if (!_dartInit(ffi$.NativeApi.initializeApiDLData)) {
      throw StateError("$_file: the library was built for another major version of Dart's API");
    }
    _port = isolate$.RawReceivePort(_receive, _file)..keepIsolateAlive = false;
    home = _dartHome(_port.sendPort.nativePort, ffi$.Pointer.fromFunction<ffi$.Void Function(ffi$.Int64)>(_dropped));
    // Rust abandons what it queued for the isolate once it exits, failing a call that
    // waits on it rather than wait forever.
    isolate$.Isolate.current.addOnExitListener(_dartExit(home) as isolate$.SendPort);
  }

  /// Make sure the contract was checked: only a call that touches nothing else of the
  /// runtime calls it.
  void check() {}

  int next() => ++_token;

  void _receive(Object? message) {
    final m = message as int;
    final token = m >> 2;
    switch (m & 3) {
      case 0:
        _wakes[token]?.call();
      case 1:
        _drops.remove(token)?.call();
      default:
        _dartRun(home);
    }
  }

  void _hold(int by) {
    _keep += by;
    _port.keepIsolateAlive = _keep > 0;
  }

  /// A token whose wakes call `wake` until forgotten, keeping the isolate alive.
  int listen(void Function() wake) {
    final token = next();
    _wakes[token] = wake;
    _hold(1);
    return token;
  }

  void forget(int token) {
    if (_wakes.remove(token) != null) _hold(-1);
  }

  /// The waker of `token`, whose wakes reach the isolate.
  _Waker waker(int token) => _dartWaker(home, token);

  /// The finalizer calling each C drop function, by its address.
  final Map<int, ffi$.NativeFinalizer> _finalizers = {};

  ffi$.NativeFinalizer finalizer(ffi$.Pointer<ffi$.Void> drop) =>
      _finalizers.putIfAbsent(drop.address, () => ffi$.NativeFinalizer(drop.cast()));

  /// `wake` as a waker Rust holds until it drops it, calling it on the isolate's event
  /// loop.
  _Waker wakerOf(void Function() wake) {
    final token = listen(wake);
    _drops[token] = () => forget(token);
    return waker(token);
  }

  /// `future` as a future Rust polls until it completes. Rust's free cancels it if it is a
  /// [Cancelable] still running, whose [Cancelled] then completes it. Any other error
  /// aborts, as Rust has nowhere to raise it.
  _ForeignFuture future(Future<void> future) {
    final token = next();
    final f = _dartFuture(home, token);
    final data = f.data;
    _drops[token] = () => std$.cancel(future);
    future.then<void>(
      (_) => _dartFutureDone(data, false),
      onError: (Object e, StackTrace s) {
        // Rust's free shows here at once, before its message reaches the isolate.
        if (!_dartFutureDone(data, true)) abort('a future given to Rust', e, s);
      },
    );
    return f;
  }

  /// The trait `what`'s two tables, made once: Rust calls through the first, whose `free`
  /// tells the isolate it dropped an implementation, and whose relays call the second's
  /// trampolines on the isolate's thread.
  (ffi$.Pointer<ffi$.Void>, ffi$.Pointer<ffi$.Void>, String) tables(
    String what,
    List<ffi$.Pointer<ffi$.Void>> relays,
    List<ffi$.Pointer<ffi$.Void>> trampolines,
  ) {
    final n = relays.length + 1;
    final ptr = _dartAlloc(2 * n * ffi$.sizeOf<ffi$.Pointer<ffi$.Void>>()).cast<ffi$.Pointer<ffi$.Void>>();
    ptr[0] = relayDrop.cast();
    ptr[n] = ffi$.nullptr;
    for (var i = 0; i < relays.length; i++) {
      ptr[i + 1] = relays[i];
      ptr[n + i + 1] = trampolines[i];
    }
    return (ptr.cast(), (ptr + n).cast(), what);
  }

  /// `implementation` given to Rust through `tables`, until Rust drops it, which calls its
  /// `close`.
  _Callback give(
    (ffi$.Pointer<ffi$.Void>, ffi$.Pointer<ffi$.Void>, String) tables,
    Object implementation,
    void Function() close,
  ) {
    final token = next();
    lent[token] = implementation;
    _drops[token] = () {
      lent.remove(token);
      try {
        close();
      } catch (e, s) {
        abort('${tables.$3}::close', e, s);
      }
    };
    return ffi$.Struct.create<_Callback>()
      ..vtable = tables.$1
      ..data = _dartRelay(home, tables.$2, token);
  }

  /// What Rust calls once it drops an implementation or a kept closure.
  ffi$.Pointer<ffi$.NativeFunction<ffi$.Void Function(ffi$.Pointer<ffi$.Void>)>> get relayDrop =>
      ffi$.Native.addressOf<ffi$.NativeFunction<ffi$.Void Function(ffi$.Pointer<ffi$.Void>)>>(_dartRelayDrop);

  /// `f` given to Rust as the relay data that calls `trampoline` with it, which Rust keeps
  /// until it frees it with [relayDrop]: Dart holds `f` until then.
  ffi$.Pointer<ffi$.Void> keep(Object f, ffi$.Pointer<ffi$.Void> trampoline) {
    final token = next();
    lent[token] = f;
    _drops[token] = () => lent.remove(token);
    return _dartRelay(home, trampoline, token);
  }

  /// The table of a [SeekableReader]'s trampolines, `read`'s then `seek`'s, made once.
  late final ffi$.Pointer<ffi$.Void> _readers = () {
    final table = _dartAlloc(2 * ffi$.sizeOf<ffi$.Pointer<ffi$.Void>>()).cast<ffi$.Pointer<ffi$.Void>>();
    table[0] = ffi$.Pointer.fromFunction<
      ffi$.Bool Function(ffi$.Pointer<ffi$.Void>, ffi$.Pointer<ffi$.Uint8>, ffi$.Size, ffi$.Pointer<ffi$.Size>, ffi$.Pointer<_Buf>)
    >(_readerRead, false).cast();
    table[1] = ffi$.Pointer.fromFunction<
      ffi$.Bool Function(ffi$.Pointer<ffi$.Void>, ffi$.Int, ffi$.Int64, ffi$.Pointer<ffi$.Uint64>, ffi$.Pointer<_Buf>)
    >(_readerSeek, false).cast();
    return table.cast<ffi$.Void>();
  }();

  /// `reader` lent to Rust for the call of the arena `a`.
  _ForeignReader reader(_Arena a, SeekableReader reader) => ffi$.Struct.create<_ForeignReader>()
    ..read = ffi$.Native.addressOf<
      ffi$.NativeFunction<
        ffi$.Bool Function(ffi$.Pointer<ffi$.Void>, ffi$.Pointer<ffi$.Uint8>, ffi$.Size, ffi$.Pointer<ffi$.Size>, ffi$.Pointer<_Buf>)
      >
    >(_dartReaderRead).cast()
    ..seek = ffi$.Native.addressOf<
      ffi$.NativeFunction<
        ffi$.Bool Function(ffi$.Pointer<ffi$.Void>, ffi$.Int, ffi$.Int64, ffi$.Pointer<ffi$.Uint64>, ffi$.Pointer<_Buf>)
      >
    >(_dartReaderSeek).cast()
    ..data = a.lend(reader, _readers);

  /// `text` as a buffer Rust owns, as `buf_copy` makes it: what a closure or a reader
  /// hands Rust. A lone surrogate throws, or in a `message` is replaced.
  _Buf copied(String text, {bool message = false}) {
    final a = _Arena();
    try {
      final view = a<_Buf>();
      if (message) {
        a.bytes(view.ref, convert$.utf8.encode(text), false);
      } else {
        a.string(view.ref, text, false);
      }
      return _bufCopy(view.ref);
    } finally {
      a.end();
    }
  }

  void setBuf(ffi$.Pointer<_Buf> dst, _Buf src) {
    dst.ref.ptr = src.ptr;
    dst.ref.len = src.len;
    dst.ref.owner = src.owner;
  }

  /// Abort with what a call into Dart threw, which Rust has nowhere to unwind to.
  Never abort(String what, Object error, StackTrace stack) => fail('$what: a call into Dart threw $error\n$stack');

  /// Abort the process with `text`.
  Never fail(String text) {
    final a = _Arena();
    final buf = a<_Buf>();
    a.bytes(buf.ref, convert$.utf8.encode(text), false);
    _dartAbort(buf.ref);
    throw StateError('unreachable');
  }

  /// Bytes Rust returned: copied up to [_lend] bytes, and past that lent to a list freed
  /// with it and every view of it.
  typed$.Uint8List bytes(_Buf buf) {
    final len = buf.len;
    if (len <= _lend) {
      final copy = typed$.Uint8List(len);
      if (len > 0) copy.setAll(0, buf.ptr.asTypedList(len));
      _bufFree(buf);
      return copy;
    }
    final list = buf.ptr.asTypedList(len, finalizer: _ownerFree, token: buf.owner).asUnmodifiableView();
    lentBytes[list] = _Lent(buf.ptr.address, buf.owner.address);
    return list;
  }

  typed$.Uint8List? bytesOrNull(_Buf buf) => buf.ptr == ffi$.nullptr ? null : bytes(buf);

  /// Bytes Rust lends a closure or an implementation for its call, copied.
  typed$.Uint8List bytesLent(_Buf buf) =>
      buf.len == 0 ? typed$.Uint8List(0) : typed$.Uint8List.fromList(buf.ptr.asTypedList(buf.len));

  typed$.Uint8List? bytesLentOrNull(_Buf buf) => buf.ptr == ffi$.nullptr ? null : bytesLent(buf);

  /// Text Rust returned, copied, then freed.
  String string(_Buf buf) {
    final text = stringLent(buf);
    _bufFree(buf);
    return text;
  }

  String? stringOrNull(_Buf buf) => buf.ptr == ffi$.nullptr ? null : string(buf);

  /// Text Rust lends, which Rust made UTF-8, copied.
  String stringLent(_Buf buf) => buf.len == 0 ? '' : convert$.utf8.decode(buf.ptr.asTypedList(buf.len));

  String? stringLentOrNull(_Buf buf) => buf.ptr == ffi$.nullptr ? null : stringLent(buf);

  /// A `char`, one Unicode scalar.
  int char(String text) {
    final runes = text.runes;
    // A lone surrogate is one rune, but no Unicode scalar.
    if (runes.length != 1 || runes.first >= 0xd800 && runes.first <= 0xdfff) {
      throw ArgumentError.value(text, 'char', 'a char is one Unicode scalar');
    }
    return runes.first;
  }

  String scalar(int code) => String.fromCharCode(code);

  void u128(_U128 dst, BigInt value) {
    if (value.isNegative || value.bitLength > 128) {
      throw ArgumentError.value(value, 'value', "out of range for Rust's u128");
    }
    // Each half as the int that holds its 64 bits.
    dst.lo = value.toSigned(64).toInt();
    dst.hi = (value >> 64).toSigned(64).toInt();
  }

  BigInt u128Of(_U128 c) =>
      BigInt.from(c.hi).toUnsigned(64) << 64 | BigInt.from(c.lo).toUnsigned(64);

  void i128(_U128 dst, BigInt value) {
    // Negative, its bit length is that of its two's complement less its sign bit.
    if (value.bitLength > 127) {
      throw ArgumentError.value(value, 'value', "out of range for Rust's i128");
    }
    // Each half of its two's complement bits as the int that holds its 64.
    dst.lo = value.toSigned(64).toInt();
    dst.hi = (value >> 64).toSigned(64).toInt();
  }

  /// The high half is signed, as the `int` holding its bits reads it.
  BigInt i128Of(_U128 c) => BigInt.from(c.hi) << 64 | BigInt.from(c.lo).toUnsigned(64);

  /// A 128-bit `NonZero`'s integer, which Rust's type holds only if it is not zero.
  BigInt nonZeroBig(BigInt v) => v != BigInt.zero ? v : throw ArgumentError.value(v, 'NonZero', 'a NonZero is zero');

  /// The [Option] of `v`, a value whose `None` C passes as its null.
  Option<T> option<T extends Object>(T? v) => v == null ? None<T>() : Some<T>(v);

  int u8(int v) => v >= 0 && v <= 0xff ? v : throw RangeError.range(v, 0, 0xff);
  int u16(int v) => v >= 0 && v <= 0xffff ? v : throw RangeError.range(v, 0, 0xffff);
  int u32(int v) => v >= 0 && v <= 0xffffffff ? v : throw RangeError.range(v, 0, 0xffffffff);
  int i8(int v) => v >= -0x80 && v <= 0x7f ? v : throw RangeError.range(v, -0x80, 0x7f);
  int i16(int v) => v >= -0x8000 && v <= 0x7fff ? v : throw RangeError.range(v, -0x8000, 0x7fff);
  int i32(int v) =>
      v >= -0x80000000 && v <= 0x7fffffff ? v : throw RangeError.range(v, -0x80000000, 0x7fffffff);

  /// Where [f32Bits] and [f32Of] convert, by bits for a NaN.
  final _float = typed$.ByteData(8);

  /// The bits of the `f32` nearest `v`, as a cast rounds: a NaN narrowed by its bits, as
  /// [f32Of] widened it, keeping its sign, its quiet bit, and its payload's top 23 bits,
  /// where the hardware's narrowing would set the quiet bit.
  int f32Bits(double v) {
    final b = _float;
    if (!v.isNaN) {
      b.setFloat32(0, v, typed$.Endian.host);
      return b.getUint32(0, typed$.Endian.host);
    }
    b.setFloat64(0, v, typed$.Endian.host);
    final bits = b.getUint64(0, typed$.Endian.host);
    var payload = (bits >> 29) & 0x7fffff;
    // A payload only in the low bits would narrow to infinity: quieted instead, as the
    // hardware does.
    if (payload == 0) payload = 1 << 22;
    return ((bits >> 32) & 0x80000000) | 0x7f800000 | payload;
  }

  /// The `double` of an `f32`'s bits: a NaN widened by its bits, its payload shifted up and
  /// its quiet bit kept, so [f32Bits] narrows it back exactly.
  double f32Of(int bits) {
    final b = _float;
    if ((bits & 0x7fffffff) <= 0x7f800000) {
      b.setUint32(0, bits, typed$.Endian.host);
      return b.getFloat32(0, typed$.Endian.host);
    }
    b.setUint64(0, ((bits & 0x80000000) << 32) | 0x7ff0000000000000 | ((bits & 0x7fffff) << 29), typed$.Endian.host);
    return b.getFloat64(0, typed$.Endian.host);
  }

  /// A `NonZero`'s integer, which Rust's type holds only if it is not zero.
  int nonZero(int v) => v != 0 ? v : throw ArgumentError.value(v, 'NonZero', 'a NonZero is zero');

  /// Whether the library's target has 64-bit words, else 32-bit ones.
  final bool _wide = ffi$.sizeOf<ffi$.Size>() == 8;

  /// A `usize`, which on a 32-bit target holds only 32 bits.
  int usize(U64 v) => _wide || v.bits >>> 32 == 0 ? v.bits : throw RangeError("${v.toBigInt()} is past this target's usize");

  /// An `isize`, which on a 32-bit target holds only 32 bits.
  int isize(int v) => _wide ? v : i32(v);
}

/// What Rust calls on the isolate's thread once it drops an implementation.
void _dropped(int token) => _n._drops.remove(token)?.call();

/// What frees the owner of bytes lent to a list.
final _ownerFree = ffi$.Native.addressOf<ffi$.NativeFunction<ffi$.Void Function(ffi$.Pointer<ffi$.Void>)>>(_dartOwnerFree);
