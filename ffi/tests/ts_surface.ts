// Compile-time type checks for the TypeScript 7.0 Ref/RefMut and ReadonlyBytes surface.
// Checked with `tsc --strict --noEmit` against both Web and Node bindings: every
// `@ts-expect-error` directive must fail to typecheck (unused directives fail `tsc`), and
// every unmarked line must typecheck cleanly.

import * as api from "./web/index.ts";
import * as std from "@rust2/std";
import * as Book from "./web/Book.ts";
import * as Counter from "./web/Counter.ts";
import * as Digest from "./web/Digest.ts";
import type { ByteFields } from "./web/ByteFields.ts";
import type { Label } from "./web/Label.ts";
import * as Local from "./web/Local.ts";
import * as Message from "./web/Message.ts";
import type { Point } from "./web/Point.ts";
import * as Scratch from "./web/Scratch.ts";
import * as Shelf from "./web/Shelf.ts";

// 1. Owned<T> <: RefMut<T> <: Ref<T>: handles pass directly to &T, &mut T, and owned T.
export function handleSubtyping(book: Book.Book, counter: Counter.Counter, shelf: Shelf.Shelf): void {
	// Owned handle passes directly to &T and &mut T without .asRef()/.asMut().
	const _pages: number = Book.pages(book);
	Book.retitle(book, std.str("renamed"));
	const _r: std.Ref<Book.Book> = book;
	const _rm: std.RefMut<Book.Book> = book;
	const _owned: std.Owned<Book.Book> = book;
	book[Symbol.dispose]();

	// RefMut<T> reborrows as Ref<T>, but cannot be consumed or disposed.
	const mutBook: std.RefMut<Book.Book> = Shelf.bookMut(shelf, 0);
	const _reborrowed: std.Ref<Book.Book> = mutBook;
	Book.pages(mutBook);
	Book.retitle(mutBook, std.str("ok"));
	// @ts-expect-error RefMut<T> cannot be passed where owned T is required
	Shelf.add(shelf, mutBook);
	// @ts-expect-error RefMut<T> is non-owning and has no Symbol.dispose
	mutBook[Symbol.dispose]();

	// Ref<T> cannot be mutated, passed as RefMut<T>, consumed, or disposed.
	const sharedBook: std.Ref<Book.Book> = Shelf.book(shelf, 0);
	Book.pages(sharedBook);
	// @ts-expect-error Ref<T> cannot be passed to &mut self
	Book.retitle(sharedBook, std.str("no"));
	// @ts-expect-error Ref<T> is not assignable to RefMut<T>
	const _badMut: std.RefMut<Book.Book> = sharedBook;
	// @ts-expect-error Ref<T> cannot be passed where owned T is required
	Shelf.add(shelf, sharedBook);
	// @ts-expect-error Ref<T> is non-owning and has no Symbol.dispose
	sharedBook[Symbol.dispose]();

	// Consuming `self` preserves normal return type and rejects Ref/RefMut.
	const _sum: std.u64 = Counter.intoSum(counter, 1);
	const counterMut: std.RefMut<Counter.Counter> = counter;
	const counterRef: std.Ref<Counter.Counter> = counter;
	// @ts-expect-error RefMut<Counter> cannot be consumed by intoSum
	Counter.intoSum(counterMut, 1);
	// @ts-expect-error Ref<Counter> cannot be consumed by intoSum
	Counter.intoSum(counterRef, 1);
	// @ts-expect-error RefMut<Counter> cannot be consumed by intoLabel
	Counter.intoLabel(counterMut, undefined);

	// Distinct handle brands are incompatible, and an unbranded owned value is not assignable to any branded handle.
	// @ts-expect-error Shelf is not assignable to Ref<Book>
	Book.pages(shelf);
	// @ts-expect-error Ref<Shelf> is not assignable to Ref<Book>
	const _wrongRef: std.Ref<Book.Book> = shelf;
	const bareHandle = shelf as unknown as std.Owned<unknown>;
	// @ts-expect-error an unbranded owned value is not assignable to Ref<Book>
	Book.pages(bareHandle);

	void [_pages, _r, _rm, _owned, _reborrowed, _badMut, _sum, _wrongRef];
}

