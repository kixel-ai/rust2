// A.d.ts
export type A = {
	b: number;
};
export declare function debug(self: A): string;
export declare function eq(a: A, b: A): boolean;

// Area.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
import type { Size } from "./Size.js";
declare const brand$: unique symbol;
export type Area = std.Owned<Area> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Area>): string;
export declare function clone(self: std.Ref<Area>): Area;
export declare function new$(size: Size): Area;
export { new$ as new };
export declare function size(self: std.Ref<Area>): Size;
export declare function pixels(self: std.Ref<Area>): std.u64;
export declare function scaledPoint(self: std.Ref<Area>, by: Point): std.u64;

// Array_.d.ts
export type Array_ =
	| { tag: "U8x4"; _0: number };

// Atlas.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
export type Atlas = {
	points: ([std.Str, Point])[];
	ids: number[];
};
export declare function debug(self: Atlas): string;
export declare function eq(a: Atlas, b: Atlas): boolean;
export declare function with$(self: Atlas, name: std.Str | std.StrRef, at: Point): Atlas;
export { with$ as with };

// B.d.ts
export type B =
	| { tag: "One" }
	| { tag: "Two"; _0: number };
export declare function debug(self: B): string;
export declare function eq(a: B, b: B): boolean;

// Badge.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Badge = std.Owned<Badge> & {readonly [brand$]: true};
export declare function clone(self: Badge): Badge;
export declare function eq(a: Badge, b: Badge): boolean;
export declare function default$(): Badge;
export { default$ as default };
export declare function onOwnThread(self: Badge): boolean;

// Badged.d.ts
import type { Badge } from "./Badge.js";
import type * as Badge$ from "./Badge.js";
export type Badged = {
	badge: Badge;
};
export declare function eq(a: Badged, b: Badged): boolean;
export declare function default$(): Badged;
export { default$ as default };
export declare function onOwnThread(self: Badged): boolean;

// Badging.d.ts
import type { Badge } from "./Badge.js";
import type { Local } from "./Local.js";
import type * as Badge$ from "./Badge.js";
import type * as Badged$ from "./Badged.js";
export type Badging =
	| { tag: "Blank" }
	| { tag: "Badge"; _0: Badge };
export declare function default$(): Badging;
export { default$ as default };
export declare function badge(self: Badging): Badge | undefined;
export declare function onOwnThread(self: Badging): boolean;
export declare function local(self: Badging): Local;

// Barrier.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Barrier = std.Owned<Barrier> & {readonly [brand$]: true};
export declare function default$(): Barrier;
export { default$ as default };
export declare function new$(): Barrier;
export { new$ as new };
export declare function open(self: std.Ref<Barrier>): void;

// Batch.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Batch = std.Owned<Batch> & {readonly [brand$]: true};
export declare function new$(): Batch;
export { new$ as new };
export declare function push(self: std.RefMut<Batch>, v: number): boolean;
export declare function capacity(self: std.Ref<Batch>): std.u64;

// Batch2.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Batch2 = std.Owned<Batch2> & {readonly [brand$]: true};
export declare function new$(): Batch2;
export { new$ as new };
export declare function push(self: std.RefMut<Batch2>, v: number): boolean;
export declare function capacity(self: std.Ref<Batch2>): std.u64;

// Berth.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Berth = std.Owned<Berth> & {readonly [brand$]: true};
export declare function debug(self: Berth): string;
export declare function clone(self: Berth): Berth;
export declare function new$(at: number | undefined): Berth;
export { new$ as new };
export declare function at(self: Berth): number | undefined;

// Board.d.ts
import * as std from "@rust2/std";
import type { Counter } from "./Counter.js";
declare const brand$: unique symbol;
export type Board = std.Owned<Board> & {readonly [brand$]: true};
export declare function new$(counters: ([std.Str, Counter])[]): Board;
export { new$ as new };
export declare function intoCounters(self: Board): ([std.Str, Counter])[];
export declare function ranked(self: std.Ref<Board>): ([std.Str, Counter])[];
export declare function best(self: std.Ref<Board>): Counter;

// Book.d.ts
import * as std from "@rust2/std";
import type * as Shelf$ from "./Shelf.js";
declare const brand$: unique symbol;
export type Book = std.Owned<Book> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Book>): string;
export declare function clone(self: std.Ref<Book>): Book;
export declare function eq(a: std.Ref<Book>, b: std.Ref<Book>): boolean;
export declare function new$(title: std.Str | std.StrRef, pages: number): Book;
export { new$ as new };
export declare function title(self: std.Ref<Book>): std.StrRef;
export declare function pages(self: std.Ref<Book>): number;
export declare function retitle(self: std.RefMut<Book>, title: std.Str | std.StrRef): void;
export declare function same(self: std.Ref<Book>, other: std.Ref<Book>): boolean;

// BoxedU16.d.ts
export type BoxedU16 = {
	value: number;
};
export declare function debug(self: BoxedU16): string;
export declare function eq(a: BoxedU16, b: BoxedU16): boolean;

// BoxedU8.d.ts
export type BoxedU8 = {
	value: number;
};
export declare function debug(self: BoxedU8): string;
export declare function eq(a: BoxedU8, b: BoxedU8): boolean;

// Buffer.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Buffer = std.Owned<Buffer> & {readonly [brand$]: true};
export declare function new$(len: number): Buffer;
export { new$ as new };
export declare function blank(self: std.RefMut<Buffer>): void;
export declare function zeroed(self: std.Ref<Buffer>): boolean;

// Builtin.d.ts
import * as std from "@rust2/std";
export type Builtin =
	| { tag: "Any"; _0: Int32Array }
	| { tag: "Boolean"; _0: std.f64 }
	| { tag: "Int"; _0: std.f64 }
	| { tag: "Native"; _0: std.f64 };
export declare function eq(a: Builtin, b: Builtin): boolean;

// ByteFields.d.ts
import * as std from "@rust2/std";
import type { ByteItem } from "./ByteItem.js";
export type ByteFields = {
	payload: std.Bytes;
	extra: std.Bytes | undefined;
	parts: std.Bytes[];
	item: ByteItem;
};
export declare function asRef(value: ByteFields): std.OwnedRef<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>;
export declare function asMut(value: ByteFields): std.OwnedRefMut<std.Tagged<ByteFields, "api_ByteFields">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>): ByteFields;

// ByteItem.d.ts
import * as std from "@rust2/std";
export type ByteItem =
	| { tag: "Empty" }
	| { tag: "Data"; _0: std.Bytes };

// C.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type C = std.Owned<C> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<C>): string;
export declare function eq(a: std.Ref<C>, b: std.Ref<C>): boolean;
export declare function new$(value: number): C;
export { new$ as new };

// CancellationError.d.ts
export type CancellationError = {
	code: number;
};

// Cancelled.d.ts
export type Cancelled = {
	step: number;
};
export declare function debug(self: Cancelled): string;
export declare function eq(a: Cancelled, b: Cancelled): boolean;

// Cell.d.ts
import * as std from "@rust2/std";
export type Cell = {
	row: number;
	col: number;
};
export declare function debug(self: Cell): string;
export declare function eq(a: Cell, b: Cell): boolean;
export declare function hash(self: Cell): std.u64;

// Channel.d.ts
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.js";
import type { Feed } from "./Feed.js";
declare const brand$: unique symbol;
export type Channel = std.Owned<Channel> & {readonly [brand$]: true};
export declare function clone(self: std.Ref<Channel>): Channel;
export declare function default$(): Channel;
export { default$ as default };
export declare function new$(): Channel;
export { new$ as new };
export declare function clear(self: std.RefMut<Channel>): void;
export declare function send(self: std.Ref<Channel>, payload: Uint8Array | std.Bytes): void;
export declare function recv(self: std.Ref<Channel>): std.Call<std.Bytes>;
export declare function notify(self: std.Ref<Channel>, waker: () => void): void;
export declare function sendLater(self: std.Ref<Channel>, payload: Uint8Array | std.Bytes): std.Call<void>;
export declare function tagged(self: std.Ref<Channel>, tag: std.StrRef): std.Call<std.Str>;
export declare function itemized(self: std.Ref<Channel>, items: Uint32Array | undefined): std.Call<std.u64>;
export declare function pollTake(self: std.Ref<Channel>): std.Call<std.Bytes>;
export declare function pollMeasure(self: std.RefMut<Channel>, extra: std.u64): std.Call<std.Result<std.u64, Error_>>;
export declare function listen(self: std.Ref<Channel>, cx: () => void): void;
export declare function recvSized(self: std.Ref<Channel>): std.Call<[std.Bytes, std.u64]>;
export declare function recvNonempty(self: std.Ref<Channel>): std.Call<std.Result<std.Bytes, Error_>>;
export declare function feed(self: std.Ref<Channel>): Feed;
export declare function sendFromThread(self: std.Ref<Channel>, payload: Uint8Array | std.Bytes): void;

// Choice.d.ts
import type { Mark } from "./Mark.js";
export type Choice =
	| { tag: "Empty" }
	| { tag: "Picked"; _0: Mark };

// Clash.d.ts
import * as std from "@rust2/std";
import type { Event } from "./Event.js";
import type { Moment } from "./Moment.js";
import type { Point } from "./Point.js";
import type { Reading } from "./Reading.js";
import type { Shape } from "./Shape.js";
import type { Stamp } from "./Stamp.js";
export type Clash =
	| { tag: "Point"; _0: Point }
	| { tag: "Shape"; _0: Shape }
	| { tag: "Event"; _0: Event }
	| { tag: "Double"; _0: std.f64 }
	| { tag: "Float"; _0: std.f32 }
	| { tag: "String"; _0: std.Str }
	| { tag: "Int"; _0: number }
	| { tag: "Boolean"; _0: boolean }
	| { tag: "Native"; _0: number }
	| { tag: "Bytes"; _0: Uint8Array }
	| { tag: "Any" }
	| { tag: "Unit" }
	| { tag: "Waker" }
	| { tag: "Mut" }
	| { tag: "Pair"; _0: number; _1: number }
	| { tag: "Stamp"; _0: std.i64 }
	| { tag: "Moment"; _0: Moment };
export declare function debug(self: Clash): string;
export declare function eq(a: Clash, b: Clash): boolean;
export declare function point(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>): Point | undefined;
export declare function of(value: std.f64): Clash;
export declare function bytes(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>): std.Bytes;
export declare function reading(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, kotlin: number): Reading;
export declare function listed(java: Uint32Array, kotlin: std.RefMut<std.Tagged<number, "u32">>): Uint32Array[];
export declare function after(first: Promise<unknown>, kotlin: std.f64): std.Call<Clash>;
export declare function joined(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, lent: Uint8Array | std.Bytes | std.ReadonlyBytes, owned: Uint8Array | std.Bytes, maybe: Uint8Array | std.Bytes | undefined): std.Bytes;
export declare function tagged(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, tag: std.StrRef): std.Call<std.Str>;
export declare function stamp(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, kotlin: std.u64): Stamp;
export declare function moment(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, kotlin: std.u64): Moment;
export declare function at(api: Point): Clash;
export declare function describe(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>, text: std.Str | std.StrRef, n: number, shape: Shape, out: std.RefMut<std.Tagged<number, "u32">>): std.Str;
export declare function asRef(value: Clash): std.OwnedRef<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>;
export declare function asMut(value: Clash): std.OwnedRefMut<std.Tagged<Clash, "api_Clash">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Clash>, "api_Clash">>): Clash;

// ClashAny.d.ts
import * as std from "@rust2/std";
export type ClashAny = {
	typeUrl: std.Str;
};
export declare function debug(self: ClashAny): string;
export declare function eq(a: ClashAny, b: ClashAny): boolean;
export declare function hash(self: ClashAny): std.u64;

// ClashBreak.d.ts
export type ClashBreak = {
	_0: number;
};
export declare function debug(self: ClashBreak): string;
export declare function eq(a: ClashBreak, b: ClashBreak): boolean;
export declare function SP_(): ClashBreak;
export declare function SP(): ClashBreak;

// ClashCandidate.d.ts
export type ClashCandidate =
	| { tag: "None" }
	| { tag: "Match"; _0: number };
export declare function debug(self: ClashCandidate): string;
export declare function eq(a: ClashCandidate, b: ClashCandidate): boolean;

// ClashChange.d.ts
export type ClashChange =
	| { tag: "Set"; new2: number; new: number }
	| { tag: "Clear" };
export declare function debug(self: ClashChange): string;
export declare function eq(a: ClashChange, b: ClashChange): boolean;

// ClashCount.d.ts
export interface ClashCount {
	next(): number;
	close?(): void;
}

// ClashDescribed.d.ts
export type ClashDescribed = {
	description: number;
	debugDescription: number;
};
export declare function toString(self: ClashDescribed): string;
export declare function debug(self: ClashDescribed): string;
export declare function eq(a: ClashDescribed, b: ClashDescribed): boolean;

// ClashEmptyString.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type ClashEmptyString = std.Owned<ClashEmptyString> & {readonly [brand$]: true};
export declare function isEmpty(self: std.Ref<ClashEmptyString>): boolean;

// ClashEraser.d.ts
export interface ClashEraser {
	delete_(new_: number, new_2: number): number;
	delete$(): number;
	close?(): void;
}

// ClashErrno.d.ts
export type ClashErrno = {
	errno: number;
};
export declare function debug(self: ClashErrno): string;
export declare function eq(a: ClashErrno, b: ClashErrno): boolean;
export declare function NULL(): ClashErrno;

// ClashEscaped.d.ts
export type ClashEscaped = {
	new: number;
};
export declare function debug(self: ClashEscaped): string;
export declare function eq(a: ClashEscaped, b: ClashEscaped): boolean;
export declare function delete_(self: ClashEscaped, new_2: number, new_: number): number;
export declare function delete$(self: ClashEscaped): number;
export { delete$ as delete };

// ClashLevel.d.ts
export type ClashLevel =
	| "Default"
	| "Debug";
export declare function debug(self: ClashLevel): string;
export declare function default$(): ClashLevel;
export { default$ as default };
export declare function index(self: ClashLevel): number;

// ClashMalformed.d.ts
export type ClashMalformed = {
	at: number;
};
export declare function toString(self: ClashMalformed): string;
export declare function debug(self: ClashMalformed): string;
export declare function eq(a: ClashMalformed, b: ClashMalformed): boolean;
export declare function is(self: ClashMalformed, at: number): boolean;

// ClashNotch.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type ClashNotch = std.Owned<ClashNotch> & {readonly [brand$]: true};
export declare function toString(self: std.Ref<ClashNotch>): string;
export declare function debug(self: std.Ref<ClashNotch>): string;
export declare function clone(self: std.Ref<ClashNotch>): ClashNotch;
export declare function eq(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): boolean;
export declare function hash(self: std.Ref<ClashNotch>): std.u64;
export declare function partialCmp(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): number | undefined;
export declare function cmp(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): number;
export declare function default$(): ClashNotch;
export { default$ as default };
export declare function new$(count: number): ClashNotch;
export { new$ as new };
export declare function count(self: std.Ref<ClashNotch>): number;

// ClashOp.d.ts
export type ClashOp =
	| "Delete_"
	| "Delete";
export declare function debug(self: ClashOp): string;

// ClashReader.d.ts
import * as std from "@rust2/std";
import type { ClashMalformed } from "./ClashMalformed.js";
declare const brand$: unique symbol;
export type ClashReader = std.Owned<ClashReader> & {readonly [brand$]: true};
export declare function new$(bytes: Uint8Array | std.Bytes): ClashReader;
export { new$ as new };
export declare function readByte(self: std.RefMut<ClashReader>): std.Result<number, ClashMalformed>;
export declare function unreadByte(self: std.RefMut<ClashReader>): std.Result<undefined, ClashMalformed>;
export declare function wait(self: std.Ref<ClashReader>, ms: std.u64): void;

// ClashSeed.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type ClashSeed = std.Owned<ClashSeed> & {readonly [brand$]: true};
export declare function default$(): ClashSeed;
export { default$ as default };
export declare function default_(): ClashSeed;
export declare function value(self: std.Ref<ClashSeed>): number;
export declare function bool(self: std.Ref<ClashSeed>): boolean;

// ClashShift.d.ts
export type ClashShift =
	| { tag: "Up"; _0: number }
	| { tag: "Down" }
	| { tag: "Tag"; _0: number };
export declare function debug(self: ClashShift): string;
export declare function eq(a: ClashShift, b: ClashShift): boolean;

// ClashSource.d.ts
export interface ClashSource {
	wait(): void;
	readByte(): number;
	close?(): void;
}

// ClashSpan.d.ts
import * as std from "@rust2/std";
export type ClashSpan = {
	width: number;
};
export declare function toString(self: ClashSpan): string;
export declare function debug(self: ClashSpan): string;
export declare function eq(a: ClashSpan, b: ClashSpan): boolean;
export declare function width(self: ClashSpan): number;
export declare function toString_(self: ClashSpan): std.Str;

// ClashStore.d.ts
import * as std from "@rust2/std";
import type { Ticket } from "./Ticket.js";
declare const brand$: unique symbol;
export type ClashStore = std.Owned<ClashStore> & {readonly [brand$]: true};
export declare function new$(count: number): ClashStore;
export { new$ as new };
export declare function free(self: std.Ref<ClashStore>): number;
export declare function close(self: std.Ref<ClashStore>): number;
export declare function wait(self: std.Ref<ClashStore>): void;
export declare function finalize(self: std.Ref<ClashStore>): void;
export declare function take(self: std.Ref<ClashStore>, ticket: Ticket): number;
export declare function take_(ticket: Ticket): number;
export declare function count_(): number;
export declare function count(self: std.Ref<ClashStore>): number;
export declare function open_(): ClashStore;
export declare function open(self: std.Ref<ClashStore>): number;

// ClashTag.d.ts
export type ClashTag =
	| { tag: "Application"; number: number }
	| { tag: "Private"; number: number };
export declare function debug(self: ClashTag): string;
export declare function eq(a: ClashTag, b: ClashTag): boolean;
export declare function number(self: ClashTag): number;

// ClashTank.d.ts
import * as std from "@rust2/std";
export type ClashTank =
	| { tag: "TOutput"; _0: number }
	| { tag: "Empty" };
export declare function debug(self: ClashTank): string;
export declare function eq(a: ClashTank, b: ClashTank): boolean;
export declare function awaited<T>(future: Promise<T>): std.Call<T>;

// ClashTone.d.ts
export type ClashTone = {
	hz: number;
};
export declare function debug(self: ClashTone): string;
export declare function eq(a: ClashTone, b: ClashTone): boolean;

// ClashTone_.d.ts
export type ClashTone_ = {
	db: number;
};
export declare function debug(self: ClashTone_): string;
export declare function eq(a: ClashTone_, b: ClashTone_): boolean;

// ClashUnderscored.d.ts
export type ClashUnderscored = {
	new2: number;
	new: number;
	debug: number;
	default: number;
};
export declare function debug(self: ClashUnderscored): string;
export declare function eq(a: ClashUnderscored, b: ClashUnderscored): boolean;
export declare function default$(): ClashUnderscored;
export { default$ as default };

// Clocked.d.ts
import type { Moment } from "./Moment.js";
export type Clocked = {
	at: Moment;
	count: number;
};
export declare function debug(self: Clocked): string;
export declare function eq(a: Clocked, b: Clocked): boolean;

