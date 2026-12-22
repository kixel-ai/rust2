// A.ts
export type A = {
    b: number;
};
export declare function debug(self: A): string;
export declare function eq(a: A, b: A): boolean;

// Area.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
import type { Size } from "./Size.ts";
export type Area = rt.Handle<"Area">;
export declare function debug(self: std.Ref<Area>): string;
export declare function clone(self: std.Ref<Area>): Area;
export declare function new$(size: Size): Area;
export declare function size(self: std.Ref<Area>): Size;
export declare function pixels(self: std.Ref<Area>): std.u64;
export declare function scaledPoint(self: std.Ref<Area>, by: Point): std.u64;
export { new$ as new };

// Array_.ts
export type Array_ = {
    tag: "U8x4";
    _0: number;
};

// Atlas.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
export type Atlas = {
    points: ([std.Str, Point])[];
    ids: number[];
};
export declare function debug(self: Atlas): string;
export declare function eq(a: Atlas, b: Atlas): boolean;
export declare function with$(self: Atlas, name: std.Str | std.StrRef, at: Point): Atlas;
export { with$ as with };

// B.ts
export type B = {
    tag: "One";
} | {
    tag: "Two";
    _0: number;
};
export declare function debug(self: B): string;
export declare function eq(a: B, b: B): boolean;

// Badge.ts
import * as rt from "./rt.ts";
export type Badge = rt.Handle<"Badge">;
export declare function clone(self: Badge): Badge;
export declare function eq(a: Badge, b: Badge): boolean;
export declare function default$(): Badge;
export declare function onOwnThread(self: Badge): boolean;
export { default$ as default };

// Badged.ts
import type { Badge } from "./Badge.ts";
export type Badged = {
    badge: Badge;
};
export declare function eq(a: Badged, b: Badged): boolean;
export declare function default$(): Badged;
export declare function onOwnThread(self: Badged): boolean;
export { default$ as default };

// Badging.ts
import type { Badge } from "./Badge.ts";
import type { Local } from "./Local.ts";
export type Badging = {
    tag: "Blank";
} | {
    tag: "Badge";
    _0: Badge;
};
export declare function default$(): Badging;
export declare function badge(self: Badging): Badge | undefined;
export declare function onOwnThread(self: Badging): boolean;
export declare function local(self: Badging): Local;
export { default$ as default };

// Batch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Batch = rt.Handle<"Batch">;
export declare function new$(): Batch;
export declare function push(self: std.RefMut<Batch>, v: number): boolean;
export declare function capacity(self: std.Ref<Batch>): number;
export { new$ as new };

// Batch2.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Batch2 = rt.Handle<"Batch2">;
export declare function new$(): Batch2;
export declare function push(self: std.RefMut<Batch2>, v: number): boolean;
export declare function capacity(self: std.Ref<Batch2>): number;
export { new$ as new };

// Beat.ts
export interface Beat {
    beat(): number;
    close?(): void;
}

// Berth.ts
import * as rt from "./rt.ts";
export type Berth = rt.Handle<"Berth">;
export declare function debug(self: Berth): string;
export declare function clone(self: Berth): Berth;
export declare function new$(at: number | undefined): Berth;
export declare function at(self: Berth): number | undefined;
export { new$ as new };

// Board.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Counter } from "./Counter.ts";
export type Board = rt.Handle<"Board">;
export declare function new$(counters: ([std.Str, Counter])[]): Board;
export declare function intoCounters(self: Board): ([std.Str, Counter])[];
export declare function ranked(self: std.Ref<Board>): ([std.Str, Counter])[];
export declare function best(self: std.Ref<Board>): Counter;
export { new$ as new };

// Book.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Book = rt.Handle<"Book">;
export declare function debug(self: std.Ref<Book>): string;
export declare function clone(self: std.Ref<Book>): Book;
export declare function eq(a: std.Ref<Book>, b: std.Ref<Book>): boolean;
export declare function new$(title: std.Str | std.StrRef, pages: number): Book;
export declare function title(self: std.Ref<Book>): std.StrRef;
export declare function pages(self: std.Ref<Book>): number;
export declare function retitle(self: std.RefMut<Book>, title: std.Str | std.StrRef): void;
export declare function same(self: std.Ref<Book>, other: std.Ref<Book>): boolean;
export { new$ as new };

// Booth.ts
import type { Mark } from "./Mark.ts";
export type Booth = {
    mark: Mark;
};
export declare function debug(self: Booth): string;
export declare function eq(a: Booth, b: Booth): boolean;

// BoxedU16.ts
export type BoxedU16 = {
    value: number;
};
export declare function debug(self: BoxedU16): string;
export declare function eq(a: BoxedU16, b: BoxedU16): boolean;

// BoxedU8.ts
export type BoxedU8 = {
    value: number;
};
export declare function debug(self: BoxedU8): string;
export declare function eq(a: BoxedU8, b: BoxedU8): boolean;

// Buffer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Buffer = rt.Handle<"Buffer">;
export declare function new$(len: number): Buffer;
export declare function blank(self: std.RefMut<Buffer>): void;
export declare function zeroed(self: std.Ref<Buffer>): boolean;
export { new$ as new };

// Builtin.ts
import * as std from "@rust2/std";
export type Builtin = {
    tag: "Any";
    _0: Int32Array;
} | {
    tag: "Boolean";
    _0: std.f64;
} | {
    tag: "Int";
    _0: std.f64;
} | {
    tag: "Native";
    _0: std.f64;
};
export declare function eq(a: Builtin, b: Builtin): boolean;

// ByteFields.ts
import * as std from "@rust2/std";
import type { ByteItem } from "./ByteItem.ts";
export type ByteFields = {
    payload: std.Bytes;
    extra: std.Bytes | undefined;
    parts: std.Bytes[];
    item: ByteItem;
};
export declare function asRef(value: ByteFields): std.OwnedRef<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>;
export declare function asMut(value: ByteFields): std.OwnedRefMut<std.Tagged<ByteFields, "api_ByteFields">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>): ByteFields;

// ByteItem.ts
import * as std from "@rust2/std";
export type ByteItem = {
    tag: "Empty";
} | {
    tag: "Data";
    _0: std.Bytes;
};

// C.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type C = rt.Handle<"C">;
export declare function debug(self: std.Ref<C>): string;
export declare function eq(a: std.Ref<C>, b: std.Ref<C>): boolean;
export declare function new$(value: number): C;
export { new$ as new };

// CancellationError.ts
export type CancellationError = {
    code: number;
};

// Cancelled.ts
export type Cancelled = {
    step: number;
};
export declare function debug(self: Cancelled): string;
export declare function eq(a: Cancelled, b: Cancelled): boolean;

// Cell.ts
import * as std from "@rust2/std";
export type Cell = {
    row: number;
    col: number;
};
export declare function debug(self: Cell): string;
export declare function eq(a: Cell, b: Cell): boolean;
export declare function hash(self: Cell): std.u64;

// Channel.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Feed } from "./Feed.ts";
export type Channel = rt.Handle<"Channel">;
export declare function clone(self: std.Ref<Channel>): Channel;
export declare function default$(): Channel;
export declare function new$(): Channel;
export declare function clear(self: std.RefMut<Channel>): void;
export declare function send(self: std.Ref<Channel>, payload: Uint8Array | std.Bytes): void;
export declare function recv(self: std.Ref<Channel>): std.Call<std.Bytes>;
export declare function notify(self: std.Ref<Channel>, waker: () => void): void;
export declare function sendLater(self: std.Ref<Channel>, payload: Uint8Array | std.Bytes): std.Call<void>;
export declare function tagged(self: std.Ref<Channel>, tag: std.StrRef): std.Call<std.Str>;
export declare function itemized(self: std.Ref<Channel>, items: Uint32Array | undefined): std.Call<number>;
export declare function pollTake(self: std.Ref<Channel>): std.Call<std.Bytes>;
export declare function pollMeasure(self: std.RefMut<Channel>, extra: number): std.Call<std.Result<number, Error_>>;
export declare function listen(self: std.Ref<Channel>, cx: () => void): void;
export declare function recvSized(self: std.Ref<Channel>): std.Call<[std.Bytes, number]>;
export declare function recvNonempty(self: std.Ref<Channel>): std.Call<std.Result<std.Bytes, Error_>>;
export declare function feed(self: std.Ref<Channel>): Feed;
export { default$ as default, new$ as new };

// Choice.ts
import type { Mark } from "./Mark.ts";
export type Choice = {
    tag: "Empty";
} | {
    tag: "Picked";
    _0: Mark;
};

// Clash.ts
import * as std from "@rust2/std";
import type { Event } from "./Event.ts";
import type { Moment } from "./Moment.ts";
import type { Point } from "./Point.ts";
import type { Reading } from "./Reading.ts";
import type { Shape } from "./Shape.ts";
import type { Stamp } from "./Stamp.ts";
export type Clash = {
    tag: "Point";
    _0: Point;
} | {
    tag: "Shape";
    _0: Shape;
} | {
    tag: "Event";
    _0: Event;
} | {
    tag: "Double";
    _0: std.f64;
} | {
    tag: "Float";
    _0: std.f32;
} | {
    tag: "String";
    _0: std.Str;
} | {
    tag: "Int";
    _0: number;
} | {
    tag: "Boolean";
    _0: boolean;
} | {
    tag: "Native";
    _0: number;
} | {
    tag: "Bytes";
    _0: Uint8Array;
} | {
    tag: "Any";
} | {
    tag: "Unit";
} | {
    tag: "Waker";
} | {
    tag: "Mut";
} | {
    tag: "Pair";
    _0: number;
    _1: number;
} | {
    tag: "Stamp";
    _0: std.i64;
} | {
    tag: "Moment";
    _0: Moment;
};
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

// ClashAny.ts
import * as std from "@rust2/std";
export type ClashAny = {
    typeUrl: std.Str;
};
export declare function debug(self: ClashAny): string;
export declare function eq(a: ClashAny, b: ClashAny): boolean;
export declare function hash(self: ClashAny): std.u64;

// ClashBreak.ts
export type ClashBreak = {
    _0: number;
};
export declare function debug(self: ClashBreak): string;
export declare function eq(a: ClashBreak, b: ClashBreak): boolean;
export declare function SP_(): ClashBreak;
export declare function SP(): ClashBreak;

// ClashCandidate.ts
export type ClashCandidate = {
    tag: "None";
} | {
    tag: "Match";
    _0: number;
};
export declare function debug(self: ClashCandidate): string;
export declare function eq(a: ClashCandidate, b: ClashCandidate): boolean;

// ClashChange.ts
export type ClashChange = {
    tag: "Set";
    new2: number;
    new: number;
} | {
    tag: "Clear";
};
export declare function debug(self: ClashChange): string;
export declare function eq(a: ClashChange, b: ClashChange): boolean;

// ClashCount.ts
export interface ClashCount {
    next(): number;
    close?(): void;
}

// ClashDescribed.ts
export type ClashDescribed = {
    description: number;
    debugDescription: number;
};
export declare function toString(self: ClashDescribed): string;
export declare function debug(self: ClashDescribed): string;
export declare function eq(a: ClashDescribed, b: ClashDescribed): boolean;

// ClashEmptyString.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ClashEmptyString = rt.Handle<"ClashEmptyString">;
export declare function isEmpty(self: std.Ref<ClashEmptyString>): boolean;

// ClashEraser.ts
export interface ClashEraser {
    delete_(new_: number, new_2: number): number;
    delete$(): number;
    close?(): void;
}

// ClashErrno.ts
export type ClashErrno = {
    errno: number;
};
export declare function debug(self: ClashErrno): string;
export declare function eq(a: ClashErrno, b: ClashErrno): boolean;
export declare function NULL(): ClashErrno;

// ClashEscaped.ts
export type ClashEscaped = {
    new: number;
};
export declare function debug(self: ClashEscaped): string;
export declare function eq(a: ClashEscaped, b: ClashEscaped): boolean;
export declare function delete_(self: ClashEscaped, new_2: number, new_: number): number;
export declare function delete$(self: ClashEscaped): number;
export { delete$ as delete };

// ClashLevel.ts
export type ClashLevel = "Default" | "Debug";
export declare function debug(self: ClashLevel): string;
export declare function default$(): ClashLevel;
export declare function index(self: ClashLevel): number;
export { default$ as default };

// ClashMalformed.ts
export type ClashMalformed = {
    at: number;
};
export declare function toString(self: ClashMalformed): string;
export declare function debug(self: ClashMalformed): string;
export declare function eq(a: ClashMalformed, b: ClashMalformed): boolean;
export declare function is(self: ClashMalformed, at: number): boolean;

// ClashNotch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ClashNotch = rt.Handle<"ClashNotch">;
export declare function toString(self: std.Ref<ClashNotch>): string;
export declare function debug(self: std.Ref<ClashNotch>): string;
export declare function clone(self: std.Ref<ClashNotch>): ClashNotch;
export declare function eq(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): boolean;
export declare function hash(self: std.Ref<ClashNotch>): std.u64;
export declare function partialCmp(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): number | undefined;
export declare function cmp(a: std.Ref<ClashNotch>, b: std.Ref<ClashNotch>): number;
export declare function default$(): ClashNotch;
export declare function new$(count: number): ClashNotch;
export declare function count(self: std.Ref<ClashNotch>): number;
export { default$ as default, new$ as new };

// ClashOp.ts
export type ClashOp = "Delete_" | "Delete";
export declare function debug(self: ClashOp): string;

// ClashReader.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClashMalformed } from "./ClashMalformed.ts";
export type ClashReader = rt.Handle<"ClashReader">;
export declare function new$(bytes: Uint8Array | std.Bytes): ClashReader;
export declare function readByte(self: std.RefMut<ClashReader>): std.Result<number, ClashMalformed>;
export declare function unreadByte(self: std.RefMut<ClashReader>): std.Result<undefined, ClashMalformed>;
export declare function wait(self: std.Ref<ClashReader>, ms: std.u64): void;
export { new$ as new };

// ClashSeed.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ClashSeed = rt.Handle<"ClashSeed">;
export declare function default$(): ClashSeed;
export declare function default_(): ClashSeed;
export declare function value(self: std.Ref<ClashSeed>): number;
export declare function bool(self: std.Ref<ClashSeed>): boolean;
export { default$ as default };

// ClashShift.ts
export type ClashShift = {
    tag: "Up";
    _0: number;
} | {
    tag: "Down";
} | {
    tag: "Tag";
    _0: number;
};
export declare function debug(self: ClashShift): string;
export declare function eq(a: ClashShift, b: ClashShift): boolean;

// ClashSource.ts
export interface ClashSource {
    wait(): void;
    readByte(): number;
    close?(): void;
}

// ClashSpan.ts
import * as std from "@rust2/std";
export type ClashSpan = {
    width: number;
};
export declare function toString(self: ClashSpan): string;
export declare function debug(self: ClashSpan): string;
export declare function eq(a: ClashSpan, b: ClashSpan): boolean;
export declare function width(self: ClashSpan): number;
export declare function toString_(self: ClashSpan): std.Str;

// ClashStore.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Ticket } from "./Ticket.ts";
export type ClashStore = rt.Handle<"ClashStore">;
export declare function new$(count: number): ClashStore;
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
export { new$ as new };

// ClashTag.ts
export type ClashTag = {
    tag: "Application";
    number: number;
} | {
    tag: "Private";
    number: number;
};
export declare function debug(self: ClashTag): string;
export declare function eq(a: ClashTag, b: ClashTag): boolean;
export declare function number(self: ClashTag): number;

// ClashTank.ts
import * as std from "@rust2/std";
export type ClashTank = {
    tag: "TOutput";
    _0: number;
} | {
    tag: "Empty";
};
export declare function debug(self: ClashTank): string;
export declare function eq(a: ClashTank, b: ClashTank): boolean;
export declare function awaited<T>(future: Promise<T>): std.Call<T>;

// ClashTone.ts
export type ClashTone = {
    hz: number;
};
export declare function debug(self: ClashTone): string;
export declare function eq(a: ClashTone, b: ClashTone): boolean;

// ClashTone_.ts
export type ClashTone_ = {
    db: number;
};
export declare function debug(self: ClashTone_): string;
export declare function eq(a: ClashTone_, b: ClashTone_): boolean;

// ClashUnderscored.ts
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

// Clocked.ts
import type { Moment } from "./Moment.ts";
export type Clocked = {
    at: Moment;
    count: number;
};
export declare function debug(self: Clocked): string;
export declare function eq(a: Clocked, b: Clocked): boolean;

// Codecs.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TlsCodec } from "./TlsCodec.ts";
export type Codecs = rt.Handle<"Codecs">;
export declare function default$(): Codecs;
export declare function listGet(self: std.Ref<Codecs>): TlsCodec[];
export declare function listSet(self: std.RefMut<Codecs>, value: TlsCodec[]): void;
export declare function new$(): Codecs;
export declare function ids(self: std.RefMut<Codecs>): number;
export { default$ as default, new$ as new };

// CopyKey.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type CopyKey = rt.Handle<"CopyKey">;
export declare function clone(self: CopyKey): CopyKey;
export declare function eq(a: CopyKey, b: CopyKey): boolean;
export declare function hash(self: CopyKey): std.u64;
export declare function new$(id: number): CopyKey;
export { new$ as new };

// Countdown.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Log } from "./Log.ts";
export type Countdown = rt.Handle<"Countdown">;
export declare function new$(from: number): Countdown;
export declare function told(from: number, log: Log): Countdown;
export declare function next(self: std.RefMut<Countdown>): std.Call<number | undefined>;
export declare function values(self: std.RefMut<Countdown>): std.Stream<number>;
export { new$ as new };

// Counter.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Label } from "./Label.ts";
import type { Point } from "./Point.ts";
import type { PolarPoint } from "./PolarPoint.ts";
import type { Size } from "./Size.ts";
import type { WrapU32 } from "./WrapU32.ts";
export type Counter = rt.Handle<"Counter">;
export declare function debug(self: std.Ref<Counter>): string;
export declare function clone(self: std.Ref<Counter>): Counter;
export declare function default$(): Counter;
export declare function new$(name: std.Str | std.StrRef, start: std.u64): Counter;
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
export { default$ as default, new$ as new };

// Cursor.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Cursor = rt.Handle<"Cursor">;
export declare function at(self: std.Ref<Cursor>): std.u64;

// Deprecated.ts
export type Deprecated = {
    on: boolean;
    lower: number;
    deprecated: boolean;
};
export declare function debug(self: Deprecated): string;
export declare function eq(a: Deprecated, b: Deprecated): boolean;
export declare function default$(): Deprecated;
export { default$ as default };

// Der.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Der = rt.Handle<"Der">;
export declare function fromSlice(bytes: std.StaticBytes): Der;
export declare function shares(self: std.Ref<Der>, other: std.Ref<Der>): boolean;
export declare function bytes(self: std.Ref<Der>): std.Bytes;

// Dial.ts
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type Dial = {
    level: std.u64;
    before: std.u64;
};
export declare function debug(self: Dial): string;
export declare function eq(a: Dial, b: Dial): boolean;
export declare function default$(): Dial;
export declare function turn(self: Dial, by: std.u64): std.Result<Dial, Error_>;
export declare function max(self: Dial): Dial;
export { default$ as default };

// Digest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Digest = rt.Handle<"Digest">;
export declare function sumGet(self: std.Ref<Digest>): Uint8Array<ArrayBuffer>;
export declare function sumSet(self: std.RefMut<Digest>, value: Uint8Array): void;
export declare function new$(): Digest;
export declare function flipped(self: std.Ref<Digest>, mask: Uint8Array): Uint8Array<ArrayBuffer>;
export { new$ as new };

// DoubleArray.ts
export type DoubleArray = {
    len: number;
};
export declare function debug(self: DoubleArray): string;
export declare function eq(a: DoubleArray, b: DoubleArray): boolean;

// Draft.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Draft = rt.Handle<"Draft">;
export declare function edited(self: Draft): boolean;
export declare function describe(self: Draft): std.Str;
export declare function commit(self: Draft): number;
export declare function titleGet(self: Draft): std.Str;
export declare function titleSet(self: Draft, value: std.Str): void;
export declare function lines(self: Draft): number;
export declare function write(self: Draft, line: std.Str | std.StrRef): void;

// Epilogue.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Log } from "./Log.ts";
export type Epilogue = rt.Handle<"Epilogue">;
export declare function new$(sink: Log, id: number): Epilogue;
export declare function redirect(self: std.RefMut<Epilogue>, sink: Log): void;
export { new$ as new };

// Error_.ts
import * as std from "@rust2/std";
export type Error_ = {
    tag: "Underflow";
    by: std.u64;
} | {
    tag: "Overflow";
};
export declare function toString(self: Error_): string;
export declare function debug(self: Error_): string;
export declare function eq(a: Error_, b: Error_): boolean;

// Event.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
export type Event = {
    tag: "Moved";
    _0: Point;
} | {
    tag: "Named";
    name: std.Str;
} | {
    tag: "Done";
};
export declare function debug(self: Event): string;
export declare function eq(a: Event, b: Event): boolean;
export declare function asRef(value: Event): std.OwnedRef<std.Tagged<std.DeepReadonly<Event>, "api_Event">>;
export declare function asMut(value: Event): std.OwnedRefMut<std.Tagged<Event, "api_Event">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Event>, "api_Event">>): Event;

// Extent.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Extent = rt.Opaque<"Extent">;
export declare function debug(self: Extent): string;
export declare function eq(a: Extent, b: Extent): boolean;
export declare function startGet(self: Extent): std.u64;
export declare function startSet(self: std.RefMut<std.Tagged<Extent, "api_Extent">>, value: std.u64): void;
export declare function new$(start: std.u64, len: std.u64): Extent;
export declare function end(self: Extent): std.u64;
export declare function slide(self: std.RefMut<std.Tagged<Extent, "api_Extent">>, by: std.u64): std.u64;
export declare function asRef(value: Extent): std.OwnedRef<std.Tagged<Extent, "api_Extent">>;
export declare function asMut(value: Extent): std.OwnedRefMut<std.Tagged<Extent, "api_Extent">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Extent, "api_Extent">>): Extent;
export { new$ as new };