// 2. Consuming async `self` preserves std.Call<T> contract and rejects Ref/RefMut.
export function consumingAsync(local: Local.Local): std.Call<number> {
	const localRef: std.Ref<Local.Local> = local;
	const localMut: std.RefMut<Local.Local> = local;
	// @ts-expect-error Ref<Local> cannot be consumed by Local.later
	Local.later(localRef);
	// @ts-expect-error RefMut<Local> cannot be consumed by Local.later
	Local.later(localMut);
	return Local.later(local);
}

// 3. Exact variance: Ref/Slice are covariant (out T); RefMut/Owned/SliceMut are invariant (in out T).
interface Base {
	readonly id: number;
}
interface Derived extends Base {
	readonly extra: string;
}

export function variance(
	refBase: std.Ref<Base>,
	refDerived: std.Ref<Derived>,
	mutBase: std.RefMut<Base>,
	mutDerived: std.RefMut<Derived>,
	ownedBase: std.Owned<Base>,
	ownedDerived: std.Owned<Derived>,
	sliceBase: std.Slice<Base>,
	sliceDerived: std.Slice<Derived>,
	sliceMutBase: std.SliceMut<Base>,
	sliceMutDerived: std.SliceMut<Derived>,
): void {
	// Covariant Ref<out T>
	const _rUp: std.Ref<Base> = refDerived;
	// @ts-expect-error Ref<out T> is not contravariant
	const _rDown: std.Ref<Derived> = refBase;

	// Invariant RefMut<in out T>
	// @ts-expect-error RefMut<in out T> is invariant (not covariant)
	const _mUp: std.RefMut<Base> = mutDerived;
	// @ts-expect-error RefMut<in out T> is invariant (not contravariant)
	const _mDown: std.RefMut<Derived> = mutBase;

	// Invariant Owned<in out T>
	// @ts-expect-error Owned<in out T> is invariant (not covariant)
	const _oUp: std.Owned<Base> = ownedDerived;
	// @ts-expect-error Owned<in out T> is invariant (not contravariant)
	const _oDown: std.Owned<Derived> = ownedBase;

	// Covariant Slice<out T>
	const _sUp: std.Slice<Base> = sliceDerived;
	// @ts-expect-error Slice<out T> is not contravariant
	const _sDown: std.Slice<Derived> = sliceBase;

	// Invariant SliceMut<in out T>
	// @ts-expect-error SliceMut<in out T> is invariant (not covariant)
	const _smUp: std.SliceMut<Base> = sliceMutDerived;
	// @ts-expect-error SliceMut<in out T> is invariant (not contravariant)
	const _smDown: std.SliceMut<Derived> = sliceMutBase;
	// SliceMut<T> reborrows as Slice<T> and RefMut<readonly T[]>
	const _smToSlice: std.Slice<Base> = sliceMutBase;
	const _smToRef: std.Ref<readonly Base[]> = sliceMutDerived;

	void [_rUp, _rDown, _mUp, _mDown, _oUp, _oDown, _sUp, _sDown, _smUp, _smDown, _smToSlice, _smToRef];
}