// Codecs.d.ts
import * as std from "@rust2/std";
import type { TlsCodec } from "./TlsCodec.js";
declare const brand$: unique symbol;
export type Codecs = std.Owned<Codecs> & {readonly [brand$]: true};
export declare function default$(): Codecs;
export { default$ as default };
export declare function listGet(self: std.Ref<Codecs>): TlsCodec[];
export declare function listSet(self: std.RefMut<Codecs>, value: TlsCodec[]): void;
export declare function new$(): Codecs;
export { new$ as new };
export declare function ids(self: std.RefMut<Codecs>): number;

// CopyKey.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type CopyKey = std.Owned<CopyKey> & {readonly [brand$]: true};
export declare function clone(self: CopyKey): CopyKey;
export declare function eq(a: CopyKey, b: CopyKey): boolean;
export declare function hash(self: CopyKey): std.u64;
export declare function new$(id: number): CopyKey;
export { new$ as new };

// Core.d.ts
export type Core = {
	id: number;
};

// Countdown.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
declare const brand$: unique symbol;
export type Countdown = std.Owned<Countdown> & {readonly [brand$]: true};
export declare function new$(from: number): Countdown;
export { new$ as new };
export declare function told(from: number, log: Log): Countdown;
export declare function next(self: std.RefMut<Countdown>): std.Call<number | undefined>;
export declare function values(self: std.RefMut<Countdown>): std.Stream<number>;

// Counter.d.ts
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.js";
import type { Label } from "./Label.js";
import type { Point } from "./Point.js";
import type { PolarPoint } from "./PolarPoint.js";
import type { Size } from "./Size.js";
import type { WrapU32 } from "./WrapU32.js";
import type * as Registry$ from "./Registry.js";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type Counter = std.Owned<Counter> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Counter>): string;
export declare function clone(self: std.Ref<Counter>): Counter;
export declare function default$(): Counter;
export { default$ as default };
export declare function new$(name: std.Str | std.StrRef, start: std.u64): Counter;
export { new$ as new };
export declare function get(self: std.Ref<Counter>): std.u64;
export declare function offset(self: std.Ref<Counter>, handle: std.u64, h: std.u64): std.u64;
export declare function intoSum(self: Counter, close: std.u64): std.u64;
export declare function name(self: std.Ref<Counter>): std.StrRef;
export declare function add(self: std.RefMut<Counter>, n: std.u64): std.Result<std.u64, Error_>;
export declare function sub(self: std.RefMut<Counter>, n: std.u64): std.Result<std.u64, Error_>;
export declare function edited(self: std.Ref<Counter>): boolean;
export declare function plus(self: std.Ref<Counter>, other: Counter | undefined): std.u64;
export declare function clamped(self: std.Ref<Counter>, low: Counter | undefined, high: Counter | undefined): std.u64;
export declare function plusLater(self: std.Ref<Counter>, other: Counter | undefined): std.Call<std.u64>;
export declare function addTo(self: std.Ref<Counter>, other: Counter | undefined): boolean;
export declare function intoLabel(self: Counter, at: Point | undefined): Label;
export declare function rename(self: std.RefMut<Counter>, name: std.Str): void;
export declare function split(self: Counter, at: std.u64): [Counter, Counter];
export declare function halves(self: Counter): [Counter, Uint32Array];
export declare function halvesListed(self: Counter): [Counter, Uint32Array];
export declare function is(self: std.Ref<Counter>, name: std.Str | std.StrRef): boolean;
export declare function seededPoint(name: std.Str | std.StrRef, from: Point): Counter;
export declare function seededCounter(name: std.Str | std.StrRef, from: std.Ref<Counter>): Counter;
export declare function seededSize(name: std.Str | std.StrRef, from: Size): Counter;
export declare function seededWrapU32(name: std.Str | std.StrRef, from: WrapU32): Counter;
export declare function seededPolarPoint(name: std.Str | std.StrRef, from: PolarPoint): Counter;

// Cursor.d.ts
import * as std from "@rust2/std";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type Cursor = std.Owned<Cursor> & {readonly [brand$]: true};
export declare function at(self: std.Ref<Cursor>): std.u64;

// Deprecated.d.ts
export type Deprecated = {
	on: boolean;
	lower: number;
	deprecated: boolean;
};
export declare function debug(self: Deprecated): string;
export declare function eq(a: Deprecated, b: Deprecated): boolean;
export declare function default$(): Deprecated;
export { default$ as default };

// Der.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Der = std.Owned<Der> & {readonly [brand$]: true};
export declare function fromSlice(bytes: std.StaticBytes): Der;
export declare function shares(self: std.Ref<Der>, other: std.Ref<Der>): boolean;
export declare function bytes(self: std.Ref<Der>): std.Bytes;

// Dial.d.ts
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.js";
import type * as ClashSpan$ from "./ClashSpan.js";
import type * as Counter$ from "./Counter.js";
import type * as Error_$ from "./Error_.js";
import type * as Log$ from "./Log.js";
import type * as Spawned$ from "./Spawned.js";
import type * as index$ from "./index.js";
export type Dial = {
	level: std.u64;
	before: std.u64;
};
export declare function debug(self: Dial): string;
export declare function eq(a: Dial, b: Dial): boolean;
export declare function default$(): Dial;
export { default$ as default };
export declare function turn(self: Dial, by: std.u64): std.Result<Dial, Error_>;
export declare function max(self: Dial): Dial;

// Digest.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Digest = std.Owned<Digest> & {readonly [brand$]: true};
export declare function sumGet(self: std.Ref<Digest>): Uint8Array<ArrayBuffer>;
export declare function sumSet(self: std.RefMut<Digest>, value: Uint8Array): void;
export declare function new$(): Digest;
export { new$ as new };
export declare function flipped(self: std.Ref<Digest>, mask: Uint8Array): Uint8Array<ArrayBuffer>;

// DoubleArray.d.ts
export type DoubleArray = {
	len: number;
};
export declare function debug(self: DoubleArray): string;
export declare function eq(a: DoubleArray, b: DoubleArray): boolean;

// Draft.d.ts
import * as std from "@rust2/std";
import type * as Ledger$ from "./Ledger.js";
declare const brand$: unique symbol;
export type Draft = std.Owned<Draft> & {readonly [brand$]: true};
export declare function edited(self: Draft): boolean;
export declare function describe(self: Draft): std.Str;
export declare function commit(self: Draft): number;
export declare function titleGet(self: Draft): std.Str;
export declare function titleSet(self: Draft, value: std.Str): void;
export declare function lines(self: Draft): number;
export declare function write(self: Draft, line: std.Str | std.StrRef): void;

// Epilogue.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
declare const brand$: unique symbol;
export type Epilogue = std.Owned<Epilogue> & {readonly [brand$]: true};
export declare function new$(sink: Log, id: number): Epilogue;
export { new$ as new };
export declare function redirect(self: std.RefMut<Epilogue>, sink: Log): void;

// Error_.d.ts
import * as std from "@rust2/std";
import type * as Counter$ from "./Counter.js";
export type Error_ =
	| { tag: "Underflow"; by: std.u64 }
	| { tag: "Overflow" };
export declare function toString(self: Error_): string;
export declare function debug(self: Error_): string;
export declare function eq(a: Error_, b: Error_): boolean;

// Event.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
export type Event =
	| { tag: "Moved"; _0: Point }
	| { tag: "Named"; name: std.Str }
	| { tag: "Done" };
export declare function debug(self: Event): string;
export declare function eq(a: Event, b: Event): boolean;
export declare function asRef(value: Event): std.OwnedRef<std.Tagged<std.DeepReadonly<Event>, "api_Event">>;
export declare function asMut(value: Event): std.OwnedRefMut<std.Tagged<Event, "api_Event">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Event>, "api_Event">>): Event;

// Extent.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Extent = {readonly [brand$]: true};
export declare function debug(self: Extent): string;
export declare function eq(a: Extent, b: Extent): boolean;
export declare function startGet(self: Extent): std.u64;
export declare function startSet(self: std.RefMut<std.Tagged<Extent, "api_Extent">>, value: std.u64): void;
export declare function new$(start: std.u64, len: std.u64): Extent;
export { new$ as new };
export declare function end(self: Extent): std.u64;
export declare function slide(self: std.RefMut<std.Tagged<Extent, "api_Extent">>, by: std.u64): std.u64;
export declare function asRef(value: Extent): std.OwnedRef<std.Tagged<Extent, "api_Extent">>;
export declare function asMut(value: Extent): std.OwnedRefMut<std.Tagged<Extent, "api_Extent">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Extent, "api_Extent">>): Extent;

// Family.d.ts
export type Family =
	| "Native";
export declare function debug(self: Family): string;

// Fault.d.ts
import * as std from "@rust2/std";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type Fault = std.Owned<Fault> & {readonly [brand$]: true};
export declare function toString(self: std.Ref<Fault>): string;
export declare function debug(self: std.Ref<Fault>): string;

// Feed.d.ts
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.js";
declare const brand$: unique symbol;
export type Feed = std.Owned<Feed> & {readonly [brand$]: true};
export declare function next(self: std.RefMut<Feed>): std.Call<std.Result<std.Bytes | undefined, Error_>>;
export declare function values(self: std.RefMut<Feed>): std.Stream<std.Result<std.Bytes, Error_>>;

// FiledReceipt.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type FiledReceipt = std.Owned<FiledReceipt> & {readonly [brand$]: true};
export declare function clone(self: FiledReceipt): FiledReceipt;
export declare function count(self: FiledReceipt): number;

// Folio.d.ts
import * as std from "@rust2/std";
import type { Hasp } from "./Hasp.js";
declare const brand$: unique symbol;
export type Folio = std.Owned<Folio> & {readonly [brand$]: true};
export declare function pageGet(self: std.Ref<Folio>): number;
export declare function pageSet(self: std.RefMut<Folio>, value: number): void;
export declare function titleGet(self: std.Ref<Folio>): std.Str;
export declare function titleSet(self: std.RefMut<Folio>, value: std.Str): void;
export declare function noteGet(self: std.Ref<Folio>): std.Str | undefined;
export declare function noteSet(self: std.RefMut<Folio>, value: std.Str | undefined): void;
export declare function haspGet(self: std.Ref<Folio>): std.Ref<Hasp>;
export declare function haspSet(self: std.RefMut<Folio>, value: Hasp): void;
export declare function dockGet(self: std.Ref<Folio>): std.Ref<Hasp>;
export declare function new$(page: number, title: std.Str | std.StrRef): Folio;
export { new$ as new };
export declare function seed(self: std.Ref<Folio>): number;

// Forged.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Forged = std.Owned<Forged> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Forged>): string;
export declare function eq(a: std.Ref<Forged>, b: std.Ref<Forged>): boolean;
export declare function nGet(self: std.Ref<Forged>): std.u64;
export declare function nSet(self: std.RefMut<Forged>, value: std.u64): void;
export declare function new$(n: std.u64): Forged;
export { new$ as new };

// Fudged.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Fudged = std.Owned<Fudged> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Fudged>): string;
export declare function clone(self: std.Ref<Fudged>): Fudged;
export declare function new$(n: std.u64): Fudged;
export { new$ as new };
export declare function n(self: std.Ref<Fudged>): std.u64;

// Gap.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Gap = std.Owned<Gap> & {readonly [brand$]: true};
export declare function debug(self: Gap): string;
export declare function clone(self: Gap): Gap;
export declare function eq(a: Gap, b: Gap): boolean;
export declare function new$(wide: std.u64, narrow: number): Gap;
export { new$ as new };
export declare function sum(self: Gap): std.u64;

// Gauge.d.ts
import * as std from "@rust2/std";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type Gauge = std.Owned<Gauge> & {readonly [brand$]: true};
export declare function clone(self: std.Ref<Gauge>): Gauge;
export declare function new$(level: std.u64): Gauge;
export { new$ as new };
export declare function set(self: std.Ref<Gauge>, level: std.u64): void;
export declare function level(self: std.Ref<Gauge>): std.u64;
export declare function intoLevel(self: Gauge): std.u64;
export declare function later(self: std.Ref<Gauge>): std.Call<std.u64>;
export declare function reaches(self: std.Ref<Gauge>, this_: std.u64): std.Call<boolean>;

// Grid.d.ts
import * as std from "@rust2/std";
import type { Cell } from "./Cell.js";
import type { Marks } from "./Marks.js";
export type Grid = {
	named: ([std.Str, number])[];
	cells: ([Cell, number])[];
	marked: Cell[];
	links: Map<number, ([number, number])[]>;
	layers: (([Cell, number])[])[];
	weights: ([Cell, std.f64])[];
	spare: Cell[] | undefined;
	layered: std.Option<Cell[]> | undefined;
	outcome: std.Result<Cell[], std.Str>;
	pair: [number, Cell[]];
	path: Cell[];
	marks: Marks;
};
export declare function debug(self: Grid): string;
export declare function eq(a: Grid, b: Grid): boolean;

// Guarded.d.ts
import * as std from "@rust2/std";
import type { Plain } from "./Plain.js";
import type { PlainFields } from "./PlainFields.js";
import type { PlainState } from "./PlainState.js";
import type * as Plain$ from "./Plain.js";
declare const brand$: unique symbol;
export type Guarded = std.Owned<Guarded> & {readonly [brand$]: true};
export declare function new$(n: std.u64): Guarded;
export { new$ as new };
export declare function nGet(self: std.Ref<Guarded>): std.u64;
export declare function onGet(self: std.Ref<Guarded>): boolean;
export declare function count(self: std.Ref<Guarded>): std.u64;
export declare function steps(self: std.Ref<Guarded>): std.u64;
export declare function locals(self: std.Ref<Guarded>): number;
export declare function visit(self: std.Ref<Guarded>): number;
export declare function again(self: std.Ref<Guarded>): Plain;
export declare function againIfOn(self: std.Ref<Guarded>): Plain | undefined;
export declare function fields(self: std.Ref<Guarded>): PlainFields;
export declare function state(self: std.Ref<Guarded>): PlainState;
export declare function beside(self: std.Ref<Guarded>, text: std.Str | std.StrRef): BigUint64Array;

// Handle.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Handle = std.Owned<Handle> & {readonly [brand$]: true};
export declare function new$(count: number): Handle;
export { new$ as new };
export declare function count(self: std.Ref<Handle>): number;
export declare function later(count: number): std.Call<Handle>;

// Hasher.d.ts
export type Hasher = {
	seed: number;
};

// Hasp.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Hasp = std.Owned<Hasp> & {readonly [brand$]: true};
export declare function default$(): Hasp;
export { default$ as default };
export declare function set(self: std.Ref<Hasp>): boolean;

// Hits.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Hits = {readonly [brand$]: true};
export declare function debug(self: Hits): string;
export declare function eq(a: Hits, b: Hits): boolean;
export declare function default$(): Hits;
export { default$ as default };
export declare function hitsGet(self: Hits): std.u64;
export declare function hitsSet(self: std.RefMut<std.Tagged<Hits, "api_Hits">>, value: std.u64): void;
export declare function missesGet(self: Hits): std.u64;
export declare function missesSet(self: std.RefMut<std.Tagged<Hits, "api_Hits">>, value: std.u64): void;
export declare function of(hits: std.u64, misses: std.u64): Hits;
export declare function add(self: std.RefMut<std.Tagged<Hits, "api_Hits">>, other: Hits): void;
export declare function eq_(self: std.RefMut<std.Tagged<Hits, "api_Hits">>, other: Hits): boolean;
export declare function asRef(value: Hits): std.OwnedRef<std.Tagged<Hits, "api_Hits">>;
export declare function asMut(value: Hits): std.OwnedRefMut<std.Tagged<Hits, "api_Hits">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Hits, "api_Hits">>): Hits;

// Holder.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Holder = std.Owned<Holder> & {readonly [brand$]: true};
export declare function new$(level: std.u64): Holder;
export { new$ as new };
export declare function levelGet(self: std.Ref<Holder>): std.u64;
export declare function doubled(self: std.Ref<Holder>): std.u64;

// Hooked.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Hooked = std.Owned<Hooked> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Hooked>): string;
export declare function eq(a: std.Ref<Hooked>, b: std.Ref<Hooked>): boolean;
export declare function nGet(self: std.Ref<Hooked>): std.u64;
export declare function nSet(self: std.RefMut<Hooked>, value: std.u64): void;
export declare function new$(n: std.u64): Hooked;
export { new$ as new };
export declare function count(self: std.Ref<Hooked>): std.u64;

// IdKey.d.ts
import * as std from "@rust2/std";
import type { CopyKey } from "./CopyKey.js";
export type IdKey = {
	id: number;
	ignored: std.f64;
	kotlin: std.PathBuf;
	handle: CopyKey | undefined;
};
export declare function eq(a: IdKey, b: IdKey): boolean;
export declare function hash(self: IdKey): std.u64;

// InnerU8.d.ts
export type InnerU8 = {
	value: number;
};
export declare function debug(self: InnerU8): string;
export declare function eq(a: InnerU8, b: InnerU8): boolean;

// Instant.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Instant = std.Owned<Instant> & {readonly [brand$]: true};
export declare function debug(self: Instant): string;
export declare function clone(self: Instant): Instant;
export declare function eq(a: Instant, b: Instant): boolean;
export declare function hash(self: Instant): std.u64;
export declare function partialCmp(a: Instant, b: Instant): number | undefined;
export declare function cmp(a: Instant, b: Instant): number;

// IoError.d.ts
import * as std from "@rust2/std";
import type { IoErrorKind } from "./IoErrorKind.js";
declare const brand$: unique symbol;
export type IoError = std.Owned<IoError> & {readonly [brand$]: true};
export declare function toString(self: std.Ref<IoError>): string;
export declare function debug(self: std.Ref<IoError>): string;
export declare function kind(self: std.Ref<IoError>): IoErrorKind;
export declare function rawOsError(self: std.Ref<IoError>): number | undefined;

// IoErrorKind.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type IoErrorKind = {readonly [brand$]: true};
export declare function toString(self: IoErrorKind): string;
export declare function debug(self: IoErrorKind): string;
export declare function eq(a: IoErrorKind, b: IoErrorKind): boolean;
export declare function hash(self: IoErrorKind): std.u64;
export declare function partialCmp(a: IoErrorKind, b: IoErrorKind): number | undefined;
export declare function cmp(a: IoErrorKind, b: IoErrorKind): number;

// Journal.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
import type * as Logger$ from "./Logger.js";
declare const brand$: unique symbol;
export type Journal = std.Owned<Journal> & {readonly [brand$]: true};
export declare function new$(sink: Log): Journal;
export { new$ as new };
export declare function redirect(self: std.RefMut<Journal>, sink: Log): void;
export declare function write(self: std.Ref<Journal>, line: std.Str | std.StrRef): boolean;

// Json.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Json = std.Owned<Json> & {readonly [brand$]: true};
export declare function parse(input: std.Str | std.StrRef): std.Result<Json, std.Str>;
export declare function toText(self: std.Ref<Json>): std.Str;

// JvmField.d.ts
export type JvmField = {
	n: number;
};
export declare function debug(self: JvmField): string;
export declare function eq(a: JvmField, b: JvmField): boolean;

// JvmStatic.d.ts
export type JvmStatic = {
	n: number;
};
export declare function debug(self: JvmStatic): string;
export declare function eq(a: JvmStatic, b: JvmStatic): boolean;