// Family.ts
export type Family = "Native" | "Wasm";
export declare function debug(self: Family): string;

// Fault.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Fault = rt.Handle<"Fault">;
export declare function toString(self: std.Ref<Fault>): string;
export declare function debug(self: std.Ref<Fault>): string;

// Feed.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type Feed = rt.Handle<"Feed">;
export declare function next(self: std.RefMut<Feed>): std.Call<std.Result<std.Bytes | undefined, Error_>>;
export declare function values(self: std.RefMut<Feed>): std.Stream<std.Result<std.Bytes, Error_>>;

// FiledReceipt.ts
import * as rt from "./rt.ts";
export type FiledReceipt = rt.Handle<"FiledReceipt">;
export declare function clone(self: FiledReceipt): FiledReceipt;
export declare function count(self: FiledReceipt): number;

// Folio.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Hasp } from "./Hasp.ts";
export type Folio = rt.Handle<"Folio">;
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
export declare function seed(self: std.Ref<Folio>): number;
export { new$ as new };

// Fudged.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Fudged = rt.Handle<"Fudged">;
export declare function debug(self: std.Ref<Fudged>): string;
export declare function clone(self: std.Ref<Fudged>): Fudged;
export declare function new$(n: std.u64): Fudged;
export declare function n(self: std.Ref<Fudged>): std.u64;
export { new$ as new };

// Gap.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Gap = rt.Handle<"Gap">;
export declare function debug(self: Gap): string;
export declare function clone(self: Gap): Gap;
export declare function eq(a: Gap, b: Gap): boolean;
export declare function new$(wide: std.u64, narrow: number): Gap;
export declare function sum(self: Gap): std.u64;
export { new$ as new };

// Gauge.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Gauge = rt.Handle<"Gauge">;
export declare function clone(self: std.Ref<Gauge>): Gauge;
export declare function new$(level: std.u64): Gauge;
export declare function set(self: std.Ref<Gauge>, level: std.u64): void;
export declare function level(self: std.Ref<Gauge>): std.u64;
export declare function intoLevel(self: Gauge): std.u64;
export declare function later(self: std.Ref<Gauge>): std.Call<std.u64>;
export declare function reaches(self: std.Ref<Gauge>, this_: std.u64): std.Call<boolean>;
export { new$ as new };

// Grid.ts
import * as std from "@rust2/std";
import type { Cell } from "./Cell.ts";
import type { Marks } from "./Marks.ts";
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

// Handle.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Handle = rt.Handle<"Handle">;
export declare function new$(count: number): Handle;
export declare function count(self: std.Ref<Handle>): number;
export declare function later(count: number): std.Call<Handle>;
export { new$ as new };

// Hasher.ts
export type Hasher = {
    seed: number;
};

// Hasp.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Hasp = rt.Handle<"Hasp">;
export declare function default$(): Hasp;
export declare function set(self: std.Ref<Hasp>): boolean;
export { default$ as default };

// Hits.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Hits = rt.Opaque<"Hits">;
export declare function debug(self: Hits): string;
export declare function eq(a: Hits, b: Hits): boolean;
export declare function default$(): Hits;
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
export { default$ as default };

// Holder.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Holder = rt.Handle<"Holder">;
export declare function new$(level: std.u64): Holder;
export declare function levelGet(self: std.Ref<Holder>): std.u64;
export declare function doubled(self: std.Ref<Holder>): std.u64;
export { new$ as new };

// IdKey.ts
import * as std from "@rust2/std";
import type { CopyKey } from "./CopyKey.ts";
export type IdKey = {
    id: number;
    ignored: std.f64;
    kotlin: std.PathBuf;
    handle: CopyKey | undefined;
};
export declare function eq(a: IdKey, b: IdKey): boolean;
export declare function hash(self: IdKey): std.u64;

// InnerU8.ts
export type InnerU8 = {
    value: number;
};
export declare function debug(self: InnerU8): string;
export declare function eq(a: InnerU8, b: InnerU8): boolean;

// Instant.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Instant = rt.Handle<"Instant">;
export declare function debug(self: Instant): string;
export declare function clone(self: Instant): Instant;
export declare function eq(a: Instant, b: Instant): boolean;
export declare function hash(self: Instant): std.u64;
export declare function partialCmp(a: Instant, b: Instant): number | undefined;
export declare function cmp(a: Instant, b: Instant): number;

// IoError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { IoErrorKind } from "./IoErrorKind.ts";
export type IoError = rt.Handle<"IoError">;
export declare function toString(self: std.Ref<IoError>): string;
export declare function debug(self: std.Ref<IoError>): string;
export declare function kind(self: std.Ref<IoError>): IoErrorKind;
export declare function rawOsError(self: std.Ref<IoError>): number | undefined;

// IoErrorKind.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type IoErrorKind = rt.Opaque<"IoErrorKind">;
export declare function toString(self: IoErrorKind): string;
export declare function debug(self: IoErrorKind): string;
export declare function eq(a: IoErrorKind, b: IoErrorKind): boolean;
export declare function hash(self: IoErrorKind): std.u64;
export declare function partialCmp(a: IoErrorKind, b: IoErrorKind): number | undefined;
export declare function cmp(a: IoErrorKind, b: IoErrorKind): number;

// Journal.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Log } from "./Log.ts";
export type Journal = rt.Handle<"Journal">;
export declare function new$(sink: Log): Journal;
export declare function redirect(self: std.RefMut<Journal>, sink: Log): void;
export declare function write(self: std.Ref<Journal>, line: std.Str | std.StrRef): boolean;
export { new$ as new };

// Json.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Json = rt.Handle<"Json">;
export declare function parse(input: std.Str | std.StrRef): std.Result<Json, std.Str>;
export declare function toText(self: std.Ref<Json>): std.Str;

// JvmField.ts
export type JvmField = {
    n: number;
};
export declare function debug(self: JvmField): string;
export declare function eq(a: JvmField, b: JvmField): boolean;

// JvmStatic.ts
export type JvmStatic = {
    n: number;
};
export declare function debug(self: JvmStatic): string;
export declare function eq(a: JvmStatic, b: JvmStatic): boolean;

// Key.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Key = rt.Handle<"Key">;
export declare function debug(self: std.Ref<Key>): string;
export declare function clone(self: std.Ref<Key>): Key;
export declare function eq(a: std.Ref<Key>, b: std.Ref<Key>): boolean;
export declare function hash(self: std.Ref<Key>): std.u64;
export declare function new$(name: std.Str | std.StrRef): Key;
export declare function hashOf(self: std.Ref<Key>): std.u64;
export { new$ as new };

// KeyBag.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Key } from "./Key.ts";
export type KeyBag = rt.Handle<"KeyBag">;
export declare function eq(a: std.Ref<KeyBag>, b: std.Ref<KeyBag>): boolean;
export declare function hash(self: std.Ref<KeyBag>): std.u64;
export declare function keyGet(self: std.Ref<KeyBag>): std.Ref<Key>;
export declare function keySet(self: std.RefMut<KeyBag>, value: Key): void;
export declare function new$(key: Key): KeyBag;
export { new$ as new };

// KeyFields.ts
import * as std from "@rust2/std";
import type { Tagged } from "./Tagged.ts";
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

// KeyIndex.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Key } from "./Key.ts";
export type KeyIndex = rt.Handle<"KeyIndex">;
export declare function new$(keys: Key[]): KeyIndex;
export declare function contains(self: std.Ref<KeyIndex>, key: std.Ref<Key>): boolean;
export { new$ as new };

// KeyRef.ts
import * as std from "@rust2/std";
import type { CopyKey } from "./CopyKey.ts";
export type KeyRef = {
    key: CopyKey;
};
export declare function eq(a: KeyRef, b: KeyRef): boolean;
export declare function hash(self: KeyRef): std.u64;

// Knob.ts
import * as std from "@rust2/std";
export type Knob = {
    level: std.u64;
};
export declare function debug(self: Knob): string;
export declare function eq(a: Knob, b: Knob): boolean;
export declare function default$(): Knob;
export declare function doubled(self: Knob): std.u64;
export { default$ as default };

// Label.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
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

// Labeled.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Labeled = rt.Handle<"Labeled">;
export declare function debug(self: std.Ref<Labeled>): string;
export declare function eq(a: std.Ref<Labeled>, b: std.Ref<Labeled>): boolean;
export declare function hash(self: std.Ref<Labeled>): std.u64;
export declare function new$(label: std.Str): Labeled;
export declare function label(self: std.Ref<Labeled>): std.StrRef;
export { new$ as new };

// Labelled.ts
export type Labelled = {
    tag: "Tagged";
    tag$: number;
} | {
    tag: "Bare";
};
export declare function debug(self: Labelled): string;
export declare function eq(a: Labelled, b: Labelled): boolean;

// Lamp.ts
import * as std from "@rust2/std";
export type Lamp = {
    tag: "Off";
} | {
    tag: "On";
    level: number;
};
export declare function debug(self: Lamp): string;
export declare function eq(a: Lamp, b: Lamp): boolean;
export declare function toggle(self: std.RefMut<std.Tagged<Lamp, "api_Lamp">>): boolean;
export declare function asRef(value: Lamp): std.OwnedRef<std.Tagged<std.DeepReadonly<Lamp>, "api_Lamp">>;
export declare function asMut(value: Lamp): std.OwnedRefMut<std.Tagged<Lamp, "api_Lamp">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Lamp>, "api_Lamp">>): Lamp;

// Latch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Latch = rt.Handle<"Latch">;
export declare function clone(self: std.Ref<Latch>): Latch;
export declare function default$(): Latch;
export declare function set(self: std.Ref<Latch>, value: number): boolean;
export declare function get(self: std.Ref<Latch>): number | undefined;
export { default$ as default };

// Layered.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Layered = rt.Handle<"Layered">;
export declare function new$(): Layered;
export declare function titleGet(self: std.Ref<Layered>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<Layered>): number;
export { new$ as new };

// Leaf.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Leaf = rt.Handle<"Leaf">;
export declare function new$(name: std.Str | std.StrRef): Leaf;
export { new$ as new };

// Ledger.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Draft } from "./Draft.ts";
import type { Error_ } from "./Error_.ts";
import type { FiledReceipt } from "./FiledReceipt.ts";
import type { Receipt } from "./Receipt.ts";
import type { Slip } from "./Slip.ts";
import type { Tab } from "./Tab.ts";
export type Ledger = rt.Handle<"Ledger">;
export declare function default$(): Ledger;
export declare function new$(): Ledger;
export declare function edit(self: Ledger): std.Result<Draft, Error_>;
export declare function published(self: std.Ref<Ledger>): number;
export declare function title(self: std.Ref<Ledger>): std.Str;
export declare function seal(self: std.RefMut<Ledger>): void;
export declare function receipt(self: Ledger): Receipt;
export declare function noted(self: Ledger): Receipt;
export declare function fileReceipt(self: Ledger, item: Receipt): FiledReceipt;
export declare function tab(self: Ledger): Tab;
export declare function slip(self: Ledger): Slip;
export { default$ as default, new$ as new };

// LeftRightU8.ts
import type { RightU8 } from "./RightU8.ts";
export type LeftRightU8 = {
    value: RightU8;
};
export declare function debug(self: LeftRightU8): string;
export declare function eq(a: LeftRightU8, b: LeftRightU8): boolean;

// LeftU8.ts
export type LeftU8 = {
    value: number;
};
export declare function debug(self: LeftU8): string;
export declare function eq(a: LeftU8, b: LeftU8): boolean;

// Level.ts
export type Level = "Error" | "Warn" | "Info" | "Debug" | "Trace";
export declare function toString(self: Level): string;
export declare function partialCmp(a: Level, b: Level): number | undefined;
export declare function cmp(a: Level, b: Level): number;

// Lexicon.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Lexicon = rt.Handle<"Lexicon">;
export declare function default$(): Lexicon;
export declare function new$(): Lexicon;
export declare function words(self: std.Ref<Lexicon>): std.Str[];
export declare function cows(self: std.Ref<Lexicon>): std.Str[];
export declare function lent(self: std.Ref<Lexicon>): std.Str[];
export declare function either(self: std.Ref<Lexicon>, n: number): std.Result<std.Str, std.Str> | undefined;
export declare function last(self: std.Ref<Lexicon>): std.Str | undefined;
export declare function boxed(self: std.Ref<Lexicon>): std.Str;
export declare function bytes(self: std.Ref<Lexicon>): Uint8Array<ArrayBuffer>[];
export declare function pairs(self: std.Ref<Lexicon>): ([std.Str, std.Str])[];
export { default$ as default, new$ as new };

// LimitsBytes.ts
import * as std from "@rust2/std";
export type LimitsBytes = {
    low: std.Bytes;
    high: std.Bytes;
};
export declare function debug(self: LimitsBytes): string;
export declare function eq(a: LimitsBytes, b: LimitsBytes): boolean;

// LimitsDuration.ts
import * as std from "@rust2/std";
export type LimitsDuration = {
    low: std.Duration;
    high: std.Duration;
};
export declare function debug(self: LimitsDuration): string;
export declare function eq(a: LimitsDuration, b: LimitsDuration): boolean;

// Local.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Local = rt.Handle<"Local">;
export declare function clone(self: std.Ref<Local>): Local;
export declare function eq(a: std.Ref<Local>, b: std.Ref<Local>): boolean;
export declare function hash(self: std.Ref<Local>): std.u64;
export declare function default$(): Local;
export declare function view(self: std.Ref<Local>): std.Ref<Local>;
export declare function viewMut(self: std.RefMut<Local>): std.RefMut<Local>;
export declare function new$(): Local;
export declare function bump(self: std.Ref<Local>): number;
export declare function share(self: std.Ref<Local>): Local;
export declare function later(self: Local): std.Call<number>;
export declare function visit(self: std.Ref<Local>, f: () => number): number;
export declare function pollCount(self: Local): std.Call<number>;
export declare function threadNumber(self: std.Ref<Local>): std.u64;
export declare function onOwnThread(self: std.Ref<Local>): boolean;
export { default$ as default, new$ as new };

// LocalWaiter.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type LocalWaiter = rt.Handle<"LocalWaiter">;
export declare function new$(waker: () => void): LocalWaiter;
export declare function pollReady(n: number): std.Call<number>;
export { new$ as new };

// Log.ts
import * as std from "@rust2/std";
export interface Log {
    log(level: number, line: std.Str): boolean;
    close?(): void;
}

// LogCount.ts
export type LogCount = {
    kept: number;
};
export declare function debug(self: LogCount): string;
export declare function eq(a: LogCount, b: LogCount): boolean;

// Logger.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Log } from "./Log.ts";
export type Logger = rt.Handle<"Logger">;
export declare function new$(sink: Log): Logger;
export declare function write(self: std.Ref<Logger>, line: std.Str | std.StrRef): boolean;
export { new$ as new };

// LongArray.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type LongArray = rt.Opaque<"LongArray">;
export declare function debug(self: LongArray): string;
export declare function eq(a: LongArray, b: LongArray): boolean;
export declare function new$(low: std.u64, high: std.u64): LongArray;
export declare function c(self: LongArray): std.u64;
export declare function also(self: LongArray, f: (a0: std.u64) => void): void;
export { new$ as new };

// Loose.ts
import * as rt from "./rt.ts";
export type Loose = rt.Opaque<"Loose">;
export declare function debug(self: Loose): string;
export declare function eq(a: Loose, b: Loose): boolean;
export declare function new$(n: number, tag: number): Loose;
export declare function tag(self: Loose): number;
export { new$ as new };

// MacrosStreams.ts
export type MacrosStreams = {
    stdin: number;
    stdout: number;
    stderr: number;
    errno: number;
};
export declare function debug(self: MacrosStreams): string;
export declare function eq(a: MacrosStreams, b: MacrosStreams): boolean;

// Mark.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Mark = rt.Handle<"Mark">;
export declare function debug(self: Mark): string;
export declare function clone(self: Mark): Mark;
export declare function eq(a: Mark, b: Mark): boolean;
export declare function of(count: std.u64): Mark;
export declare function count(self: Mark): std.u64;
export declare function add(self: Mark, by: std.u64): void;

// Marker.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
export type Marker = rt.Handle<"Marker">;
export declare function new$(label: std.Str | std.StrRef, x: number, y: number): Marker;
export declare function label(self: std.Ref<Marker>): std.Str;
export declare function x(self: std.Ref<Marker>): number;
export declare function y(): number;
export declare function xGet(self: std.Ref<Marker>): number;
export declare function xSet(self: std.RefMut<Marker>, value: number): void;
export declare function yGet(self: std.Ref<Marker>): number;
export declare function ySet(self: std.RefMut<Marker>, value: number): void;
export declare function offset(self: std.Ref<Marker>, dx: number, dy: number): Point;
export { new$ as new };

// Marks.ts
import type { Cell } from "./Cell.ts";
export type Marks = {
    tag: "Blank";
} | {
    tag: "Cells";
    _0: Cell[];
};
export declare function debug(self: Marks): string;
export declare function eq(a: Marks, b: Marks): boolean;

// MaybeBadged.ts
import type { Badge } from "./Badge.ts";
export type MaybeBadged = {
    badge: Badge | undefined;
};
export declare function default$(): MaybeBadged;
export { default$ as default };

// Measure.ts
import * as std from "@rust2/std";
import type { Numbers } from "./Numbers.ts";
export type Measure = {
    value: std.f64;
    numbers: Numbers;
};
export declare function debug(self: Measure): string;
export declare function eq(a: Measure, b: Measure): boolean;
export declare function new$(value: std.f64, negative: boolean): Measure;
export { new$ as new };

// Message.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Stamp } from "./Stamp.ts";
export type Message = rt.Handle<"Message">;
export declare function debug(self: std.Ref<Message>): string;
export declare function clone(self: std.Ref<Message>): Message;
export declare function stampGet(self: std.Ref<Message>): Stamp | undefined;
export declare function stampSet(self: std.RefMut<Message>, value: Stamp | undefined): void;
export declare function payloadGet(self: std.Ref<Message>): std.ReadonlyBytes;
export declare function payloadSet(self: std.RefMut<Message>, value: Uint8Array | std.Bytes): void;
export declare function new$(stamp: Stamp | undefined, payload: Uint8Array | std.Bytes): Message;
export declare function sent(self: std.Ref<Message>): boolean;
export { new$ as new };

// Meter.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Meter = rt.Handle<"Meter">;
export declare function default$(): Meter;
export declare function add(self: std.Ref<Meter>, n: std.u64): std.u64;
export declare function count(self: std.Ref<Meter>): std.u64;
export declare function sumLater(self: std.Ref<Meter>, other: std.Ref<Meter>): std.Call<std.u64>;
export declare function reset(self: std.RefMut<Meter>): void;
export { default$ as default };

// Meters.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Meter } from "./Meter.ts";
export type Meters = rt.Handle<"Meters">;
export declare function default$(): Meters;
export declare function lastGet(self: std.Ref<Meters>): std.Ref<Meter>;
export declare function lastSet(self: std.RefMut<Meters>, value: Meter): void;
export declare function spareGet(self: std.Ref<Meters>): std.Ref<Meter> | undefined;
export declare function spareSet(self: std.RefMut<Meters>, value: Meter | undefined): void;
export declare function new$(): Meters;
export declare function first(self: std.Ref<Meters>): std.Ref<Meter>;
export declare function clear(self: std.RefMut<Meters>): void;
export { default$ as default, new$ as new };

// Moment.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Moment = rt.Opaque<"Moment">;
export declare function debug(self: Moment): string;
export declare function eq(a: Moment, b: Moment): boolean;
export declare function new$(ticks: std.u64, rate: std.u64): Moment | undefined;
export declare function millis(self: Moment): std.u64;
export declare function after(self: Moment, ticks: std.u64): Moment;
export { new$ as new };

// Moor.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Hasp } from "./Hasp.ts";
export type Moor = rt.Handle<"Moor">;
export declare function haspGet(self: std.Ref<Moor>): std.Ref<Hasp>;
export declare function new$(set: boolean): Moor;
export declare function reset(self: std.RefMut<Moor>): void;
export { new$ as new };

// Name.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Name = rt.Handle<"Name">;
export declare function debug(self: std.Ref<Name>): string;
export declare function clone(self: std.Ref<Name>): Name;
export declare function eq(a: std.Ref<Name>, b: std.Ref<Name>): boolean;
export declare function owned(text: std.Str): Name;
export declare function asStr(self: std.Ref<Name>): std.StrRef;
export declare function join(self: std.Ref<Name>, other: std.Ref<Name>): Name;
export declare function borrowed(text: std.StaticStr): Name;
export declare function shares(self: std.Ref<Name>, other: std.Ref<Name>): boolean;
export declare function rename(self: std.RefMut<Name>, text: std.Str): void;

// NeedleF32.ts
import * as std from "@rust2/std";
export type NeedleF32 = {
    level: std.f32;
};

// Node.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Node = rt.Handle<"Node">;
export declare function debug(self: std.Ref<Node>): string;
export declare function valueGet(self: std.Ref<Node>): std.u64;
export declare function valueSet(self: std.RefMut<Node>, value: std.u64): void;
export declare function nextGet(self: std.Ref<Node>): std.Ref<Node> | undefined;
export declare function nextSet(self: std.RefMut<Node>, value: Node | undefined): void;
export declare function new$(value: std.u64, next: Node | undefined): Node;
export declare function push(self: std.RefMut<Node>, value: std.u64): void;
export declare function sum(self: std.Ref<Node>): std.u64;
export { new$ as new };