// 4. ReadonlyBytes: extends Slice<Tagged<number, "u8">>, no .buffer, no mutators,
//    subarray() stays ReadonlyBytes, slice() and std.copyBytes() return Uint8Array<ArrayBuffer>.
export function readonlyBytes(
	b: std.ReadonlyBytes,
	i64Slice: std.Slice<std.Tagged<std.i64, "i64">>,
	pointRef: std.Ref<std.Tagged<std.DeepReadonly<Point>, "api_Point">>,
	msg: Message.Message,
	scratch: Scratch.Scratch,
): void {
	const _len: number = b.length;
	const _at: number | undefined = b.at(0);
	const _copy1: Uint8Array<ArrayBuffer> = b.slice(0, 2);
	const _copy2: Uint8Array<ArrayBuffer> = std.copyBytes(b);
	const _sub: std.ReadonlyBytes = b.subarray(1, 3);
	const _asSlice: std.Slice<std.Tagged<number, "u8">> = b;
	const _asRef: std.Ref<readonly std.Tagged<number, "u8">[]> = b;
	for (const _byte of b) {
		void _byte;
	}

	// @ts-expect-error ReadonlyBytes has no .buffer
	void b.buffer;
	// @ts-expect-error ReadonlyBytes has no .set()
	b.set([1, 2]);
	// @ts-expect-error ReadonlyBytes has no .fill()
	b.fill(0);
	// @ts-expect-error ReadonlyBytes has no .reverse()
	b.reverse();
	// @ts-expect-error ReadonlyBytes has no .sort()
	b.sort();
	// @ts-expect-error ReadonlyBytes cannot be indexed for mutation
	b[0] = 1;
	// @ts-expect-error ReadonlyBytes is not assignable to writable Uint8Array
	const _writable: Uint8Array = b;
	// @ts-expect-error ReadonlyBytes.subarray() returns ReadonlyBytes, not writable Uint8Array
	const _writableSub: Uint8Array = b.subarray(1);
	// @ts-expect-error ReadonlyBytes is shared, not RefMut
	const _mutBytes: std.RefMut<readonly std.Tagged<number, "u8">[]> = b;

	// Nominal Rust-type tags prevent mismatched slice and record borrows at compile time.
	// @ts-expect-error ReadonlyBytes (&[u8]) cannot be passed as &[u32]
	api.sumU32(b);
	// @ts-expect-error &[i64] cannot be passed as &[u32]
	api.sumU32(i64Slice);
	// @ts-expect-error Ref<Point> cannot be passed where Ref<Label> is expected
	api.labelName(pointRef);

	// Distinct container borrows do not conflate with ReadonlyBytes (&[u8]).
	// @ts-expect-error ReadonlyBytes (&[u8]) is not Ref<Uint8Array> (&Vec<u8>)
	api.vecView(b);
	// @ts-expect-error ReadonlyBytes (&[u8]) is not Ref<std.Bytes> (&Bytes)
	api.bytesView(b);
	// @ts-expect-error ReadonlyBytes (&[u8]) is not Ref<FixedArray<u8, 3>> (&[u8; 3])
	api.arrayView(b);

	// `&mut [u8]` and `&mut str` reborrow as their shared forms, and no shared one is exclusive.
	const _bytesMut: std.BytesRefMut = Scratch.bytesMut(scratch);
	const _bytesShared: std.ReadonlyBytes = _bytesMut;
	const _textMut: std.StrRefMut = Scratch.textMut(scratch);
	const _textShared: std.StrRef = _textMut;
	// @ts-expect-error ReadonlyBytes (&[u8]) is not BytesRefMut (&mut [u8])
	const _badBytesMut: std.BytesRefMut = _bytesShared;
	// @ts-expect-error StrRef (&str) is not StrRefMut (&mut str)
	const _badTextMut: std.StrRefMut = _textShared;

	// Borrowed `&Bytes` returns `ReadonlyBytes` directly (no `Ref<Bytes>` wrapper).
	const _payload: std.ReadonlyBytes = Message.payloadGet(msg);
	const _payloadHead: std.ReadonlyBytes = api.head(_payload, 2);
	const _payloadLen: number | std.u64 = api.len(_payload);
	// @ts-expect-error borrowed &Bytes returns ReadonlyBytes, not writable Uint8Array
	const _badPayload: Uint8Array = Message.payloadGet(msg);

	void [
		_textShared,
		_badBytesMut,
		_badTextMut,
		_len,
		_at,
		_copy1,
		_copy2,
		_sub,
		_asSlice,
		_asRef,
		_writable,
		_writableSub,
		_mutBytes,
		_payload,
		_payloadHead,
		_payloadLen,
		_badPayload,
	];
}