// Key.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Key = std.Owned<Key> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Key>): string;
export declare function clone(self: std.Ref<Key>): Key;
export declare function eq(a: std.Ref<Key>, b: std.Ref<Key>): boolean;
export declare function hash(self: std.Ref<Key>): std.u64;
export declare function new$(name: std.Str | std.StrRef): Key;
export { new$ as new };
export declare function hashOf(self: std.Ref<Key>): std.u64;

// KeyBag.d.ts
import * as std from "@rust2/std";
import type { Key } from "./Key.js";
declare const brand$: unique symbol;
export type KeyBag = std.Owned<KeyBag> & {readonly [brand$]: true};
export declare function eq(a: std.Ref<KeyBag>, b: std.Ref<KeyBag>): boolean;
export declare function hash(self: std.Ref<KeyBag>): std.u64;
export declare function keyGet(self: std.Ref<KeyBag>): std.Ref<Key>;
export declare function keySet(self: std.RefMut<KeyBag>, value: Key): void;
export declare function new$(key: Key): KeyBag;
export { new$ as new };

// KeyFields.d.ts
import * as std from "@rust2/std";
import type { Tagged } from "./Tagged.js";
export type KeyFields = {
	paths: std.PathBuf[];
	names: ([std.PathBuf, number])[];
	point: Uint32Array;
	tags: Tagged[];
	address: std.SocketAddr;
	bytes: Uint8Array;
	elapsed: std.Duration;
};
export declare function eq(a: KeyFields, b: KeyFields): boolean;
export declare function hash(self: KeyFields): std.u64;

// KeyIndex.d.ts
import * as std from "@rust2/std";
import type { Key } from "./Key.js";
declare const brand$: unique symbol;
export type KeyIndex = std.Owned<KeyIndex> & {readonly [brand$]: true};
export declare function new$(keys: Key[]): KeyIndex;
export { new$ as new };
export declare function contains(self: std.Ref<KeyIndex>, key: std.Ref<Key>): boolean;

// KeyRef.d.ts
import * as std from "@rust2/std";
import type { CopyKey } from "./CopyKey.js";
export type KeyRef = {
	key: CopyKey;
};
export declare function eq(a: KeyRef, b: KeyRef): boolean;
export declare function hash(self: KeyRef): std.u64;

// Knob.d.ts
import * as std from "@rust2/std";
import type * as Dial$ from "./Dial.js";
export type Knob = {
	level: std.u64;
};
export declare function debug(self: Knob): string;
export declare function eq(a: Knob, b: Knob): boolean;
export declare function default$(): Knob;
export { default$ as default };
export declare function doubled(self: Knob): std.u64;

// Label.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
export type Label = {
	name: std.Str;
	at: Point | undefined;
	ttl: std.Duration | undefined;
};
export declare function debug(self: Label): string;
export declare function eq(a: Label, b: Label): boolean;
export declare function words(self: std.Ref<std.Tagged<std.DeepReadonly<Label>, "api_Label">>): std.Result<[std.StrRef, std.StrRef | undefined], std.Ref<std.Tagged<std.Str, "String">>>;
export declare function asRef(value: Label): std.OwnedRef<std.Tagged<std.DeepReadonly<Label>, "api_Label">>;
export declare function asMut(value: Label): std.OwnedRefMut<std.Tagged<Label, "api_Label">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Label>, "api_Label">>): Label;

// Labeled.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Labeled = std.Owned<Labeled> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Labeled>): string;
export declare function eq(a: std.Ref<Labeled>, b: std.Ref<Labeled>): boolean;
export declare function hash(self: std.Ref<Labeled>): std.u64;
export declare function new$(label: std.Str): Labeled;
export { new$ as new };
export declare function label(self: std.Ref<Labeled>): std.StrRef;

// Labelled.d.ts
export type Labelled =
	| { tag: "Tagged"; tag$: number }
	| { tag: "Bare" };
export declare function debug(self: Labelled): string;
export declare function eq(a: Labelled, b: Labelled): boolean;

// Lamp.d.ts
import * as std from "@rust2/std";
export type Lamp =
	| { tag: "Off" }
	| { tag: "On"; level: number };
export declare function debug(self: Lamp): string;
export declare function eq(a: Lamp, b: Lamp): boolean;
export declare function toggle(self: std.RefMut<std.Tagged<Lamp, "api_Lamp">>): boolean;
export declare function asRef(value: Lamp): std.OwnedRef<std.Tagged<std.DeepReadonly<Lamp>, "api_Lamp">>;
export declare function asMut(value: Lamp): std.OwnedRefMut<std.Tagged<Lamp, "api_Lamp">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Lamp>, "api_Lamp">>): Lamp;

// Latch.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Latch = std.Owned<Latch> & {readonly [brand$]: true};
export declare function clone(self: std.Ref<Latch>): Latch;
export declare function default$(): Latch;
export { default$ as default };
export declare function set(self: std.Ref<Latch>, value: number): boolean;
export declare function get(self: std.Ref<Latch>): number | undefined;

// Layered.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Layered = std.Owned<Layered> & {readonly [brand$]: true};
export declare function new$(): Layered;
export { new$ as new };
export declare function titleGet(self: std.Ref<Layered>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<Layered>): number;

// Leaf.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Leaf = std.Owned<Leaf> & {readonly [brand$]: true};
export declare function new$(name: std.Str | std.StrRef): Leaf;
export { new$ as new };

// Ledger.d.ts
import * as std from "@rust2/std";
import type { Draft } from "./Draft.js";
import type { Error_ } from "./Error_.js";
import type { FiledReceipt } from "./FiledReceipt.js";
import type { Receipt } from "./Receipt.js";
import type { Slip } from "./Slip.js";
import type { Tab } from "./Tab.js";
import type * as Draft$ from "./Draft.js";
declare const brand$: unique symbol;
export type Ledger = std.Owned<Ledger> & {readonly [brand$]: true};
export declare function default$(): Ledger;
export { default$ as default };
export declare function new$(): Ledger;
export { new$ as new };
export declare function edit(self: Ledger): std.Result<Draft, Error_>;
export declare function published(self: std.Ref<Ledger>): number;
export declare function title(self: std.Ref<Ledger>): std.Str;
export declare function seal(self: std.RefMut<Ledger>): void;
export declare function receipt(self: Ledger): Receipt;
export declare function noted(self: Ledger): Receipt;
export declare function fileReceipt(self: Ledger, item: Receipt): FiledReceipt;
export declare function tab(self: Ledger): Tab;
export declare function slip(self: Ledger): Slip;

// LeftRightU8.d.ts
import type { RightU8 } from "./RightU8.js";
export type LeftRightU8 = {
	value: RightU8;
};
export declare function debug(self: LeftRightU8): string;
export declare function eq(a: LeftRightU8, b: LeftRightU8): boolean;

// LeftU8.d.ts
export type LeftU8 = {
	value: number;
};
export declare function debug(self: LeftU8): string;
export declare function eq(a: LeftU8, b: LeftU8): boolean;

// Level.d.ts
export type Level =
	| "Error"
	| "Warn"
	| "Info"
	| "Debug"
	| "Trace";
export declare function toString(self: Level): string;
export declare function partialCmp(a: Level, b: Level): number | undefined;
export declare function cmp(a: Level, b: Level): number;

// Lexicon.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Lexicon = std.Owned<Lexicon> & {readonly [brand$]: true};
export declare function default$(): Lexicon;
export { default$ as default };
export declare function new$(): Lexicon;
export { new$ as new };
export declare function words(self: std.Ref<Lexicon>): std.Str[];
export declare function cows(self: std.Ref<Lexicon>): std.Str[];
export declare function lent(self: std.Ref<Lexicon>): std.Str[];
export declare function either(self: std.Ref<Lexicon>, n: number): std.Result<std.Str, std.Str> | undefined;
export declare function last(self: std.Ref<Lexicon>): std.Str | undefined;
export declare function boxed(self: std.Ref<Lexicon>): std.Str;
export declare function bytes(self: std.Ref<Lexicon>): Uint8Array<ArrayBuffer>[];
export declare function pairs(self: std.Ref<Lexicon>): ([std.Str, std.Str])[];

// LimitsBytes.d.ts
import * as std from "@rust2/std";
export type LimitsBytes = {
	low: std.Bytes;
	high: std.Bytes;
};
export declare function debug(self: LimitsBytes): string;
export declare function eq(a: LimitsBytes, b: LimitsBytes): boolean;

// LimitsDuration.d.ts
import * as std from "@rust2/std";
export type LimitsDuration = {
	low: std.Duration;
	high: std.Duration;
};
export declare function debug(self: LimitsDuration): string;
export declare function eq(a: LimitsDuration, b: LimitsDuration): boolean;

// Local.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Local = std.Owned<Local> & {readonly [brand$]: true};
export declare function clone(self: std.Ref<Local>): Local;
export declare function eq(a: std.Ref<Local>, b: std.Ref<Local>): boolean;
export declare function hash(self: std.Ref<Local>): std.u64;
export declare function default$(): Local;
export { default$ as default };
export declare function view(self: std.Ref<Local>): std.Ref<Local>;
export declare function viewMut(self: std.RefMut<Local>): std.RefMut<Local>;
export declare function new$(): Local;
export { new$ as new };
export declare function bump(self: std.Ref<Local>): number;
export declare function share(self: std.Ref<Local>): Local;
export declare function later(self: Local): std.Call<number>;
export declare function visit(self: std.Ref<Local>, f: () => number): number;
export declare function pollCount(self: Local): std.Call<number>;
export declare function threadNumber(self: std.Ref<Local>): std.u64;
export declare function onOwnThread(self: std.Ref<Local>): boolean;

// LocalWaiter.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type LocalWaiter = std.Owned<LocalWaiter> & {readonly [brand$]: true};
export declare function new$(waker: () => void): LocalWaiter;
export { new$ as new };
export declare function pollReady(n: number): std.Call<number>;

// Log.d.ts
import * as std from "@rust2/std";
export interface Log {
	log(level: number, line: std.Str): boolean;
	close?(): void;
}

// LogCount.d.ts
export type LogCount = {
	kept: number;
};
export declare function debug(self: LogCount): string;
export declare function eq(a: LogCount, b: LogCount): boolean;

// LogKeeper.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type LogKeeper = std.Owned<LogKeeper> & {readonly [brand$]: true};
export declare function new$(log: Log): LogKeeper;
export { new$ as new };

// LogThread.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
declare const brand$: unique symbol;
export type LogThread = std.Owned<LogThread> & {readonly [brand$]: true};
export declare function new$(log: Log, line: std.Str): LogThread;
export { new$ as new };
export declare function join(self: LogThread): boolean;

// Logger.d.ts
import * as std from "@rust2/std";
import type { Log } from "./Log.js";
declare const brand$: unique symbol;
export type Logger = std.Owned<Logger> & {readonly [brand$]: true};
export declare function new$(sink: Log): Logger;
export { new$ as new };
export declare function write(self: std.Ref<Logger>, line: std.Str | std.StrRef): boolean;
export declare function writeFromThread(self: std.Ref<Logger>, line: std.Str | std.StrRef): boolean;

// LongArray.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type LongArray = {readonly [brand$]: true};
export declare function debug(self: LongArray): string;
export declare function eq(a: LongArray, b: LongArray): boolean;
export declare function new$(low: std.u64, high: std.u64): LongArray;
export { new$ as new };
export declare function c(self: LongArray): std.u64;
export declare function also(self: LongArray, f: (a0: std.u64) => void): void;

// Loose.d.ts
declare const brand$: unique symbol;
export type Loose = {readonly [brand$]: true};
export declare function debug(self: Loose): string;
export declare function eq(a: Loose, b: Loose): boolean;
export declare function new$(n: number, tag: number): Loose;
export { new$ as new };
export declare function tag(self: Loose): number;

// MacrosStreams.d.ts
export type MacrosStreams = {
	stdin: number;
	stdout: number;
	stderr: number;
	errno: number;
};
export declare function debug(self: MacrosStreams): string;
export declare function eq(a: MacrosStreams, b: MacrosStreams): boolean;

// Mark.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Mark = std.Owned<Mark> & {readonly [brand$]: true};
export declare function debug(self: Mark): string;
export declare function clone(self: Mark): Mark;
export declare function eq(a: Mark, b: Mark): boolean;
export declare function of(count: std.u64): Mark;
export declare function count(self: Mark): std.u64;
export declare function add(self: Mark, by: std.u64): void;

// Marker.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
declare const brand$: unique symbol;
export type Marker = std.Owned<Marker> & {readonly [brand$]: true};
export declare function new$(label: std.Str | std.StrRef, x: number, y: number): Marker;
export { new$ as new };
export declare function label(self: std.Ref<Marker>): std.Str;
export declare function x(self: std.Ref<Marker>): number;
export declare function y(): number;
export declare function xGet(self: std.Ref<Marker>): number;
export declare function xSet(self: std.RefMut<Marker>, value: number): void;
export declare function yGet(self: std.Ref<Marker>): number;
export declare function ySet(self: std.RefMut<Marker>, value: number): void;
export declare function offset(self: std.Ref<Marker>, dx: number, dy: number): Point;

// Marks.d.ts
import type { Cell } from "./Cell.js";
export type Marks =
	| { tag: "Blank" }
	| { tag: "Cells"; _0: Cell[] };
export declare function debug(self: Marks): string;
export declare function eq(a: Marks, b: Marks): boolean;

// MaybeBadged.d.ts
import type { Badge } from "./Badge.js";
import type * as Badge$ from "./Badge.js";
export type MaybeBadged = {
	badge: Badge | undefined;
};
export declare function default$(): MaybeBadged;
export { default$ as default };

// Measure.d.ts
import * as std from "@rust2/std";
import type { Numbers } from "./Numbers.js";
import type * as Numbers$ from "./Numbers.js";
export type Measure = {
	value: std.f64;
	numbers: Numbers;
};
export declare function debug(self: Measure): string;
export declare function eq(a: Measure, b: Measure): boolean;
export declare function new$(value: std.f64, negative: boolean): Measure;
export { new$ as new };

// Message.d.ts
import * as std from "@rust2/std";
import type { Stamp } from "./Stamp.js";
declare const brand$: unique symbol;
export type Message = std.Owned<Message> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Message>): string;
export declare function clone(self: std.Ref<Message>): Message;
export declare function stampGet(self: std.Ref<Message>): Stamp | undefined;
export declare function stampSet(self: std.RefMut<Message>, value: Stamp | undefined): void;
export declare function payloadGet(self: std.Ref<Message>): std.ReadonlyBytes;
export declare function payloadSet(self: std.RefMut<Message>, value: Uint8Array | std.Bytes): void;
export declare function new$(stamp: Stamp | undefined, payload: Uint8Array | std.Bytes): Message;
export { new$ as new };
export declare function sent(self: std.Ref<Message>): boolean;

// Meter.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Meter = std.Owned<Meter> & {readonly [brand$]: true};
export declare function default$(): Meter;
export { default$ as default };
export declare function add(self: std.Ref<Meter>, n: std.u64): std.u64;
export declare function count(self: std.Ref<Meter>): std.u64;
export declare function sumLater(self: std.Ref<Meter>, other: std.Ref<Meter>): std.Call<std.u64>;
export declare function reset(self: std.RefMut<Meter>): void;

// Meters.d.ts
import * as std from "@rust2/std";
import type { Meter } from "./Meter.js";
declare const brand$: unique symbol;
export type Meters = std.Owned<Meters> & {readonly [brand$]: true};
export declare function default$(): Meters;
export { default$ as default };
export declare function lastGet(self: std.Ref<Meters>): std.Ref<Meter>;
export declare function lastSet(self: std.RefMut<Meters>, value: Meter): void;
export declare function spareGet(self: std.Ref<Meters>): std.Ref<Meter> | undefined;
export declare function spareSet(self: std.RefMut<Meters>, value: Meter | undefined): void;
export declare function new$(): Meters;
export { new$ as new };
export declare function first(self: std.Ref<Meters>): std.Ref<Meter>;
export declare function clear(self: std.RefMut<Meters>): void;

// Moment.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Moment = {readonly [brand$]: true};
export declare function debug(self: Moment): string;
export declare function eq(a: Moment, b: Moment): boolean;
export declare function new$(ticks: std.u64, rate: std.u64): Moment | undefined;
export { new$ as new };
export declare function millis(self: Moment): std.u64;
export declare function after(self: Moment, ticks: std.u64): Moment;

// Moor.d.ts
import * as std from "@rust2/std";
import type { Hasp } from "./Hasp.js";
declare const brand$: unique symbol;
export type Moor = std.Owned<Moor> & {readonly [brand$]: true};
export declare function haspGet(self: std.Ref<Moor>): std.Ref<Hasp>;
export declare function new$(set: boolean): Moor;
export { new$ as new };
export declare function reset(self: std.RefMut<Moor>): void;

// Name.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Name = std.Owned<Name> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Name>): string;
export declare function clone(self: std.Ref<Name>): Name;
export declare function eq(a: std.Ref<Name>, b: std.Ref<Name>): boolean;
export declare function owned(text: std.Str): Name;
export declare function asStr(self: std.Ref<Name>): std.StrRef;
export declare function join(self: std.Ref<Name>, other: std.Ref<Name>): Name;
export declare function borrowed(text: std.StaticStr): Name;
export declare function shares(self: std.Ref<Name>, other: std.Ref<Name>): boolean;
export declare function rename(self: std.RefMut<Name>, text: std.Str): void;

// NeedleF32.d.ts
import * as std from "@rust2/std";
export type NeedleF32 = {
	level: std.f32;
};

// Node.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Node = std.Owned<Node> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Node>): string;
export declare function valueGet(self: std.Ref<Node>): std.u64;
export declare function valueSet(self: std.RefMut<Node>, value: std.u64): void;
export declare function nextGet(self: std.Ref<Node>): std.Ref<Node> | undefined;
export declare function nextSet(self: std.RefMut<Node>, value: Node | undefined): void;
export declare function new$(value: std.u64, next: Node | undefined): Node;
export { new$ as new };
export declare function push(self: std.RefMut<Node>, value: std.u64): void;
export declare function sum(self: std.Ref<Node>): std.u64;

// NonZeros.d.ts
import * as std from "@rust2/std";
export type NonZeros = {
	u8: std.NonZero<number>;
	u16: std.NonZero<number>;
	u32: std.NonZero<number>;
	u64: std.NonZero<std.u64>;
	usize: std.NonZero<std.u64>;
	i8: std.NonZero<number>;
	i16: std.NonZero<number>;
	i32: std.NonZero<number>;
	i64: std.NonZero<std.i64>;
	isize: std.NonZero<std.i64>;
};
export declare function debug(self: NonZeros): string;

// Note.d.ts
import * as std from "@rust2/std";
export type Note = {
	text: std.Str | undefined;
};
export declare function debug(self: Note): string;
export declare function eq(a: Note, b: Note): boolean;
export declare function default$(): Note;
export { default$ as default };

// Numbers.d.ts
export type Numbers = {
	u16s: Uint16Array;
	u32s: Uint32Array;
	u64s: BigUint64Array;
	i8s: Int8Array;
	i16s: Int16Array;
	i32s: Int32Array;
	i64s: BigInt64Array;
	f32s: Float32Array;
	f64s: Float64Array;
	some: Int32Array | undefined;
};
export declare function debug(self: Numbers): string;
export declare function eq(a: Numbers, b: Numbers): boolean;
export declare function edges(): Numbers;
export declare function zero(negative: boolean): Numbers;
export declare function reversed(self: Numbers): Numbers;