// NonZeros.ts
import * as std from "@rust2/std";
export type NonZeros = {
    u8: std.NonZero<number>;
    u16: std.NonZero<number>;
    u32: std.NonZero<number>;
    u64: std.NonZero<std.u64>;
    usize: std.NonZero<number>;
    i8: std.NonZero<number>;
    i16: std.NonZero<number>;
    i32: std.NonZero<number>;
    i64: std.NonZero<std.i64>;
    isize: std.NonZero<number>;
};
export declare function debug(self: NonZeros): string;

// Note.ts
import * as std from "@rust2/std";
export type Note = {
    text: std.Str | undefined;
};
export declare function debug(self: Note): string;
export declare function eq(a: Note, b: Note): boolean;
export declare function default$(): Note;
export { default$ as default };

// Numbers.ts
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

// OptIn.ts
export type OptIn = {
    n: number;
};
export declare function debug(self: OptIn): string;
export declare function eq(a: OptIn, b: OptIn): boolean;

// OuterInnerU8.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type OuterInnerU8 = rt.Handle<"OuterInnerU8">;
export declare function new$(value: number): OuterInnerU8;
export declare function get(self: std.Ref<OuterInnerU8>): number;
export { new$ as new };

// Packaged.ts
import type { Point } from "./Point.ts";
import type { Shape } from "./Shape.ts";
export type Packaged = {
    api: number;
};
export declare function debug(self: Packaged): string;
export declare function eq(a: Packaged, b: Packaged): boolean;
export declare function point(self: Packaged): Point;
export declare function shape(self: Packaged): Shape;

// Packet.ts
import * as std from "@rust2/std";
export type Packet = {
    seq: number;
    payload: std.Bytes;
};
export declare function advance(self: std.RefMut<std.Tagged<Packet, "api_Packet">>): void;
export declare function asRef(value: Packet): std.OwnedRef<std.Tagged<std.DeepReadonly<Packet>, "api_Packet">>;
export declare function asMut(value: Packet): std.OwnedRefMut<std.Tagged<Packet, "api_Packet">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Packet>, "api_Packet">>): Packet;

// PacketBatch.ts
import * as std from "@rust2/std";
import type { Packet } from "./Packet.ts";
export type PacketBatch = {
    packet: Packet;
    parts: std.Str[];
    tail: Uint16Array;
};

// PadU16.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type PadU16 = rt.Handle<"PadU16">;
export declare function wide(): PadU16;
export declare function tag(self: std.Ref<PadU16>): number;
export declare function title(self: std.Ref<PadU16>): number;
export declare function titleGet(self: std.Ref<PadU16>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<PadU16>): number;
export declare function describe(self: std.Ref<PadU16>): std.Str;

// PadU8.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type PadU8 = rt.Handle<"PadU8">;
export declare function small(): PadU8;
export declare function describe(self: std.Ref<PadU8>): std.Str;
export declare function titleGet(self: std.Ref<PadU8>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function lines(self: std.Ref<PadU8>): number;

// Page.ts
export type Page = {
    size: number;
};
export declare function debug(self: Page): string;
export declare function eq(a: Page, b: Page): boolean;
export declare function default$(): Page;
export { default$ as default };

// PairNonZeroU16.ts
import * as std from "@rust2/std";
export type PairNonZeroU16 = {
    left: std.NonZero<number>;
    right: std.NonZero<number>;
};
export declare function debug(self: PairNonZeroU16): string;
export declare function eq(a: PairNonZeroU16, b: PairNonZeroU16): boolean;
export declare function swap(self: PairNonZeroU16): PairNonZeroU16;
export declare function even(self: PairNonZeroU16): boolean;

// PairSizeU8.ts
import type { PairU8Size } from "./PairU8Size.ts";
import type { Size } from "./Size.ts";
export type PairSizeU8 = {
    left: Size;
    right: number;
};
export declare function debug(self: PairSizeU8): string;
export declare function eq(a: PairSizeU8, b: PairSizeU8): boolean;
export declare function swap(self: PairSizeU8): PairU8Size;

// PairU32.ts
import type { PairU8Size } from "./PairU8Size.ts";
import type { Size } from "./Size.ts";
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

// PairU8Size.ts
import type { PairSizeU8 } from "./PairSizeU8.ts";
import type { Size } from "./Size.ts";
export type PairU8Size = {
    left: number;
    right: Size;
};
export declare function debug(self: PairU8Size): string;
export declare function eq(a: PairU8Size, b: PairU8Size): boolean;
export declare function swap(self: PairU8Size): PairSizeU8;

// Parcel.ts
import * as std from "@rust2/std";
import type { Mark } from "./Mark.ts";
export type Parcel = {
    mark: Mark;
    payload: std.Bytes;
};
export declare function intoRef(value: Parcel): std.OwnedRef<std.Tagged<std.DeepReadonly<Parcel>, "api_Parcel">>;
export declare function intoMut(value: Parcel): std.OwnedRefMut<std.Tagged<Parcel, "api_Parcel">>;

// Pass.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Pass = rt.Handle<"Pass">;
export declare function debug(self: std.Ref<Pass>): string;
export declare function eq(a: std.Ref<Pass>, b: std.Ref<Pass>): boolean;
export declare function partialCmp(a: std.Ref<Pass>, b: std.Ref<Pass>): number | undefined;
export declare function cmp(a: std.Ref<Pass>, b: std.Ref<Pass>): number;
export declare function new$(number: number): Pass;
export declare function redeem(self: Pass): number;
export { new$ as new };

// PathEntry.ts
import * as std from "@rust2/std";
export type PathEntry = {
    path: std.PathBuf;
    count: number;
};
export declare function eq(a: PathEntry, b: PathEntry): boolean;
export declare function hash(self: PathEntry): std.u64;

// Peer.ts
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

// Pinboard.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Pinboard = rt.Handle<"Pinboard">;
export declare function debug(self: std.Ref<Pinboard>): string;
export declare function default$(): Pinboard;
export declare function new$(): Pinboard;
export declare function post(self: std.Ref<Pinboard>, text: std.Str | std.StrRef): void;
export declare function posts(self: std.Ref<Pinboard>): std.Str;
export declare function takePosts(self: std.Ref<Pinboard>): std.Str;
export declare function clear(self: std.RefMut<Pinboard>): void;
export { default$ as default, new$ as new };

// Placement.ts
export type Placement = {
    tag: "Anywhere";
};

// Plain.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { PlainFields } from "./PlainFields.ts";
import type { PlainState } from "./PlainState.ts";
export type Plain = rt.Handle<"Plain">;
export declare function debug(self: std.Ref<Plain>): string;
export declare function eq(a: std.Ref<Plain>, b: std.Ref<Plain>): boolean;
export declare function hash(self: std.Ref<Plain>): std.u64;
export declare function nGet(self: std.Ref<Plain>): std.u64;
export declare function nSet(self: std.RefMut<Plain>, value: std.u64): void;
export declare function onGet(self: std.Ref<Plain>): boolean;
export declare function onSet(self: std.RefMut<Plain>, value: boolean): void;
export declare function new$(n: std.u64, on: boolean): Plain;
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
export { new$ as new };

// PlainFields.ts
import * as std from "@rust2/std";
export type PlainFields = {
    n: std.u64;
    on: boolean;
};
export declare function debug(self: PlainFields): string;
export declare function eq(a: PlainFields, b: PlainFields): boolean;

// PlainState.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type PlainState = rt.Handle<"PlainState">;
export declare function debug(self: std.Ref<PlainState>): string;
export declare function eq(a: std.Ref<PlainState>, b: std.Ref<PlainState>): boolean;

// Platform.ts
export type Platform = {
    tag: "Wasm";
    bits: number;
} | {
    tag: "Native";
    _0: number;
};

// Point.ts
import * as std from "@rust2/std";
export type Point = {
    x: number;
    y: number;
};
export declare function debug(self: Point): string;
export declare function eq(a: Point, b: Point): boolean;
export declare function default$(): Point;
export declare function offset(self: Point, dx: number, dy: number): Point;
export declare function getX(): number;
export declare function asRef(value: Point): std.OwnedRef<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function asMut(value: Point): std.OwnedRefMut<std.Tagged<Point, "api_Point">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Point>, "api_Point">>): Point;
export { default$ as default };

// PolarPoint.ts
export type PolarPoint = {
    turns: number;
    distance: number;
};
export declare function debug(self: PolarPoint): string;
export declare function eq(a: PolarPoint, b: PolarPoint): boolean;

// PolarTurn.ts
export type PolarTurn = {
    whole: number;
};
export declare function debug(self: PolarTurn): string;
export declare function eq(a: PolarTurn, b: PolarTurn): boolean;

// Polar_Turn.ts
export type Polar_Turn = {
    part: number;
};
export declare function debug(self: Polar_Turn): string;
export declare function eq(a: Polar_Turn, b: Polar_Turn): boolean;

// Qualifiers.ts
import * as std from "@rust2/std";
export type Qualifiers = {
    api: std.f64;
    kotlin: std.f64;
};
export declare function eq(a: Qualifiers, b: Qualifiers): boolean;

// Quantity.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Quantity = rt.Handle<"Quantity">;
export declare function debug(self: std.Ref<Quantity>): string;
export declare function eq(a: std.Ref<Quantity>, b: std.Ref<Quantity>): boolean;
export declare function partialCmp(a: std.Ref<Quantity>, b: std.Ref<Quantity>): number | undefined;
export declare function new$(value: std.i64, unit: std.Char): Quantity;
export { new$ as new };

// Rank.ts
export type Rank = {
    tag: "Unranked";
} | {
    tag: "Ranked";
    compare: number;
    partialCompare: number;
    compareTo: number;
    partialCompareTo: number;
};
export declare function debug(self: Rank): string;
export declare function eq(a: Rank, b: Rank): boolean;
export declare function partialCmp(a: Rank, b: Rank): number | undefined;
export declare function cmp(a: Rank, b: Rank): number;

// Rated.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Rated = rt.Opaque<"Rated">;
export declare function debug(self: Rated): string;
export declare function eq(a: Rated, b: Rated): boolean;
export declare function new$(count: std.u64, scale: std.u64): Rated;
export declare function scale(self: Rated): std.u64;
export { new$ as new };

// Reading.ts
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
import type { Shape } from "./Shape.ts";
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
    len: number;
    tag: number;
};
export declare function debug(self: Reading): string;
export declare function eq(a: Reading, b: Reading): boolean;
export declare function next(self: std.Ref<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>): Reading | undefined;
export declare function asRef(value: Reading): std.OwnedRef<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>;
export declare function asMut(value: Reading): std.OwnedRefMut<std.Tagged<Reading, "api_Reading">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Reading>, "api_Reading">>): Reading;

// Receipt.ts
import * as rt from "./rt.ts";
export type Receipt = rt.Handle<"Receipt">;
export declare function clone(self: Receipt): Receipt;
export declare function count(self: Receipt): number;

// Refusal.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Refusal = rt.Handle<"Refusal">;
export declare function toString(self: std.Ref<Refusal>): string;
export declare function debug(self: std.Ref<Refusal>): string;

// Registry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Counter } from "./Counter.ts";
export type Registry = rt.Handle<"Registry">;
export declare function default$(): Registry;
export declare function firstGet(self: std.Ref<Registry>): std.Ref<Counter>;
export declare function firstSet(self: std.RefMut<Registry>, value: Counter): void;
export declare function new$(first: Counter): Registry;
export declare function last(self: std.Ref<Registry>): std.Ref<Counter> | undefined;
export declare function push(self: std.RefMut<Registry>, counter: Counter): void;
export declare function edit(self: std.RefMut<Registry>, edit: (a0: std.RefMut<Counter>) => boolean): boolean;
export { default$ as default, new$ as new };

// Regs.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Point } from "./Point.ts";
export type Regs = rt.Opaque<"Regs">;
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
export declare function seed(self: Regs): number;
export declare function asRef(value: Regs): std.OwnedRef<std.Tagged<Regs, "api_Regs">>;
export declare function asMut(value: Regs): std.OwnedRefMut<std.Tagged<Regs, "api_Regs">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Regs, "api_Regs">>): Regs;
export { new$ as new };

// Relabeled.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Labeled } from "./Labeled.ts";
export type Relabeled = rt.Handle<"Relabeled">;
export declare function new$(label: std.Str): Relabeled;
export declare function labeled(self: std.Ref<Relabeled>): std.Ref<Labeled>;
export { new$ as new };

// Resolving.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TlsResolver } from "./TlsResolver.ts";
export type Resolving = rt.Handle<"Resolving">;
export declare function _0_get(self: std.Ref<Resolving>): TlsResolver;
export declare function _0_set(self: std.RefMut<Resolving>, value: TlsResolver): void;
export declare function new$(name: std.Str | std.StrRef): Resolving;
export { new$ as new };

// Retired.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Retired = rt.Handle<"Retired">;
export declare function new$(from: number): Retired;
export declare function next(self: std.RefMut<Retired>): std.Call<number | undefined>;
export declare function values(self: std.RefMut<Retired>): std.Stream<number>;
export { new$ as new };

// Retry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Retry = rt.Handle<"Retry">;
export declare function limitGet(self: std.Ref<Retry>): number | undefined;
export declare function limitSet(self: std.RefMut<Retry>, value: number | undefined): void;
export declare function delayGet(self: std.Ref<Retry>): number | undefined;
export declare function delaySet(self: std.RefMut<Retry>, value: number | undefined): void;
export declare function new$(limit: number | undefined): Retry;
export declare function limit(self: std.Ref<Retry>): number;
export declare function delay(self: std.Ref<Retry>): number;
export declare function setLimit(self: std.RefMut<Retry>, limit: number): void;
export { new$ as new };

// RightLeftU8.ts
import type { LeftU8 } from "./LeftU8.ts";
export type RightLeftU8 = {
    value: LeftU8;
};
export declare function debug(self: RightLeftU8): string;
export declare function eq(a: RightLeftU8, b: RightLeftU8): boolean;

// RightU8.ts
export type RightU8 = {
    value: number;
};
export declare function debug(self: RightU8): string;
export declare function eq(a: RightU8, b: RightU8): boolean;

// Satchel.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Book } from "./Book.ts";
export type Satchel = rt.Handle<"Satchel">;
export declare function bookGet(self: std.Ref<Satchel>): Book;
export declare function bookSet(self: std.RefMut<Satchel>, value: Book): void;
export declare function new$(book: Book): Satchel;
export declare function seed(self: std.Ref<Satchel>): number;
export { new$ as new };

// Scan.ts
import * as std from "@rust2/std";
export interface Scan {
    scan(payload: Uint8Array, rest: Uint8Array | undefined): std.u64;
    close?(): void;
}

// Score.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Mark } from "./Mark.ts";
export type Score = rt.Opaque<"Score">;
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

// Scratch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Scratch = rt.Handle<"Scratch">;
export declare function new$(text: std.Str | std.StrRef): Scratch;
export declare function bytesMut(self: std.RefMut<Scratch>): std.BytesRefMut;
export declare function textMut(self: std.RefMut<Scratch>): std.StrRefMut;
export declare function partsMut(self: std.RefMut<Scratch>): [std.BytesRefMut | undefined, std.StrRefMut | undefined];
export declare function bytesPast(self: std.RefMut<Scratch>, mark: std.StrRef): std.BytesRefMut;
export declare function textPast(self: std.RefMut<Scratch>, mark: std.StrRef): std.StrRefMut | undefined;
export { new$ as new };

// Seat.ts
import * as std from "@rust2/std";
import type { Mark } from "./Mark.ts";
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

// Sensor.ts
export interface Sensor {
    read(): number;
    interface$(): number;
    close$(): void;
    close?(): void;
}

// Shadowed.ts
export type Shadowed = {
    other: Int32Array;
    a: number;
    b: number;
};
export declare function debug(self: Shadowed): string;
export declare function eq(a: Shadowed, b: Shadowed): boolean;

// Shape.ts
import * as std from "@rust2/std";
export type Shape = "Circle" | "Square";
export declare function debug(self: Shape): string;
export declare function valueOf(name: std.Str | std.StrRef): Shape | undefined;
export declare function ALL(): Shape[];
export declare function BOTH(): Shape[];

// Sheet.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Sheet = rt.Handle<"Sheet">;
export declare function debug(self: std.Ref<Sheet>): string;
export declare function clone(self: std.Ref<Sheet>): Sheet;
export declare function default$(): Sheet;
export declare function titleGet(self: std.Ref<Sheet>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function titleSet(self: std.RefMut<Sheet>, value: std.Str): void;
export declare function new$(): Sheet;
export declare function lines(self: std.Ref<Sheet>): number;
export declare function write(self: std.RefMut<Sheet>, line: std.Str | std.StrRef): void;
export declare function describe(self: std.Ref<Sheet>): std.Str;
export { default$ as default, new$ as new };

// Shelf.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Book } from "./Book.ts";
import type { Leaf } from "./Leaf.ts";
export type Shelf = rt.Handle<"Shelf">;
export declare function genreGet(self: std.Ref<Shelf>): std.StrRef;
export declare function new$(label: std.Str | std.StrRef): Shelf;
export declare function add(self: std.RefMut<Shelf>, book: Book): void;
export declare function book(self: std.Ref<Shelf>, at: number): std.Ref<Book>;
export declare function bookMut(self: std.RefMut<Shelf>, at: number): std.RefMut<Book>;
export declare function label(self: std.Ref<Shelf>): std.StrRef;
export declare function find(self: std.Ref<Shelf>, title: std.Str | std.StrRef): std.Ref<Book> | undefined;
export declare function firstTitle(self: std.Ref<Shelf>): std.StrRef | undefined;
export declare function tuck(self: std.Ref<Shelf>, first: Leaf, second: Leaf): std.StrRef;
export declare function titled(self: std.Ref<Shelf>, title: std.StrRef): std.Ref<Book>;
export { new$ as new };

// Site.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Url } from "./Url.ts";
export type Site = rt.Handle<"Site">;
export declare function homeGet(self: std.Ref<Site>): std.Ref<Url>;
export declare function homeSet(self: std.RefMut<Site>, value: Url): void;
export declare function new$(home: Url): Site;
export { new$ as new };

// Size.ts
export type Size = {
    width: number;
    height: number;
};
export declare function debug(self: Size): string;
export declare function eq(a: Size, b: Size): boolean;

// Slip.ts
import * as rt from "./rt.ts";
import type { Receipt } from "./Receipt.ts";
export type Slip = rt.Handle<"Slip">;
export declare function clone(self: Slip): Slip;
export declare function receiptGet(self: Slip): Receipt;
export declare function receiptSet(self: Slip, value: Receipt): void;
export declare function globalGet(self: Slip): Receipt;
export declare function globalSet(self: Slip, value: Receipt): void;
export declare function count(self: Slip): number;

// SlotU32.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type SlotU32 = rt.Handle<"SlotU32">;
export declare function valueGet(self: std.Ref<SlotU32>): number;
export declare function valueSet(self: std.RefMut<SlotU32>, value: number): void;
export declare function new$(value: number): SlotU32;
export { new$ as new };

// SlotU8.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type SlotU8 = rt.Handle<"SlotU8">;
export declare function valueGet(self: std.Ref<SlotU8>): number;
export declare function valueSet(self: std.RefMut<SlotU8>, value: number): void;
export declare function new$(value: number): SlotU8;
export declare function value(self: std.Ref<SlotU8>): number;
export { new$ as new };

// Span.ts
import * as std from "@rust2/std";
import type { Shape } from "./Shape.ts";
export type Span = {
    bounds: [number, number];
    named: [std.Str, Shape] | undefined;
};
export declare function debug(self: Span): string;
export declare function eq(a: Span, b: Span): boolean;
export declare function asRef(value: Span): std.OwnedRef<std.Tagged<std.DeepReadonly<Span>, "api_Span">>;
export declare function asMut(value: Span): std.OwnedRefMut<std.Tagged<Span, "api_Span">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Span>, "api_Span">>): Span;

// Spot.ts
import * as std from "@rust2/std";
import type { Json } from "./Json.ts";
export type Spot = {
    x: number;
    y: number;
};
export declare function debug(self: Spot): string;
export declare function eq(a: Spot, b: Spot): boolean;
export declare function deserialize(deserializer: Json): std.Result<Spot, std.Str>;

// Stack.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Counter } from "./Counter.ts";
import type { Point } from "./Point.ts";
import type { PolarPoint } from "./PolarPoint.ts";
import type { Size } from "./Size.ts";
import type { WrapU32 } from "./WrapU32.ts";
export type Stack = rt.Handle<"Stack">;
export declare function debug(self: std.Ref<Stack>): string;
export declare function default$(): Stack;
export declare function new$(): Stack;
export declare function push(self: std.RefMut<Stack>, item: Counter): void;
export declare function pop(self: std.RefMut<Stack>): Counter | undefined;
export declare function depth(self: std.Ref<Stack>): number;
export declare function depthPastPoint(self: std.Ref<Stack>, from: Point): std.u64;
export declare function depthPastCounter(self: std.Ref<Stack>, from: std.Ref<Counter>): std.u64;
export declare function depthPastSize(self: std.Ref<Stack>, from: Size): std.u64;
export declare function depthPastWrapU32(self: std.Ref<Stack>, from: WrapU32): std.u64;
export declare function depthPastPolarPoint(self: std.Ref<Stack>, from: PolarPoint): std.u64;
export { default$ as default, new$ as new };

// Stage.ts
export type Stage = {
    tag: "Init";
    _0: number;
} | {
    tag: "Done";
};
export declare function debug(self: Stage): string;
export declare function eq(a: Stage, b: Stage): boolean;