// 5. Strict StrRef (Ref<str>), DeepReadonly<R>, and view vs escaping borrow parameters.
export function strAndViews(
	sr: std.StrRef,
	s: std.Str,
	rawBytes: Uint8Array,
	rb: std.ReadonlyBytes,
	roLabel: std.DeepReadonly<Label>,
	roFields: std.DeepReadonly<ByteFields>,
	labelRef: std.Ref<std.Tagged<std.DeepReadonly<Label>, "api_Label">>,
	labelMut: std.RefMut<std.Tagged<Label, "api_Label">>,
	u32s: Uint32Array,
	u32Slice: std.Slice<std.Tagged<number, "u32">>,
): void {
	const _text: string = sr.toString();
	const _utf8: Uint8Array<ArrayBuffer> = sr.utf8();
	const _bytes: std.ReadonlyBytes = sr.asBytes();
	const _asRef: std.Ref<std.str> = sr;

	// @ts-expect-error StrRef is strict and not assignable to string
	const _badStr: string = sr;
	// @ts-expect-error StrRef (&str) is not assignable to owned std.Str
	const _badOwnedStr: std.Str = sr;
	// @ts-expect-error StrRef (&str) is not assignable to Ref<std.Str> (&String)
	api.textOf(sr);
	// @ts-expect-error StrRef is not directly assignable to ReadonlyBytes (use .asBytes())
	const _badBytes: std.ReadonlyBytes = sr;

	// Escaping borrow params require strict StrRef / ReadonlyBytes.
	const _w: std.StrRef = api.firstWord(sr);
	const _h: std.ReadonlyBytes = api.head(rb, 2);
	// @ts-expect-error plain std.Str cannot be passed to escaping &str parameter
	api.firstWord(s);
	// @ts-expect-error plain Uint8Array cannot be passed to escaping &[u8] parameter
	api.head(rawBytes, 2);

	// RefMut<Tagged<Label>> reborrows cleanly as Ref<Tagged<DeepReadonly<Label>>>.
	api.labelName(labelMut);
	api.cowWords(labelMut);

	// Non-escaping sync view params accept both plain values and borrows.
	Book.new(s, 1);
	Book.new(sr, 1);
	api.find(rawBytes, rb);
	api.cowWords(roLabel);
	api.cowWords(labelRef);
	api.sumU32(u32s);
	api.sumU32(u32Slice);

	// DeepReadonly<R> prevents top-level and nested field mutation.
	// @ts-expect-error DeepReadonly<Label> forbids mutating top-level fields
	roLabel.name = s;
	if (roLabel.at !== undefined) {
		// @ts-expect-error DeepReadonly<Label> forbids mutating nested record fields
		roLabel.at.x = 1;
	}
	// @ts-expect-error DeepReadonly<ByteFields> forbids mutating fields
	roFields.plain = rawBytes;

	void [_text, _utf8, _bytes, _asRef, _badStr, _badOwnedStr, _badBytes, _w, _h];
}

// 6. ABI-2 std.char accepts single-scalar strings; numeric code points use std.charCode.
export function abi2Char(): void {
	const _a: std.Char = std.char("a");
	const _code: std.Char = std.charCode(65);
	// @ts-expect-error ABI-2 std.char rejects numbers (use std.charCode)
	std.char(65);
	void [_a, _code];
}

// 7. Platform boundaries: `withSignal` keeps a call's type, and owned byte copies are
//    standalone `Uint8Array<ArrayBuffer>`s the Web's `BufferSource` APIs take.
export function platform(call: std.Call<std.u64>, signal: AbortSignal, bytes: std.Bytes, b: std.ReadonlyBytes, shared: Uint8Array<SharedArrayBuffer>): void {
	const _signalled: std.Call<std.u64> = call.withSignal(signal);
	const _source: BufferSource = bytes.slice();
	const _copy: Uint8Array<ArrayBuffer> = std.copyBytes(b);
	// @ts-expect-error withSignal takes an AbortSignal
	call.withSignal({ aborted: true });
	// @ts-expect-error ReadonlyBytes is no BufferSource: copy it first
	const _borrowed: BufferSource = b;
	// @ts-expect-error a SharedArrayBuffer's view is no owned copy
	const _sharedCopy: Uint8Array<ArrayBuffer> = shared;
	void [_signalled, _source, _copy, _borrowed, _sharedCopy];
}

export function ownedCopies(digest: Digest.Digest, shared: Uint8Array<SharedArrayBuffer>, view: Uint8Array<ArrayBufferLike>, port: MessagePort): void {
	Digest.sumSet(digest, view);
	const returned = Digest.flipped(digest, shared);
	crypto.subtle.digest("SHA-256", returned);
	port.postMessage(returned, [returned.buffer]);
	const fingerprint = api.fingerprint(std.str("00000000"));
	if (fingerprint.ok) port.postMessage(fingerprint.value, [fingerprint.value.buffer]);
	const [boxed] = api.boxedTuple(shared);
	const copies: BufferSource[] = [boxed, ...api.keyBytes([shared]), ...api.keyFixed([view])];
	void copies;
}