// OptIn.d.ts
export type OptIn = {
	n: number;
};
export declare function debug(self: OptIn): string;
export declare function eq(a: OptIn, b: OptIn): boolean;

// OuterInnerU8.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type OuterInnerU8 = std.Owned<OuterInnerU8> & {readonly [brand$]: true};
export declare function new$(value: number): OuterInnerU8;
export { new$ as new };
export declare function get(self: std.Ref<OuterInnerU8>): number;

// Packaged.d.ts
import type { Point } from "./Point.js";
import type { Shape } from "./Shape.js";
export type Packaged = {
	api: number;
};
export declare function debug(self: Packaged): string;
export declare function eq(a: Packaged, b: Packaged): boolean;
export declare function point(self: Packaged): Point;
export declare function shape(self: Packaged): Shape;

// Packet.d.ts
import * as std from "@rust2/std";
export type Packet = {
	seq: number;
	payload: std.Bytes;
};
export declare function advance(self: std.RefMut<std.Tagged<Packet, "api_Packet">>): void;
export declare function asRef(value: Packet): std.OwnedRef<std.Tagged<std.DeepReadonly<Packet>, "api_Packet">>;
export declare function asMut(value: Packet): std.OwnedRefMut<std.Tagged<Packet, "api_Packet">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Packet>, "api_Packet">>): Packet;

// PacketBatch.d.ts
import * as std from "@rust2/std";
import type { Packet } from "./Packet.js";
export type PacketBatch = {
	packet: Packet;
	parts: std.Str[];
	tail: Uint16Array;
};

// PadU16.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type PadU16 = std.Owned<PadU16> & {readonly [brand$]: true};
export declare function wide(): PadU16;
export declare function tag(self: std.Ref<PadU16>): number;
export declare function title(self: std.Ref<PadU16>): number;
export declare function titleGet(self: std.Ref<PadU16>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<PadU16>): number;
export declare function describe(self: std.Ref<PadU16>): std.Str;

// PadU8.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type PadU8 = std.Owned<PadU8> & {readonly [brand$]: true};
export declare function small(): PadU8;
export declare function describe(self: std.Ref<PadU8>): std.Str;
export declare function titleGet(self: std.Ref<PadU8>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<PadU8>): number;

// PairNonZeroU16.d.ts
import * as std from "@rust2/std";
export type PairNonZeroU16 = {
	left: std.NonZero<number>;
	right: std.NonZero<number>;
};
export declare function debug(self: PairNonZeroU16): string;
export declare function eq(a: PairNonZeroU16, b: PairNonZeroU16): boolean;
export declare function swap(self: PairNonZeroU16): PairNonZeroU16;
export declare function even(self: PairNonZeroU16): boolean;

// PairSizeU8.d.ts
import type { PairU8Size } from "./PairU8Size.js";
import type { Size } from "./Size.js";
export type PairSizeU8 = {
	left: Size;
	right: number;
};
export declare function debug(self: PairSizeU8): string;
export declare function eq(a: PairSizeU8, b: PairSizeU8): boolean;
export declare function swap(self: PairSizeU8): PairU8Size;

// PairU32.d.ts
import type { PairU8Size } from "./PairU8Size.js";
import type { Size } from "./Size.js";
export type PairU32 = {
	left: number;
	right: number;
};
export declare function debug(self: PairU32): string;
export declare function eq(a: PairU32, b: PairU32): boolean;
export declare function swap(self: PairU32): PairU32;
export declare function even(self: PairU32): boolean;
export declare function sum(self: PairU32): number;
export declare function besideSize(self: PairU32, right: Size): PairU8Size;

// PairU8Size.d.ts
import type { PairSizeU8 } from "./PairSizeU8.js";
import type { Size } from "./Size.js";
export type PairU8Size = {
	left: number;
	right: Size;
};
export declare function debug(self: PairU8Size): string;
export declare function eq(a: PairU8Size, b: PairU8Size): boolean;
export declare function swap(self: PairU8Size): PairSizeU8;

// Parcel.d.ts
import * as std from "@rust2/std";
import type { Mark } from "./Mark.js";
export type Parcel = {
	mark: Mark;
	payload: std.Bytes;
};
export declare function intoRef(value: Parcel): std.OwnedRef<std.Tagged<std.DeepReadonly<Parcel>, "api_Parcel">>;
export declare function intoMut(value: Parcel): std.OwnedRefMut<std.Tagged<Parcel, "api_Parcel">>;

// Part.d.ts
import * as std from "@rust2/std";
import type * as Pinned$ from "./Pinned.js";
declare const brand$: unique symbol;
export type Part = std.Owned<Part> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Part>): string;
export declare function eq(a: std.Ref<Part>, b: std.Ref<Part>): boolean;
export declare function hash(self: std.Ref<Part>): std.u64;
export declare function valueGet(self: std.Ref<Part>): std.u64;
export declare function valueSet(self: std.RefMut<Part>, value: std.u64): void;

// Pass.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Pass = std.Owned<Pass> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Pass>): string;
export declare function eq(a: std.Ref<Pass>, b: std.Ref<Pass>): boolean;
export declare function partialCmp(a: std.Ref<Pass>, b: std.Ref<Pass>): number | undefined;
export declare function cmp(a: std.Ref<Pass>, b: std.Ref<Pass>): number;
export declare function new$(number: number): Pass;
export { new$ as new };
export declare function redeem(self: Pass): number;

// PathEntry.d.ts
import * as std from "@rust2/std";
export type PathEntry = {
	path: std.PathBuf;
	count: number;
};
export declare function eq(a: PathEntry, b: PathEntry): boolean;
export declare function hash(self: PathEntry): std.u64;

// Peer.d.ts
import * as std from "@rust2/std";
export type Peer = {
	addr: std.SocketAddr;
	names: std.Str[];
};
export declare function debug(self: Peer): string;
export declare function eq(a: Peer, b: Peer): boolean;
export declare function aliases(self: std.Ref<std.Tagged<std.DeepReadonly<Peer>, "api_Peer">>): std.Str[];
export declare function next(self: std.Ref<std.Tagged<std.DeepReadonly<Peer>, "api_Peer">>, name: std.Str | std.StrRef): Peer;
export declare function asRef(value: Peer): std.OwnedRef<std.Tagged<std.DeepReadonly<Peer>, "api_Peer">>;
export declare function asMut(value: Peer): std.OwnedRefMut<std.Tagged<Peer, "api_Peer">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Peer>, "api_Peer">>): Peer;

// Pinboard.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Pinboard = std.Owned<Pinboard> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Pinboard>): string;
export declare function default$(): Pinboard;
export { default$ as default };
export declare function new$(): Pinboard;
export { new$ as new };
export declare function post(self: std.Ref<Pinboard>, text: std.Str | std.StrRef): void;
export declare function posts(self: std.Ref<Pinboard>): std.Str;
export declare function takePosts(self: std.Ref<Pinboard>): std.Str;
export declare function clear(self: std.RefMut<Pinboard>): void;

// Pinned.d.ts
import * as std from "@rust2/std";
import type { Part } from "./Part.js";
import type { Tally } from "./Tally.js";
declare const brand$: unique symbol;
export type Pinned = std.Owned<Pinned> & {readonly [brand$]: true};
export declare function valueGet(self: std.Ref<Pinned>): std.u64;
export declare function valueSet(self: std.RefMut<Pinned>, value: std.u64): void;
export declare function new$(value: std.u64): Pinned;
export { new$ as new };
export declare function tally(self: std.Ref<Pinned>): std.Ref<Tally>;
export declare function part(self: std.Ref<Pinned>): std.Ref<Part>;

// Placement.d.ts
import type { Core } from "./Core.js";
export type Placement =
	| { tag: "Anywhere" }
	| { tag: "Pinned"; _0: Core };

// Plain.d.ts
import * as std from "@rust2/std";
import type { PlainFields } from "./PlainFields.js";
import type { PlainState } from "./PlainState.js";
declare const brand$: unique symbol;
export type Plain = std.Owned<Plain> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Plain>): string;
export declare function eq(a: std.Ref<Plain>, b: std.Ref<Plain>): boolean;
export declare function hash(self: std.Ref<Plain>): std.u64;
export declare function nGet(self: std.Ref<Plain>): std.u64;
export declare function nSet(self: std.RefMut<Plain>, value: std.u64): void;
export declare function onGet(self: std.Ref<Plain>): boolean;
export declare function onSet(self: std.RefMut<Plain>, value: boolean): void;
export declare function new$(n: std.u64, on: boolean): Plain;
export { new$ as new };
export declare function count(self: std.Ref<Plain>): std.u64;
export declare function recount(self: std.RefMut<Plain>, n: std.u64): void;
export declare function steps(self: std.Ref<Plain>): std.u64;
export declare function locals(self: std.Ref<Plain>): number;
export declare function visit(self: std.Ref<Plain>): number;
export declare function again(self: std.Ref<Plain>): Plain;
export declare function againIfOn(self: std.Ref<Plain>): Plain | undefined;
export declare function fields(self: std.Ref<Plain>): PlainFields;
export declare function state(self: std.Ref<Plain>): PlainState;
export declare function beside(self: std.Ref<Plain>, text: std.Str | std.StrRef): BigUint64Array;

// PlainFields.d.ts
import * as std from "@rust2/std";
import type * as Plain$ from "./Plain.js";
export type PlainFields = {
	n: std.u64;
	on: boolean;
};
export declare function debug(self: PlainFields): string;
export declare function eq(a: PlainFields, b: PlainFields): boolean;

// PlainState.d.ts
import * as std from "@rust2/std";
import type * as Plain$ from "./Plain.js";
declare const brand$: unique symbol;
export type PlainState = std.Owned<PlainState> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<PlainState>): string;
export declare function eq(a: std.Ref<PlainState>, b: std.Ref<PlainState>): boolean;

// Platform.d.ts
export type Platform =
	| { tag: "Native"; _0: number };

// Point.d.ts
import * as std from "@rust2/std";
export type Point = {
	x: number;
	y: number;
};
export declare function debug(self: Point): string;
export declare function eq(a: Point, b: Point): boolean;
export declare function default$(): Point;
export { default$ as default };
export declare function offset(self: Point, dx: number, dy: number): Point;
export declare function getX(): number;
export declare function asRef(value: Point): std.OwnedRef<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function asMut(value: Point): std.OwnedRefMut<std.Tagged<Point, "api_Point">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Point>, "api_Point">>): Point;

// PolarPoint.d.ts
export type PolarPoint = {
	turns: number;
	distance: number;
};
export declare function debug(self: PolarPoint): string;
export declare function eq(a: PolarPoint, b: PolarPoint): boolean;

// PolarTurn.d.ts
export type PolarTurn = {
	whole: number;
};
export declare function debug(self: PolarTurn): string;
export declare function eq(a: PolarTurn, b: PolarTurn): boolean;

// Polar_Turn.d.ts
export type Polar_Turn = {
	part: number;
};
export declare function debug(self: Polar_Turn): string;
export declare function eq(a: Polar_Turn, b: Polar_Turn): boolean;

// Qualifiers.d.ts
import * as std from "@rust2/std";
export type Qualifiers = {
	api: std.f64;
	kotlin: std.f64;
};
export declare function eq(a: Qualifiers, b: Qualifiers): boolean;

// Quantity.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Quantity = std.Owned<Quantity> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Quantity>): string;
export declare function eq(a: std.Ref<Quantity>, b: std.Ref<Quantity>): boolean;
export declare function partialCmp(a: std.Ref<Quantity>, b: std.Ref<Quantity>): number | undefined;
export declare function new$(value: std.i64, unit: std.Char): Quantity;
export { new$ as new };

// Rank.d.ts
export type Rank =
	| { tag: "Unranked" }
	| { tag: "Ranked"; compare: number; partialCompare: number; compareTo: number; partialCompareTo: number };
export declare function debug(self: Rank): string;
export declare function eq(a: Rank, b: Rank): boolean;
export declare function partialCmp(a: Rank, b: Rank): number | undefined;
export declare function cmp(a: Rank, b: Rank): number;

// Rated.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Rated = {readonly [brand$]: true};
export declare function debug(self: Rated): string;
export declare function eq(a: Rated, b: Rated): boolean;
export declare function new$(count: std.u64, scale: std.u64): Rated;
export { new$ as new };
export declare function scale(self: Rated): std.u64;

// Reading.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
import type { Shape } from "./Shape.js";
export type Reading = {
	ok: boolean;
	level: std.f32;
	ratio: std.f64;
	mark: std.Char;
	shape: Shape;
	at: Point;
	note: std.Str;
	count: std.u64;
	offset: number;
	len: std.u64;
	tag: number;
};
export declare function debug(self: Reading): string;
export declare function eq(a: Reading, b: Reading): boolean;
export declare function next(self: std.Ref<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>): Reading | undefined;
export declare function asRef(value: Reading): std.OwnedRef<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>;
export declare function asMut(value: Reading): std.OwnedRefMut<std.Tagged<Reading, "api_Reading">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>): Reading;

// Receipt.d.ts
import * as std from "@rust2/std";
import type * as Draft$ from "./Draft.js";
import type * as Ledger$ from "./Ledger.js";
declare const brand$: unique symbol;
export type Receipt = std.Owned<Receipt> & {readonly [brand$]: true};
export declare function clone(self: Receipt): Receipt;
export declare function count(self: Receipt): number;

// Refusal.d.ts
import * as std from "@rust2/std";
import type * as index$ from "./index.js";
declare const brand$: unique symbol;
export type Refusal = std.Owned<Refusal> & {readonly [brand$]: true};
export declare function toString(self: std.Ref<Refusal>): string;
export declare function debug(self: std.Ref<Refusal>): string;

// Registry.d.ts
import * as std from "@rust2/std";
import type { Counter } from "./Counter.js";
declare const brand$: unique symbol;
export type Registry = std.Owned<Registry> & {readonly [brand$]: true};
export declare function default$(): Registry;
export { default$ as default };
export declare function firstGet(self: std.Ref<Registry>): std.Ref<Counter>;
export declare function firstSet(self: std.RefMut<Registry>, value: Counter): void;
export declare function new$(first: Counter): Registry;
export { new$ as new };
export declare function last(self: std.Ref<Registry>): std.Ref<Counter> | undefined;
export declare function push(self: std.RefMut<Registry>, counter: Counter): void;
export declare function edit(self: std.RefMut<Registry>, edit: (a0: std.RefMut<Counter>) => boolean): boolean;

// Regs.d.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.js";
declare const brand$: unique symbol;
export type Regs = {readonly [brand$]: true};
export declare function debug(self: Regs): string;
export declare function eq(a: Regs, b: Regs): boolean;
export declare function fcwGet(self: Regs): number;
export declare function fcwSet(self: std.RefMut<std.Tagged<Regs, "api_Regs">>, value: number): void;
export declare function wideGet(self: Regs): std.u64;
export declare function wideSet(self: std.RefMut<std.Tagged<Regs, "api_Regs">>, value: std.u64): void;
export declare function atGet(self: Regs): Point;
export declare function atSet(self: std.RefMut<std.Tagged<Regs, "api_Regs">>, value: Point): void;
export declare function tagGet(self: Regs): number;
export declare function tagSet(self: std.RefMut<std.Tagged<Regs, "api_Regs">>, value: number): void;
export declare function new$(fcw: number, wide: std.u64, at: Point): Regs;
export { new$ as new };
export declare function seed(self: Regs): number;
export declare function asRef(value: Regs): std.OwnedRef<std.Tagged<Regs, "api_Regs">>;
export declare function asMut(value: Regs): std.OwnedRefMut<std.Tagged<Regs, "api_Regs">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Regs, "api_Regs">>): Regs;

// Relabeled.d.ts
import * as std from "@rust2/std";
import type { Labeled } from "./Labeled.js";
import type * as Labeled$ from "./Labeled.js";
declare const brand$: unique symbol;
export type Relabeled = std.Owned<Relabeled> & {readonly [brand$]: true};
export declare function new$(label: std.Str): Relabeled;
export { new$ as new };
export declare function labeled(self: std.Ref<Relabeled>): std.Ref<Labeled>;

// Resolving.d.ts
import * as std from "@rust2/std";
import type { TlsResolver } from "./TlsResolver.js";
declare const brand$: unique symbol;
export type Resolving = std.Owned<Resolving> & {readonly [brand$]: true};
export declare function _0_get(self: std.Ref<Resolving>): TlsResolver;
export declare function _0_set(self: std.RefMut<Resolving>, value: TlsResolver): void;
export declare function new$(name: std.Str | std.StrRef): Resolving;
export { new$ as new };

// Retired.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Retired = std.Owned<Retired> & {readonly [brand$]: true};
export declare function new$(from: number): Retired;
export { new$ as new };
export declare function next(self: std.RefMut<Retired>): std.Call<number | undefined>;
export declare function values(self: std.RefMut<Retired>): std.Stream<number>;

// Retry.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Retry = std.Owned<Retry> & {readonly [brand$]: true};
export declare function limitGet(self: std.Ref<Retry>): number | undefined;
export declare function limitSet(self: std.RefMut<Retry>, value: number | undefined): void;
export declare function delayGet(self: std.Ref<Retry>): number | undefined;
export declare function delaySet(self: std.RefMut<Retry>, value: number | undefined): void;
export declare function new$(limit: number | undefined): Retry;
export { new$ as new };
export declare function limit(self: std.Ref<Retry>): number;
export declare function delay(self: std.Ref<Retry>): number;
export declare function setLimit(self: std.RefMut<Retry>, limit: number): void;

// RightLeftU8.d.ts
import type { LeftU8 } from "./LeftU8.js";
export type RightLeftU8 = {
	value: LeftU8;
};
export declare function debug(self: RightLeftU8): string;
export declare function eq(a: RightLeftU8, b: RightLeftU8): boolean;

// RightU8.d.ts
export type RightU8 = {
	value: number;
};
export declare function debug(self: RightU8): string;
export declare function eq(a: RightU8, b: RightU8): boolean;

// Rung.d.ts
import * as std from "@rust2/std";
export type Rung = {
	n: std.u64;
};
export declare function debug(self: Rung): string;
export declare function eq(a: Rung, b: Rung): boolean;
export declare function partialCmp(a: Rung, b: Rung): number | undefined;
export declare function cmp(a: Rung, b: Rung): number;

// Satchel.d.ts
import * as std from "@rust2/std";
import type { Book } from "./Book.js";
declare const brand$: unique symbol;
export type Satchel = std.Owned<Satchel> & {readonly [brand$]: true};
export declare function bookGet(self: std.Ref<Satchel>): Book;
export declare function bookSet(self: std.RefMut<Satchel>, value: Book): void;
export declare function new$(book: Book): Satchel;
export { new$ as new };
export declare function seed(self: std.Ref<Satchel>): number;

// Scan.d.ts
import * as std from "@rust2/std";
export interface Scan {
	scan(payload: Uint8Array, rest: Uint8Array | undefined): std.u64;
	close?(): void;
}