// Stamp.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Stamp = rt.Opaque<"Stamp">;
export declare function debug(self: Stamp): string;
export declare function eq(a: Stamp, b: Stamp): boolean;
export declare function partialCmp(a: Stamp, b: Stamp): number | undefined;
export declare function cmp(a: Stamp, b: Stamp): number;
export declare function default$(): Stamp;
export declare function fromMillis(millis: std.u64): Stamp;
export declare function secs(self: Stamp): std.u64;
export declare function whole(self: Stamp): Stamp;
export declare function later(self: Stamp, other: Stamp): boolean;
export { default$ as default };

// Stamped.ts
import * as std from "@rust2/std";
import type { Stamp } from "./Stamp.ts";
export type Stamped = {
    at: Stamp;
    count: number;
};
export declare function total(self: std.Ref<std.Tagged<std.DeepReadonly<Stamped>, "api_Stamped">>): std.u64;
export declare function asRef(value: Stamped): std.OwnedRef<std.Tagged<std.DeepReadonly<Stamped>, "api_Stamped">>;
export declare function asMut(value: Stamped): std.OwnedRefMut<std.Tagged<Stamped, "api_Stamped">>;

// StartSeekable.ts
import * as std from "@rust2/std";
export type StartSeekable = {
    at: std.u64;
};
export declare function debug(self: StartSeekable): string;
export declare function eq(a: StartSeekable, b: StartSeekable): boolean;

// Status.ts
export type Status = "Moved" | "Kept";
export declare function debug(self: Status): string;

// StdNumParseIntError.ts
import * as rt from "./rt.ts";
export type StdNumParseIntError = rt.Handle<"StdNumParseIntError">;

// Stretch.ts
export interface Stretch {
    stretch(): number;
    close?(): void;
}

// Tab.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Ledger } from "./Ledger.ts";
export type Tab = rt.Handle<"Tab">;
export declare function ledgerGet(self: Tab): Ledger;
export declare function labelGet(self: Tab): std.Str;

// Tag.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Tag = rt.Handle<"Tag">;
export declare function default$(): Tag;
export declare function new$(): Tag;
export declare function tagged(self: std.RefMut<Tag>, n: std.RefMut<std.Tagged<number, "u32">>, f: () => std.Char): std.StrRef;
export { default$ as default, new$ as new };

// TagAlias.ts
export type TagAlias = "First" | "Second";

// TagChoice.ts
import * as std from "@rust2/std";
export type TagChoice = {
    tag: "Left";
    _0: number;
} | {
    tag: "Right";
    _0: number;
};
export declare function eq(a: TagChoice, b: TagChoice): boolean;
export declare function hash(self: TagChoice): std.u64;

// Tagged.ts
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

// TaggedOuter.ts
import * as std from "@rust2/std";
import type { Tagged } from "./Tagged.ts";
export type TaggedOuter = {
    tag: Tagged;
    count: number;
};
export declare function eq(a: TaggedOuter, b: TaggedOuter): boolean;
export declare function hash(self: TaggedOuter): std.u64;

// Tallies.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Meters } from "./Meters.ts";
import type { Tally } from "./Tally.ts";
export type Tallies = rt.Handle<"Tallies">;
export declare function default$(): Tallies;
export declare function new$(): Tallies;
export declare function first(self: std.Ref<Tallies>): std.Ref<Tally>;
export declare function meters(self: std.Ref<Tallies>): std.Ref<Meters>;
export { default$ as default, new$ as new };

// Tally.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Tally = rt.Handle<"Tally">;
export declare function debug(self: std.Ref<Tally>): string;
export declare function eq(a: std.Ref<Tally>, b: std.Ref<Tally>): boolean;
export declare function default$(): Tally;
export declare function new$(): Tally;
export declare function bump(self: std.Ref<Tally>): number;
export declare function bumpLater(self: Tally): std.Call<number>;
export { default$ as default, new$ as new };

// Ticket.ts
import * as rt from "./rt.ts";
export type Ticket = rt.Opaque<"Ticket">;
export declare function debug(self: Ticket): string;
export declare function eq(a: Ticket, b: Ticket): boolean;
export declare function new$(number: number): Ticket;
export declare function number(self: Ticket): number;
export declare function wait(self: Ticket): void;
export declare function clones(): number;
export { new$ as new };

// Tier.ts
export type Tier = "Low" | "High" | "CompareTo" | "PartialCompareTo";
export declare function debug(self: Tier): string;
export declare function partialCmp(a: Tier, b: Tier): number | undefined;
export declare function cmp(a: Tier, b: Tier): number;

// TlsCert.ts
import * as rt from "./rt.ts";
export type TlsCert = rt.Handle<"TlsCert">;

// TlsCodec.ts
import * as rt from "./rt.ts";
export type TlsCodec = rt.Handle<"TlsCodec">;

// TlsConfig.ts
import * as rt from "./rt.ts";
export type TlsConfig = rt.Handle<"TlsConfig">;
export declare function clone(self: TlsConfig): TlsConfig;

// TlsPolicyLifetime.ts
export type TlsPolicyLifetime = {
    seconds: number;
};
export declare function debug(self: TlsPolicyLifetime): string;
export declare function eq(a: TlsPolicyLifetime, b: TlsPolicyLifetime): boolean;

// TlsResolver.ts
import * as rt from "./rt.ts";
export type TlsResolver = rt.Handle<"TlsResolver">;
export declare function clone(self: TlsResolver): TlsResolver;

// TlsSession.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TlsPolicyLifetime } from "./TlsPolicyLifetime.ts";
export type TlsSession = rt.Handle<"TlsSession">;
export declare function alpn(self: std.Ref<TlsSession>): std.Str;
export declare function lifetime(self: std.Ref<TlsSession>): TlsPolicyLifetime;

// Token.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Token = rt.Handle<"Token">;
export declare function clone(self: std.Ref<Token>): Token;
export declare function idGet(self: std.Ref<Token>): number;
export declare function idSet(self: std.RefMut<Token>, value: number): void;
export declare function new$(id: number): Token;
export declare function twice(self: std.Ref<Token>): Token[];
export { new$ as new };

// Trail.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Label } from "./Label.ts";
import type { Point } from "./Point.ts";
export type Trail = rt.Handle<"Trail">;
export declare function new$(points: readonly std.DeepReadonly<Point>[] | std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>, names: readonly std.Str[] | std.Slice<std.Tagged<std.Str, "String">>): Trail;
export declare function points(self: std.Ref<Trail>): std.Slice<std.Tagged<std.DeepReadonly<Point>, "api_Point">>;
export declare function labels(self: std.Ref<Trail>): std.Slice<std.Tagged<std.DeepReadonly<Label>, "api_Label">>;
export declare function iter(self: std.Ref<Trail>): Point[];
export declare function names(self: std.Ref<Trail>): std.Str[];
export declare function beyond(self: std.Ref<Trail>, x: number): Point[];
export declare function bytes(self: std.Ref<Trail>): std.Bytes;
export declare function drain(self: std.RefMut<Trail>): Label[];
export { new$ as new };

// Turner.ts
import * as std from "@rust2/std";
export interface Turner {
    by(): std.u64;
    once(): std.u64;
    close?(): void;
}

// Undo.ts
export interface Undo {
    delete$(n: number): number;
    free(): number;
    type(): number;
    close?(): void;
}

// UniqueKey.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type UniqueKey = rt.Handle<"UniqueKey">;
export declare function eq(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): boolean;
export declare function hash(self: std.Ref<UniqueKey>): std.u64;
export declare function partialCmp(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): number | undefined;
export declare function cmp(a: std.Ref<UniqueKey>, b: std.Ref<UniqueKey>): number;
export declare function new$(name: std.Str): UniqueKey;
export declare function name(self: std.Ref<UniqueKey>): std.Str;
export { new$ as new };

// Url.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Url = rt.Handle<"Url">;
export declare function toString(self: std.Ref<Url>): string;
export declare function debug(self: std.Ref<Url>): string;
export declare function clone(self: std.Ref<Url>): Url;
export declare function eq(a: std.Ref<Url>, b: std.Ref<Url>): boolean;
export declare function hash(self: std.Ref<Url>): std.u64;
export declare function partialCmp(a: std.Ref<Url>, b: std.Ref<Url>): number | undefined;
export declare function cmp(a: std.Ref<Url>, b: std.Ref<Url>): number;
export declare function parse(input: std.Str | std.StrRef): std.Result<Url, std.Str>;

// VecClashTone.ts
export type VecClashTone = "Error";
export declare function debug(self: VecClashTone): string;

// Verbosity.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Level } from "./Level.ts";
export type Verbosity = rt.Handle<"Verbosity">;
export declare function levelGet(self: std.Ref<Verbosity>): Level;
export declare function levelSet(self: std.RefMut<Verbosity>, value: Level): void;
export declare function new$(level: Level): Verbosity;
export declare function filter(self: std.Ref<Verbosity>): Level | undefined;
export { new$ as new };

// Version.ts
export type Version = {
    major: number;
    minor: number;
};
export declare function debug(self: Version): string;
export declare function eq(a: Version, b: Version): boolean;
export declare function partialCmp(a: Version, b: Version): number | undefined;
export declare function cmp(a: Version, b: Version): number;

// Waiter.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Waiter = rt.Handle<"Waiter">;
export declare function new$(waker: () => void): Waiter;
export declare function waker(self: std.Ref<Waiter>): std.Waker;
export declare function context(self: std.Ref<Waiter>): std.Waker;
export declare function pollFuture(future: Promise<unknown>): std.Call<void>;
export { new$ as new };

// Walk.ts
import * as std from "@rust2/std";
export type Walk = {
    taken: number;
    last: std.Str;
};
export declare function debug(self: Walk): string;
export declare function eq(a: Walk, b: Walk): boolean;
export declare function default$(): Walk;
export declare function step(self: std.RefMut<std.Tagged<Walk, "api_Walk">>, n: number, last: std.Str | std.StrRef): number;
export declare function feed(self: std.RefMut<std.Tagged<Walk, "api_Walk">>, text: std.StrRef): std.StrRef;
export declare function asRef(value: Walk): std.OwnedRef<std.Tagged<std.DeepReadonly<Walk>, "api_Walk">>;
export declare function asMut(value: Walk): std.OwnedRefMut<std.Tagged<Walk, "api_Walk">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Walk>, "api_Walk">>): Walk;
export { default$ as default };

// Weighted.ts
import * as std from "@rust2/std";
import type { Score } from "./Score.ts";
export type Weighted = {
    score: Score;
    weight: number;
};
export declare function total(self: std.Ref<std.Tagged<std.DeepReadonly<Weighted>, "api_Weighted">>): std.u64;
export declare function asRef(value: Weighted): std.OwnedRef<std.Tagged<std.DeepReadonly<Weighted>, "api_Weighted">>;
export declare function asMut(value: Weighted): std.OwnedRefMut<std.Tagged<Weighted, "api_Weighted">>;

// Wide.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Wide = rt.Opaque<"Wide">;
export declare function debug(self: Wide): string;
export declare function eq(a: Wide, b: Wide): boolean;
export declare function new$(seed: std.u64): Wide;
export declare function sum(self: Wide): std.u64;
export { new$ as new };

// Window.ts
import * as std from "@rust2/std";
export type Window = {
    range: {
        start: std.u64;
        end: std.u64;
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
};
export declare function debug(self: Window): string;
export declare function eq(a: Window, b: Window): boolean;
export declare function contains(self: std.Ref<std.Tagged<std.DeepReadonly<Window>, "api_Window">>, n: std.u64): boolean;
export declare function asRef(value: Window): std.OwnedRef<std.Tagged<std.DeepReadonly<Window>, "api_Window">>;
export declare function asMut(value: Window): std.OwnedRefMut<std.Tagged<Window, "api_Window">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<Window>, "api_Window">>): Window;

// Word.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Word = rt.Opaque<"Word">;
export declare function fixed(): Word;
export declare function asRef(value: Word): std.OwnedRef<std.Tagged<Word, "api_Word">>;
export declare function asMut(value: Word): std.OwnedRefMut<std.Tagged<Word, "api_Word">>;
export declare function cloneRef(self: std.Ref<std.Tagged<Word, "api_Word">>): Word;

// Worker.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Worker = rt.Handle<"Worker">;
export declare function new$(id: number): Worker;
export declare function id(self: std.Ref<Worker>): number;
export { new$ as new };

// WrapU32.ts
export type WrapU32 = {
    value: number;
};
export declare function debug(self: WrapU32): string;
export declare function eq(a: WrapU32, b: WrapU32): boolean;

// Wrapped.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Plain } from "./Plain.ts";
import type { PlainFields } from "./PlainFields.ts";
import type { PlainState } from "./PlainState.ts";
export type Wrapped = rt.Handle<"Wrapped">;
export declare function new$(n: std.u64): Wrapped;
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
export { new$ as new };