// Score.d.ts
import * as std from "@rust2/std";
import type { Mark } from "./Mark.js";
declare const brand$: unique symbol;
export type Score = {readonly [brand$]: true};
export declare function debug(self: Score): string;
export declare function of(count: std.u64): Score;
export declare function count(self: Score): std.u64;
export declare function add(self: std.RefMut<std.Tagged<Score, "api_Score">>, other: Score): void;
export declare function doubled(self: Score): Score;
export declare function take(self: std.RefMut<std.Tagged<Score, "api_Score">>): std.u64;
export declare function note(self: std.RefMut<std.Tagged<Score, "api_Score">>, mark: Mark): std.u64;
export declare function absorb(self: std.RefMut<std.Tagged<Score, "api_Score">>, other: std.RefMut<std.Tagged<Score, "api_Score">>): [std.u64, std.u64];
export declare function asRef(value: Score): std.OwnedRef<std.Tagged<Score, "api_Score">>;
export declare function asMut(value: Score): std.OwnedRefMut<std.Tagged<Score, "api_Score">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Score, "api_Score">>): Score;

// Scratch.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Scratch = std.Owned<Scratch> & {readonly [brand$]: true};
export declare function new$(text: std.Str | std.StrRef): Scratch;
export { new$ as new };
export declare function bytesMut(self: std.RefMut<Scratch>): std.BytesRefMut;
export declare function textMut(self: std.RefMut<Scratch>): std.StrRefMut;
export declare function partsMut(self: std.RefMut<Scratch>): [std.BytesRefMut | undefined, std.StrRefMut | undefined];
export declare function bytesPast(self: std.RefMut<Scratch>, mark: std.StrRef): std.BytesRefMut;
export declare function textPast(self: std.RefMut<Scratch>, mark: std.StrRef): std.StrRefMut | undefined;

// Seat.d.ts
import * as std from "@rust2/std";
import type { Mark } from "./Mark.js";
export type Seat = {
	mark: Mark;
	row: number;
};
export declare function debug(self: Seat): string;
export declare function eq(a: Seat, b: Seat): boolean;
export declare function count(self: std.Ref<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>): std.u64;
export declare function intoRef(value: Seat): std.OwnedRef<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>;
export declare function intoMut(value: Seat): std.OwnedRefMut<std.Tagged<Seat, "api_Seat">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>): Seat;

// Sensor.d.ts
export interface Sensor {
	read(): number;
	interface$(): number;
	close$(): void;
	close?(): void;
}

// Shadowed.d.ts
export type Shadowed = {
	other: Int32Array;
	a: number;
	b: number;
};
export declare function debug(self: Shadowed): string;
export declare function eq(a: Shadowed, b: Shadowed): boolean;

// Shape.d.ts
import * as std from "@rust2/std";
export type Shape =
	| "Circle"
	| "Square";
export declare function debug(self: Shape): string;
export declare function valueOf(name: std.Str | std.StrRef): Shape | undefined;
export declare function ALL(): Shape[];
export declare function BOTH(): Shape[];

// Sheet.d.ts
import * as std from "@rust2/std";
import type * as Draft$ from "./Draft.js";
declare const brand$: unique symbol;
export type Sheet = std.Owned<Sheet> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Sheet>): string;
export declare function clone(self: std.Ref<Sheet>): Sheet;
export declare function default$(): Sheet;
export { default$ as default };
export declare function titleGet(self: std.Ref<Sheet>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function titleSet(self: std.RefMut<Sheet>, value: std.Str): void;
export declare function new$(): Sheet;
export { new$ as new };
export declare function lines(self: std.Ref<Sheet>): number;
export declare function write(self: std.RefMut<Sheet>, line: std.Str | std.StrRef): void;
export declare function describe(self: std.Ref<Sheet>): std.Str;

// Shelf.d.ts
import * as std from "@rust2/std";
import type { Book } from "./Book.js";
import type { Leaf } from "./Leaf.js";
declare const brand$: unique symbol;
export type Shelf = std.Owned<Shelf> & {readonly [brand$]: true};
export declare function genreGet(self: std.Ref<Shelf>): std.StrRef;
export declare function new$(label: std.Str | std.StrRef): Shelf;
export { new$ as new };
export declare function add(self: std.RefMut<Shelf>, book: Book): void;
export declare function book(self: std.Ref<Shelf>, at: number): std.Ref<Book>;
export declare function bookMut(self: std.RefMut<Shelf>, at: number): std.RefMut<Book>;
export declare function label(self: std.Ref<Shelf>): std.StrRef;
export declare function find(self: std.Ref<Shelf>, title: std.Str | std.StrRef): std.Ref<Book> | undefined;
export declare function firstTitle(self: std.Ref<Shelf>): std.StrRef | undefined;
export declare function tuck(self: std.Ref<Shelf>, first: Leaf, second: Leaf): std.StrRef;
export declare function titled(self: std.Ref<Shelf>, title: std.StrRef): std.Ref<Book>;

// Site.d.ts
import * as std from "@rust2/std";
import type { Url } from "./Url.js";
declare const brand$: unique symbol;
export type Site = std.Owned<Site> & {readonly [brand$]: true};
export declare function homeGet(self: std.Ref<Site>): std.Ref<Url>;
export declare function homeSet(self: std.RefMut<Site>, value: Url): void;
export declare function new$(home: Url): Site;
export { new$ as new };

// Size.d.ts
export type Size = {
	width: number;
	height: number;
};
export declare function debug(self: Size): string;
export declare function eq(a: Size, b: Size): boolean;

// Slip.d.ts
import * as std from "@rust2/std";
import type { Receipt } from "./Receipt.js";
declare const brand$: unique symbol;
export type Slip = std.Owned<Slip> & {readonly [brand$]: true};
export declare function clone(self: Slip): Slip;
export declare function receiptGet(self: Slip): Receipt;
export declare function receiptSet(self: Slip, value: Receipt): void;
export declare function globalGet(self: Slip): Receipt;
export declare function globalSet(self: Slip, value: Receipt): void;
export declare function count(self: Slip): number;

// SlotU32.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type SlotU32 = std.Owned<SlotU32> & {readonly [brand$]: true};
export declare function valueGet(self: std.Ref<SlotU32>): number;
export declare function valueSet(self: std.RefMut<SlotU32>, value: number): void;
export declare function new$(value: number): SlotU32;
export { new$ as new };

// SlotU8.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type SlotU8 = std.Owned<SlotU8> & {readonly [brand$]: true};
export declare function valueGet(self: std.Ref<SlotU8>): number;
export declare function valueSet(self: std.RefMut<SlotU8>, value: number): void;
export declare function new$(value: number): SlotU8;
export { new$ as new };
export declare function value(self: std.Ref<SlotU8>): number;

// Span.d.ts
import * as std from "@rust2/std";
import type { Shape } from "./Shape.js";
export type Span = {
	bounds: [number, number];
	named: [std.Str, Shape] | undefined;
};
export declare function debug(self: Span): string;
export declare function eq(a: Span, b: Span): boolean;
export declare function asRef(value: Span): std.OwnedRef<std.Tagged<std.DeepReadonly<Span>, "api_Span">>;
export declare function asMut(value: Span): std.OwnedRefMut<std.Tagged<Span, "api_Span">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Span>, "api_Span">>): Span;

// Spawned.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Spawned = std.Owned<Spawned> & {readonly [brand$]: true};
export declare function new$(task: () => number): Spawned;
export { new$ as new };
export declare function join(self: Spawned): number;

// Spot.d.ts
import * as std from "@rust2/std";
import type { Json } from "./Json.js";
export type Spot = {
	x: number;
	y: number;
};
export declare function debug(self: Spot): string;
export declare function eq(a: Spot, b: Spot): boolean;
export declare function deserialize(deserializer: Json): std.Result<Spot, std.Str>;

// Stack.d.ts
import * as std from "@rust2/std";
import type { Counter } from "./Counter.js";
import type { Point } from "./Point.js";
import type { PolarPoint } from "./PolarPoint.js";
import type { Size } from "./Size.js";
import type { WrapU32 } from "./WrapU32.js";
declare const brand$: unique symbol;
export type Stack = std.Owned<Stack> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Stack>): string;
export declare function default$(): Stack;
export { default$ as default };
export declare function new$(): Stack;
export { new$ as new };
export declare function push(self: std.RefMut<Stack>, item: Counter): void;
export declare function pop(self: std.RefMut<Stack>): Counter | undefined;
export declare function depth(self: std.Ref<Stack>): std.u64;
export declare function depthPastPoint(self: std.Ref<Stack>, from: Point): std.u64;
export declare function depthPastCounter(self: std.Ref<Stack>, from: std.Ref<Counter>): std.u64;
export declare function depthPastSize(self: std.Ref<Stack>, from: Size): std.u64;
export declare function depthPastWrapU32(self: std.Ref<Stack>, from: WrapU32): std.u64;
export declare function depthPastPolarPoint(self: std.Ref<Stack>, from: PolarPoint): std.u64;

// Stage.d.ts
export type Stage =
	| { tag: "Init"; _0: number }
	| { tag: "Done" };
export declare function debug(self: Stage): string;
export declare function eq(a: Stage, b: Stage): boolean;

// Stamp.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Stamp = {readonly [brand$]: true};
export declare function debug(self: Stamp): string;
export declare function eq(a: Stamp, b: Stamp): boolean;
export declare function partialCmp(a: Stamp, b: Stamp): number | undefined;
export declare function cmp(a: Stamp, b: Stamp): number;
export declare function default$(): Stamp;
export { default$ as default };
export declare function fromMillis(millis: std.u64): Stamp;
export declare function secs(self: Stamp): std.u64;
export declare function whole(self: Stamp): Stamp;
export declare function later(self: Stamp, other: Stamp): boolean;

// Stamped.d.ts
import * as std from "@rust2/std";
import type { Stamp } from "./Stamp.js";
export type Stamped = {
	at: Stamp;
	count: number;
};
export declare function total(self: std.Ref<std.Tagged<std.DeepReadonly<Stamped>, "api_Stamped">>): std.u64;
export declare function asRef(value: Stamped): std.OwnedRef<std.Tagged<std.DeepReadonly<Stamped>, "api_Stamped">>;
export declare function asMut(value: Stamped): std.OwnedRefMut<std.Tagged<Stamped, "api_Stamped">>;

// StartSeekable.d.ts
import * as std from "@rust2/std";
export type StartSeekable = {
	at: std.u64;
};
export declare function debug(self: StartSeekable): string;
export declare function eq(a: StartSeekable, b: StartSeekable): boolean;

// Status.d.ts
export type Status =
	| "Moved"
	| "Kept";
export declare function debug(self: Status): string;

// StdNumParseIntError.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type StdNumParseIntError = std.Owned<StdNumParseIntError> & {readonly [brand$]: true};

// Stretch.d.ts
import * as std from "@rust2/std";
export interface Stretch {
	stretch(): std.u64;
	close?(): void;
}

// Tab.d.ts
import * as std from "@rust2/std";
import type { Ledger } from "./Ledger.js";
import type * as Ledger$ from "./Ledger.js";
declare const brand$: unique symbol;
export type Tab = std.Owned<Tab> & {readonly [brand$]: true};
export declare function ledgerGet(self: Tab): Ledger;
export declare function labelGet(self: Tab): std.Str;

// Tag.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Tag = std.Owned<Tag> & {readonly [brand$]: true};
export declare function default$(): Tag;
export { default$ as default };
export declare function new$(): Tag;
export { new$ as new };
export declare function tagged(self: std.RefMut<Tag>, n: std.RefMut<std.Tagged<number, "u32">>, f: () => std.Char): std.StrRef;

// TagAlias.d.ts
export type TagAlias =
	| "First"
	| "Second";

// TagChoice.d.ts
import * as std from "@rust2/std";
export type TagChoice =
	| { tag: "Left"; _0: number }
	| { tag: "Right"; _0: number };
export declare function eq(a: TagChoice, b: TagChoice): boolean;
export declare function hash(self: TagChoice): std.u64;

// Tagged.d.ts
import * as std from "@rust2/std";
export type Tagged = {
	id: number;
	label: std.Str;
};
export declare function debug(self: Tagged): string;
export declare function eq(a: Tagged, b: Tagged): boolean;
export declare function hash(self: Tagged): std.u64;
export declare function partialCmp(a: Tagged, b: Tagged): number | undefined;
export declare function cmp(a: Tagged, b: Tagged): number;

// TaggedOuter.d.ts
import * as std from "@rust2/std";
import type { Tagged } from "./Tagged.js";
export type TaggedOuter = {
	tag: Tagged;
	count: number;
};
export declare function eq(a: TaggedOuter, b: TaggedOuter): boolean;
export declare function hash(self: TaggedOuter): std.u64;

// Tallies.d.ts
import * as std from "@rust2/std";
import type { Meters } from "./Meters.js";
import type { Tally } from "./Tally.js";
import type * as Meters$ from "./Meters.js";
declare const brand$: unique symbol;
export type Tallies = std.Owned<Tallies> & {readonly [brand$]: true};
export declare function default$(): Tallies;
export { default$ as default };
export declare function new$(): Tallies;
export { new$ as new };
export declare function first(self: std.Ref<Tallies>): std.Ref<Tally>;
export declare function meters(self: std.Ref<Tallies>): std.Ref<Meters>;

// Tally.d.ts
import * as std from "@rust2/std";
import type { Barrier } from "./Barrier.js";
import type { Log } from "./Log.js";
declare const brand$: unique symbol;
export type Tally = std.Owned<Tally> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Tally>): string;
export declare function eq(a: std.Ref<Tally>, b: std.Ref<Tally>): boolean;
export declare function default$(): Tally;
export { default$ as default };
export declare function new$(): Tally;
export { new$ as new };
export declare function bump(self: std.Ref<Tally>): number;
export declare function bumpLater(self: Tally): std.Call<number>;
export declare function holdDropping(self: std.Ref<Tally>, log: Log, barrier: std.Ref<Barrier>): number;

// Ticket.d.ts
declare const brand$: unique symbol;
export type Ticket = {readonly [brand$]: true};
export declare function debug(self: Ticket): string;
export declare function eq(a: Ticket, b: Ticket): boolean;
export declare function new$(number: number): Ticket;
export { new$ as new };
export declare function number(self: Ticket): number;
export declare function wait(self: Ticket): void;
export declare function clones(): number;

// Tier.d.ts
export type Tier =
	| "Low"
	| "High"
	| "CompareTo"
	| "PartialCompareTo";
export declare function debug(self: Tier): string;
export declare function partialCmp(a: Tier, b: Tier): number | undefined;
export declare function cmp(a: Tier, b: Tier): number;

// TlsCert.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type TlsCert = std.Owned<TlsCert> & {readonly [brand$]: true};

// TlsCodec.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type TlsCodec = std.Owned<TlsCodec> & {readonly [brand$]: true};

// TlsConfig.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type TlsConfig = std.Owned<TlsConfig> & {readonly [brand$]: true};
export declare function clone(self: TlsConfig): TlsConfig;

// TlsPolicyLifetime.d.ts
export type TlsPolicyLifetime = {
	seconds: number;
};
export declare function debug(self: TlsPolicyLifetime): string;
export declare function eq(a: TlsPolicyLifetime, b: TlsPolicyLifetime): boolean;

// TlsResolver.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type TlsResolver = std.Owned<TlsResolver> & {readonly [brand$]: true};
export declare function clone(self: TlsResolver): TlsResolver;

// TlsSession.d.ts
import * as std from "@rust2/std";
import type { TlsPolicyLifetime } from "./TlsPolicyLifetime.js";
declare const brand$: unique symbol;
export type TlsSession = std.Owned<TlsSession> & {readonly [brand$]: true};
export declare function alpn(self: std.Ref<TlsSession>): std.Str;
export declare function lifetime(self: std.Ref<TlsSession>): TlsPolicyLifetime;

// Token.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Token = std.Owned<Token> & {readonly [brand$]: true};
export declare function clone(self: std.Ref<Token>): Token;
export declare function idGet(self: std.Ref<Token>): number;
export declare function idSet(self: std.RefMut<Token>, value: number): void;
export declare function new$(id: number): Token;
export { new$ as new };
export declare function twice(self: std.Ref<Token>): Token[];

// Tolled.d.ts
import * as std from "@rust2/std";
import type { Rung } from "./Rung.js";
declare const brand$: unique symbol;
export type Tolled = std.Owned<Tolled> & {readonly [brand$]: true};
export declare function debug(self: std.Ref<Tolled>): string;
export declare function clone(self: std.Ref<Tolled>): Tolled;
export declare function new$(n: std.u64): Tolled;
export { new$ as new };
export declare function n(self: std.Ref<Tolled>): std.u64;
export declare function alone(self: std.Ref<Tolled>): Tolled[];
export declare function rungs(rungs: std.Ref<std.Tagged<Rung[], "api_set_Rung">>): std.u64;

// Trail.d.ts
import * as std from "@rust2/std";
import type { Label } from "./Label.js";
import type { Point } from "./Point.js";
declare const brand$: unique symbol;
export type Trail = std.Owned<Trail> & {readonly [brand$]: true};
export declare function new$(points: readonly std.DeepReadonly<Point>[] | std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>, names: readonly std.Str[] | std.Slice<std.Tagged<std.Str, "String">>): Trail;
export { new$ as new };
export declare function points(self: std.Ref<Trail>): std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function labels(self: std.Ref<Trail>): std.Slice<std.Tagged<std.DeepReadonly<Label>, "api_Label">>;
export declare function iter(self: std.Ref<Trail>): Point[];
export declare function names(self: std.Ref<Trail>): std.Str[];
export declare function beyond(self: std.Ref<Trail>, x: number): Point[];
export declare function bytes(self: std.Ref<Trail>): std.Bytes;
export declare function drain(self: std.RefMut<Trail>): Label[];

// Turner.d.ts
import * as std from "@rust2/std";
import type * as Dial$ from "./Dial.js";
export interface Turner {
	by(): std.u64;
	once(): std.u64;
	close?(): void;
}

// Undo.d.ts
export interface Undo {
	delete$(n: number): number;
	free(): number;
	type(): number;
	close?(): void;
}

// UniqueKey.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type UniqueKey = std.Owned<UniqueKey> & {readonly [brand$]: true};
export declare function eq(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): boolean;
export declare function hash(self: std.Ref<UniqueKey>): std.u64;
export declare function partialCmp(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): number | undefined;
export declare function cmp(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): number;
export declare function new$(name: std.Str): UniqueKey;
export { new$ as new };
export declare function name(self: std.Ref<UniqueKey>): std.Str;

// Url.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Url = std.Owned<Url> & {readonly [brand$]: true};
export declare function toString(self: std.Ref<Url>): string;
export declare function debug(self: std.Ref<Url>): string;
export declare function clone(self: std.Ref<Url>): Url;
export declare function eq(a: std.Ref<Url>, b: std.Ref<Url>): boolean;
export declare function hash(self: std.Ref<Url>): std.u64;
export declare function partialCmp(a: std.Ref<Url>, b: std.Ref<Url>): number | undefined;
export declare function cmp(a: std.Ref<Url>, b: std.Ref<Url>): number;
export declare function parse(input: std.Str | std.StrRef): std.Result<Url, std.Str>;

// VecClashTone.d.ts
export type VecClashTone =
	| "Error";
export declare function debug(self: VecClashTone): string;

// Verbosity.d.ts
import * as std from "@rust2/std";
import type { Level } from "./Level.js";
declare const brand$: unique symbol;
export type Verbosity = std.Owned<Verbosity> & {readonly [brand$]: true};
export declare function levelGet(self: std.Ref<Verbosity>): Level;
export declare function levelSet(self: std.RefMut<Verbosity>, value: Level): void;
export declare function new$(level: Level): Verbosity;
export { new$ as new };
export declare function filter(self: std.Ref<Verbosity>): Level | undefined;

// Version.d.ts
export type Version = {
	major: number;
	minor: number;
};
export declare function debug(self: Version): string;
export declare function eq(a: Version, b: Version): boolean;
export declare function partialCmp(a: Version, b: Version): number | undefined;
export declare function cmp(a: Version, b: Version): number;

// Waiter.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Waiter = std.Owned<Waiter> & {readonly [brand$]: true};
export declare function new$(waker: () => void): Waiter;
export { new$ as new };
export declare function waker(self: std.Ref<Waiter>): std.Waker;
export declare function context(self: std.Ref<Waiter>): std.Waker;
export declare function pollFuture(future: Promise<unknown>): std.Call<void>;

// Walk.d.ts
import * as std from "@rust2/std";
export type Walk = {
	taken: number;
	last: std.Str;
};
export declare function debug(self: Walk): string;
export declare function eq(a: Walk, b: Walk): boolean;
export declare function default$(): Walk;
export { default$ as default };
export declare function step(self: std.RefMut<std.Tagged<Walk, "api_Walk">>, n: number, last: std.Str | std.StrRef): number;
export declare function feed(self: std.RefMut<std.Tagged<Walk, "api_Walk">>, text: std.StrRef): std.StrRef;
export declare function asRef(value: Walk): std.OwnedRef<std.Tagged<std.DeepReadonly<Walk>, "api_Walk">>;
export declare function asMut(value: Walk): std.OwnedRefMut<std.Tagged<Walk, "api_Walk">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Walk>, "api_Walk">>): Walk;

// Weighted.d.ts
import * as std from "@rust2/std";
import type { Score } from "./Score.js";
export type Weighted = {
	score: Score;
	weight: number;
};
export declare function total(self: std.Ref<std.Tagged<std.DeepReadonly<Weighted>, "api_Weighted">>): std.u64;
export declare function asRef(value: Weighted): std.OwnedRef<std.Tagged<std.DeepReadonly<Weighted>, "api_Weighted">>;
export declare function asMut(value: Weighted): std.OwnedRefMut<std.Tagged<Weighted, "api_Weighted">>;

// Wide.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Wide = {readonly [brand$]: true};
export declare function debug(self: Wide): string;
export declare function eq(a: Wide, b: Wide): boolean;
export declare function new$(seed: std.u64): Wide;
export { new$ as new };
export declare function sum(self: Wide): std.u64;

// Window.d.ts
import * as std from "@rust2/std";
export type Window = {
	range: { start: std.u64; end: std.u64 };
	end: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" };
};
export declare function debug(self: Window): string;
export declare function eq(a: Window, b: Window): boolean;
export declare function contains(self: std.Ref<std.Tagged<std.DeepReadonly<Window>, "api_Window">>, n: std.u64): boolean;
export declare function asRef(value: Window): std.OwnedRef<std.Tagged<std.DeepReadonly<Window>, "api_Window">>;
export declare function asMut(value: Window): std.OwnedRefMut<std.Tagged<Window, "api_Window">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Window>, "api_Window">>): Window;

// Word.d.ts
import * as std from "@rust2/std";
declare const brand$: unique symbol;
export type Word = {readonly [brand$]: true};
export declare function fixed(): Word;
export declare function asRef(value: Word): std.OwnedRef<std.Tagged<Word, "api_Word">>;
export declare function asMut(value: Word): std.OwnedRefMut<std.Tagged<Word, "api_Word">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Word, "api_Word">>): Word;

// WrapU32.d.ts
export type WrapU32 = {
	value: number;
};
export declare function debug(self: WrapU32): string;
export declare function eq(a: WrapU32, b: WrapU32): boolean;

// Wrapped.d.ts
import * as std from "@rust2/std";
import type { Plain } from "./Plain.js";
import type { PlainFields } from "./PlainFields.js";
import type { PlainState } from "./PlainState.js";
import type * as Plain$ from "./Plain.js";
declare const brand$: unique symbol;
export type Wrapped = std.Owned<Wrapped> & {readonly [brand$]: true};
export declare function new$(n: std.u64): Wrapped;
export { new$ as new };
export declare function nGet(self: std.Ref<Wrapped>): std.u64;
export declare function nSet(self: std.RefMut<Wrapped>, value: std.u64): void;
export declare function onGet(self: std.Ref<Wrapped>): boolean;
export declare function onSet(self: std.RefMut<Wrapped>, value: boolean): void;
export declare function count(self: std.Ref<Wrapped>): std.u64;
export declare function recount(self: std.RefMut<Wrapped>, n: std.u64): void;
export declare function steps(self: std.Ref<Wrapped>): std.u64;
export declare function locals(self: std.Ref<Wrapped>): number;
export declare function visit(self: std.Ref<Wrapped>): number;
export declare function again(self: std.Ref<Wrapped>): Plain;
export declare function againIfOn(self: std.Ref<Wrapped>): Plain | undefined;
export declare function fields(self: std.Ref<Wrapped>): PlainFields;
export declare function state(self: std.Ref<Wrapped>): PlainState;
export declare function beside(self: std.Ref<Wrapped>, text: std.Str | std.StrRef): BigUint64Array;