// glue.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { A } from "./A.ts";
import type { Atlas } from "./Atlas.ts";
import type { B } from "./B.ts";
import type { Badge } from "./Badge.ts";
import type { Badged } from "./Badged.ts";
import type { Badging } from "./Badging.ts";
import type { Booth } from "./Booth.ts";
import type { BoxedU16 } from "./BoxedU16.ts";
import type { BoxedU8 } from "./BoxedU8.ts";
import type { Builtin } from "./Builtin.ts";
import type { ByteFields } from "./ByteFields.ts";
import type { ByteItem } from "./ByteItem.ts";
import type { Cancelled } from "./Cancelled.ts";
import type { Cell } from "./Cell.ts";
import type { Choice } from "./Choice.ts";
import type { Clash } from "./Clash.ts";
import type { ClashAny } from "./ClashAny.ts";
import type { ClashBreak } from "./ClashBreak.ts";
import type { ClashCandidate } from "./ClashCandidate.ts";
import type { ClashChange } from "./ClashChange.ts";
import type { ClashDescribed } from "./ClashDescribed.ts";
import type { ClashErrno } from "./ClashErrno.ts";
import type { ClashEscaped } from "./ClashEscaped.ts";
import type { ClashLevel } from "./ClashLevel.ts";
import type { ClashMalformed } from "./ClashMalformed.ts";
import type { ClashNotch } from "./ClashNotch.ts";
import type { ClashOp } from "./ClashOp.ts";
import type { ClashShift } from "./ClashShift.ts";
import type { ClashSpan } from "./ClashSpan.ts";
import type { ClashTag } from "./ClashTag.ts";
import type { ClashTank } from "./ClashTank.ts";
import type { ClashTone } from "./ClashTone.ts";
import type { ClashTone_ } from "./ClashTone_.ts";
import type { ClashUnderscored } from "./ClashUnderscored.ts";
import type { Clocked } from "./Clocked.ts";
import type { Counter } from "./Counter.ts";
import type { Cursor } from "./Cursor.ts";
import type { Deprecated } from "./Deprecated.ts";
import type { Dial } from "./Dial.ts";
import type { DoubleArray } from "./DoubleArray.ts";
import type { Error_ } from "./Error_.ts";
import type { Event } from "./Event.ts";
import type { Extent } from "./Extent.ts";
import type { Family } from "./Family.ts";
import type { Fudged } from "./Fudged.ts";
import type { Gauge } from "./Gauge.ts";
import type { Grid } from "./Grid.ts";
import type { Handle } from "./Handle.ts";
import type { Hits } from "./Hits.ts";
import type { IdKey } from "./IdKey.ts";
import type { InnerU8 } from "./InnerU8.ts";
import type { IoError } from "./IoError.ts";
import type { IoErrorKind } from "./IoErrorKind.ts";
import type { Json } from "./Json.ts";
import type { JvmField } from "./JvmField.ts";
import type { JvmStatic } from "./JvmStatic.ts";
import type { Key } from "./Key.ts";
import type { KeyBag } from "./KeyBag.ts";
import type { KeyFields } from "./KeyFields.ts";
import type { KeyRef } from "./KeyRef.ts";
import type { Knob } from "./Knob.ts";
import type { Label } from "./Label.ts";
import type { Labelled } from "./Labelled.ts";
import type { Lamp } from "./Lamp.ts";
import type { LeftRightU8 } from "./LeftRightU8.ts";
import type { LeftU8 } from "./LeftU8.ts";
import type { Level } from "./Level.ts";
import type { LimitsBytes } from "./LimitsBytes.ts";
import type { LimitsDuration } from "./LimitsDuration.ts";
import type { Local } from "./Local.ts";
import type { LogCount } from "./LogCount.ts";
import type { LongArray } from "./LongArray.ts";
import type { Loose } from "./Loose.ts";
import type { MacrosStreams } from "./MacrosStreams.ts";
import type { Mark } from "./Mark.ts";
import type { Marks } from "./Marks.ts";
import type { MaybeBadged } from "./MaybeBadged.ts";
import type { Measure } from "./Measure.ts";
import type { Moment } from "./Moment.ts";
import type { NeedleF32 } from "./NeedleF32.ts";
import type { NonZeros } from "./NonZeros.ts";
import type { Note } from "./Note.ts";
import type { Numbers } from "./Numbers.ts";
import type { OptIn } from "./OptIn.ts";
import type { Packaged } from "./Packaged.ts";
import type { Packet } from "./Packet.ts";
import type { PacketBatch } from "./PacketBatch.ts";
import type { Page } from "./Page.ts";
import type { PairNonZeroU16 } from "./PairNonZeroU16.ts";
import type { PairSizeU8 } from "./PairSizeU8.ts";
import type { PairU32 } from "./PairU32.ts";
import type { PairU8Size } from "./PairU8Size.ts";
import type { Parcel } from "./Parcel.ts";
import type { PathEntry } from "./PathEntry.ts";
import type { Peer } from "./Peer.ts";
import type { Placement } from "./Placement.ts";
import type { PlainFields } from "./PlainFields.ts";
import type { Platform } from "./Platform.ts";
import type { Point } from "./Point.ts";
import type { PolarPoint } from "./PolarPoint.ts";
import type { PolarTurn } from "./PolarTurn.ts";
import type { Polar_Turn } from "./Polar_Turn.ts";
import type { Qualifiers } from "./Qualifiers.ts";
import type { Rank } from "./Rank.ts";
import type { Rated } from "./Rated.ts";
import type { Reading } from "./Reading.ts";
import type { Refusal } from "./Refusal.ts";
import type { Regs } from "./Regs.ts";
import type { RightLeftU8 } from "./RightLeftU8.ts";
import type { RightU8 } from "./RightU8.ts";
import type { Score } from "./Score.ts";
import type { Seat } from "./Seat.ts";
import type { Shadowed } from "./Shadowed.ts";
import type { Shape } from "./Shape.ts";
import type { Size } from "./Size.ts";
import type { Span } from "./Span.ts";
import type { Spot } from "./Spot.ts";
import type { Stage } from "./Stage.ts";
import type { Stamp } from "./Stamp.ts";
import type { Stamped } from "./Stamped.ts";
import type { StartSeekable } from "./StartSeekable.ts";
import type { Status } from "./Status.ts";
import type { TagAlias } from "./TagAlias.ts";
import type { TagChoice } from "./TagChoice.ts";
import type { Tagged } from "./Tagged.ts";
import type { TaggedOuter } from "./TaggedOuter.ts";
import type { Tally } from "./Tally.ts";
import type { Ticket } from "./Ticket.ts";
import type { Tier } from "./Tier.ts";
import type { TlsCert } from "./TlsCert.ts";
import type { TlsCodec } from "./TlsCodec.ts";
import type { TlsPolicyLifetime } from "./TlsPolicyLifetime.ts";
import type { Token } from "./Token.ts";
import type { UniqueKey } from "./UniqueKey.ts";
import type { VecClashTone } from "./VecClashTone.ts";
import type { Version } from "./Version.ts";
import type { Waiter } from "./Waiter.ts";
import type { Walk } from "./Walk.ts";
import type { Weighted } from "./Weighted.ts";
import type { Wide } from "./Wide.ts";
import type { Window } from "./Window.ts";
import type { Word } from "./Word.ts";
import type { WrapU32 } from "./WrapU32.ts";
export declare function e_Family(v: Family): number;
export declare function e_Level(v: Level): number;
export declare function e_Shape(v: Shape): number;
export declare function e_Status_2(v: Status): number;
export declare function e_TagAlias(v: TagAlias): number;
export declare function e_Tier(v: Tier): number;
export declare function e_VecClashTone(v: VecClashTone): number;
export declare function e_clash_Level(v: ClashLevel): number;
export declare function e_clash_Op(v: ClashOp): number;
export declare function f0(): number;
export declare function f1(): number;
export declare function f10(): number;
export declare function f11(): number;
export declare function f12(): number;
export declare function f13(): number;
export declare function f14(): number;
export declare function f15(): number;
export declare function f16(): number;
export declare function f17(): number;
export declare function f18(): number;
export declare function f19(): number;
export declare function f2(): number;
export declare function f20(): number;
export declare function f21(): number;
export declare function f22(): number;
export declare function f23(): number;
export declare function f24(): number;
export declare function f25(): number;
export declare function f26(): number;
export declare function f3(): number;
export declare function f4(): number;
export declare function f5(): number;
export declare function f6(): number;
export declare function f7(): number;
export declare function f8(): number;
export declare function f9(): number;
export declare function f_Level(c: number): Level;
export declare function f_Shape(c: number): Shape;
export declare function f_TagAlias(c: number): TagAlias;
export declare function f_clash_Level(c: number): ClashLevel;
export declare const k_Area: rt.Kind;
export declare const k_Badge: rt.Kind;
export declare const k_Batch: rt.Kind;
export declare const k_Batch_2: rt.Kind;
export declare const k_Berth: rt.Kind;
export declare const k_Board: rt.Kind;
export declare const k_Book: rt.Kind;
export declare const k_Buffer: rt.Kind;
export declare const k_Channel: rt.Kind;
export declare const k_Codecs: rt.Kind;
export declare const k_CopyKey: rt.Kind;
export declare const k_Countdown: rt.Kind;
export declare const k_Counter: rt.Kind;
export declare const k_Cursor: rt.Kind;
export declare const k_Der: rt.Kind;
export declare const k_Digest: rt.Kind;
export declare const k_Draft: rt.Kind;
export declare const k_Epilogue: rt.Kind;
export declare const k_Fault: rt.Kind;
export declare const k_Feed: rt.Kind;
export declare const k_Filed_Receipt: rt.Kind;
export declare const k_Folio: rt.Kind;
export declare const k_Fudged: rt.Kind;
export declare const k_Gap: rt.Kind;
export declare const k_Gauge: rt.Kind;
export declare const k_Handle: rt.Kind;
export declare const k_Hasp: rt.Kind;
export declare const k_Holder: rt.Kind;
export declare const k_Instant: rt.Kind;
export declare const k_IoError: rt.Kind;
export declare const k_Journal: rt.Kind;
export declare const k_Json: rt.Kind;
export declare const k_Key: rt.Kind;
export declare const k_KeyBag: rt.Kind;
export declare const k_KeyIndex: rt.Kind;
export declare const k_Labeled: rt.Kind;
export declare const k_Latch: rt.Kind;
export declare const k_Layered: rt.Kind;
export declare const k_Leaf: rt.Kind;
export declare const k_Ledger: rt.Kind;
export declare const k_Lexicon: rt.Kind;
export declare const k_Local: rt.Kind;
export declare const k_LocalWaiter: rt.Kind;
export declare const k_Logger: rt.Kind;
export declare const k_Mark: rt.Kind;
export declare const k_Marker: rt.Kind;
export declare const k_Message: rt.Kind;
export declare const k_Meter: rt.Kind;
export declare const k_Meters: rt.Kind;
export declare const k_Moor: rt.Kind;
export declare const k_Name: rt.Kind;
export declare const k_Node: rt.Kind;
export declare const k_Outer_Inner_u8: rt.Kind;
export declare const k_Pad_u16: rt.Kind;
export declare const k_Pad_u8: rt.Kind;
export declare const k_Pass: rt.Kind;
export declare const k_Pinboard: rt.Kind;
export declare const k_Plain: rt.Kind;
export declare const k_PlainState: rt.Kind;
export declare const k_Quantity: rt.Kind;
export declare const k_Receipt: rt.Kind;
export declare const k_Refusal: rt.Kind;
export declare const k_Registry: rt.Kind;
export declare const k_Relabeled: rt.Kind;
export declare const k_Resolving: rt.Kind;
export declare const k_Retired: rt.Kind;
export declare const k_Retry: rt.Kind;
export declare const k_Satchel: rt.Kind;
export declare const k_Scratch: rt.Kind;
export declare const k_Sheet: rt.Kind;
export declare const k_Shelf: rt.Kind;
export declare const k_Site: rt.Kind;
export declare const k_Slip: rt.Kind;
export declare const k_Slot_u32: rt.Kind;
export declare const k_Slot_u8: rt.Kind;
export declare const k_Stack: rt.Kind;
export declare const k_Tab: rt.Kind;
export declare const k_Tag: rt.Kind;
export declare const k_Tallies: rt.Kind;
export declare const k_Tally: rt.Kind;
export declare const k_Token: rt.Kind;
export declare const k_Trail: rt.Kind;
export declare const k_UniqueKey: rt.Kind;
export declare const k_Url: rt.Kind;
export declare const k_Verbosity: rt.Kind;
export declare const k_Waiter: rt.Kind;
export declare const k_Worker: rt.Kind;
export declare const k_Wrapped: rt.Kind;
export declare const k_c: rt.Kind;
export declare const k_clash_Empty_string: rt.Kind;
export declare const k_clash_Notch_: rt.Kind;
export declare const k_clash_Reader: rt.Kind;
export declare const k_clash_Seed: rt.Kind;
export declare const k_clash_Store: rt.Kind;
export declare const k_std_num_ParseIntError: rt.Kind;
export declare const k_tls_Cert: rt.Kind;
export declare const k_tls_Codec: rt.Kind;
export declare const k_tls_Config: rt.Kind;
export declare const k_tls_Resolver: rt.Kind;
export declare const k_tls_Session: rt.Kind;
export declare function p_Channel_itemized_ref(f: number, w$: number): [boolean, number];
export declare function p_Channel_poll_measure_ref(f: number, w$: number): [boolean, std.Result<number, Error_>];
export declare function p_Channel_poll_take_ref(f: number, w$: number): [boolean, std.Bytes];
export declare function p_Channel_recv_nonempty_ref(f: number, w$: number): [boolean, std.Result<std.Bytes, Error_>];
export declare function p_Channel_recv_ref(f: number, w$: number): [boolean, std.Bytes];
export declare function p_Channel_recv_sized_ref(f: number, w$: number): [boolean, [std.Bytes, number]];
export declare function p_Channel_send_later_ref(f: number, w$: number): [boolean, void];
export declare function p_Channel_tagged_ref(f: number, w$: number): [boolean, std.Str];
export declare function p_Clash_after(f: number, w$: number): [boolean, Clash];
export declare function p_Clash_tagged_ref(f: number, w$: number): [boolean, std.Str];
export declare function p_Countdown_next_ref(f: number, w$: number): [boolean, number | undefined];
export declare function p_Counter_plus_later_ref(f: number, w$: number): [boolean, std.u64];
export declare function p_Feed_next_ref(f: number, w$: number): [boolean, std.Result<std.Bytes | undefined, Error_>];
export declare function p_Gauge_later_ref(f: number, w$: number): [boolean, std.u64];
export declare function p_Gauge_reaches_ref(f: number, w$: number): [boolean, boolean];
export declare function p_Handle_later(f: number, w$: number): [boolean, Handle];
export declare function p_LocalWaiter_poll_ready(f: number, w$: number): [boolean, number];
export declare function p_Local_later(f: number, w$: number): [boolean, number];
export declare function p_Local_poll_count(f: number, w$: number): [boolean, number];
export declare function p_Meter_sum_later_ref(f: number, w$: number): [boolean, std.u64];
export declare function p_Retired_next_ref(f: number, w$: number): [boolean, number | undefined];
export declare function p_Tally_bump_later(f: number, w$: number): [boolean, number];
export declare function p_Waiter_poll_future(f: number, w$: number): [boolean, void];
export declare function p_adopted(f: number, w$: number): [boolean, std.Str];
export declare function p_after(f: number, w$: number): [boolean, number];
export declare function p_after_counter_ref(f: number, w$: number): [boolean, std.u64];
export declare function p_awaited(f: number, w$: number): [boolean, unknown];
export declare function p_awaited_send(f: number, w$: number): [boolean, unknown];
export declare function p_both(f: number, w$: number): [boolean, unknown];
export declare function p_byte_len_ref(f: number, w$: number): [boolean, number];
export declare function p_chunked(f: number, w$: number): [boolean, std.Str];
export declare function p_clash_Tank_awaited(f: number, w$: number): [boolean, unknown];
export declare function p_consume(f: number, w$: number): [boolean, number];
export declare function p_corner_later(f: number, w$: number): [boolean, [number, number]];
export declare function p_counted(f: number, w$: number): [boolean, std.Result<number, Error_>];
export declare function p_drive(f: number, w$: number): [boolean, std.Str];
export declare function p_either_later(f: number, w$: number): [boolean, number];
export declare function p_fill_2_ref(f: number, w$: number): [boolean, Uint32Array];
export declare function p_fill_4_ref(f: number, w$: number): [boolean, Uint32Array];
export declare function p_found_later(f: number, w$: number): [boolean, std.Result<number, IoError>];
export declare function p_framed(f: number, w$: number): [boolean, std.Str];
export declare function p_gauged(f: number, w$: number): [boolean, std.Str];
export declare function p_halved(f: number, w$: number): [boolean, number | undefined];
export declare function p_labeled_ref(f: number, w$: number): [boolean, unknown];
export declare function p_lettered_later(f: number, w$: number): [boolean, std.Char];
export declare function p_lettered_soon(f: number, w$: number): [boolean, std.Char];
export declare function p_lettered_with_local(f: number, w$: number): [boolean, std.Char];
export declare function p_level_later(f: number, w$: number): [boolean, std.u64];
export declare function p_local_after(f: number, w$: number): [boolean, Local];
export declare function p_local_later(f: number, w$: number): [boolean, number];
export declare function p_local_or_new_later(f: number, w$: number): [boolean, Local];
export declare function p_located(f: number, w$: number): [boolean, std.Str];
export declare function p_log_later(f: number, w$: number): [boolean, boolean];
export declare function p_parse_later_ref(f: number, w$: number): [boolean, std.Result<number, std.Str>];
export declare function p_placed(f: number, w$: number): [boolean, std.Str];
export declare function p_poll_tripled(f: number, w$: number): [boolean, number];
export declare function p_quoted(f: number, w$: number): [boolean, std.Str];
export declare function p_read_later_ref(f: number, w$: number): [boolean, number];
export declare function p_return_packet(f: number, w$: number): [boolean, number];
export declare function p_spanned(f: number, w$: number): [boolean, std.Str];
export declare function p_started(f: number, w$: number): [boolean, unknown];
export declare function p_unescaped_later_ref(f: number, w$: number): [boolean, std.Str];
export declare function p_unescaped_maybe(f: number, w$: number): [boolean, std.Str | undefined];
export declare function p_verified(f: number, w$: number): [boolean, std.Result<number, Error_>];
export declare function p_widened(f: number, w$: number): [boolean, std.u64];
export declare function p_with_local_later(f: number, w$: number): [boolean, number];
export declare function p_within(f: number, w$: number): [boolean, std.Result<unknown, Error_>];
export declare function p_within_at(f: number, w$: number): [boolean, std.Result<unknown, Error_>];
export declare function p_yielded(f: number, w$: number): [boolean, number];
export declare function r_Atlas(p: number, o: boolean): Atlas;
export declare function r_Badged(p: number, o: boolean): Badged;
export declare function r_Badging(p: number, o: boolean): Badging;
export declare function r_Boxed_u16(p: number, o: boolean): BoxedU16;
export declare function r_Boxed_u8(p: number, o: boolean): BoxedU8;
export declare function r_ByteFields(p: number, o: boolean): ByteFields;
export declare function r_ByteItem(p: number, o: boolean): ByteItem;
export declare function r_Cell(p: number, o: boolean): Cell;
export declare function r_Clash(p: number, o: boolean): Clash;
export declare function r_Clocked(p: number, o: boolean): Clocked;
export declare function r_Deprecated(p: number, o: boolean): Deprecated;
export declare function r_Dial(p: number, o: boolean): Dial;
export declare function r_Error(p: number, o: boolean): Error_;
export declare function r_Event(p: number, o: boolean): Event;
export declare function r_Extent(p: number, o: boolean): Extent;
export declare function r_Grid(p: number, o: boolean): Grid;
export declare function r_Hits(p: number, o: boolean): Hits;
export declare function r_IdKey(p: number, o: boolean): IdKey;
export declare function r_IoErrorKind(p: number, o: boolean): IoErrorKind;
export declare function r_KeyFields(p: number, o: boolean): KeyFields;
export declare function r_KeyRef(p: number, o: boolean): KeyRef;
export declare function r_Knob(p: number, o: boolean): Knob;
export declare function r_Label(p: number, o: boolean): Label;
export declare function r_Labelled(p: number, o: boolean): Labelled;
export declare function r_Lamp(p: number, o: boolean): Lamp;
export declare function r_Limits_bytes(p: number, o: boolean): LimitsBytes;
export declare function r_LongArray(p: number, o: boolean): LongArray;
export declare function r_Loose(p: number, o: boolean): Loose;
export declare function r_Marks(p: number, o: boolean): Marks;
export declare function r_MaybeBadged(p: number, o: boolean): MaybeBadged;
export declare function r_Measure(p: number, o: boolean): Measure;
export declare function r_Moment(p: number, o: boolean): Moment;
export declare function r_NonZeros(p: number, o: boolean): NonZeros;
export declare function r_Note(p: number, o: boolean): Note;
export declare function r_Numbers(p: number, o: boolean): Numbers;
export declare function r_Packet(p: number, o: boolean): Packet;
export declare function r_Page(p: number, o: boolean): Page;
export declare function r_Pair_Size_u8(p: number, o: boolean): PairSizeU8;
export declare function r_Pair_non_zero_u16(p: number, o: boolean): PairNonZeroU16;
export declare function r_Pair_u32(p: number, o: boolean): PairU32;
export declare function r_Pair_u8_Size(p: number, o: boolean): PairU8Size;
export declare function r_PathEntry(p: number, o: boolean): PathEntry;
export declare function r_Peer(p: number, o: boolean): Peer;
export declare function r_Placement(p: number, o: boolean): Placement;
export declare function r_PlainFields(p: number, o: boolean): PlainFields;
export declare function r_Platform(p: number, o: boolean): Platform;
export declare function r_Point(p: number, o: boolean): Point;
export declare function r_Rated(p: number, o: boolean): Rated;
export declare function r_Reading(p: number, o: boolean): Reading;
export declare function r_Regs(p: number, o: boolean): Regs;
export declare function r_Score(p: number, o: boolean): Score;
export declare function r_Seat(p: number, o: boolean): Seat;
export declare function r_Size(p: number, o: boolean): Size;
export declare function r_Span(p: number, o: boolean): Span;
export declare function r_Spot(p: number, o: boolean): Spot;
export declare function r_Stage(p: number, o: boolean): Stage;
export declare function r_Stamp(p: number, o: boolean): Stamp;
export declare function r_TagChoice(p: number, o: boolean): TagChoice;
export declare function r_Tagged(p: number, o: boolean): Tagged;
export declare function r_TaggedOuter(p: number, o: boolean): TaggedOuter;
export declare function r_Ticket(p: number, o: boolean): Ticket;
export declare function r_Walk(p: number, o: boolean): Walk;
export declare function r_Wide(p: number, o: boolean): Wide;
export declare function r_Window(p: number, o: boolean): Window;
export declare function r_Word(p: number, o: boolean): Word;
export declare function r_bound_isize(p: number, o: boolean): {
    readonly tag: "Included";
    readonly _0: number;
} | {
    readonly tag: "Excluded";
    readonly _0: number;
} | {
    readonly tag: "Unbounded";
};
export declare function r_bound_u64(p: number, o: boolean): {
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
};
export declare function r_bounds_u64(p: number, o: boolean): {
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
};
export declare function r_clash_Any(p: number, o: boolean): ClashAny;
export declare function r_clash_Break(p: number, o: boolean): ClashBreak;
export declare function r_clash_Candidate(p: number, o: boolean): ClashCandidate;
export declare function r_clash_Change(p: number, o: boolean): ClashChange;
export declare function r_clash_Errno(p: number, o: boolean): ClashErrno;
export declare function r_clash_Malformed(p: number, o: boolean): ClashMalformed;
export declare function r_clash_Tone(p: number, o: boolean): ClashTone;
export declare function r_clash_Underscored(p: number, o: boolean): ClashUnderscored;
export declare function r_option_Badged(p: number, o: boolean): Badged | undefined;
export declare function r_option_Level(p: number, o: boolean): Level | undefined;
export declare function r_option_Moment(p: number, o: boolean): Moment | undefined;
export declare function r_option_Point(p: number, o: boolean): Point | undefined;
export declare function r_option_Reading(p: number, o: boolean): Reading | undefined;
export declare function r_option_Shape(p: number, o: boolean): Shape | undefined;
export declare function r_option_Stamp(p: number, o: boolean): Stamp | undefined;
export declare function r_option_Tagged(p: number, o: boolean): Tagged | undefined;
export declare function r_option_char(p: number, o: boolean): std.Char | undefined;
export declare function r_option_duration(p: number, o: boolean): std.Duration | undefined;
export declare function r_option_i32(p: number, o: boolean): number | undefined;
export declare function r_option_non_zero_u64(p: number, o: boolean): std.NonZero<std.u64> | undefined;
export declare function r_option_option_bytes(p: number, o: boolean): std.Option<std.Bytes> | undefined;
export declare function r_option_option_string(p: number, o: boolean): std.Option<std.Str> | undefined;
export declare function r_option_option_u32(p: number, o: boolean): std.Option<number> | undefined;
export declare function r_option_option_vec_Cell(p: number, o: boolean): std.Option<Cell[]> | undefined;
export declare function r_option_polar_Point(p: number, o: boolean): PolarPoint | undefined;
export declare function r_option_result_string_string(p: number, o: boolean): std.Result<std.Str, std.Str> | undefined;
export declare function r_option_tuple_Counter_vec_tuple_u32_string(p: number, o: boolean): [Counter, ([number, std.Str])[]] | undefined;
export declare function r_option_tuple_option_u32(p: number, o: boolean): [number | undefined] | undefined;
export declare function r_option_tuple_string(p: number, o: boolean): [std.Str] | undefined;
export declare function r_option_tuple_string_2(p: number, o: boolean): [std.Str] | undefined;
export declare function r_option_tuple_string_Shape(p: number, o: boolean): [std.Str, Shape] | undefined;
export declare function r_option_tuple_u8_i16_u32_u64(p: number, o: boolean): [number, number, number, std.u64] | undefined;
export declare function r_option_tuple_usize_usize(p: number, o: boolean): [number, number] | undefined;
export declare function r_option_u128(p: number, o: boolean): std.u128 | undefined;
export declare function r_option_u32(p: number, o: boolean): number | undefined;
export declare function r_option_u64(p: number, o: boolean): std.u64 | undefined;
export declare function r_polar_Point(p: number, o: boolean): PolarPoint;
export declare function r_range_u32(p: number, o: boolean): {
    start: number;
    end: number;
};
export declare function r_range_u64(p: number, o: boolean): {
    start: std.u64;
    end: std.u64;
};
export declare function r_range_usize(p: number, o: boolean): {
    start: number;
    end: number;
};
export declare function r_result_string_string(p: number, o: boolean): std.Result<std.Str, std.Str>;
export declare function r_result_u32_string(p: number, o: boolean): std.Result<number, std.Str>;
export declare function r_result_vec_Cell_string(p: number, o: boolean): std.Result<Cell[], std.Str>;
export declare function r_tls_policy_Lifetime(p: number, o: boolean): TlsPolicyLifetime;
export declare function r_tuple_Cell_f64(p: number, o: boolean): [Cell, std.f64];
export declare function r_tuple_Cell_u32(p: number, o: boolean): [Cell, number];
export declare function r_tuple_Counter_vec_tuple_u32_string(p: number, o: boolean): [Counter, ([number, std.Str])[]];
export declare function r_tuple_Key_u32(p: number, o: boolean): [Key, number];
export declare function r_tuple_Key_u32_2(p: number, o: boolean): [Key, number];
export declare function r_tuple_Key_vec_u32(p: number, o: boolean): [Key, Uint32Array];
export declare function r_tuple_Tagged_u32(p: number, o: boolean): [Tagged, number];
export declare function r_tuple_UniqueKey_u32(p: number, o: boolean): [UniqueKey, number];
export declare function r_tuple_bytes(p: number, o: boolean): [Uint8Array<ArrayBuffer>];
export declare function r_tuple_bytes_u32(p: number, o: boolean): [Uint8Array<ArrayBuffer>, number];
export declare function r_tuple_duration_non_zero_u32_u128_i128(p: number, o: boolean): [std.Duration, std.NonZero<number>, std.u128, std.i128];
export declare function r_tuple_option_Tagged_vec_Tagged(p: number, o: boolean): [Tagged | undefined, Tagged[]];
export declare function r_tuple_option_u32(p: number, o: boolean): [number | undefined];
export declare function r_tuple_path_u32(p: number, o: boolean): [std.PathBuf, number];
export declare function r_tuple_string(p: number, o: boolean): [std.Str];
export declare function r_tuple_string_2(p: number, o: boolean): [std.Str];
export declare function r_tuple_string_Counter(p: number, o: boolean): [std.Str, Counter];
export declare function r_tuple_string_Counter_2(p: number, o: boolean): [std.Str, Counter];
export declare function r_tuple_string_Json(p: number, o: boolean): [std.Str, Json];
export declare function r_tuple_string_Point(p: number, o: boolean): [std.Str, Point];
export declare function r_tuple_string_Shape(p: number, o: boolean): [std.Str, Shape];
export declare function r_tuple_string_Shape_Point(p: number, o: boolean): [std.Str, Shape, Point];
export declare function r_tuple_string_Ticket(p: number, o: boolean): [std.Str, Ticket];
export declare function r_tuple_string_string(p: number, o: boolean): [std.Str, std.Str];
export declare function r_tuple_string_u32(p: number, o: boolean): [std.Str, number];
export declare function r_tuple_u32_Counter(p: number, o: boolean): [number, Counter];
export declare function r_tuple_u32_string(p: number, o: boolean): [number, std.Str];
export declare function r_tuple_u32_u32(p: number, o: boolean): [number, number];
export declare function r_tuple_u32_vec_Cell(p: number, o: boolean): [number, Cell[]];
export declare function r_tuple_u32_vec_tuple_u32_u32(p: number, o: boolean): [number, ([number, number])[]];
export declare function r_tuple_u8_i16_u32_u64(p: number, o: boolean): [number, number, number, std.u64];
export declare function r_tuple_usize_usize(p: number, o: boolean): [number, number];
export declare function r_tuple_vec_string_vec_string(p: number, o: boolean): [std.Str[], std.Str[]];
export declare function r_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr(p: number, o: boolean): [Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr];
export declare function r_tuple_vec_u32_path(p: number, o: boolean): [Uint32Array, std.PathBuf];
export declare function r_vec_ByteFields(p: number, o: boolean): ByteFields[];
export declare function r_vec_Cell(p: number, o: boolean): Cell[];
export declare function r_vec_Cell_2(p: number, o: boolean): Cell[];
export declare function r_vec_Counter(p: number, o: boolean): Counter[];
export declare function r_vec_Fudged(p: number, o: boolean): Fudged[];
export declare function r_vec_IdKey(p: number, o: boolean): IdKey[];
export declare function r_vec_Key(p: number, o: boolean): Key[];
export declare function r_vec_KeyBag(p: number, o: boolean): KeyBag[];
export declare function r_vec_KeyFields(p: number, o: boolean): KeyFields[];
export declare function r_vec_KeyRef(p: number, o: boolean): KeyRef[];
export declare function r_vec_Key_2(p: number, o: boolean): Key[];
export declare function r_vec_Key_3(p: number, o: boolean): Key[];
export declare function r_vec_Label(p: number, o: boolean): Label[];
export declare function r_vec_Label_2(p: number, o: boolean): Label[];
export declare function r_vec_PathEntry(p: number, o: boolean): PathEntry[];
export declare function r_vec_Point(p: number, o: boolean): Point[];
export declare function r_vec_Point_2(p: number, o: boolean): Point[];
export declare function r_vec_Point_3(p: number, o: boolean): Point[];
export declare function r_vec_Seat(p: number, o: boolean): Seat[];
export declare function r_vec_Shape(p: number, o: boolean): Shape[];
export declare function r_vec_Shape_2(p: number, o: boolean): Shape[];
export declare function r_vec_TagAlias(p: number, o: boolean): TagAlias[];
export declare function r_vec_TagChoice(p: number, o: boolean): TagChoice[];
export declare function r_vec_Tagged(p: number, o: boolean): Tagged[];
export declare function r_vec_TaggedOuter(p: number, o: boolean): TaggedOuter[];
export declare function r_vec_Tagged_2(p: number, o: boolean): Tagged[];
export declare function r_vec_Ticket(p: number, o: boolean): Ticket[];
export declare function r_vec_Token(p: number, o: boolean): Token[];
export declare function r_vec_UniqueKey(p: number, o: boolean): UniqueKey[];
export declare function r_vec_UniqueKey_2(p: number, o: boolean): UniqueKey[];
export declare function r_vec_UniqueKey_3(p: number, o: boolean): UniqueKey[];
export declare function r_vec_array_u8_4(p: number, o: boolean): Uint8Array<ArrayBuffer>[];
export declare function r_vec_bound_u64(p: number, o: boolean): ({
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
})[];
export declare function r_vec_bounds_u64(p: number, o: boolean): ({
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
})[];
export declare function r_vec_bytes(p: number, o: boolean): std.Bytes[];
export declare function r_vec_bytes_2(p: number, o: boolean): Uint8Array<ArrayBuffer>[];
export declare function r_vec_bytes_3(p: number, o: boolean): Uint8Array<ArrayBuffer>[];
export declare function r_vec_bytes_4(p: number, o: boolean): std.Bytes[];
export declare function r_vec_clash_Notch_(p: number, o: boolean): ClashNotch[];
export declare function r_vec_clash_Tone(p: number, o: boolean): ClashTone[];
export declare function r_vec_f32(p: number, o: boolean): Float32Array;
export declare function r_vec_f64(p: number, o: boolean): Float64Array;
export declare function r_vec_f64_2(p: number, o: boolean): Float64Array;
export declare function r_vec_i16(p: number, o: boolean): Int16Array;
export declare function r_vec_i32(p: number, o: boolean): Int32Array;
export declare function r_vec_i64(p: number, o: boolean): BigInt64Array;
export declare function r_vec_i64_2(p: number, o: boolean): BigInt64Array;
export declare function r_vec_i8(p: number, o: boolean): Int8Array;
export declare function r_vec_ip_addr(p: number, o: boolean): std.IpAddr[];
export declare function r_vec_option_path(p: number, o: boolean): (std.PathBuf | undefined)[];
export declare function r_vec_option_vec_u32(p: number, o: boolean): (Uint32Array | undefined)[];
export declare function r_vec_path(p: number, o: boolean): std.PathBuf[];
export declare function r_vec_path_2(p: number, o: boolean): std.PathBuf[];
export declare function r_vec_range_u32(p: number, o: boolean): ({
    start: number;
    end: number;
})[];
export declare function r_vec_result_u32_string(p: number, o: boolean): (std.Result<number, std.Str>)[];
export declare function r_vec_socket_addr(p: number, o: boolean): std.SocketAddr[];
export declare function r_vec_socket_addr_v4(p: number, o: boolean): std.SocketAddrV4[];
export declare function r_vec_socket_addr_v6(p: number, o: boolean): std.SocketAddrV6[];
export declare function r_vec_string(p: number, o: boolean): std.Str[];
export declare function r_vec_string_2(p: number, o: boolean): std.Str[];
export declare function r_vec_string_3(p: number, o: boolean): std.Str[];
export declare function r_vec_string_4(p: number, o: boolean): std.Str[];
export declare function r_vec_string_5(p: number, o: boolean): std.Str[];
export declare function r_vec_tls_Codec(p: number, o: boolean): TlsCodec[];
export declare function r_vec_tuple_Cell_f64(p: number, o: boolean): ([Cell, std.f64])[];
export declare function r_vec_tuple_Cell_u32(p: number, o: boolean): ([Cell, number])[];
export declare function r_vec_tuple_Key_u32(p: number, o: boolean): ([Key, number])[];
export declare function r_vec_tuple_Key_u32_2(p: number, o: boolean): ([Key, number])[];
export declare function r_vec_tuple_Key_vec_u32(p: number, o: boolean): ([Key, Uint32Array])[];
export declare function r_vec_tuple_Tagged_u32(p: number, o: boolean): ([Tagged, number])[];
export declare function r_vec_tuple_UniqueKey_u32(p: number, o: boolean): ([UniqueKey, number])[];
export declare function r_vec_tuple_duration_non_zero_u32_u128_i128(p: number, o: boolean): ([std.Duration, std.NonZero<number>, std.u128, std.i128])[];
export declare function r_vec_tuple_option_Tagged_vec_Tagged(p: number, o: boolean): ([Tagged | undefined, Tagged[]])[];
export declare function r_vec_tuple_path_u32(p: number, o: boolean): ([std.PathBuf, number])[];
export declare function r_vec_tuple_string_Counter(p: number, o: boolean): ([std.Str, Counter])[];
export declare function r_vec_tuple_string_Counter_2(p: number, o: boolean): ([std.Str, Counter])[];
export declare function r_vec_tuple_string_Json(p: number, o: boolean): ([std.Str, Json])[];
export declare function r_vec_tuple_string_Json_2(p: number, o: boolean): ([std.Str, Json])[];
export declare function r_vec_tuple_string_Point(p: number, o: boolean): ([std.Str, Point])[];
export declare function r_vec_tuple_string_Shape_Point(p: number, o: boolean): ([std.Str, Shape, Point])[];
export declare function r_vec_tuple_string_Ticket(p: number, o: boolean): ([std.Str, Ticket])[];
export declare function r_vec_tuple_string_string(p: number, o: boolean): ([std.Str, std.Str])[];
export declare function r_vec_tuple_string_u32(p: number, o: boolean): ([std.Str, number])[];
export declare function r_vec_tuple_u32_string(p: number, o: boolean): ([number, std.Str])[];
export declare function r_vec_tuple_u32_string_2(p: number, o: boolean): ([number, std.Str])[];
export declare function r_vec_tuple_u32_u32(p: number, o: boolean): ([number, number])[];
export declare function r_vec_tuple_u32_u32_2(p: number, o: boolean): Map<number, number>;
export declare function r_vec_tuple_u32_vec_tuple_u32_u32(p: number, o: boolean): Map<number, ([number, number])[]>;
export declare function r_vec_tuple_vec_string_vec_string(p: number, o: boolean): ([std.Str[], std.Str[]])[];
export declare function r_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr(p: number, o: boolean): ([Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr])[];
export declare function r_vec_tuple_vec_u32_path(p: number, o: boolean): ([Uint32Array, std.PathBuf])[];
export declare function r_vec_u16(p: number, o: boolean): Uint16Array;
export declare function r_vec_u32(p: number, o: boolean): number[];
export declare function r_vec_u32_2(p: number, o: boolean): Uint32Array;
export declare function r_vec_u32_3(p: number, o: boolean): Uint32Array;
export declare function r_vec_u32_4(p: number, o: boolean): Uint32Array;
export declare function r_vec_u32_5(p: number, o: boolean): Uint32Array;
export declare function r_vec_u32_6(p: number, o: boolean): Uint32Array;
export declare function r_vec_u64(p: number, o: boolean): BigUint64Array;
export declare function r_vec_u64_2(p: number, o: boolean): BigUint64Array;
export declare function r_vec_vec_Key(p: number, o: boolean): Key[][];
export declare function r_vec_vec_Tagged(p: number, o: boolean): Tagged[][];
export declare function r_vec_vec_UniqueKey(p: number, o: boolean): UniqueKey[][];
export declare function r_vec_vec_UniqueKey_2(p: number, o: boolean): UniqueKey[][];
export declare function r_vec_vec_option_vec_u32(p: number, o: boolean): ((Uint32Array | undefined)[])[];
export declare function r_vec_vec_path(p: number, o: boolean): std.PathBuf[][];
export declare function r_vec_vec_tuple_Cell_u32(p: number, o: boolean): (([Cell, number])[])[];
export declare function r_vec_vec_tuple_path_u32(p: number, o: boolean): (([std.PathBuf, number])[])[];
export declare function r_vec_vec_tuple_vec_u32_path(p: number, o: boolean): (([Uint32Array, std.PathBuf])[])[];
export declare function r_vec_vec_u32(p: number, o: boolean): Uint32Array[];
export declare function r_vec_vec_u32_2(p: number, o: boolean): number[][];
export declare function r_vec_vec_u32_3(p: number, o: boolean): Uint32Array[];
export declare function r_vec_vec_u32_4(p: number, o: boolean): number[][];
export declare function r_vec_vec_u32_5(p: number, o: boolean): Uint32Array[];
export declare function r_vec_vec_u32_6(p: number, o: boolean): Uint32Array[];
export declare function r_vec_vec_vec_tuple_vec_u32_path(p: number, o: boolean): ((([Uint32Array, std.PathBuf])[])[])[];
export declare function r_vec_vec_vec_u32(p: number, o: boolean): number[][][];
export declare function r_vec_vec_vec_u32_2(p: number, o: boolean): Uint32Array[][];
export declare function t0(f: (a0: std.u64) => void, p0: bigint): void;
export declare function t1(f: () => std.Char): number;
export declare function t10(f: (a0: number) => void, p0: number): void;
export declare function t11(f: (a0: number, a1: std.Str) => boolean, p0: number, p1: number): number;
export declare function t12(f: (a0: std.Ref<Local>) => number, p0: number): number;
export declare function t13(f: (a0: std.Ref<Local>) => number, p0: number): number;
export declare function t14(f: (a0: std.Ref<Gauge>) => std.u64, p0: number): bigint;
export declare function t15(f: (a0: std.Bytes, a1: std.Option<std.Bytes> | undefined) => number, p0: number, p1: number): number;
export declare function t16(f: () => Packet, p0: number): void;
export declare function t17(f: () => Parcel, p0: number): void;
export declare function t18(f: (a0: number) => std.Result<PacketBatch | undefined, std.Str>, p0: number, p1: number): void;
export declare function t19(f: (a0: std.Ref<Cursor>) => std.u64, p0: number): bigint;
export declare function t2(f: (a0: std.RefMut<Counter>) => boolean, p0: number): number;
export declare function t20(f: (a0: std.Ref<Tally>) => number, p0: number): number;
export declare function t21(f: (a0: std.NonZero<number>) => number, p0: number): number;
export declare function t22(f: (a0: number) => number, p0: number): number;
export declare function t23(f: (a0: std.PathBuf) => void, p0: number): void;
export declare function t24(f: (a0: Uint8Array | undefined) => std.u64, p0: number): bigint;
export declare function t25(f: () => number): number;
export declare function t26(f: () => number): number;
export declare function t27(f: () => number): number;
export declare function t28(f: () => std.Char): number;
export declare function t29(f: (a0: std.Ref<Local>) => std.Char, p0: number): number;
export declare function t3(f: () => number): number;
export declare function t4(f: (a0: Moment, a1: std.Ref<Waiter>) => std.Result<Moment | undefined, std.Str>, p0: number, p1: number, p2: number, p3: number): number;
export declare function t5(f: (a0: number) => std.Str, r$: number, p0: number): void;
export declare function t6(f: (a0: Ticket) => Ticket, p0: number): number;
export declare function t7(f: (a0: Ticket) => Ticket, p0: number): number;
export declare function t8(f: () => std.Result<undefined, std.Str>, p0: number): number;
export declare function t9(f: (a0: Moment) => Moment, r$: number, p0: number): void;
export declare function t_Moment(p: number, v: Moment): void;
export declare function t_Ticket(p: number, v: Ticket): void;
export declare function t_option_Moment(p: number, v: Moment | undefined): void;
export declare function v_Counter(slot: number, v$: unknown): void;
export declare function v_Label(slot: number, v$: unknown): void;
export declare function v_Needle_f32(slot: number, v$: unknown): void;
export declare function v_Packet(slot: number, v$: unknown): void;
export declare function v_Parcel(slot: number, v$: unknown): void;
export declare function v_box_range_u32(slot: number, v$: unknown): void;
export declare function v_bytes(slot: number, v$: unknown): void;
export declare function v_result_Point_Error(slot: number, v$: unknown): void;
export declare function v_result_option_PacketBatch_string(slot: number, v$: unknown): void;
export declare function v_result_unit_Error(slot: number, v$: unknown): void;
export declare function v_string(slot: number, v$: unknown): void;
export declare function v_u32(slot: number, v$: unknown): void;
export declare function v_vec_u8(slot: number, v$: unknown): void;
export declare function vt_Beat(): number;
export declare function vt_Log(): number;
export declare function vt_Scan(): number;
export declare function vt_Sensor(): number;
export declare function vt_Stretch(): number;
export declare function vt_Turner(): number;
export declare function vt_Undo(): number;
export declare function vt_clash_Count_(): number;
export declare function vt_clash_Eraser(): number;
export declare function vt_clash_Source(): number;
export declare function w_Atlas(p: number, v: Atlas): void;
export declare function w_Badged(p: number, v: Badged): void;
export declare function w_Badging(p: number, v: Badging): void;
export declare function w_Booth(p: number, v: Booth): void;
export declare function w_Boxed_u16(p: number, v: BoxedU16): void;
export declare function w_Boxed_u8(p: number, v: BoxedU8): void;
export declare function w_Builtin(p: number, v: Builtin): void;
export declare function w_ByteFields(p: number, v: ByteFields, share?: boolean): void;
export declare function w_ByteItem(p: number, v: ByteItem, share?: boolean): void;
export declare function w_Cancelled(p: number, v: Cancelled): void;
export declare function w_Cell(p: number, v: Cell): void;
export declare function w_Choice(p: number, v: Choice): void;
export declare function w_Clash(p: number, v: Clash): void;
export declare function w_Clocked(p: number, v: Clocked): void;
export declare function w_Deprecated(p: number, v: Deprecated): void;
export declare function w_Dial(p: number, v: Dial): void;
export declare function w_DoubleArray(p: number, v: DoubleArray): void;
export declare function w_Error(p: number, v: Error_): void;
export declare function w_Event(p: number, v: Event): void;
export declare function w_Extent(p: number, v: Extent): void;
export declare function w_Grid(p: number, v: Grid): void;
export declare function w_Hits(p: number, v: Hits): void;
export declare function w_IdKey(p: number, v: IdKey): void;
export declare function w_Inner_u8(p: number, v: InnerU8): void;
export declare function w_IoErrorKind(p: number, v: IoErrorKind): void;
export declare function w_JvmField(p: number, v: JvmField): void;
export declare function w_JvmStatic(p: number, v: JvmStatic): void;
export declare function w_KeyFields(p: number, v: KeyFields): void;
export declare function w_KeyRef(p: number, v: KeyRef): void;
export declare function w_Knob(p: number, v: Knob): void;
export declare function w_Label(p: number, v: Label): void;
export declare function w_Labelled(p: number, v: Labelled): void;
export declare function w_Lamp(p: number, v: Lamp): void;
export declare function w_Left_Right_u8(p: number, v: LeftRightU8): void;
export declare function w_Left_u8(p: number, v: LeftU8): void;
export declare function w_Limits_bytes(p: number, v: LimitsBytes, share?: boolean): void;
export declare function w_Limits_duration(p: number, v: LimitsDuration): void;
export declare function w_LogCount(p: number, v: LogCount): void;
export declare function w_LongArray(p: number, v: LongArray): void;
export declare function w_Loose(p: number, v: Loose): void;
export declare function w_Marks(p: number, v: Marks): void;
export declare function w_MaybeBadged(p: number, v: MaybeBadged): void;
export declare function w_Measure(p: number, v: Measure): void;
export declare function w_Moment(p: number, v: Moment): void;
export declare function w_Needle_f32(p: number, v: NeedleF32): void;
export declare function w_NonZeros(p: number, v: NonZeros): void;
export declare function w_Note(p: number, v: Note): void;
export declare function w_Numbers(p: number, v: Numbers): void;
export declare function w_OptIn(p: number, v: OptIn): void;
export declare function w_Packaged(p: number, v: Packaged): void;
export declare function w_Packet(p: number, v: Packet, share?: boolean): void;
export declare function w_PacketBatch(p: number, v: PacketBatch, share?: boolean): void;
export declare function w_Page(p: number, v: Page): void;
export declare function w_Pair_Size_u8(p: number, v: PairSizeU8): void;
export declare function w_Pair_non_zero_u16(p: number, v: PairNonZeroU16): void;
export declare function w_Pair_u32(p: number, v: PairU32): void;
export declare function w_Pair_u8_Size(p: number, v: PairU8Size): void;
export declare function w_Parcel(p: number, v: Parcel, share?: boolean): void;
export declare function w_PathEntry(p: number, v: PathEntry): void;
export declare function w_Peer(p: number, v: Peer): void;
export declare function w_PlainFields(p: number, v: PlainFields): void;
export declare function w_Platform(p: number, v: Platform): void;
export declare function w_Point(p: number, v: Point): void;
export declare function w_PolarTurn(p: number, v: PolarTurn): void;
export declare function w_Qualifiers(p: number, v: Qualifiers): void;
export declare function w_Rank(p: number, v: Rank): void;
export declare function w_Rated(p: number, v: Rated): void;
export declare function w_Reading(p: number, v: Reading): void;
export declare function w_Regs(p: number, v: Regs): void;
export declare function w_Right_Left_u8(p: number, v: RightLeftU8): void;
export declare function w_Right_u8(p: number, v: RightU8): void;
export declare function w_Score(p: number, v: Score): void;
export declare function w_Seat(p: number, v: Seat): void;
export declare function w_Shadowed(p: number, v: Shadowed): void;
export declare function w_Size(p: number, v: Size): void;
export declare function w_Span(p: number, v: Span): void;
export declare function w_Spot(p: number, v: Spot): void;
export declare function w_Stage(p: number, v: Stage): void;
export declare function w_Stamp(p: number, v: Stamp): void;
export declare function w_Stamped(p: number, v: Stamped): void;
export declare function w_StartSeekable(p: number, v: StartSeekable): void;
export declare function w_TagChoice(p: number, v: TagChoice): void;
export declare function w_Tagged(p: number, v: Tagged): void;
export declare function w_TaggedOuter(p: number, v: TaggedOuter): void;
export declare function w_Ticket(p: number, v: Ticket): void;
export declare function w_Version(p: number, v: Version): void;
export declare function w_Walk(p: number, v: Walk): void;
export declare function w_Weighted(p: number, v: Weighted): void;
export declare function w_Wide(p: number, v: Wide): void;
export declare function w_Window(p: number, v: Window): void;
export declare function w_Word(p: number, v: Word): void;
export declare function w_Wrap_u32(p: number, v: WrapU32): void;
export declare function w_a(p: number, v: A): void;
export declare function w_b(p: number, v: B): void;
export declare function w_bound_u64(p: number, v: {
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
}): void;
export declare function w_bounds_u64(p: number, v: {
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
}): void;
export declare function w_clash_Any(p: number, v: ClashAny): void;
export declare function w_clash_Break(p: number, v: ClashBreak): void;
export declare function w_clash_Candidate(p: number, v: ClashCandidate): void;
export declare function w_clash_Change(p: number, v: ClashChange): void;
export declare function w_clash_Described(p: number, v: ClashDescribed): void;
export declare function w_clash_Errno(p: number, v: ClashErrno): void;
export declare function w_clash_Escaped(p: number, v: ClashEscaped): void;
export declare function w_clash_Malformed(p: number, v: ClashMalformed): void;
export declare function w_clash_Shift_(p: number, v: ClashShift): void;
export declare function w_clash_Span(p: number, v: ClashSpan): void;
export declare function w_clash_TONE(p: number, v: ClashTone_): void;
export declare function w_clash_Tag(p: number, v: ClashTag): void;
export declare function w_clash_Tank(p: number, v: ClashTank): void;
export declare function w_clash_Tone(p: number, v: ClashTone): void;
export declare function w_clash_Underscored(p: number, v: ClashUnderscored): void;
export declare function w_macros_Streams(p: number, v: MacrosStreams): void;
export declare function w_option_Badged(p: number, v: Badged | undefined): void;
export declare function w_option_Level(p: number, v: Level | undefined): void;
export declare function w_option_PacketBatch(p: number, v: PacketBatch | undefined, share?: boolean): void;
export declare function w_option_Point(p: number, v: Point | undefined): void;
export declare function w_option_Point_2(p: number, v: Point | undefined): void;
export declare function w_option_Reading(p: number, v: Reading | undefined): void;
export declare function w_option_Stamp(p: number, v: Stamp | undefined): void;
export declare function w_option_Tagged(p: number, v: Tagged | undefined): void;
export declare function w_option_duration(p: number, v: std.Duration | undefined): void;
export declare function w_option_non_zero_u64(p: number, v: std.NonZero<std.u64> | undefined): void;
export declare function w_option_option_u32(p: number, v: std.Option<number> | undefined): void;
export declare function w_option_option_vec_Cell(p: number, v: std.Option<Cell[]> | undefined): void;
export declare function w_option_tuple_Counter(p: number, v: [Counter] | undefined): void;
export declare function w_option_tuple_Counter_Refusal(p: number, v: [Counter, Refusal] | undefined): void;
export declare function w_option_tuple_Counter_vec_tuple_u32_string(p: number, v: [Counter, ([number, std.Str])[]] | undefined): void;
export declare function w_option_tuple_option_u32(p: number, v: [number | undefined] | undefined): void;
export declare function w_option_tuple_string_Shape(p: number, v: [std.Str, Shape] | undefined): void;
export declare function w_option_tuple_tuple_u8_u16_u32(p: number, v: [[number, number], number] | undefined): void;
export declare function w_option_tuple_tuple_u8_u16_u32_(p: number, v: [[number, number, number]] | undefined): void;
export declare function w_option_u32(p: number, v: number | undefined): void;
export declare function w_polar_Point(p: number, v: PolarPoint): void;
export declare function w_polar_Turn(p: number, v: Polar_Turn): void;
export declare function w_range_u32(p: number, v: {
    start: number;
    end: number;
}): void;
export declare function w_range_u64(p: number, v: {
    start: std.u64;
    end: std.u64;
}): void;
export declare function w_result_u32_string(p: number, v: std.Result<number, std.Str>): void;
export declare function w_result_vec_Cell_string(p: number, v: std.Result<Cell[], std.Str>): void;
export declare function w_tls_policy_Lifetime(p: number, v: TlsPolicyLifetime): void;
export declare function w_tuple_Cell_f64(p: number, v: [Cell, std.f64]): void;
export declare function w_tuple_Cell_u32(p: number, v: [Cell, number]): void;
export declare function w_tuple_Counter(p: number, v: [Counter]): void;
export declare function w_tuple_Counter_Mark_Seat_Choice(p: number, v: [Counter, Mark, Seat, Choice]): void;
export declare function w_tuple_Counter_Refusal(p: number, v: [Counter, Refusal]): void;
export declare function w_tuple_Counter_bytes(p: number, v: [Counter, std.Bytes], share?: boolean): void;
export declare function w_tuple_Counter_tuple_Counter_u32(p: number, v: [Counter, [Counter, number]]): void;
export declare function w_tuple_Counter_u32(p: number, v: [Counter, number]): void;
export declare function w_tuple_Counter_vec_tuple_u32_string(p: number, v: [Counter, Map<number, std.Str>]): void;
export declare function w_tuple_Counter_vec_tuple_u32_string_2(p: number, v: [Counter, ([number, std.Str])[]]): void;
export declare function w_tuple_Key_u32(p: number, v: [Key, number]): void;
export declare function w_tuple_Key_vec_u32(p: number, v: [Key, Uint32Array]): void;
export declare function w_tuple_Mark_bytes(p: number, v: [Mark, std.Bytes], share?: boolean): void;
export declare function w_tuple_Tagged_u32(p: number, v: [Tagged, number]): void;
export declare function w_tuple_UniqueKey_u32(p: number, v: [UniqueKey, number]): void;
export declare function w_tuple_bytes(p: number, v: [Uint8Array]): void;
export declare function w_tuple_bytes_Refusal(p: number, v: [std.Bytes, Refusal], share?: boolean): void;
export declare function w_tuple_bytes_u32(p: number, v: [Uint8Array, number]): void;
export declare function w_tuple_duration_non_zero_u32_u128_i128(p: number, v: [std.Duration, std.NonZero<number>, std.u128, std.i128]): void;
export declare function w_tuple_option_Tagged_vec_Tagged(p: number, v: [Tagged | undefined, Tagged[]]): void;
export declare function w_tuple_option_u32(p: number, v: [number | undefined]): void;
export declare function w_tuple_path_u32(p: number, v: [std.PathBuf, number]): void;
export declare function w_tuple_string_Counter(p: number, v: [std.Str, Counter]): void;
export declare function w_tuple_string_Json(p: number, v: [std.Str, Json]): void;
export declare function w_tuple_string_Point(p: number, v: [std.Str, Point]): void;
export declare function w_tuple_string_Shape(p: number, v: [std.Str, Shape]): void;
export declare function w_tuple_string_Ticket(p: number, v: [std.Str, Ticket]): void;
export declare function w_tuple_string_u32(p: number, v: [std.Str, number]): void;
export declare function w_tuple_tuple_u8_u16_u32(p: number, v: [[number, number], number]): void;
export declare function w_tuple_tuple_u8_u16_u32_(p: number, v: [[number, number, number]]): void;
export declare function w_tuple_u32_option_Badge(p: number, v: [number, Badge | undefined]): void;
export declare function w_tuple_u32_string(p: number, v: [number, std.Str]): void;
export declare function w_tuple_u32_u32(p: number, v: [number, number]): void;
export declare function w_tuple_u32_vec_Cell(p: number, v: [number, Cell[]]): void;
export declare function w_tuple_u32_vec_tuple_u32_u32(p: number, v: [number, ([number, number])[]]): void;
export declare function w_tuple_u8_u16(p: number, v: [number, number]): void;
export declare function w_tuple_u8_u16_u32(p: number, v: [number, number, number]): void;
export declare function w_tuple_vec_string_vec_string(p: number, v: [std.Str[], std.Str[]]): void;
export declare function w_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr(p: number, v: [Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr]): void;
export declare function w_tuple_vec_u32_path(p: number, v: [Uint32Array, std.PathBuf]): void;
export declare function w_vec_Badged(p: number, v: Badged[]): void;
export declare function w_vec_ByteFields(p: number, v: ByteFields[]): void;
export declare function w_vec_ByteFields_2(p: number, v: ByteFields[]): void;
export declare function w_vec_Cell(p: number, v: Cell[]): void;
export declare function w_vec_Cell_2(p: number, v: Cell[]): void;
export declare function w_vec_Counter(p: number, v: Counter[]): void;
export declare function w_vec_Counter_2(p: number, v: Counter[]): void;
export declare function w_vec_Fudged(p: number, v: Fudged[]): void;
export declare function w_vec_IdKey(p: number, v: IdKey[]): void;
export declare function w_vec_Key(p: number, v: Key[]): void;
export declare function w_vec_KeyBag(p: number, v: KeyBag[]): void;
export declare function w_vec_KeyFields(p: number, v: KeyFields[]): void;
export declare function w_vec_KeyRef(p: number, v: KeyRef[]): void;
export declare function w_vec_Key_2(p: number, v: Key[]): void;
export declare function w_vec_Label(p: number, v: Label[]): void;
export declare function w_vec_PathEntry(p: number, v: PathEntry[]): void;
export declare function w_vec_Point(p: number, v: Point[]): void;
export declare function w_vec_Point_2(p: number, v: Point[]): void;
export declare function w_vec_Refusal(p: number, v: Refusal[]): void;
export declare function w_vec_Seat(p: number, v: Seat[]): void;
export declare function w_vec_TagAlias(p: number, v: TagAlias[]): void;
export declare function w_vec_TagChoice(p: number, v: TagChoice[]): void;
export declare function w_vec_Tagged(p: number, v: Tagged[]): void;
export declare function w_vec_TaggedOuter(p: number, v: TaggedOuter[]): void;
export declare function w_vec_Tagged_2(p: number, v: Tagged[]): void;
export declare function w_vec_Ticket(p: number, v: Ticket[]): void;
export declare function w_vec_UniqueKey(p: number, v: UniqueKey[]): void;
export declare function w_vec_UniqueKey_2(p: number, v: UniqueKey[]): void;
export declare function w_vec_UniqueKey_3(p: number, v: UniqueKey[]): void;
export declare function w_vec_array_u8_4(p: number, v: Uint8Array[]): void;
export declare function w_vec_bound_u64(p: number, v: ({
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
})[]): void;
export declare function w_vec_bounds_u64(p: number, v: ({
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
})[]): void;
export declare function w_vec_bytes(p: number, v: std.Bytes[]): void;
export declare function w_vec_bytes_2(p: number, v: Uint8Array[]): void;
export declare function w_vec_bytes_3(p: number, v: std.Bytes[]): void;
export declare function w_vec_bytes_4(p: number, v: Uint8Array[]): void;
export declare function w_vec_f32(p: number, v: Float32Array): void;
export declare function w_vec_f64(p: number, v: Float64Array): void;
export declare function w_vec_f64_2(p: number, v: Float64Array): void;
export declare function w_vec_i16(p: number, v: Int16Array): void;
export declare function w_vec_i32(p: number, v: Int32Array): void;
export declare function w_vec_i32_2(p: number, v: Int32Array): void;
export declare function w_vec_i64(p: number, v: BigInt64Array): void;
export declare function w_vec_i64_2(p: number, v: BigInt64Array): void;
export declare function w_vec_i8(p: number, v: Int8Array): void;
export declare function w_vec_ip_addr(p: number, v: std.IpAddr[]): void;
export declare function w_vec_option_vec_u32(p: number, v: (Uint32Array | undefined)[]): void;
export declare function w_vec_path(p: number, v: std.PathBuf[]): void;
export declare function w_vec_path_2(p: number, v: std.PathBuf[]): void;
export declare function w_vec_path_3(p: number, v: std.PathBuf[]): void;
export declare function w_vec_range_u32(p: number, v: ({
    start: number;
    end: number;
})[]): void;
export declare function w_vec_result_u32_string(p: number, v: (std.Result<number, std.Str>)[]): void;
export declare function w_vec_socket_addr(p: number, v: std.SocketAddr[]): void;
export declare function w_vec_socket_addr_2(p: number, v: std.SocketAddr[]): void;
export declare function w_vec_socket_addr_v4(p: number, v: std.SocketAddrV4[]): void;
export declare function w_vec_socket_addr_v6(p: number, v: std.SocketAddrV6[]): void;
export declare function w_vec_string(p: number, v: std.Str[]): void;
export declare function w_vec_string_2(p: number, v: std.Str[]): void;
export declare function w_vec_string_3(p: number, v: std.Str[]): void;
export declare function w_vec_tls_Cert(p: number, v: TlsCert[]): void;
export declare function w_vec_tls_Codec(p: number, v: TlsCodec[]): void;
export declare function w_vec_tuple_Cell_f64(p: number, v: ([Cell, std.f64])[]): void;
export declare function w_vec_tuple_Cell_u32(p: number, v: ([Cell, number])[]): void;
export declare function w_vec_tuple_Counter_Refusal(p: number, v: ([Counter, Refusal])[]): void;
export declare function w_vec_tuple_Key_u32(p: number, v: ([Key, number])[]): void;
export declare function w_vec_tuple_Key_vec_u32(p: number, v: ([Key, Uint32Array])[]): void;
export declare function w_vec_tuple_Tagged_u32(p: number, v: ([Tagged, number])[]): void;
export declare function w_vec_tuple_UniqueKey_u32(p: number, v: ([UniqueKey, number])[]): void;
export declare function w_vec_tuple_duration_non_zero_u32_u128_i128(p: number, v: ([std.Duration, std.NonZero<number>, std.u128, std.i128])[]): void;
export declare function w_vec_tuple_option_Tagged_vec_Tagged(p: number, v: ([Tagged | undefined, Tagged[]])[]): void;
export declare function w_vec_tuple_path_u32(p: number, v: ([std.PathBuf, number])[]): void;
export declare function w_vec_tuple_string_Counter(p: number, v: ([std.Str, Counter])[]): void;
export declare function w_vec_tuple_string_Json(p: number, v: ([std.Str, Json])[]): void;
export declare function w_vec_tuple_string_Point(p: number, v: ([std.Str, Point])[]): void;
export declare function w_vec_tuple_string_Ticket(p: number, v: ([std.Str, Ticket])[]): void;
export declare function w_vec_tuple_string_u32(p: number, v: ([std.Str, number])[]): void;
export declare function w_vec_tuple_u32_string(p: number, v: Map<number, std.Str>): void;
export declare function w_vec_tuple_u32_string_2(p: number, v: ([number, std.Str])[]): void;
export declare function w_vec_tuple_u32_u32(p: number, v: ([number, number])[]): void;
export declare function w_vec_tuple_u32_u32_2(p: number, v: Map<number, number>): void;
export declare function w_vec_tuple_u32_vec_tuple_u32_u32(p: number, v: Map<number, ([number, number])[]>): void;
export declare function w_vec_tuple_vec_string_vec_string(p: number, v: ([std.Str[], std.Str[]])[]): void;
export declare function w_vec_tuple_vec_u32_option_option_u32_result_u32_string_socket_addr(p: number, v: ([Uint32Array, std.Option<number> | undefined, std.Result<number, std.Str>, std.SocketAddr])[]): void;
export declare function w_vec_tuple_vec_u32_path(p: number, v: ([Uint32Array, std.PathBuf])[]): void;
export declare function w_vec_u16(p: number, v: Uint16Array): void;
export declare function w_vec_u16_2(p: number, v: Uint16Array): void;
export declare function w_vec_u32(p: number, v: number[]): void;
export declare function w_vec_u32_2(p: number, v: Uint32Array): void;
export declare function w_vec_u32_3(p: number, v: Uint32Array): void;
export declare function w_vec_u32_4(p: number, v: Uint32Array): void;
export declare function w_vec_u32_5(p: number, v: Uint32Array): void;
export declare function w_vec_u32_6(p: number, v: number[]): void;
export declare function w_vec_u32_7(p: number, v: Uint32Array): void;
export declare function w_vec_u64(p: number, v: BigUint64Array): void;
export declare function w_vec_vec_Key(p: number, v: Key[][]): void;
export declare function w_vec_vec_Tagged(p: number, v: Tagged[][]): void;
export declare function w_vec_vec_UniqueKey(p: number, v: UniqueKey[][]): void;
export declare function w_vec_vec_UniqueKey_2(p: number, v: UniqueKey[][]): void;
export declare function w_vec_vec_option_vec_u32(p: number, v: ((Uint32Array | undefined)[])[]): void;
export declare function w_vec_vec_path(p: number, v: std.PathBuf[][]): void;
export declare function w_vec_vec_tuple_Cell_u32(p: number, v: (([Cell, number])[])[]): void;
export declare function w_vec_vec_tuple_path_u32(p: number, v: (([std.PathBuf, number])[])[]): void;
export declare function w_vec_vec_tuple_vec_u32_path(p: number, v: (([Uint32Array, std.PathBuf])[])[]): void;
export declare function w_vec_vec_u32(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_u32_2(p: number, v: number[][]): void;
export declare function w_vec_vec_u32_3(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_u32_4(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_u32_5(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_u32_6(p: number, v: number[][]): void;
export declare function w_vec_vec_u32_7(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_u32_8(p: number, v: Uint32Array[]): void;
export declare function w_vec_vec_vec_tuple_vec_u32_path(p: number, v: ((([Uint32Array, std.PathBuf])[])[])[]): void;
export declare function w_vec_vec_vec_u32(p: number, v: number[][][]): void;
export declare function w_vec_vec_vec_u32_2(p: number, v: Uint32Array[][]): void;
export declare const imports: {
    api_web_cb_Beat_beat: (data: number) => number;
    api_web_cb_Log_log: (data: number, p0: number, p1: number) => number;
    api_web_cb_Scan_scan: (data: number, p0: number, p1: number) => bigint;
    api_web_cb_Sensor_close: (data: number) => void;
    api_web_cb_Sensor_interface: (data: number) => number;
    api_web_cb_Sensor_read: (data: number) => number;
    api_web_cb_Stretch_stretch: (data: number) => number;
    api_web_cb_Turner_by: (data: number) => bigint;
    api_web_cb_Turner_once: (data: number) => bigint;
    api_web_cb_Undo_delete: (data: number, p0: number) => number;
    api_web_cb_Undo_free: (data: number) => number;
    api_web_cb_Undo_type: (data: number) => number;
    api_web_cb_clash_Count__next: (data: number) => number;
    api_web_cb_clash_Eraser_delete: (data: number) => number;
    api_web_cb_clash_Eraser_delete_: (data: number, p0: number, p1: number) => number;
    api_web_cb_clash_Source_read_byte: (data: number) => number;
    api_web_cb_clash_Source_wait: (data: number) => void;
    api_web_i_fn_0: (data: number, p0: bigint) => void;
    api_web_i_fn_1: (data: number) => number;
    api_web_i_fn_10: (data: number, p0: number, p1: number) => number;
    api_web_i_fn_11: (data: number, p0: number) => number;
    api_web_i_fn_12: (data: number, p0: number) => bigint;
    api_web_i_fn_13: (data: number, p0: number, p1: number) => number;
    api_web_i_fn_14: (data: number, p0: number) => void;
    api_web_i_fn_15: (data: number, p0: number) => void;
    api_web_i_fn_16: (data: number, p0: number, p1: number) => void;
    api_web_i_fn_17: (data: number, p0: number) => bigint;
    api_web_i_fn_18: (data: number, p0: number) => number;
    api_web_i_fn_19: (data: number, p0: number) => number;
    api_web_i_fn_2: (data: number, p0: number) => number;
    api_web_i_fn_20: (data: number, p0: number) => number;
    api_web_i_fn_21: (data: number, p0: number) => void;
    api_web_i_fn_22: (data: number, p0: number) => bigint;
    api_web_i_fn_23: (data: number) => number;
    api_web_i_fn_24: (data: number) => number;
    api_web_i_fn_25: (data: number) => number;
    api_web_i_fn_26: (data: number, p0: number) => number;
    api_web_i_fn_3: (data: number) => number;
    api_web_i_fn_4: (data: number, p0: number, p1: number, p2: number, p3: number) => number;
    api_web_i_fn_5: (r$: number, data: number, p0: number) => void;
    api_web_i_fn_6: (data: number, p0: number) => number;
    api_web_i_fn_7: (data: number, p0: number) => number;
    api_web_i_fn_8: (r$: number, data: number, p0: number) => void;
    api_web_i_fn_9: (data: number, p0: number) => void;
};

// host.ts
export declare const imports: Record<string, Record<string, (...args: never[]) => unknown>>;

// index.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Area } from "./Area.ts";
import type { Badge } from "./Badge.ts";
import type { Badged } from "./Badged.ts";
import type { Badging } from "./Badging.ts";
import type { Batch } from "./Batch.ts";
import type { Batch2 } from "./Batch2.ts";
import type { Beat } from "./Beat.ts";
import type { Book } from "./Book.ts";
import type { Booth } from "./Booth.ts";
import type { BoxedU16 } from "./BoxedU16.ts";
import type { BoxedU8 } from "./BoxedU8.ts";
import type { ByteFields } from "./ByteFields.ts";
import type { Cell } from "./Cell.ts";
import type { Choice } from "./Choice.ts";
import type { ClashAny } from "./ClashAny.ts";
import type { ClashCandidate } from "./ClashCandidate.ts";
import type { ClashChange } from "./ClashChange.ts";
import type { ClashCount } from "./ClashCount.ts";
import type { ClashDescribed } from "./ClashDescribed.ts";
import type { ClashEmptyString } from "./ClashEmptyString.ts";
import type { ClashEraser } from "./ClashEraser.ts";
import type { ClashNotch } from "./ClashNotch.ts";
import type { ClashOp } from "./ClashOp.ts";
import type { ClashShift } from "./ClashShift.ts";
import type { ClashSource } from "./ClashSource.ts";
import type { ClashStore } from "./ClashStore.ts";
import type { ClashTone } from "./ClashTone.ts";
import type { ClashUnderscored } from "./ClashUnderscored.ts";
import type { Clocked } from "./Clocked.ts";
import type { Counter } from "./Counter.ts";
import type { Cursor } from "./Cursor.ts";
import type { Dial } from "./Dial.ts";
import type { Draft } from "./Draft.ts";
import type { Error_ } from "./Error_.ts";
import type { Event } from "./Event.ts";
import type { Family } from "./Family.ts";
import type { Fault } from "./Fault.ts";
import type { Fudged } from "./Fudged.ts";
import type { Gauge } from "./Gauge.ts";
import type { Grid } from "./Grid.ts";
import type { IdKey } from "./IdKey.ts";
import type { Instant } from "./Instant.ts";
import type { IoError } from "./IoError.ts";
import type { Json } from "./Json.ts";
import type { JvmField } from "./JvmField.ts";
import type { JvmStatic } from "./JvmStatic.ts";
import type { Key } from "./Key.ts";
import type { KeyBag } from "./KeyBag.ts";
import type { KeyFields } from "./KeyFields.ts";
import type { KeyRef } from "./KeyRef.ts";
import type { Knob } from "./Knob.ts";
import type { Label } from "./Label.ts";
import type { Labelled } from "./Labelled.ts";
import type { Leaf } from "./Leaf.ts";
import type { LeftRightU8 } from "./LeftRightU8.ts";
import type { Level } from "./Level.ts";
import type { LimitsBytes } from "./LimitsBytes.ts";
import type { LimitsDuration } from "./LimitsDuration.ts";
import type { Local } from "./Local.ts";
import type { Log } from "./Log.ts";
import type { MacrosStreams } from "./MacrosStreams.ts";
import type { Mark } from "./Mark.ts";
import type { MaybeBadged } from "./MaybeBadged.ts";
import type { Moment } from "./Moment.ts";
import type { Name } from "./Name.ts";
import type { NeedleF32 } from "./NeedleF32.ts";
import type { NonZeros } from "./NonZeros.ts";
import type { Note } from "./Note.ts";
import type { OptIn } from "./OptIn.ts";
import type { Packet } from "./Packet.ts";
import type { PacketBatch } from "./PacketBatch.ts";
import type { Page } from "./Page.ts";
import type { PairNonZeroU16 } from "./PairNonZeroU16.ts";
import type { PairSizeU8 } from "./PairSizeU8.ts";
import type { PairU32 } from "./PairU32.ts";
import type { Parcel } from "./Parcel.ts";
import type { PathEntry } from "./PathEntry.ts";
import type { Pinboard } from "./Pinboard.ts";
import type { Placement } from "./Placement.ts";
import type { Platform } from "./Platform.ts";
import type { Point } from "./Point.ts";
import type { PolarPoint } from "./PolarPoint.ts";
import type { PolarTurn } from "./PolarTurn.ts";
import type { Polar_Turn } from "./Polar_Turn.ts";
import type { Reading } from "./Reading.ts";
import type { Receipt } from "./Receipt.ts";
import type { Refusal } from "./Refusal.ts";
import type { RightLeftU8 } from "./RightLeftU8.ts";
import type { Scan } from "./Scan.ts";
import type { Seat } from "./Seat.ts";
import type { Sensor } from "./Sensor.ts";
import type { Shape } from "./Shape.ts";
import type { Shelf } from "./Shelf.ts";
import type { Size } from "./Size.ts";
import type { SlotU32 } from "./SlotU32.ts";
import type { Span } from "./Span.ts";
import type { Stage } from "./Stage.ts";
import type { Stamp } from "./Stamp.ts";
import type { Status } from "./Status.ts";
import type { StdNumParseIntError } from "./StdNumParseIntError.ts";
import type { Stretch } from "./Stretch.ts";
import type { TagAlias } from "./TagAlias.ts";
import type { TagChoice } from "./TagChoice.ts";
import type { Tagged } from "./Tagged.ts";
import type { TaggedOuter } from "./TaggedOuter.ts";
import type { Tally } from "./Tally.ts";
import type { Ticket } from "./Ticket.ts";
import type { TlsCert } from "./TlsCert.ts";
import type { TlsConfig } from "./TlsConfig.ts";
import type { TlsResolver } from "./TlsResolver.ts";
import type { TlsSession } from "./TlsSession.ts";
import type { Turner } from "./Turner.ts";
import type { Undo } from "./Undo.ts";
import type { UniqueKey } from "./UniqueKey.ts";
import type { Url } from "./Url.ts";
import type { Waiter } from "./Waiter.ts";
import type { Word } from "./Word.ts";
import type { WrapU32 } from "./WrapU32.ts";
export declare function load(source?: rt.Source): Promise<void>;
export declare function unload(): void;
export declare const LIMIT: std.u64;
export declare const FAR: std.i64;
export declare const WASM_PAGE: number;
export declare const EOF: number;
export declare const URL$: std.u64;
export declare const STEP: std.u64;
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
export declare function find(haystack: Uint8Array | std.Bytes | std.ReadonlyBytes, needle: Uint8Array | std.Bytes | std.ReadonlyBytes): [number, number] | undefined;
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
export declare function total(range: {
    start: std.u64;
    end: std.u64;
}): std.u64;
export declare function reach(start: number, end: number): number;
export declare function scaled(v: std.u128, by: std.u64): std.u128 | undefined;
export declare function pair(): Batch2;
export declare function drain4(batch: std.RefMut<Batch>): std.u64;
export declare function drain2(batch: std.RefMut<Batch2>): std.u64;
export declare function capacities44(a: std.Ref<Batch>, b: std.Ref<Batch>): number;
export declare function capacities42(a: std.Ref<Batch>, b: std.Ref<Batch2>): number;
export declare function capacities24(a: std.Ref<Batch2>, b: std.Ref<Batch>): number;
export declare function capacities22(a: std.Ref<Batch2>, b: std.Ref<Batch2>): number;
export declare function fill4(batch: std.RefMut<Batch>, v: number): std.Call<Uint32Array>;
export declare function fill2(batch: std.RefMut<Batch2>, v: number): std.Call<Uint32Array>;
export declare function widen(range: {
    start: std.u64;
    end: std.u64;
}, by: std.u64): {
    start: std.u64;
    end: std.u64;
};
export declare function indices(len: number): {
    start: number;
    end: number;
};
export declare function beyond(n: number): {
    readonly tag: "Included";
    readonly _0: number;
} | {
    readonly tag: "Excluded";
    readonly _0: number;
} | {
    readonly tag: "Unbounded";
};
export declare function count(range: {
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
}): number;
export declare function end(limit: std.u64): {
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
};
export declare function ends(limit: std.u64): [{
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
}, {
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
}];
export declare function below(n: std.u64, limit: std.u64): std.Result<std.u64, {
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
}>;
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
export declare function spanned(future: Promise<{
    start: number;
    end: number;
}>): std.Call<std.Str>;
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
export declare function checkFields(value: ByteFields, borrowed: std.DeepReadonly<ByteFields> | std.Ref<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>, batch: ByteFields[], slice: readonly std.DeepReadonly<ByteFields>[] | std.Slice<std.Tagged<std.DeepReadonly<ByteFields>, "api_ByteFields">>): number;
export declare function readField(read: (a0: std.Bytes, a1: std.Option<std.Bytes> | undefined) => number): number;
export declare function callPacket(make: () => Packet): number;
export declare function callParcel(make: () => Parcel): std.u64;
export declare function callBatch(make: (a0: number) => std.Result<PacketBatch | undefined, std.Str>): number;
export declare function returnPacket(make: Promise<Packet>): std.Call<number>;
export declare function nextPacket(packet: Packet): Packet;
export declare function fingerprint(hex: std.Str | std.StrRef): std.Result<Uint8Array<ArrayBuffer>, std.Str>;
export declare function dropped(): number;
export declare function bumpBoth(a: std.Ref<Tally>, b: std.Ref<Tally>): number;
export declare function offset(by: () => number, byData: number): number;
export declare function shift(by: () => number, cBy: number): number;
export declare function walk(steps: std.u64, visit: (a0: std.Ref<Cursor>) => std.u64): std.u64;
export declare function each(steps: number, visit: (a0: number) => void): number;
export declare function peek(tally: std.Ref<Tally>, peek: (a0: std.Ref<Tally>) => number): number;
export declare function len(payload: Uint8Array | std.Bytes | std.ReadonlyBytes): number;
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
export declare function byteLen(bytes: std.ReadonlyBytes): std.Call<number>;
export declare function certLen(cert: TlsCert): number;
export declare function certDer(cert: TlsCert): std.Bytes;
export declare function chainLen(chain: TlsCert[]): number;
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
export declare function offeredLen(alpns: Uint8Array[]): number;
export declare function joinWords(words: std.Str[]): std.Str;
export declare function resume(alpn: std.Str | std.StrRef, seconds: number): std.Result<TlsSession, std.Str>;
export declare function either(text: std.Str | undefined): number;
export declare function eitherLater(text: std.Str | undefined): std.Call<number>;
export declare function prefixed(payload: Uint8Array | std.Bytes | std.ReadonlyBytes, prefix: Uint8Array | std.Bytes | undefined): std.Bytes;
export declare function sumLists(a: Int32Array, b: Int32Array | undefined, c: Int32Array | undefined): number;
export declare function coordinates(point: Point | undefined): number;
export declare function chunks(bytes: Uint8Array | std.Bytes | std.ReadonlyBytes, size: number): Uint8Array<ArrayBuffer>[];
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
export declare function visitChunks(payload: Uint8Array | std.Bytes | std.ReadonlyBytes, size: number, visit: (a0: Uint8Array | undefined) => std.u64): BigUint64Array;
export declare function scanned(scan: Scan, payload: Uint8Array | std.Bytes): std.u64;
export declare function boxedFloats(items: Float64Array): Float64Array;
export declare function summed(points: Point[]): Point;
export declare function breadth(limits: LimitsDuration): std.Duration;
export declare function byteLimits(low: Uint8Array | std.Bytes, high: Uint8Array | std.Bytes): LimitsBytes;
export declare function joined(parts: readonly std.Bytes[] | std.Slice<std.Tagged<std.Bytes, "Bytes">>): std.Bytes;
export declare function firstOf(items: std.Slice<std.Tagged<std.Str, "String">>): std.Ref<std.Tagged<std.Str, "String">> | undefined;
export declare function readLen(reader: Uint8Array | std.Bytes | std.ReadonlyBytes): std.u64;
export declare function longest(words: std.Str[]): number;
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
export declare function excuse(note: Uint8Array | std.Bytes, entry: [std.Bytes, Refusal]): number;
export declare function relay(log: Log, refusals: Refusal[]): number;
export declare function refuse(reason: std.Str | std.StrRef): std.Result<number, Refusal>;
export declare function jam(n: number): std.Result<number, Fault>;
export declare function platform(): Platform;
export declare function pointerBits(platform: Platform): number;
export declare function sameLabelled(labelled: Labelled): Labelled;
export declare function placement(): Placement;
export declare function isFamily(family: Family): boolean;
export declare function wasmOnly(): number;
export declare function wasmTake(counter: Counter): std.Result<std.u64, Error_>;
export declare function wasmLog(log: Log): void;
export declare function boothCount(booth: Booth): std.u64;
export declare function page(): Page;
export declare function beats(beat: Beat): number;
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
export declare function sameUsize(v: number): number;
export declare function sameIsize(v: number): number;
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
export declare function measured(f: () => number): number;
export declare function negated(f: () => number): number;
export declare function lettered(f: () => std.Char): std.Char;
export declare function letteredSoon(local: Local | undefined, f: () => std.Char): std.Call<std.Char>;
export declare function letteredLater(local: Local | undefined, f: () => std.Char): std.Call<std.Char>;
export declare function letteredWithLocal(f: (a0: std.Ref<Local>) => std.Char): std.Call<std.Char>;
export declare function bumped(n: std.RefMut<std.Tagged<number, "u32">>, f: () => std.Char): std.Char;
export declare function stretched(stretch: Stretch): number;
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
export declare function keyLimits(keys: ({
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
})[]): ({
    start: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: std.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: std.u64;
    } | {
        readonly tag: "Unbounded";
    };
})[];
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
export declare function keyRanges(keys: ({
    start: number;
    end: number;
})[]): ({
    start: number;
    end: number;
})[];
export declare function keyBounds(keys: ({
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
})[]): ({
    readonly tag: "Included";
    readonly _0: std.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: std.u64;
} | {
    readonly tag: "Unbounded";
})[];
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
export declare function arrayU83AsRef(value: Uint8Array): std.OwnedRef<std.FixedArray<std.Tagged<number, "u8">, 3>>;
export declare function arrayU83AsMut(value: Uint8Array): std.OwnedRefMut<std.FixedArray<std.Tagged<number, "u8">, 3>>;
export declare function arrayU83CloneRef(self: std.Ref<std.FixedArray<std.Tagged<number, "u8">, 3>>): Uint8Array<ArrayBuffer>;
export declare function bytesAsRef(value: Uint8Array | std.Bytes): std.OwnedRef<std.Tagged<std.Bytes, "Bytes">>;
export declare function bytesCloneRef(self: std.Ref<std.Tagged<std.Bytes, "Bytes">>): std.Bytes;
export declare function hashSetPathEntryAsRef(value: PathEntry[]): std.OwnedRef<std.Tagged<PathEntry[], "api_hash_set_PathEntry">>;
export declare function optionReadingAsRef(value: Reading | undefined): std.OwnedRef<std.Tagged<Reading | undefined, "api_option_Reading">>;
export declare function optionReadingAsMut(value: Reading | undefined): std.OwnedRefMut<std.Tagged<Reading | undefined, "api_option_Reading">>;
export declare function optionReadingCloneRef(self: std.Ref<std.Tagged<Reading | undefined, "api_option_Reading">>): Reading | undefined;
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
export { URL$ as URL };

// rt.ts
import { Bytes, type Owned, type BytesRefMut, type OwnedReadonlyBytes, type OwnedRef, type OwnedRefMut, type OwnedSlice, type OwnedStrRef, type ReadonlyBytes, type Ref, type RefMut, type Slice, type SliceMut, type StrRefMut, type StrRef, type Call, type Duration, type f32, type f64, type i64, type i128, type IpAddr, type Ipv4Addr, type Ipv6Addr, type PathBuf, type Reader, type SocketAddr, type SocketAddrV4, type SocketAddrV6, type StaticBytes, type StaticStr, type Str, type u128, type u64, type Waker } from "@rust2/std";
declare const brand: unique symbol;
export declare function pathFrom(text: string): PathBuf;
export declare function pathText(path: PathBuf): string;
export interface Opaque<T extends string = string> {
    readonly [brand]: T;
}
export declare class Opaque<T extends string = string> {
    #private;
    private constructor();
}
export declare function opaqueMade(bytes: Uint8Array): Opaque;
export declare function itemsMap<K, V>(v: Map<K, V>): [K, V][];
export declare function itemsSet<T>(v: Set<T>): T[];
export declare function opaquePut(v: Opaque, n: number, p: number): void;
type Exports = Record<string, any>;
export declare let w: Exports;
export declare function dv(): DataView;
export declare function mem(): Uint8Array<ArrayBuffer>;
export type Addr = number;
export declare const s: {
    d: number;
};
export declare function abort(message: string): never;
export declare function enter(): number;
export declare function leave(mark: number): void;
export declare function alloc(size: number, align: number): number;
export declare function status(p: number, what: string): void;
export interface Handle<T extends string = string> extends Owned<Handle<T>> {
    readonly [brand]: T;
}
export type Kind = {
    readonly name: string;
    readonly free: string;
    readonly drop?: string;
};
export declare class Handle<T extends string = string> {
    readonly p: number;
    readonly k: Kind;
    h: number;
    closed: boolean;
    readonly owned: boolean;
    readonly checked: boolean;
    n: number;
    readonly g: number;
    constructor(p: number, k: Kind, owned: boolean);
    evict(): void;
    hold(): number;
    release(): void;
    free(): void;
    [Symbol.dispose](): void;
}
export declare function hold(handle: Handle<any>): number;
export declare function holdOr(handle: Handle<any> | undefined): number;
export declare function lentHandle<T extends string>(p: number, k: Kind): Handle<T>;
export declare function put8(p: number, v: number): void;
export declare function put16(p: number, v: number): void;
export declare function put32(p: number, v: number): void;
export declare function f32Get(p: number): f32;
export declare function f32Put(p: number, v: f32): void;
export declare function f64Get(p: number): f64;
export declare function f64Put(p: number, v: f64): void;
export declare function u64Get(p: number): u64;
export declare function i64Get(p: number): i64;
export declare function u64Put(p: number, v: u64): void;
export declare function i64Put(p: number, v: i64): void;
export declare function u128Get(p: number): u128;
export declare function u128Put(p: number, v: u128): void;
export declare function i128Get(p: number): i128;
export declare function i128Put(p: number, v: i128): void;
export declare function items<T>(v: readonly T[]): readonly T[];
export declare function typedBytes(v: unknown, kind: string, size: number): Uint8Array;
export declare function encoded(text: string): Uint8Array;
export declare function putStr(dst: number, text: Str): void;
export declare function putStaticStr(dst: number, text: StaticStr): void;
export declare function putStaticBytes(dst: number, bytes: StaticBytes): void;
export declare function putBytes(dst: number, data: Uint8Array | Bytes, share?: boolean): void;
export declare function shareAll(): void;
export declare function putNone(dst: number): void;
export declare function isNone(p: number): boolean;
export declare function bytesLent(p: number): Uint8Array<ArrayBuffer>;
export declare function strLent(p: number): Str;
export declare function bytes_(p: number): Uint8Array<ArrayBuffer>;
export declare function refPut(p: number, v: unknown, mut: boolean, tag: string, kind?: Kind): void;
export declare function viewPutBytes(p: number, offset: number, v: Uint8Array | Bytes | ReadonlyBytes): void;
export declare function viewPutStr(p: number, offset: number, v: Str | StrRef): void;
export declare function viewPutRef(p: number, offset: number, v: unknown, tag: string): boolean;
export declare function refGet<T>(p: number, tag: string, keep?: unknown): Ref<T>;
export declare function refGetOr<T>(p: number, tag: string, keep?: unknown): Ref<T> | undefined;
export declare function refMutGet<T>(p: number, tag: string, keep?: unknown): RefMut<T>;
export declare function refMutGetOr<T>(p: number, tag: string, keep?: unknown): RefMut<T> | undefined;
export declare function sliceGet<T>(p: number, tag: string, keep?: unknown): Slice<T>;
export declare function sliceGetOr<T>(p: number, tag: string, keep?: unknown): Slice<T> | undefined;
export declare function sliceMutGet<T>(p: number, tag: string, keep?: unknown): SliceMut<T>;
export declare function sliceMutGetOr<T>(p: number, tag: string, keep?: unknown): SliceMut<T> | undefined;
export declare function bytesRefGet(p: number, keep?: unknown): ReadonlyBytes;
export declare function bytesRefGetOr(p: number, keep?: unknown): ReadonlyBytes | undefined;
export declare function strRefGet(p: number, keep?: unknown): StrRef;
export declare function strRefGetOr(p: number, keep?: unknown): StrRef | undefined;
export declare function bytesRefMutGet(p: number, keep?: unknown): BytesRefMut;
export declare function bytesRefMutGetOr(p: number, keep?: unknown): BytesRefMut | undefined;
export declare function strRefMutGet(p: number, keep?: unknown): StrRefMut;
export declare function strRefMutGetOr(p: number, keep?: unknown): StrRefMut | undefined;
export declare function ownedRefGet<T>(p: number, free: string, tag: string, len?: number): OwnedRef<T>;
export declare function ownedRefMutGet<T>(p: number, free: string, tag: string, len?: number): OwnedRefMut<T>;
export declare function ownedSliceGet<T>(p: number, free: string, tag: string, len: number): OwnedSlice<T>;
export declare function bufAsRef(data: Uint8Array | Bytes): OwnedReadonlyBytes;
export declare function strAsRef(text: Str): OwnedStrRef;
export declare function returnedBytes(p: number): Bytes;
export declare function str(p: number): Str;
export declare function text(p: number): string;
export declare function copied(dst: number, text: Str): void;
export declare function copiedBytes(dst: number, data: Uint8Array | Bytes): void;
export declare function arrayPut(p: number, data: Uint8Array, n: number): void;
export declare function pathBytes(path: PathBuf): Uint8Array;
export declare function durationGet(p: number): Duration;
export declare function durationPut(p: number, v: Duration): void;
export declare function ipv4Get(p: number): Ipv4Addr;
export declare function ipv4Put(p: number, v: Ipv4Addr): void;
export declare function ipv6Get(p: number): Ipv6Addr;
export declare function ipv6Put(p: number, v: Ipv6Addr): void;
export declare function ipGet(p: number): IpAddr;
export declare function ipPut(p: number, v: IpAddr): void;
export declare function socketV4Get(p: number): SocketAddrV4;
export declare function socketV4Put(p: number, v: SocketAddrV4): void;
export declare function socketV6Get(p: number): SocketAddrV6;
export declare function socketV6Put(p: number, v: SocketAddrV6): void;
export declare function socketGet(p: number): SocketAddr;
export declare function socketPut(p: number, v: SocketAddr): void;
export declare function give(value: unknown, drop?: () => void): number;
export declare function dropToken(t: number): void;
export declare function jsTake<T>(t: number): T;
export declare function onTokenUnload(t: number, unload: () => void): void;
export declare function giveUnload(value: unknown, unload: () => void): number;
export declare function isInstance(v: unknown, name: string): boolean;
export declare function jsCheck<T>(v: T, name: string): T;
export declare function textAt(p: Addr, len: number): string;
export declare function cancelLater(promise: Promise<unknown>): void;
export declare function generation(): number;
export declare function alive(g: number): boolean;
export declare function callIn(g: number, f: Addr, data: Addr): void;
export declare function callbackPut(p: number, vtable: Addr, value: {
    close?(): void;
}): void;
export declare function lend(value: unknown): number;
export declare function find<T>(t: number): T;
type Fns = {
    readonly wake: Addr;
    readonly wakerDrop: Addr;
    readonly free: Addr;
    readonly poll: Addr;
    readonly read: Addr;
    readonly seek: Addr;
    readonly valuePoll: Addr;
};
export declare let fn: Fns;
export declare function out<T>(what: string, f: () => T): T;
export declare function wakerOf(dst: number, wake: () => void): void;
export declare function wakerGet(p: number): Waker;
type Foreign = {
    given: boolean;
    done: boolean;
    failed: unknown;
    wake: Addr;
    drop: Addr;
    data: Addr;
    call?: Call<unknown>;
    payload: boolean;
    rejected: boolean;
    settled: unknown;
    set: ((slot: Addr, value: unknown) => void) | undefined;
    g: number;
};
export declare function futurePrepare(promise: Promise<unknown>, payload?: boolean, set?: (slot: Addr, value: unknown) => void): Foreign;
export declare function futurePut(dst: number, f: Foreign): void;
export declare function futureOf(dst: number, promise: Promise<unknown>): void;
export declare function payloadGet(p: number): unknown;
export declare function readyWith<T>(value: () => T): Call<T>;
export declare function readerOf(dst: number, reader: Reader): void;
export declare function pending<T>(f: number, poll: (f: number, waker: number) => [boolean, T], free: string): Call<T>;
export declare function on(mask: bigint, name: string): void;
export type Source = WebAssembly.Module | BufferSource | Response | PromiseLike<Response> | URL;
export type Glue = {
    readonly prefix: string;
    readonly space: string;
    readonly file: string;
    readonly contract: bigint;
    readonly glue: bigint;
    readonly stdAbi: number;
    readonly targets: readonly number[];
    readonly imports: Record<string, (...args: never[]) => unknown>;
    readonly host: Readonly<Record<string, Readonly<Record<string, (...args: never[]) => unknown>>>>;
    readonly holders: Readonly<Record<string, string>>;
};
export declare function load(source: Source, glue: Glue): Promise<void>;
export declare function unload(): void;
export {};