// index.d.ts
import * as std from "@rust2/std";
import type { Area } from "./Area.js";
import type { Badge } from "./Badge.js";
import type { Badged } from "./Badged.js";
import type { Badging } from "./Badging.js";
import type { Batch } from "./Batch.js";
import type { Batch2 } from "./Batch2.js";
import type { Book } from "./Book.js";
import type { BoxedU16 } from "./BoxedU16.js";
import type { BoxedU8 } from "./BoxedU8.js";
import type { ByteFields } from "./ByteFields.js";
import type { Cell } from "./Cell.js";
import type { Choice } from "./Choice.js";
import type { ClashAny } from "./ClashAny.js";
import type { ClashCandidate } from "./ClashCandidate.js";
import type { ClashChange } from "./ClashChange.js";
import type { ClashCount } from "./ClashCount.js";
import type { ClashDescribed } from "./ClashDescribed.js";
import type { ClashEmptyString } from "./ClashEmptyString.js";
import type { ClashEraser } from "./ClashEraser.js";
import type { ClashNotch } from "./ClashNotch.js";
import type { ClashOp } from "./ClashOp.js";
import type { ClashShift } from "./ClashShift.js";
import type { ClashSource } from "./ClashSource.js";
import type { ClashStore } from "./ClashStore.js";
import type { ClashTone } from "./ClashTone.js";
import type { ClashUnderscored } from "./ClashUnderscored.js";
import type { Clocked } from "./Clocked.js";
import type { Counter } from "./Counter.js";
import type { Cursor } from "./Cursor.js";
import type { Dial } from "./Dial.js";
import type { Draft } from "./Draft.js";
import type { Error_ } from "./Error_.js";
import type { Event } from "./Event.js";
import type { Family } from "./Family.js";
import type { Fault } from "./Fault.js";
import type { Fudged } from "./Fudged.js";
import type { Gauge } from "./Gauge.js";
import type { Grid } from "./Grid.js";
import type { IdKey } from "./IdKey.js";
import type { Instant } from "./Instant.js";
import type { IoError } from "./IoError.js";
import type { Json } from "./Json.js";
import type { JvmField } from "./JvmField.js";
import type { JvmStatic } from "./JvmStatic.js";
import type { Key } from "./Key.js";
import type { KeyBag } from "./KeyBag.js";
import type { KeyFields } from "./KeyFields.js";
import type { KeyRef } from "./KeyRef.js";
import type { Knob } from "./Knob.js";
import type { Label } from "./Label.js";
import type { Labelled } from "./Labelled.js";
import type { Leaf } from "./Leaf.js";
import type { LeftRightU8 } from "./LeftRightU8.js";
import type { Level } from "./Level.js";
import type { LimitsBytes } from "./LimitsBytes.js";
import type { LimitsDuration } from "./LimitsDuration.js";
import type { Local } from "./Local.js";
import type { Log } from "./Log.js";
import type { MacrosStreams } from "./MacrosStreams.js";
import type { Mark } from "./Mark.js";
import type { MaybeBadged } from "./MaybeBadged.js";
import type { Moment } from "./Moment.js";
import type { Name } from "./Name.js";
import type { NeedleF32 } from "./NeedleF32.js";
import type { NonZeros } from "./NonZeros.js";
import type { Note } from "./Note.js";
import type { OptIn } from "./OptIn.js";
import type { Packet } from "./Packet.js";
import type { PacketBatch } from "./PacketBatch.js";
import type { PairNonZeroU16 } from "./PairNonZeroU16.js";
import type { PairSizeU8 } from "./PairSizeU8.js";
import type { PairU32 } from "./PairU32.js";
import type { Parcel } from "./Parcel.js";
import type { PathEntry } from "./PathEntry.js";
import type { Pinboard } from "./Pinboard.js";
import type { Placement } from "./Placement.js";
import type { Platform } from "./Platform.js";
import type { Point } from "./Point.js";
import type { PolarPoint } from "./PolarPoint.js";
import type { PolarTurn } from "./PolarTurn.js";
import type { Polar_Turn } from "./Polar_Turn.js";
import type { Reading } from "./Reading.js";
import type { Receipt } from "./Receipt.js";
import type { Refusal } from "./Refusal.js";
import type { RightLeftU8 } from "./RightLeftU8.js";
import type { Rung } from "./Rung.js";
import type { Scan } from "./Scan.js";
import type { Seat } from "./Seat.js";
import type { Sensor } from "./Sensor.js";
import type { Shape } from "./Shape.js";
import type { Shelf } from "./Shelf.js";
import type { Size } from "./Size.js";
import type { SlotU32 } from "./SlotU32.js";
import type { Span } from "./Span.js";
import type { Stage } from "./Stage.js";
import type { Stamp } from "./Stamp.js";
import type { Status } from "./Status.js";
import type { StdNumParseIntError } from "./StdNumParseIntError.js";
import type { Stretch } from "./Stretch.js";
import type { TagAlias } from "./TagAlias.js";
import type { TagChoice } from "./TagChoice.js";
import type { Tagged } from "./Tagged.js";
import type { TaggedOuter } from "./TaggedOuter.js";
import type { Tally } from "./Tally.js";
import type { Ticket } from "./Ticket.js";
import type { TlsCert } from "./TlsCert.js";
import type { TlsConfig } from "./TlsConfig.js";
import type { TlsResolver } from "./TlsResolver.js";
import type { TlsSession } from "./TlsSession.js";
import type { Token } from "./Token.js";
import type { Turner } from "./Turner.js";
import type { Undo } from "./Undo.js";
import type { UniqueKey } from "./UniqueKey.js";
import type { Url } from "./Url.js";
import type { Waiter } from "./Waiter.js";
import type { Word } from "./Word.js";
import type { WrapU32 } from "./WrapU32.js";
import type * as Counter$ from "./Counter.js";
import type * as Dial$ from "./Dial.js";
import type * as Forged$ from "./Forged.js";
import type * as Hooked$ from "./Hooked.js";
import type * as Ledger$ from "./Ledger.js";
import type * as Pinned$ from "./Pinned.js";
export declare const LIMIT: std.u64;
export declare const FAR: std.i64;
export declare const EOF: number;
export declare const URL: std.u64;
export declare const STEP: std.u64;
export declare const WORD: std.u64;
export declare function hasText(note: Note): boolean;
export declare function marked(apiMarked: Mark): std.u64;
export declare function reading(n: number): Reading | undefined;
export declare function readingDebug(n: number): std.Str;
export declare function readingEcho(reading: Reading | undefined): Reading | undefined;
export declare function readingBump(reading: std.RefMut<std.Tagged<Reading | undefined, "api_option_Reading">>): void;
export declare function afterCounter(counter: std.Ref<Counter>, first: Promise<unknown>): std.Call<std.u64>;
export declare function advance(stage: Stage): Stage;
export declare function namesSorted(named: [Counter, Map<number, std.Str>]): [Counter, ([number, std.Str])[]];
export declare function namesListed(named: [Counter, ([number, std.Str])[]] | undefined): [Counter, ([number, std.Str])[]] | undefined;
export declare function regroup(outer: [Counter, [Counter, number]]): [number, [number, Counter], Counter];
export declare function only(counter: Counter): [Counter];
export declare function widths(n: std.u64): [number, number, number, std.u64];
export declare function divide(a: std.u64, b: std.u64): std.Result<[std.u64, std.u64], Error_>;
export declare function corner(unit: boolean): std.Result<[number, number], Error_>;
export declare function cornerLater(): std.Call<[number, number]>;
export declare function spread(n: std.u64): [number, number, number, std.u64] | undefined;
export declare function find(haystack: Uint8Array | std.Bytes | std.ReadonlyBytes, needle: Uint8Array | std.Bytes | std.ReadonlyBytes): [std.u64, std.u64] | undefined;
export declare function rows(points: readonly std.DeepReadonly<Point>[] | std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>): ([std.Str, Shape, Point])[];
export declare function port(text: std.Str | std.StrRef): std.Result<number, std.Str>;
export declare function span(start: number, end: number): number;
export declare function halves(span: std.DeepReadonly<Span> | std.Ref<std.Tagged<std.DeepReadonly<Span>, "api_Span">>): [[number, number], [number, number]];
export declare function doubled(value: [number | undefined] | undefined): [number | undefined] | undefined;
export declare function title(formal: boolean): [std.Str] | undefined;
export declare function named(name: std.Str | std.StrRef): [std.Str] | undefined;
export declare function lentBack(value: std.Ref<std.Tagged<[Uint8Array], "api_tuple_vec_u8">>): std.Ref<std.Tagged<[Uint8Array], "api_tuple_vec_u8">>;
export declare function boxedTuple(bytes: Uint8Array | std.Bytes): [Uint8Array<ArrayBuffer>];
export declare function swapped(pair: [std.Str, number]): [number, std.Str];
export declare function lasting(draft: Draft): boolean;
export declare function stored(receipt: Receipt): number;
export declare function tallied(receipt: Receipt): number;
export declare function summedUpReceipt(totaled: Receipt): number;
export declare function erased(receipt: Receipt): number;
export declare function longer(a: Name, b: std.Ref<Name>): Name;
export declare function unnamed(): Name;
export declare function total(range: { start: std.u64; end: std.u64 }): std.u64;
export declare function reach(start: number, end: number): number;
export declare function scaled(v: std.u128, by: std.u64): std.u128 | undefined;
export declare function pair(): Batch2;
export declare function drain4(batch: std.RefMut<Batch>): std.u64;
export declare function drain2(batch: std.RefMut<Batch2>): std.u64;
export declare function capacities44(a: std.Ref<Batch>, b: std.Ref<Batch>): std.u64;
export declare function capacities42(a: std.Ref<Batch>, b: std.Ref<Batch2>): std.u64;
export declare function capacities24(a: std.Ref<Batch2>, b: std.Ref<Batch>): std.u64;
export declare function capacities22(a: std.Ref<Batch2>, b: std.Ref<Batch2>): std.u64;
export declare function fill4(batch: std.RefMut<Batch>, v: number): std.Call<Uint32Array>;
export declare function fill2(batch: std.RefMut<Batch2>, v: number): std.Call<Uint32Array>;
export declare function widen(range: { start: std.u64; end: std.u64 }, by: std.u64): { start: std.u64; end: std.u64 };
export declare function indices(len: std.u64): { start: std.u64; end: std.u64 };
export declare function beyond(n: std.i64): { readonly tag: "Included"; readonly _0: std.i64 } | { readonly tag: "Excluded"; readonly _0: std.i64 } | { readonly tag: "Unbounded" };
export declare function count(range: { start: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }; end: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" } }): std.u64;
export declare function end(limit: std.u64): { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" };
export declare function ends(limit: std.u64): [{ readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }, { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }];
export declare function below(n: std.u64, limit: std.u64): std.Result<std.u64, { start: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }; end: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" } }>;
export declare function drive(start: Moment, poll: (a0: Moment, a1: std.Ref<Waiter>) => std.Result<Moment | undefined, std.Str>): std.Call<std.Str>;
export declare function made(n: number, make: (a0: number) => std.Str): std.Str;
export declare function tickets(entries: ([std.Str, Ticket])[]): ([std.Str, Ticket])[];
export declare function reissue(ticket: Ticket, swap: (a0: Ticket) => Ticket): Ticket;
export declare function reissueLent(ticket: Ticket, swap: (a0: Ticket) => Ticket): Ticket;
export declare function seat(mark: Mark, row: number): Seat;
export declare function frontSeat(seats: std.Slice<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>): std.Ref<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">> | undefined;
export declare function admit(entry: [Counter, Mark, Seat, Choice]): std.u64;
export declare function choose(choice: Choice): std.u64;
export declare function heft(marked: [Mark, std.Bytes], lent: std.Ref<std.Tagged<std.DeepReadonly<Parcel>, "api_Parcel">>, moved: [Counter, std.Bytes]): std.u64;
export declare function spend(e: Counter, it: Counter): std.Result<std.u64, std.Str>;
export declare function isKept(status: Status): boolean;
export declare function attempt(check: () => std.Result<undefined, std.Str>): std.Result<undefined, std.Str>;
export declare function tail(file: std.Reader, len: std.u64): std.Result<[Uint8Array<ArrayBuffer>, std.u64], IoError>;
export declare function seekTo(file: std.Reader, at: std.u64): std.Result<std.u64, IoError>;
export declare function halved(n: number): std.Call<number | undefined>;
export declare function yielded(value: number): std.Call<number>;
export declare function after(first: Promise<unknown>, value: number): std.Call<number>;
export declare function awaited<T>(future: Promise<T>): std.Call<T>;
export declare function awaitedSend<T>(future: Promise<T>): std.Call<T>;
export declare function widened(future: Promise<number>): std.Call<std.u64>;
export declare function quoted(future: Promise<std.Str>): std.Call<std.Str>;
export declare function located(future: Promise<Label>): std.Call<std.Str>;
export declare function adopted(future: Promise<Counter>): std.Call<std.Str>;
export declare function placed(future: Promise<std.Result<Point, Error_>>): std.Call<std.Str>;
export declare function verified(future: Promise<std.Result<undefined, Error_>>): std.Call<std.Result<number, Error_>>;
export declare function framed(future: Promise<Uint8Array | std.Bytes>): std.Call<std.Str>;
export declare function chunked(future: Promise<Uint8Array | std.Bytes>): std.Call<std.Str>;
export declare function spanned(future: Promise<{ start: number; end: number }>): std.Call<std.Str>;
export declare function gauged(future: Promise<NeedleF32>): std.Call<std.Str>;
export declare function started<T>(future: Promise<T>): std.Call<T>;
export declare function starts(): number;
export declare function labeled<T>(label: std.StrRef, future: Promise<T>): std.Call<T>;
export declare function both<T>(first: Promise<unknown>, second: Promise<T>): std.Call<T>;
export declare function consume(future: Promise<unknown>): std.Call<number>;
export declare function within<T>(polls: number, future: Promise<T>): std.Call<std.Result<T, Error_>>;
export declare function withinAt<T>(now: Stamp, deadline: Stamp, future: Promise<T>): std.Call<std.Result<T, Error_>>;
export declare function past(at: Stamp, deadline: Stamp): std.Result<Stamp, Stamp>;
export declare function odd(n: number): std.Result<number, number>;
export declare function momentAt(ticks: std.u64, rate: std.u64): std.Result<Moment, std.Str>;
export declare function stampAt(millis: std.u64): std.Result<Stamp, std.Str>;
export declare function shifted(moment: Moment, shift: (a0: Moment) => Moment): Moment;
export declare function jvmSum(field: JvmField, method: JvmStatic, opt: OptIn): number;
export declare function clockedAfter(clocked: Clocked, ticks: std.u64): Clocked;
export declare function emit(log: Log, lines: Uint8Array | std.Bytes): number;
export declare function sensed(sensor: Sensor): number;
export declare function counted(n: number, count: (a0: number) => void): std.Call<std.Result<number, Error_>>;
export declare function filter(lines: Uint8Array | std.Bytes, keep: (a0: number, a1: std.Str) => boolean): number;
export declare function logLater(log: Log): std.Call<boolean>;
export declare function logCounts(log: Log, level: number, counter: std.Ref<Counter>, more: Counter[]): number;
export declare function onFirstThread(): boolean;
export declare function localsDropped(): number;
export declare function badgesOnOwnThread(badges: Badged[]): boolean;
export declare function badgesHeld(badges: Badged[] | undefined): number | undefined;
export declare function badgedFill(slot: std.Place<Badged | undefined>): boolean;
export declare function localByBadges(badges: Badged[]): Local;
export declare function localByBadging(badging: Badging): Local;
export declare function localByMaybe(maybe: MaybeBadged): Local;
export declare function localByPair(pair: [number, Badge | undefined]): Local;
export declare function fudgedSlice(): std.Slice<Fudged>;
export declare function localOrNew(local: Local | undefined): Local;
export declare function localOrNewLater(local: Local | undefined): std.Call<Local>;
export declare function bumpEither(first: Local | undefined, second: std.Ref<Local>): number;
export declare function withLocal(f: (a0: std.Ref<Local>) => number): number;
export declare function withMark(mark: number, f: () => number): number;
export declare function threadMark(): number;
export declare function withLocalLater(f: (a0: std.Ref<Local>) => number): std.Call<number>;
export declare function localAfter(): std.Call<Local>;
export declare function localLater(n: number): std.Call<number>;
export declare function foundLater(n: number): std.Call<std.Result<number, IoError>>;
export declare function pollTripled(n: number): std.Call<number>;
export declare function watch(gauge: std.Ref<Gauge>, watch: (a0: std.Ref<Gauge>) => std.u64): std.u64;
export declare function tokenBytes(id: number, len: number): std.Bytes;
export declare function tokenSlice(id: number, len: number, of: number): std.Bytes;
export declare function byteFields(full: boolean): ByteFields;
export declare function checkFields(value: ByteFields, borrowed: std.DeepReadonly<ByteFields> | std.Ref<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>, batch: ByteFields[], slice: readonly std.DeepReadonly<ByteFields>[] | std.Slice<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>): std.u64;
export declare function readField(read: (a0: std.Bytes, a1: std.Option<std.Bytes> | undefined) => std.u64): std.u64;
export declare function callPacket(make: () => Packet): std.u64;
export declare function callParcel(make: () => Parcel): std.u64;
export declare function callBatch(make: (a0: number) => std.Result<PacketBatch | undefined, std.Str>): std.u64;
export declare function returnPacket(make: Promise<Packet>): std.Call<std.u64>;
export declare function nextPacket(packet: Packet): Packet;
export declare function fingerprint(hex: std.Str | std.StrRef): std.Result<Uint8Array<ArrayBuffer>, std.Str>;
export declare function dropped(): number;
export declare function bumpBoth(a: std.Ref<Tally>, b: std.Ref<Tally>): number;
export declare function offset(by: () => number, byData: number): number;
export declare function shift(by: () => number, cBy: number): number;
export declare function walk(steps: std.u64, visit: (a0: std.Ref<Cursor>) => std.u64): std.u64;
export declare function each(steps: number, visit: (a0: number) => void): number;
export declare function peek(tally: std.Ref<Tally>, peek: (a0: std.Ref<Tally>) => number): number;
export declare function len(payload: Uint8Array | std.Bytes | std.ReadonlyBytes): std.u64;
export declare function hex(payload: Uint8Array | std.Bytes): std.Str;
export declare function timedHex(payload: Uint8Array | std.Bytes): std.Str;
export declare function sampleHex(sample: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Str;
export declare function queuedHex(queued: Uint8Array | std.Bytes): std.Str;
export declare function tickName(tick: Label): std.Str;
export declare function rootedName(rooted: Label): std.Str;
export declare function storedText(stored: std.Str | std.StrRef): std.Str;
export declare function layerName(layer: Label): std.Str;
export declare function greet(name: std.Str, shape: Shape): std.Str;
export declare function describe(event: std.Ref<std.Tagged<std.DeepReadonly<Event>, "api_Event">>): std.Str;
export declare function tag(size: Size, tag: number): PairSizeU8;
export declare function cross(left: LeftRightU8, right: RightLeftU8): number;
export declare function keptPoint(from: Point): std.u64;
export declare function keptCounter(from: Counter): std.u64;
export declare function keptSize(from: Size): std.u64;
export declare function keptWrapU32(from: WrapU32): std.u64;
export declare function keptPolarPoint(from: PolarPoint): std.u64;
export declare function keepPoint(kept: Point): number;
export declare function keptOrPoint(kept: Point | undefined): number;
export declare function keeperPoint(keeper: Point): number;
export declare function BOXED(): BoxedU16;
export declare function keeps(log: Log): BoxedU8;
export declare function weighPoint(from: Point): number;
export declare function applyNonZeroU16(pair: PairNonZeroU16, f: (a0: std.NonZero<number>) => number): number;
export declare function applyU32(pair: PairU32, f: (a0: number) => number): number;
export declare function reportNonZeroU16(pair: PairNonZeroU16, log: Log): number;
export declare function reportU32(pair: PairU32, log: Log): number;
export declare function tallyLogCount(log: Log): number;
export declare function wind(whole: PolarTurn, part: Polar_Turn): number;
export declare function area(size: Size): std.u64;
export declare function seedsPointPoint(from: Point): std.u64;
export declare function seedsPointCounter(from: std.Ref<Counter>): std.u64;
export declare function seedsPointSize(from: Size): std.u64;
export declare function seedsPointWrapU32(from: WrapU32): std.u64;
export declare function seedsPointPolarPoint(from: PolarPoint): std.u64;
export declare function seedsCounterPoint(from: Point): std.u64;
export declare function seedsCounterCounter(from: std.Ref<Counter>): std.u64;
export declare function seedsCounterSize(from: Size): std.u64;
export declare function seedsCounterWrapU32(from: WrapU32): std.u64;
export declare function seedsCounterPolarPoint(from: PolarPoint): std.u64;
export declare function grow(area: std.Ref<Area>, by: number): Area;
export declare function wide(value: number): SlotU32;
export declare function host(url: std.Ref<Url>): std.Str | undefined;
export declare function resolve(base: Url, path: std.Str | std.StrRef): std.Result<Url, std.Str>;
export declare function ports(addrs: std.SocketAddr[]): Uint16Array;
export declare function doubledTtl(ttl: std.Duration): std.Duration;
export declare function file(dir: std.PathBuf, name: std.Str | std.StrRef): std.PathBuf;
export declare function stray(): std.PathBuf;
export declare function visitStray(visit: (a0: std.PathBuf) => void): void;
export declare function nextChar(c: std.Char): std.Char | undefined;
export declare function extended(duration: std.Duration, by: std.Duration): std.Duration | undefined;
export declare function parents(paths: std.PathBuf[]): (std.PathBuf | undefined)[];
export declare function words(text: std.Str | std.StrRef): std.Str[];
export declare function sentence(words: std.Str[] | undefined): std.Str;
export declare function putNumber(value: number, buf: std.Place<Uint8Array>): void;
export declare function secondLater(w235: std.Duration): std.Duration;
export declare function digit(r: std.Place<std.Bytes>): std.Result<number, Error_>;
export declare function pushCounted(entry: std.RefMut<std.Tagged<[Uint8Array, number], "api_tuple_vec_u8_u32">>, byte: number): number;
export declare function nudge(point: std.RefMut<std.Tagged<Point, "api_Point">>, by: number): void;
export declare function nudgeBy(point: std.RefMut<std.Tagged<Point, "api_Point">>, refusal: std.Ref<Refusal>): void;
export declare function secure(alpn: std.Str | std.StrRef): TlsConfig;
export declare function alpn(config: TlsConfig): std.Str;
export declare function alpnLent(config: TlsConfig): std.Str;
export declare function certify(der: Uint8Array | std.Bytes | std.ReadonlyBytes): TlsCert;
export declare function byteLen(bytes: std.ReadonlyBytes): std.Call<std.u64>;
export declare function certLen(cert: TlsCert): std.u64;
export declare function certDer(cert: TlsCert): std.Bytes;
export declare function chainLen(chain: TlsCert[]): std.u64;
export declare function verify(cert: TlsCert): std.Result<number, std.Str>;
export declare function parseCert(text: std.StrRef): std.Result<number, std.Str>;
export declare function parseLater(text: std.StrRef): std.Call<std.Result<number, std.Str>>;
export declare function resolver(name: std.Str | std.StrRef): TlsResolver;
export declare function resolved(resolver: TlsResolver): std.Str;
export declare function failure(message: std.Str | std.StrRef): IoError;
export declare function failureMessage(error: std.Ref<IoError>): std.Str;
export declare function failureKind(error: IoError): std.Str;
export declare function failureCode(error: IoError): number | undefined;
export declare function attemptIo(code: number, message: std.Str | std.StrRef, invalid: boolean): std.Result<number, IoError>;
export declare function attemptFuturesIo(code: number): std.Result<number, IoError>;
export declare function unparsed(text: std.Str | std.StrRef): StdNumParseIntError;
export declare function unparsedMessage(error: StdNumParseIntError): std.Str;
export declare function unparsedKind(error: StdNumParseIntError): std.Str;
export declare function sumAll(items: number[]): number;
export declare function heavierCounter(a: std.Ref<Counter>, b: std.Ref<Counter>): std.Ref<Counter>;
export declare function weighAllCounter(items: Counter[]): std.u64;
export declare function offeredLen(alpns: Uint8Array[]): std.u64;
export declare function joinWords(words: std.Str[]): std.Str;
export declare function resume(alpn: std.Str | std.StrRef, seconds: number): std.Result<TlsSession, std.Str>;
export declare function either(text: std.Str | undefined): std.u64;
export declare function eitherLater(text: std.Str | undefined): std.Call<std.u64>;
export declare function prefixed(payload: Uint8Array | std.Bytes | std.ReadonlyBytes, prefix: Uint8Array | std.Bytes | undefined): std.Bytes;
export declare function sumLists(a: Int32Array, b: Int32Array | undefined, c: Int32Array | undefined): number;
export declare function coordinates(point: Point | undefined): number;
export declare function chunks(bytes: Uint8Array | std.Bytes | std.ReadonlyBytes, size: std.u64): Uint8Array<ArrayBuffer>[];
export declare function counters(names: std.Str[]): Counter[];
export declare function worth(some: Counter[] | undefined, boxed: Counter[]): std.u64;
export declare function heldCount(held: [Counter] | undefined): std.u64 | undefined;
export declare function boxedCounter(name: std.Str | undefined): Counter | undefined;
export declare function boxedName(boxed: Counter | undefined): std.Str | undefined;
export declare function less(value: number, value2: number): number;
export declare function sums(rows: Uint32Array[]): Uint32Array;
export declare function least(sets: number[][]): number[][];
export declare function splitLast(items: Int32Array): [Int32Array, number];
export declare function sumU32(items: Uint32Array | std.Slice<std.Tagged<number, "u32">>): std.u64;
export declare function doubledI64(items: BigInt64Array | std.Slice<std.Tagged<std.i64, "i64">>): BigInt64Array;
export declare function visitChunks(payload: Uint8Array | std.Bytes | std.ReadonlyBytes, size: std.u64, visit: (a0: Uint8Array | undefined) => std.u64): BigUint64Array;
export declare function scanned(scan: Scan, payload: Uint8Array | std.Bytes): std.u64;
export declare function boxedFloats(items: Float64Array): Float64Array;
export declare function summed(points: Point[]): Point;
export declare function breadth(limits: LimitsDuration): std.Duration;
export declare function byteLimits(low: Uint8Array | std.Bytes, high: Uint8Array | std.Bytes): LimitsBytes;
export declare function joined(parts: readonly std.Bytes[] | std.Slice<std.Tagged<std.Bytes, "Bytes">>): std.Bytes;
export declare function firstOf(items: std.Slice<std.Tagged<std.Str, "String">>): std.Ref<std.Tagged<std.Str, "String">> | undefined;
export declare function readLen(reader: Uint8Array | std.Bytes | std.ReadonlyBytes): std.u64;
export declare function longest(words: std.Str[]): std.u64;
export declare function encode(value: std.Ref<Json>): std.Str;
export declare function tagged(doc: Json, tag: std.Str | std.StrRef): Json;
export declare function entries(entries: ([std.Str, Json])[], tag: std.Str | std.StrRef): ([std.Str, Json])[];
export declare function sections(entries: ([std.Str, Json])[]): ([std.Str, Json])[];
export declare function now(): Instant;
export declare function later(at: Instant, by: std.Duration): Instant;
export declare function since(later: Instant, earlier: Instant): std.Duration;
export declare function hasInstant(at: Instant | undefined): boolean;
export declare function louder(filter: Level | undefined): Level | undefined;
export declare function spell(filter: Level | undefined): std.Str;
export declare function GREETINGS(): std.Str[];
export declare function PRIMES(): Uint32Array;
export declare function numbered(names: std.Str[]): Counter[];
export declare function nexts(v4: std.SocketAddrV4, v6: std.SocketAddrV6): [std.SocketAddrV4, std.SocketAddrV6];
export declare function nextIps(v4: std.Ipv4Addr, v6: std.Ipv6Addr): [std.Ipv4Addr, std.Ipv6Addr];
export declare function flip(ip: std.IpAddr): std.IpAddr;
export declare function reasons(pairs: ([Counter, Refusal])[], last: [Counter, Refusal] | undefined): std.Str;
export declare function excuse(note: Uint8Array | std.Bytes, entry: [std.Bytes, Refusal]): std.u64;
export declare function relay(log: Log, refusals: Refusal[]): number;
export declare function refuse(reason: std.Str | std.StrRef): std.Result<number, Refusal>;
export declare function jam(n: number): std.Result<number, Fault>;
export declare function platform(): Platform;
export declare function pointerBits(platform: Platform): number;
export declare function sameLabelled(labelled: Labelled): Labelled;
export declare function placement(): Placement;
export declare function isFamily(family: Family): boolean;
export declare function paired(f: () => number, fUnwind: () => number): number;
export declare function same(a: std.f64, b: std.f64): number;
export declare function errno(): number;
export declare function assert(holds: boolean): boolean;
export declare function offsetof(field: number): number;
export declare function returnValues(point: std.RefMut<std.Tagged<Point, "api_Point">>, fail: boolean): std.Result<[std.Str, [number, number, number, std.u64] | undefined, Uint8Array<ArrayBuffer>[]], Error_>;
export declare function returnMoved(counter: Counter, fail: boolean): std.Result<Counter, Error_>;
export declare function nonZeros(): NonZeros;
export declare function describeNonZeros(nonZeros: NonZeros): std.Str;
export declare function nextHop(hop: std.NonZero<std.u64> | undefined): std.NonZero<std.u64> | undefined;
export declare function fartherHop(hops: PairNonZeroU16): std.NonZero<number>;
export declare function wexitstatus(status: number): number;
export declare function sameDuration(v: std.Duration): std.Duration;
export declare function sameU64(v: std.u64): std.u64;
export declare function sameUsize(v: std.u64): std.u64;
export declare function sameIsize(v: std.i64): std.i64;
export declare function sameU128(v: std.u128): std.u128;
export declare function sameChar(v: std.Char): std.Char;
export declare function sameString(v: std.Str): std.Str;
export declare function samePath(v: std.PathBuf): std.PathBuf;
export declare function sameSocketAddr(v: std.SocketAddr): std.SocketAddr;
export declare function sameSocketAddrV4(v: std.SocketAddrV4): std.SocketAddrV4;
export declare function sameSocketAddrV6(v: std.SocketAddrV6): std.SocketAddrV6;
export declare function sameIpAddr(v: std.IpAddr): std.IpAddr;
export declare function unescaped(text: std.StrRef): std.Str;
export declare function unescapedLater(text: std.StrRef): std.Call<std.Str>;
export declare function unescapedMaybe(text: std.Str | undefined): std.Call<std.Str | undefined>;
export declare function unzeroed(bytes: std.ReadonlyBytes): std.Bytes;
export declare function deprecated(note: number): number;
export declare function deprecated_(note: number): number;
export declare function all(note: number): number;
export declare function all_(note: number): number;
export declare function knob(dial: Dial): Knob;
export declare function levelLater(dial: Dial): std.Call<std.u64>;
export declare function turned(dial: Dial, turner: Turner): std.Result<Dial, Error_>;
export declare function undone(undo: Undo, n: number): number;
export declare function unwound(): number;
export declare function measured(f: () => std.u64): std.u64;
export declare function negated(f: () => std.i64): std.i64;
export declare function lettered(f: () => std.Char): std.Char;
export declare function letteredSoon(local: Local | undefined, f: () => std.Char): std.Call<std.Char>;
export declare function letteredLater(local: Local | undefined, f: () => std.Char): std.Call<std.Char>;
export declare function letteredWithLocal(f: (a0: std.Ref<Local>) => std.Char): std.Call<std.Char>;
export declare function bumped(n: std.RefMut<std.Tagged<number, "u32">>, f: () => std.Char): std.Char;
export declare function stretched(stretch: Stretch): std.u64;
export declare function halve(v: number): std.Result<number, std.UnitError>;
export declare function sharedPinboard(): Pinboard;
export declare function isSharedPinboard(pinboard: Pinboard, text: std.Str | std.StrRef): boolean;
export declare function sharedGauge(): Gauge;
export declare function isSharedGauge(gauge: Gauge, level: std.u64): boolean;
export declare function doubledResults(results: (std.Result<number, std.Str>)[]): (std.Result<number, std.Str>)[];
export declare function results(n: number): (std.Result<number, std.Str>)[];
export declare function described(results: (std.Result<number, std.Str>)[]): std.Str;
export declare function given(v: std.Option<number> | undefined): std.Str;
export declare function spelled(n: number): std.Option<std.Str> | undefined;
export declare function sumThree(v: Uint16Array): number;
export declare function sumPairs(v: Uint32Array[]): std.u64;
export declare function sumTriples(v: Uint32Array[]): std.u64;
export declare function negatedWide(v: std.i128): std.i128;
export declare function wordCounts(text: std.Str | std.StrRef): ([std.Str, number])[];
export declare function countOf(counts: ([std.Str, number])[], word: std.Str | std.StrRef): number;
export declare function grid(n: number): Grid;
export declare function sameGrid(a: Grid, b: Grid): boolean;
export declare function doubledCounts(counts: Map<number, number>): Map<number, number>;
export declare function fallen(): std.Str;
export declare function internedName(name: std.StaticStr): std.Str;
export declare function firstWord(text: std.StrRef): std.StrRef;
export declare function head(bytes: std.ReadonlyBytes, n: number): std.ReadonlyBytes;
export declare function catalog(first: std.Ref<Book>, second: std.Ref<Book>, fail: boolean): std.Result<[std.Ref<Book>, std.Ref<Book> | undefined, number], std.Ref<Book>>;
export declare function pairMut(shelf: std.RefMut<Shelf>): [std.RefMut<Book>, std.RefMut<Book>];
export declare function readLater(book: std.RefMut<Book>, other: std.Ref<Book>, first: std.Ref<Leaf>, second: std.Ref<Leaf>): std.Call<number>;
export declare function thicker(a: std.Ref<Book>, b: std.Ref<Book>): std.Ref<Book>;
export declare function classic(): std.Ref<Book>;
export declare function firstOver(shelf: std.Ref<Shelf>, than: std.Ref<Book>): std.Ref<Book>;
export declare function sharedKeys(): Key[];
export declare function sharedKeyMap(): ([Key, number])[];
export declare function hasEntry(keys: std.Ref<std.Tagged<PathEntry[], "api_hash_set_PathEntry">>, key: PathEntry): boolean;
export declare function readWord(word: std.Ref<std.Tagged<Word, "api_Word">>): number;
export declare function wordView(word: std.Ref<std.Tagged<Word, "api_Word">>): std.Ref<std.Tagged<Word, "api_Word">>;
export declare function labelName(label: std.Ref<std.Tagged<std.DeepReadonly<Label>, "api_Label">>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function textOf(name: std.Ref<std.Tagged<std.Str, "String">>): std.StrRef;
export declare function suffix(points: std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>): std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function pointsView(points: std.Ref<std.Tagged<Point[], "api_vec_Point">>): std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function cowWords(label: std.DeepReadonly<Label> | std.Ref<std.Tagged<std.DeepReadonly<Label>, "api_Label">>): std.Str[];
export declare function firstTicket(items: std.Slice<std.Tagged<Ticket, "api_Ticket">>, fallback: Ticket): Ticket;
export declare function renameLabel(label: std.RefMut<std.Tagged<Label, "api_Label">>, name: std.Str): void;
export declare function arrayView(input: std.Ref<std.FixedArray<std.Tagged<number, "u8">, 3>>): std.ReadonlyBytes;
export declare function vecView(input: std.Ref<std.Tagged<Uint8Array, "api_vec_u8">>): std.ReadonlyBytes;
export declare function bytesView(input: std.Ref<std.Tagged<std.Bytes, "Bytes">>): std.ReadonlyBytes;
export declare function crowded(reading: Reading, a: Stamp, b: Stamp, n0: std.u64, n1: std.u64, n2: std.u64, n3: std.u64, n4: std.u64, n5: std.u64, n6: std.u64, n7: std.u64, n8: std.u64, n9: std.u64, n10: std.u64, n11: std.u64, n12: std.u64, n13: std.u64, n14: std.u64, n15: std.u64, n16: std.u64, n17: std.u64, n18: std.u64, n19: std.u64, n20: std.u64, n21: std.u64, n22: std.u64, n23: std.u64, n24: std.u64, n25: std.u64, n26: std.u64, n27: std.u64, n28: std.u64, n29: std.u64, n30: std.u64, n31: std.u64, n32: std.u64, n33: std.u64, n34: std.u64, n35: std.u64, n36: std.u64, n37: std.u64, n38: std.u64, n39: std.u64, n40: std.u64, n41: std.u64, n42: std.u64, n43: std.u64, n44: std.u64, n45: std.u64, n46: std.u64, n47: std.u64, n48: std.u64, n49: std.u64, n50: std.u64, n51: std.u64, n52: std.u64, n53: std.u64, n54: std.u64, n55: std.u64, n56: std.u64, n57: std.u64, n58: std.u64, n59: std.u64, n60: std.u64, n61: std.u64, n62: std.u64, n63: std.u64, n64: std.u64, n65: std.u64, n66: std.u64, n67: std.u64, n68: std.u64, n69: std.u64, n70: std.u64, n71: std.u64, n72: std.u64, n73: std.u64, n74: std.u64, n75: std.u64, n76: std.u64, n77: std.u64, n78: std.u64, n79: std.u64, n80: std.u64, n81: std.u64, n82: std.u64, n83: std.u64, n84: std.u64, n85: std.u64, n86: std.u64, n87: std.u64, n88: std.u64, n89: std.u64, n90: std.u64, n91: std.u64, n92: std.u64, n93: std.u64, n94: std.u64, n95: std.u64, n96: std.u64, n97: std.u64, n98: std.u64, n99: std.u64, n100: std.u64, n101: std.u64, n102: std.u64, n103: std.u64, n104: std.u64, n105: std.u64, n106: std.u64, n107: std.u64, n108: std.u64, n109: std.u64, n110: std.u64, n111: std.u64, n112: std.u64, n113: std.u64, n114: std.u64, n115: std.u64, n116: std.u64, n117: std.u64, n118: std.u64): std.u64;
export declare function crammed(a: Moment, b: Moment, n0: std.u64, n1: std.u64, n2: std.u64, n3: std.u64, n4: std.u64, n5: std.u64, n6: std.u64, n7: std.u64, n8: std.u64, n9: std.u64, n10: std.u64, n11: std.u64, n12: std.u64, n13: std.u64, n14: std.u64, n15: std.u64, n16: std.u64, n17: std.u64, n18: std.u64, n19: std.u64, n20: std.u64, n21: std.u64, n22: std.u64, n23: std.u64, n24: std.u64, n25: std.u64, n26: std.u64, n27: std.u64, n28: std.u64, n29: std.u64, n30: std.u64, n31: std.u64, n32: std.u64, n33: std.u64, n34: std.u64, n35: std.u64, n36: std.u64, n37: std.u64, n38: std.u64, n39: std.u64, n40: std.u64, n41: std.u64, n42: std.u64, n43: std.u64, n44: std.u64, n45: std.u64, n46: std.u64, n47: std.u64, n48: std.u64, n49: std.u64, n50: std.u64, n51: std.u64, n52: std.u64, n53: std.u64, n54: std.u64, n55: std.u64, n56: std.u64, n57: std.u64, n58: std.u64, n59: std.u64, n60: std.u64, n61: std.u64, n62: std.u64, n63: std.u64, n64: std.u64, n65: std.u64, n66: std.u64, n67: std.u64, n68: std.u64, n69: std.u64, n70: std.u64, n71: std.u64, n72: std.u64, n73: std.u64, n74: std.u64, n75: std.u64, n76: std.u64, n77: std.u64, n78: std.u64, n79: std.u64, n80: std.u64, n81: std.u64, n82: std.u64, n83: std.u64, n84: std.u64, n85: std.u64, n86: std.u64, n87: std.u64, n88: std.u64, n89: std.u64, n90: std.u64, n91: std.u64, n92: std.u64, n93: std.u64, n94: std.u64, n95: std.u64, n96: std.u64, n97: std.u64, n98: std.u64, n99: std.u64, n100: std.u64, n101: std.u64, n102: std.u64, n103: std.u64, n104: std.u64, n105: std.u64, n106: std.u64, n107: std.u64, n108: std.u64, n109: std.u64, n110: std.u64, n111: std.u64, n112: std.u64, n113: std.u64, n114: std.u64, n115: std.u64, n116: std.u64, n117: std.u64, n118: std.u64, n119: std.u64, n120: std.u64, n121: std.u64, n122: std.u64, n123: std.u64): std.u64;
export declare function pathKeys(keys: std.PathBuf[]): std.PathBuf[];
export declare function pathEntries(keys: PathEntry[]): PathEntry[];
export declare function pathSets(keys: std.PathBuf[][]): std.PathBuf[][];
export declare function pathMaps(keys: (([std.PathBuf, number])[])[]): (([std.PathBuf, number])[])[];
export declare function pathTree(keys: ([std.PathBuf, number])[]): ([std.PathBuf, number])[];
export declare function pathMembers(keys: std.PathBuf[]): std.PathBuf[];
export declare function keyFields(keys: KeyFields[]): KeyFields[];
export declare function taggedMap(keys: ([Tagged, number])[]): ([Tagged, number])[];
export declare function taggedTree(keys: Tagged[]): Tagged[];
export declare function taggedKeys(keys: Tagged[][]): Tagged[][];
export declare function taggedOuters(keys: TaggedOuter[]): TaggedOuter[];
export declare function tagChoices(keys: TagChoice[]): TagChoice[];
export declare function tagAliases(keys: TagAlias[]): TagAlias[];
export declare function tagPairs(keys: ([Tagged | undefined, Tagged[]])[]): ([Tagged | undefined, Tagged[]])[];
export declare function keyArrays(keys: Uint32Array[]): Uint32Array[];
export declare function keyPoints(keys: ((Uint32Array | undefined)[])[]): ((Uint32Array | undefined)[])[];
export declare function keyLimits(keys: ({ start: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }; end: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" } })[]): ({ start: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" }; end: { readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" } })[];
export declare function keyNested(keys: ((([Uint32Array, std.PathBuf])[])[])[]): ((([Uint32Array, std.PathBuf])[])[])[];
export declare function keyTrees(keys: number[][][]): number[][][];
export declare function keyVectors(keys: Uint32Array[][]): Uint32Array[][];
export declare function keySequences(keys: ([std.Str[], std.Str[]])[]): ([std.Str[], std.Str[]])[];
export declare function keyBlocks(keys: Uint32Array[]): Uint32Array[];
export declare function cellMap(keys: ([Cell, number])[]): ([Cell, number])[];
export declare function keyBytes(keys: Uint8Array[]): Uint8Array<ArrayBuffer>[];
export declare function keyFixed(keys: Uint8Array[]): Uint8Array<ArrayBuffer>[];
export declare function keySockets(keys: std.SocketAddr[]): std.SocketAddr[];
export declare function keySocketsV4(keys: std.SocketAddrV4[]): std.SocketAddrV4[];
export declare function keySocketsV6(keys: std.SocketAddrV6[]): std.SocketAddrV6[];
export declare function keyIps(keys: std.IpAddr[]): std.IpAddr[];
export declare function keyRanges(keys: ({ start: number; end: number })[]): ({ start: number; end: number })[];
export declare function keyBounds(keys: ({ readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" })[]): ({ readonly tag: "Included"; readonly _0: std.u64 } | { readonly tag: "Excluded"; readonly _0: std.u64 } | { readonly tag: "Unbounded" })[];
export declare function keyNumbers(keys: ([std.Duration, std.NonZero<number>, std.u128, std.i128])[]): ([std.Duration, std.NonZero<number>, std.u128, std.i128])[];
export declare function keyTuple(keys: ([Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr])[]): ([Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr])[];
export declare function keyHandles(keys: Key[]): Key[];
export declare function keyHandleMap(keys: ([Key, number])[]): ([Key, number])[];
export declare function keyHandleLists(keys: Key[][]): Key[][];
export declare function keyHandlePairs(keys: ([Key, Uint32Array])[]): ([Key, Uint32Array])[];
export declare function keyBags(keys: KeyBag[]): KeyBag[];
export declare function copyKeys(keys: KeyRef[]): KeyRef[];
export declare function idKeys(keys: IdKey[]): IdKey[];
export declare function uniqueKeys(keys: UniqueKey[]): UniqueKey[];
export declare function uniqueMap(keys: ([UniqueKey, number])[]): ([UniqueKey, number])[];
export declare function uniqueLists(keys: UniqueKey[][]): UniqueKey[][];
export declare function uniqueTrees(keys: UniqueKey[][]): UniqueKey[][];
export declare function jniOne(): number;
export declare function polarPoint(distance: number): PolarPoint | undefined;
export declare function macrosStreamed(streams: MacrosStreams, errno: number): number;
export declare function clashAny(typeUrl: std.Str): ClashAny;
export declare function clashCandidate(at: number): ClashCandidate;
export declare function clashIgnore(arg0: number, arg1: number, arg2: number): number;
export declare function clashEmpty(): ClashEmptyString;
export declare function clashDescribed(described: ClashDescribed): number;
export declare function clashWaited(source: ClashSource): number;
export declare function clashUnderscored(underscored: ClashUnderscored, op: ClashOp, change: ClashChange): number;
export declare function clashUnderscoredNext(underscored: ClashUnderscored, change: ClashChange): [ClashUnderscored, ClashChange];
export declare function clashErased(eraser: ClashEraser): number;
export declare function clashNotches(n: number): ClashNotch[];
export declare function clashShifted(at: number, shift: ClashShift): number;
export declare function clashCounted(count: ClashCount): number;
export declare function clashErase_(): number;
export declare function clashErase(): number;
export declare function clashLend_(store: ClashStore | undefined): number;
export declare function clashLend(): number;
export declare function clashRun(work2: () => number, work: number): number;
export declare function clashAudible(tone: ClashTone): std.Result<ClashTone, ClashTone[]>;
export declare function clashNested(a: [[number, number], number] | undefined, b: [[number, number, number]] | undefined): number;
export declare function clashAudioEncoderFinish(): number;
export declare function clashAudioEncoderFinish_(): number;
export declare function emitFromThread(log: Log, lines: Uint8Array | std.Bytes): number;
export declare function emitLater(log: Log, lines: Uint8Array | std.Bytes): std.Call<number>;
export declare function logReleased(log: Log, line: std.Str): void;
export declare function releaseLogs(): void;
export declare function logOnDrop(log: Log): std.Call<void>;
export declare function pendHolding(token: Token): std.Call<void>;
export declare function logWaker(log: Log): std.Waker;
export declare function hook(f: () => void): void;
export declare function unhook(): void;
export declare function arrayU83AsRef(value: Uint8Array): std.OwnedRef<std.FixedArray<std.Tagged<number, "u8">, 3>>;
export declare function arrayU83AsMut(value: Uint8Array): std.OwnedRefMut<std.FixedArray<std.Tagged<number, "u8">, 3>>;
export declare function arrayU83CloneRef(self: std.Ref<std.FixedArray<std.Tagged<number, "u8">, 3>>): Uint8Array<ArrayBuffer>;
export declare function bytesAsRef(value: Uint8Array | std.Bytes): std.OwnedRef<std.Tagged<std.Bytes, "Bytes">>;
export declare function bytesCloneRef(self: std.Ref<std.Tagged<std.Bytes, "Bytes">>): std.Bytes;
export declare function hashSetPathEntryAsRef(value: PathEntry[]): std.OwnedRef<std.Tagged<PathEntry[], "api_hash_set_PathEntry">>;
export declare function optionReadingAsRef(value: Reading | undefined): std.OwnedRef<std.Tagged<Reading | undefined, "api_option_Reading">>;
export declare function optionReadingAsMut(value: Reading | undefined): std.OwnedRefMut<std.Tagged<Reading | undefined, "api_option_Reading">>;
export declare function optionReadingCloneRef(self: std.Ref<std.Tagged<Reading | undefined, "api_option_Reading">>): Reading | undefined;
export declare function setRungAsRef(value: Rung[]): std.OwnedRef<std.Tagged<Rung[], "api_set_Rung">>;
export declare function setRungCloneRef(self: std.Ref<std.Tagged<Rung[], "api_set_Rung">>): Rung[];
export declare function sliceByteFieldsAsRef(value: ByteFields[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>;
export declare function sliceByteFieldsCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>): ByteFields[];
export declare function sliceFudgedIntoRef(value: Fudged[]): std.OwnedSlice<Fudged>;
export declare function sliceFudgedCloneRef(self: std.Slice<Fudged>): Fudged[];
export declare function sliceLabelAsRef(value: Label[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<Label>, "api_Label">>;
export declare function sliceLabelCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<Label>, "api_Label">>): Label[];
export declare function slicePointAsRef(value: Point[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function slicePointCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>): Point[];
export declare function sliceSeatIntoRef(value: Seat[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>;
export declare function sliceSeatCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<Seat>, "api_Seat">>): Seat[];
export declare function sliceTicketAsRef(value: Ticket[]): std.OwnedSlice<std.Tagged<Ticket, "api_Ticket">>;
export declare function sliceTicketCloneRef(self: std.Slice<std.Tagged<Ticket, "api_Ticket">>): Ticket[];
export declare function sliceBytesAsRef(value: std.Bytes[]): std.OwnedSlice<std.Tagged<std.Bytes, "Bytes">>;
export declare function sliceBytesCloneRef(self: std.Slice<std.Tagged<std.Bytes, "Bytes">>): std.Bytes[];
export declare function sliceI64AsRef(value: BigInt64Array): std.OwnedSlice<std.Tagged<std.i64, "i64">>;
export declare function sliceI64CloneRef(self: std.Slice<std.Tagged<std.i64, "i64">>): BigInt64Array;
export declare function sliceStringAsRef(value: std.Str[]): std.OwnedSlice<std.Tagged<std.Str, "String">>;
export declare function sliceStringCloneRef(self: std.Slice<std.Tagged<std.Str, "String">>): std.Str[];
export declare function sliceU32AsRef(value: Uint32Array): std.OwnedSlice<std.Tagged<number, "u32">>;
export declare function sliceU32CloneRef(self: std.Slice<std.Tagged<number, "u32">>): Uint32Array;
export declare function stringAsRef(value: std.Str): std.OwnedRef<std.Tagged<std.Str, "String">>;
export declare function stringCloneRef(self: std.Ref<std.Tagged<std.Str, "String">>): std.Str;
export declare function tupleVecU8AsRef(value: [Uint8Array]): std.OwnedRef<std.Tagged<[Uint8Array], "api_tuple_vec_u8">>;
export declare function tupleVecU8AsMut(value: [Uint8Array]): std.OwnedRefMut<std.Tagged<[Uint8Array], "api_tuple_vec_u8">>;
export declare function tupleVecU8CloneRef(self: std.Ref<std.Tagged<[Uint8Array], "api_tuple_vec_u8">>): [Uint8Array<ArrayBuffer>];
export declare function tupleVecU8U32AsRef(value: [Uint8Array, number]): std.OwnedRef<std.Tagged<[Uint8Array, number], "api_tuple_vec_u8_u32">>;
export declare function tupleVecU8U32AsMut(value: [Uint8Array, number]): std.OwnedRefMut<std.Tagged<[Uint8Array, number], "api_tuple_vec_u8_u32">>;
export declare function tupleVecU8U32CloneRef(self: std.Ref<std.Tagged<[Uint8Array, number], "api_tuple_vec_u8_u32">>): [Uint8Array<ArrayBuffer>, number];
export declare function u32AsRef(value: number): std.OwnedRef<std.Tagged<number, "u32">>;
export declare function u32AsMut(value: number): std.OwnedRefMut<std.Tagged<number, "u32">>;
export declare function u32CloneRef(self: std.Ref<std.Tagged<number, "u32">>): number;
export declare function vecPointAsRef(value: Point[]): std.OwnedRef<std.Tagged<Point[], "api_vec_Point">>;
export declare function vecPointCloneRef(self: std.Ref<std.Tagged<Point[], "api_vec_Point">>): Point[];
export declare function vecU8AsRef(value: Uint8Array | std.Bytes): std.OwnedRef<std.Tagged<Uint8Array, "api_vec_u8">>;
export declare function vecU8CloneRef(self: std.Ref<std.Tagged<Uint8Array, "api_vec_u8">>): std.Bytes;
export declare function strAsRef(text: std.Str): std.OwnedStrRef;
export declare function bufAsRef(data: Uint8Array | std.Bytes): std.OwnedReadonlyBytes;
