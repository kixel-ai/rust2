// AnnounceAnnounce.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { OriginRouteInfo } from "./OriginRouteInfo.ts";
import type { Path } from "./Path.ts";
export type AnnounceAnnounce = rt.Handle<"AnnounceAnnounce">;
export declare function debug(self: std.Ref<AnnounceAnnounce>): string;
export declare function clone(self: std.Ref<AnnounceAnnounce>): AnnounceAnnounce;
export declare function prefixGet(self: std.Ref<AnnounceAnnounce>): std.Ref<Path>;
export declare function prefixSet(self: std.RefMut<AnnounceAnnounce>, value: Path): void;
export declare function routeGet(self: std.Ref<AnnounceAnnounce>): std.Ref<OriginRouteInfo>;
export declare function routeSet(self: std.RefMut<AnnounceAnnounce>, value: OriginRouteInfo): void;

// AnnounceConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AnnounceEvent } from "./AnnounceEvent.ts";
import type { Error_ } from "./Error_.ts";
import type { Path } from "./Path.ts";
export type AnnounceConsumer = rt.Handle<"AnnounceConsumer">;
export declare function next(self: std.RefMut<AnnounceConsumer>): std.Call<AnnounceEvent | undefined>;
export declare function tryNext(self: std.RefMut<AnnounceConsumer>): AnnounceEvent | undefined;
export declare function isClosed(self: std.Ref<AnnounceConsumer>): boolean;
export declare function pollSynced(self: std.Ref<AnnounceConsumer>): std.Call<void>;
export declare function root(self: std.Ref<AnnounceConsumer>): std.Ref<Path>;
export declare function absolute(self: std.Ref<AnnounceConsumer>, prefix: std.Str): std.Result<Path, Error_>;
export declare function values(self: std.RefMut<AnnounceConsumer>): std.Stream<AnnounceEvent>;

// AnnounceEvent.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type AnnounceEvent = rt.Handle<"AnnounceEvent">;
export declare function debug(self: std.Ref<AnnounceEvent>): string;
export declare function clone(self: std.Ref<AnnounceEvent>): AnnounceEvent;

// AuthCredential.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthWatch } from "./AuthWatch.ts";
import type { Error_ } from "./Error_.ts";
export type AuthCredential = rt.Handle<"AuthCredential">;
export declare function debug(self: std.Ref<AuthCredential>): string;
export declare function clone(self: std.Ref<AuthCredential>): AuthCredential;
export declare function eq(a: std.Ref<AuthCredential>, b: std.Ref<AuthCredential>): boolean;
export declare function grant(self: std.Ref<AuthCredential>): AuthWatch;
export declare function closed(self: std.Ref<AuthCredential>): std.Call<Error_>;
export declare function answered(self: std.Ref<AuthCredential>): std.Call<std.Result<undefined, Error_>>;

// AuthGrant.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { Prefixes } from "./Prefixes.ts";
export type AuthGrant = rt.Handle<"AuthGrant">;
export declare function debug(self: std.Ref<AuthGrant>): string;
export declare function clone(self: std.Ref<AuthGrant>): AuthGrant;
export declare function eq(a: std.Ref<AuthGrant>, b: std.Ref<AuthGrant>): boolean;
export declare function default$(): AuthGrant;
export declare function publishGet(self: std.Ref<AuthGrant>): std.Ref<Prefixes>;
export declare function publishSet(self: std.RefMut<AuthGrant>, value: Prefixes): void;
export declare function subscribeGet(self: std.Ref<AuthGrant>): std.Ref<Prefixes>;
export declare function subscribeSet(self: std.RefMut<AuthGrant>, value: Prefixes): void;
export declare function expiresGet(self: std.Ref<AuthGrant>): ClockWall | undefined;
export declare function expiresSet(self: std.RefMut<AuthGrant>, value: ClockWall | undefined): void;
export declare function all(): AuthGrant;
export { default$ as default };

// AuthHandle.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthCredential } from "./AuthCredential.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthWatch } from "./AuthWatch.ts";
import type { Error_ } from "./Error_.ts";
export type AuthHandle = rt.Handle<"AuthHandle">;
export declare function clone(self: std.Ref<AuthHandle>): AuthHandle;
export declare function default$(): AuthHandle;
export declare function new$(): AuthHandle;
export declare function grant(self: std.Ref<AuthHandle>): AuthWatch;
export declare function add(self: std.Ref<AuthHandle>, token: Uint8Array | std.Bytes): std.Result<AuthCredential, Error_>;
export declare function authorize(self: std.Ref<AuthHandle>, grant: std.Ref<AuthGrant>): void;
export declare function abort(self: std.Ref<AuthHandle>, err: Error_): void;
export { default$ as default, new$ as new };

// AuthIssued.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthGrant } from "./AuthGrant.ts";
import type { Error_ } from "./Error_.ts";
import type { SessionError } from "./SessionError.ts";
export type AuthIssued = rt.Handle<"AuthIssued">;
export declare function update(self: std.Ref<AuthIssued>, grant: AuthGrant): void;
export declare function revoke(self: AuthIssued, code: SessionError, reason: std.Str): void;
export declare function closed(self: std.Ref<AuthIssued>): std.Call<Error_>;

// AuthRequest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthIssued } from "./AuthIssued.ts";
import type { Error_ } from "./Error_.ts";
import type { SessionError } from "./SessionError.ts";
export type AuthRequest = rt.Handle<"AuthRequest">;
export declare function token(self: std.Ref<AuthRequest>): std.ReadonlyBytes;
export declare function closed(self: std.Ref<AuthRequest>): std.Call<Error_>;
export declare function accept(self: AuthRequest, grant: AuthGrant): AuthIssued;
export declare function reject(self: AuthRequest, code: SessionError, reason: std.Str): void;

// AuthRequests.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthRequest } from "./AuthRequest.ts";
export type AuthRequests = rt.Handle<"AuthRequests">;
export declare function next(self: std.RefMut<AuthRequests>): std.Call<AuthRequest | undefined>;
export declare function values(self: std.RefMut<AuthRequests>): std.Stream<AuthRequest>;

// AuthWatch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthGrant } from "./AuthGrant.ts";
import type { Error_ } from "./Error_.ts";
export type AuthWatch = rt.Handle<"AuthWatch">;
export declare function peek(self: std.Ref<AuthWatch>): AuthGrant | undefined;
export declare function changed(self: std.RefMut<AuthWatch>): std.Call<std.Result<AuthGrant | undefined, Error_>>;

// BandwidthAllocator.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthReservation } from "./BandwidthReservation.ts";
import type { TrackDemand } from "./TrackDemand.ts";
export type BandwidthAllocator = rt.Handle<"BandwidthAllocator">;
export declare function debug(self: std.Ref<BandwidthAllocator>): string;
export declare function clone(self: std.Ref<BandwidthAllocator>): BandwidthAllocator;
export declare function default$(): BandwidthAllocator;
export declare function new$(estimate: BandwidthConsumer): BandwidthAllocator;
export declare function setTarget(self: std.Ref<BandwidthAllocator>, target: BandwidthRate | undefined): void;
export declare function unlimited(): BandwidthAllocator;
export declare function reserve(self: std.Ref<BandwidthAllocator>, track: std.Ref<TrackDemand>, max: BandwidthRate): BandwidthReservation;
export { default$ as default, new$ as new };

// BandwidthCap.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type BandwidthCap = rt.Handle<"BandwidthCap">;
export declare function debug(self: BandwidthCap): string;
export declare function clone(self: BandwidthCap): BandwidthCap;
export declare function eq(a: BandwidthCap, b: BandwidthCap): boolean;
export declare function rateGet(self: BandwidthCap): BandwidthRate;
export declare function rateSet(self: BandwidthCap, value: BandwidthRate): void;
export declare function burstGet(self: BandwidthCap): std.Duration;
export declare function burstSet(self: BandwidthCap, value: std.Duration): void;
export declare function DEFAULT_BURST(): std.Duration;
export declare function new$(rate: BandwidthRate): BandwidthCap;
export declare function withBurst(self: BandwidthCap, burst: std.Duration): BandwidthCap;
export { new$ as new };

// BandwidthConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthConsumer = rt.Handle<"BandwidthConsumer">;
export declare function clone(self: std.Ref<BandwidthConsumer>): BandwidthConsumer;
export declare function peek(self: std.Ref<BandwidthConsumer>): BandwidthRate | undefined;
export declare function probed(self: std.Ref<BandwidthConsumer>): boolean;
export declare function changed(self: std.RefMut<BandwidthConsumer>): std.Call<std.Result<BandwidthRate | undefined, Error_>>;

// BandwidthDemand.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type BandwidthDemand = rt.Handle<"BandwidthDemand">;
export declare function clone(self: std.Ref<BandwidthDemand>): BandwidthDemand;
export declare function wanted(self: std.Ref<BandwidthDemand>): boolean;
export declare function wantedChanged(self: std.RefMut<BandwidthDemand>): std.Call<std.Result<boolean, Error_>>;

// BandwidthLimit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthCap } from "./BandwidthCap.ts";
export type BandwidthLimit = rt.Handle<"BandwidthLimit">;
export declare function debug(self: std.Ref<BandwidthLimit>): string;
export declare function clone(self: std.Ref<BandwidthLimit>): BandwidthLimit;
export declare function default$(): BandwidthLimit;
export declare function new$(cap: BandwidthCap | undefined): BandwidthLimit;
export declare function set(self: std.Ref<BandwidthLimit>, cap: BandwidthCap | undefined): void;
export declare function get(self: std.RefMut<BandwidthLimit>): BandwidthCap | undefined;
export declare function changed(self: std.RefMut<BandwidthLimit>): std.Call<BandwidthCap | undefined>;
export { default$ as default, new$ as new };

// BandwidthProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthDemand } from "./BandwidthDemand.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthWeak } from "./BandwidthWeak.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthProducer = rt.Handle<"BandwidthProducer">;
export declare function clone(self: std.Ref<BandwidthProducer>): BandwidthProducer;
export declare function default$(): BandwidthProducer;
export declare function new$(): BandwidthProducer;
export declare function set(self: std.Ref<BandwidthProducer>, bitrate: BandwidthRate | undefined): std.Result<undefined, Error_>;
export declare function consume(self: std.Ref<BandwidthProducer>): BandwidthConsumer;
export declare function weak(self: std.Ref<BandwidthProducer>): BandwidthWeak;
export declare function demand(self: std.Ref<BandwidthProducer>): BandwidthDemand;
export { default$ as default, new$ as new };

// BandwidthRate.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type BandwidthRate = rt.Opaque<"BandwidthRate">;
export declare function debug(self: BandwidthRate): string;
export declare function eq(a: BandwidthRate, b: BandwidthRate): boolean;
export declare function hash(self: BandwidthRate): std.u64;
export declare function partialCmp(a: BandwidthRate, b: BandwidthRate): number | undefined;
export declare function cmp(a: BandwidthRate, b: BandwidthRate): number;
export declare function default$(): BandwidthRate;
export declare function ZERO(): BandwidthRate;
export declare function fromBps(bps: std.u64): BandwidthRate;
export declare function fromKbps(kbps: std.u64): BandwidthRate;
export declare function fromMbps(mbps: std.u64): BandwidthRate;
export declare function asBps(self: BandwidthRate): std.u64;
export declare function scaled(self: BandwidthRate, factor: std.f64): BandwidthRate;
export declare function absDiff(self: BandwidthRate, other: BandwidthRate): BandwidthRate;
export { default$ as default };

// BandwidthReservation.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type BandwidthReservation = rt.Handle<"BandwidthReservation">;
export declare function rate(self: std.Ref<BandwidthReservation>): BandwidthRate | undefined;
export declare function consume(self: std.Ref<BandwidthReservation>): BandwidthConsumer;
export declare function update(self: std.Ref<BandwidthReservation>, max: BandwidthRate): void;

// BandwidthViewer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthViewer = rt.Handle<"BandwidthViewer">;
export declare function rate(self: std.Ref<BandwidthViewer>): BandwidthRate | undefined;
export declare function consume(self: std.Ref<BandwidthViewer>): BandwidthConsumer;
export declare function update(self: std.Ref<BandwidthViewer>, max: BandwidthRate): std.Result<undefined, Error_>;

// BandwidthViewers.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthViewer } from "./BandwidthViewer.ts";
import type { BandwidthWeak } from "./BandwidthWeak.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthViewers = rt.Handle<"BandwidthViewers">;
export declare function debug(self: std.Ref<BandwidthViewers>): string;
export declare function clone(self: std.Ref<BandwidthViewers>): BandwidthViewers;
export declare function default$(): BandwidthViewers;
export declare function MAX_TARGET(): BandwidthRate;
export declare function new$(estimate: BandwidthWeak): BandwidthViewers;
export declare function watch(self: std.Ref<BandwidthViewers>, max: BandwidthRate): std.Result<BandwidthViewer, Error_>;
export declare function setTarget(self: std.Ref<BandwidthViewers>, target: BandwidthRate | undefined): std.Result<undefined, Error_>;
export { default$ as default, new$ as new };

// BandwidthWeak.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
export type BandwidthWeak = rt.Handle<"BandwidthWeak">;
export declare function clone(self: std.Ref<BandwidthWeak>): BandwidthWeak;
export declare function consume(self: std.Ref<BandwidthWeak>): BandwidthConsumer;

// BroadcastConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { BroadcastTracks } from "./BroadcastTracks.ts";
import type { DatagramConsumer } from "./DatagramConsumer.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaConsumer } from "./MetaConsumer.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
export type BroadcastConsumer = rt.Handle<"BroadcastConsumer">;
export declare function clone(self: std.Ref<BroadcastConsumer>): BroadcastConsumer;
export declare function tracks(self: std.Ref<BroadcastConsumer>): std.Result<BroadcastTracks, Error_>;
export declare function info(self: std.Ref<BroadcastConsumer>): std.Ref<BroadcastInfo>;
export declare function track(self: std.Ref<BroadcastConsumer>, name: std.Str | std.StrRef): std.Result<TrackConsumer, Error_>;
export declare function meta(self: std.Ref<BroadcastConsumer>, name: std.Str | std.StrRef): std.Result<MetaConsumer, Error_>;
export declare function datagrams(self: std.Ref<BroadcastConsumer>, name: std.Str | std.StrRef): std.Result<DatagramConsumer, Error_>;
export declare function isClosed(self: std.Ref<BroadcastConsumer>): boolean;
export declare function closed(self: std.Ref<BroadcastConsumer>): std.Call<void>;
export declare function isClone(self: std.Ref<BroadcastConsumer>, other: std.Ref<BroadcastConsumer>): boolean;

// BroadcastDatagramRequests.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { DatagramRequest } from "./DatagramRequest.ts";
import type { Error_ } from "./Error_.ts";
export type BroadcastDatagramRequests = rt.Handle<"BroadcastDatagramRequests">;
export declare function clone(self: std.Ref<BroadcastDatagramRequests>): BroadcastDatagramRequests;
export declare function requested(self: std.RefMut<BroadcastDatagramRequests>): std.Call<std.Result<DatagramRequest, Error_>>;

// BroadcastDemand.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type BroadcastDemand = rt.Handle<"BroadcastDemand">;
export declare function clone(self: std.Ref<BroadcastDemand>): BroadcastDemand;
export declare function wanted(self: std.Ref<BroadcastDemand>): boolean;
export declare function wantedChanged(self: std.RefMut<BroadcastDemand>): std.Call<std.Result<boolean, Error_>>;

// BroadcastInfo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { CachePool } from "./CachePool.ts";
import type { Identity } from "./Identity.ts";
import type { Path } from "./Path.ts";
export type BroadcastInfo = rt.Handle<"BroadcastInfo">;
export declare function debug(self: std.Ref<BroadcastInfo>): string;
export declare function clone(self: std.Ref<BroadcastInfo>): BroadcastInfo;
export declare function default$(): BroadcastInfo;
export declare function poolGet(self: std.Ref<BroadcastInfo>): std.Ref<CachePool>;
export declare function poolSet(self: std.RefMut<BroadcastInfo>, value: CachePool): void;
export declare function cacheDurationGet(self: std.Ref<BroadcastInfo>): std.Duration | undefined;
export declare function cacheDurationSet(self: std.RefMut<BroadcastInfo>, value: std.Duration | undefined): void;
export declare function pathGet(self: std.Ref<BroadcastInfo>): std.Ref<Path>;
export declare function pathSet(self: std.RefMut<BroadcastInfo>, value: Path): void;
export declare function identityGet(self: std.Ref<BroadcastInfo>): std.Ref<std.Tagged<Identity | undefined, "moq_option_Identity">>;
export declare function identitySet(self: std.RefMut<BroadcastInfo>, value: Identity | undefined): void;
export declare function new$(): BroadcastInfo;
export declare function produce(self: BroadcastInfo): BroadcastProducer;
export { default$ as default, new$ as new };

// BroadcastKind.ts
export type BroadcastKind = "Track" | "Datagrams";
export declare function debug(self: BroadcastKind): string;

// BroadcastLister.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastKind } from "./BroadcastKind.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type BroadcastLister = rt.Handle<"BroadcastLister">;
export declare function pollWanted(self: std.Ref<BroadcastLister>): std.Call<std.Result<undefined, Error_>>;
export declare function pollUnwanted(self: std.Ref<BroadcastLister>): std.Call<std.Result<undefined, Error_>>;
export declare function add(self: std.Ref<BroadcastLister>, name: std.Str | std.StrRef, info: TrackInfo): std.Result<undefined, Error_>;
export declare function remove(self: std.Ref<BroadcastLister>, kind: BroadcastKind, name: std.Str | std.StrRef): std.Result<undefined, Error_>;
export declare function finish(self: std.Ref<BroadcastLister>, kind: BroadcastKind, name: std.Str | std.StrRef): std.Result<undefined, Error_>;
export declare function synced(self: std.Ref<BroadcastLister>): void;
export declare function clear(self: std.Ref<BroadcastLister>): void;
export declare function end(self: std.Ref<BroadcastLister>): void;
export declare function abort(self: std.Ref<BroadcastLister>, err: Error_): void;

// BroadcastProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastDemand } from "./BroadcastDemand.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { BroadcastRequests } from "./BroadcastRequests.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { DatagramProducer } from "./DatagramProducer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequest } from "./TrackRequest.ts";
export type BroadcastProducer = rt.Handle<"BroadcastProducer">;
export declare function clone(self: std.Ref<BroadcastProducer>): BroadcastProducer;
export declare function new$(info: BroadcastInfo): BroadcastProducer;
export declare function info(self: std.Ref<BroadcastProducer>): std.Ref<BroadcastInfo>;
export declare function demand(self: std.Ref<BroadcastProducer>): BroadcastDemand;
export declare function createTrack(self: std.Ref<BroadcastProducer>, name: std.Str | std.StrRef, info: TrackInfo | undefined): TrackProducer | undefined;
export declare function createDatagrams(self: std.Ref<BroadcastProducer>, name: std.Str | std.StrRef, info: DatagramInfo): DatagramProducer | undefined;
export declare function reserveTrack(self: std.Ref<BroadcastProducer>, name: std.Str | std.StrRef): TrackRequest | undefined;
export declare function reserveUnlistedTrack(self: std.Ref<BroadcastProducer>, name: std.Str | std.StrRef): TrackRequest | undefined;
export declare function uniqueTrack(self: std.Ref<BroadcastProducer>, suffix: std.Str | std.StrRef, info: TrackInfo | undefined): TrackProducer;
export declare function uniqueName(self: std.Ref<BroadcastProducer>, suffix: std.Str | std.StrRef): std.Str;
export declare function requests(self: std.Ref<BroadcastProducer>): BroadcastRequests;
export declare function consume(self: std.Ref<BroadcastProducer>): BroadcastConsumer;
export declare function close(self: std.Ref<BroadcastProducer>): void;
export declare function isClone(self: std.Ref<BroadcastProducer>, other: std.Ref<BroadcastProducer>): boolean;
export { new$ as new };

// BroadcastRequests.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastDatagramRequests } from "./BroadcastDatagramRequests.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { BroadcastLister } from "./BroadcastLister.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackRequest } from "./TrackRequest.ts";
export type BroadcastRequests = rt.Handle<"BroadcastRequests">;
export declare function clone(self: std.Ref<BroadcastRequests>): BroadcastRequests;
export declare function info(self: std.Ref<BroadcastRequests>): std.Ref<BroadcastInfo>;
export declare function requestedTrack(self: std.RefMut<BroadcastRequests>): std.Call<std.Result<TrackRequest, Error_>>;
export declare function consume(self: std.Ref<BroadcastRequests>): BroadcastConsumer;
export declare function datagrams(self: std.Ref<BroadcastRequests>): BroadcastDatagramRequests;
export declare function lister(self: std.Ref<BroadcastRequests>): std.Result<BroadcastLister, Error_>;
export declare function closed(self: std.Ref<BroadcastRequests>): std.Call<void>;
export declare function isClone(self: std.Ref<BroadcastRequests>, other: std.Ref<BroadcastRequests>): boolean;

// BroadcastTracks.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastTracksEvent } from "./BroadcastTracksEvent.ts";
import type { Error_ } from "./Error_.ts";
export type BroadcastTracks = rt.Handle<"BroadcastTracks">;
export declare function next(self: std.RefMut<BroadcastTracks>): std.Call<std.Result<BroadcastTracksEvent | undefined, Error_>>;
export declare function broadcast(self: std.Ref<BroadcastTracks>): std.Ref<BroadcastConsumer>;
export declare function values(self: std.RefMut<BroadcastTracks>): std.Stream<std.Result<BroadcastTracksEvent, Error_>>;

// BroadcastTracksEvent.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type BroadcastTracksEvent = rt.Handle<"BroadcastTracksEvent">;
export declare function debug(self: std.Ref<BroadcastTracksEvent>): string;
export declare function clone(self: std.Ref<BroadcastTracksEvent>): BroadcastTracksEvent;

// CacheConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type CacheConfig = rt.Handle<"CacheConfig">;
export declare function debug(self: std.Ref<CacheConfig>): string;
export declare function clone(self: std.Ref<CacheConfig>): CacheConfig;
export declare function default$(): CacheConfig;
export declare function withCapacity(self: CacheConfig, capacity: std.u64 | undefined): CacheConfig;
export declare function withExpiry(self: CacheConfig, expiry: std.Duration | undefined): CacheConfig;
export { default$ as default };

// CachePool.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { CacheConfig } from "./CacheConfig.ts";
import type { CachePoolWeak } from "./CachePoolWeak.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Waiter } from "./Waiter.ts";
export type CachePool = rt.Handle<"CachePool">;
export declare function debug(self: std.Ref<CachePool>): string;
export declare function clone(self: std.Ref<CachePool>): CachePool;
export declare function default$(): CachePool;
export declare function new$(config: CacheConfig): CachePool;
export declare function unbounded(): CachePool;
export declare function capacity(self: std.Ref<CachePool>): std.u64 | undefined;
export declare function used(self: std.Ref<CachePool>): std.u64;
export declare function pinned(self: std.Ref<CachePool>): std.u64;
export declare function resize(self: std.Ref<CachePool>, capacity: std.u64 | undefined): void;
export declare function expiry(self: std.Ref<CachePool>): std.Duration | undefined;
export declare function poll(self: std.Ref<CachePool>, now: ClockInstant, waiter: std.Ref<Waiter>): ClockInstant | undefined;
export declare function downgrade(self: std.Ref<CachePool>): CachePoolWeak;
export { default$ as default, new$ as new };

// CachePoolWeak.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { CachePool } from "./CachePool.ts";
export type CachePoolWeak = rt.Handle<"CachePoolWeak">;
export declare function debug(self: std.Ref<CachePoolWeak>): string;
export declare function clone(self: std.Ref<CachePoolWeak>): CachePoolWeak;
export declare function upgrade(self: std.Ref<CachePoolWeak>): CachePool | undefined;

// Client.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthHandle } from "./AuthHandle.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthViewers } from "./BandwidthViewers.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Driver } from "./Driver.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Session } from "./Session.ts";
import type { SessionLimits } from "./SessionLimits.ts";
import type { SetupToken } from "./SetupToken.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { TransportMemorySession } from "./TransportMemorySession.ts";
import type { Url } from "./Url.ts";
import type { Versions } from "./Versions.ts";
export type Client = rt.Handle<"Client">;
export declare function clone(self: std.Ref<Client>): Client;
export declare function default$(): Client;
export declare function new$(): Client;
export declare function withPublisherProducer(self: Client, publish: std.Ref<OriginProducer>): Client;
export declare function withPublisherConsumer(self: Client, publish: std.Ref<OriginConsumer>): Client;
export declare function withSubscriber(self: Client, subscribe: OriginProducer): Client;
export declare function withStats(self: Client, stats: StatsSession): Client;
export declare function withLimits(self: Client, limits: SessionLimits): Client;
export declare function withAllocator(self: Client, allocator: BandwidthAllocator): Client;
export declare function withViewers(self: Client, viewers: BandwidthViewers): Client;
export declare function withVersions(self: Client, versions: Versions): Client;
export declare function withUrl(self: Client, url: Url): Client;
export declare function url(self: std.Ref<Client>): std.Ref<Url> | undefined;
export declare function withToken(self: Client, token: SetupToken): Client;
export declare function withAuth(self: Client, auth: AuthHandle): Client;
export declare function withImplementation(self: Client, implementation: std.Str): Client;
export declare function withCost(self: Client, cost: OriginCost): Client;
export declare function withPeerNode(self: Client, node: std.NonZero<std.u64>): Client;
export declare function connectSession(self: std.Ref<Client>, now: ClockInstant, session: TransportMemorySession): std.Call<std.Result<[Session, Driver], Error_>>;
export { default$ as default, new$ as new };

// ClockClock.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockClock = rt.Handle<"ClockClock">;
export declare function debug(self: std.Ref<ClockClock>): string;
export declare function clone(self: std.Ref<ClockClock>): ClockClock;
export declare function eq(a: std.Ref<ClockClock>, b: std.Ref<ClockClock>): boolean;
export declare function current(): ClockClock;
export declare function now(self: std.Ref<ClockClock>): ClockInstant;
export declare function wall(self: std.Ref<ClockClock>): ClockWall;
export declare function suspended(self: std.Ref<ClockClock>): std.Duration;

// ClockDeadline.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockDeadlines } from "./ClockDeadlines.ts";
import type { ClockInstant } from "./ClockInstant.ts";
export type ClockDeadline = rt.Handle<"ClockDeadline">;
export declare function debug(self: std.Ref<ClockDeadline>): string;
export declare function new$(deadlines: std.Ref<ClockDeadlines>): ClockDeadline;
export declare function after(deadlines: std.Ref<ClockDeadlines>, duration: std.Duration): ClockDeadline;
export declare function set(self: std.RefMut<ClockDeadline>, at: ClockInstant | undefined): void;
export declare function deadline(self: std.Ref<ClockDeadline>): ClockInstant | undefined;
export declare function poll(self: std.RefMut<ClockDeadline>): std.Call<void>;
export { new$ as new };

// ClockDeadlines.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockEntered } from "./ClockEntered.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Waiter } from "./Waiter.ts";
export type ClockDeadlines = rt.Handle<"ClockDeadlines">;
export declare function clone(self: std.Ref<ClockDeadlines>): ClockDeadlines;
export declare function new$(now: ClockInstant): ClockDeadlines;
export declare function advance(self: std.Ref<ClockDeadlines>, now: ClockInstant): void;
export declare function park(self: std.Ref<ClockDeadlines>, waiter: std.Ref<Waiter>): ClockInstant | undefined;
export declare function next(self: std.Ref<ClockDeadlines>): ClockInstant | undefined;
export declare function now(self: std.Ref<ClockDeadlines>): ClockInstant;
export declare function enter(self: std.Ref<ClockDeadlines>): ClockEntered;
export { new$ as new };

// ClockElapsed.ts
import * as rt from "./rt.ts";
export type ClockElapsed = rt.Opaque<"ClockElapsed">;
export declare function toString(self: ClockElapsed): string;
export declare function debug(self: ClockElapsed): string;
export declare function eq(a: ClockElapsed, b: ClockElapsed): boolean;

// ClockEntered.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ClockEntered = rt.Handle<"ClockEntered">;
export declare function debug(self: std.Ref<ClockEntered>): string;

// ClockInstant.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Instant } from "./Instant.ts";
export type ClockInstant = rt.Opaque<"ClockInstant">;
export declare function debug(self: ClockInstant): string;
export declare function eq(a: ClockInstant, b: ClockInstant): boolean;
export declare function hash(self: ClockInstant): std.u64;
export declare function partialCmp(a: ClockInstant, b: ClockInstant): number | undefined;
export declare function cmp(a: ClockInstant, b: ClockInstant): number;
export declare function ZERO(): ClockInstant;
export declare function now(): ClockInstant;
export declare function elapsed(self: ClockInstant): std.Duration;
export declare function durationSince(self: ClockInstant, earlier: ClockInstant): std.Duration;
export declare function checkedDurationSince(self: ClockInstant, earlier: ClockInstant): std.Duration | undefined;
export declare function saturatingDurationSince(self: ClockInstant, earlier: ClockInstant): std.Duration;
export declare function checkedAdd(self: ClockInstant, duration: std.Duration): ClockInstant | undefined;
export declare function checkedSub(self: ClockInstant, duration: std.Duration): ClockInstant | undefined;
export declare function saturatingAdd(self: ClockInstant, duration: std.Duration): ClockInstant;
export declare function saturatingSub(self: ClockInstant, duration: std.Duration): ClockInstant;
export declare function intoStd(self: ClockInstant): Instant;
export declare function fromStd(at: Instant): ClockInstant;

// ClockInterval.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockMissedTickBehavior } from "./ClockMissedTickBehavior.ts";
export type ClockInterval = rt.Handle<"ClockInterval">;
export declare function tick(self: std.RefMut<ClockInterval>): std.Call<ClockInstant>;
export declare function setMissedTickBehavior(self: std.RefMut<ClockInterval>, missed: ClockMissedTickBehavior): void;
export declare function period(self: std.Ref<ClockInterval>): std.Duration;

// ClockManual.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockManual = rt.Handle<"ClockManual">;
export declare function debug(self: std.Ref<ClockManual>): string;
export declare function clone(self: std.Ref<ClockManual>): ClockManual;
export declare function default$(): ClockManual;
export declare function WALL_START(): ClockWall;
export declare function new$(): ClockManual;
export declare function now(self: std.Ref<ClockManual>): ClockInstant;
export declare function wall(self: std.Ref<ClockManual>): ClockWall;
export declare function suspended(self: std.Ref<ClockManual>): std.Duration;
export declare function advance(self: std.RefMut<ClockManual>, duration: std.Duration): void;
export declare function stepWall(self: std.RefMut<ClockManual>, wall: ClockWall): void;
export declare function setDrift(self: std.RefMut<ClockManual>, ppm: number): void;
export declare function suspend(self: std.RefMut<ClockManual>, duration: std.Duration): void;
export { default$ as default, new$ as new };

// ClockMissedTickBehavior.ts
export type ClockMissedTickBehavior = "Burst" | "Delay" | "Skip";
export declare function debug(self: ClockMissedTickBehavior): string;
export declare function default$(): ClockMissedTickBehavior;
export { default$ as default };

// ClockRng.ts
import * as rt from "./rt.ts";
export type ClockRng = rt.Handle<"ClockRng">;

// ClockWall.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ClockWall = rt.Opaque<"ClockWall">;
export declare function debug(self: ClockWall): string;
export declare function eq(a: ClockWall, b: ClockWall): boolean;
export declare function hash(self: ClockWall): std.u64;
export declare function partialCmp(a: ClockWall, b: ClockWall): number | undefined;
export declare function cmp(a: ClockWall, b: ClockWall): number;
export declare function UNIX_EPOCH(): ClockWall;
export declare function fromUnixSecs(secs: std.u64): ClockWall;
export declare function now(): ClockWall;
export declare function checkedDurationSince(self: ClockWall, earlier: ClockWall): std.Duration | undefined;
export declare function saturatingDurationSince(self: ClockWall, earlier: ClockWall): std.Duration;
export declare function checkedAdd(self: ClockWall, duration: std.Duration): ClockWall | undefined;
export declare function saturatingAdd(self: ClockWall, duration: std.Duration): ClockWall;
export declare function checkedSub(self: ClockWall, duration: std.Duration): ClockWall | undefined;

// ClockWallMap.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockWallMap = rt.Handle<"ClockWallMap">;
export declare function debug(self: ClockWallMap): string;
export declare function clone(self: ClockWallMap): ClockWallMap;
export declare function default$(): ClockWallMap;
export declare function TOLERANCE(): std.Duration;
export declare function sample(self: ClockWallMap, now: ClockInstant, wall: ClockWall): void;
export declare function map(self: ClockWallMap, at: ClockWall): ClockInstant | undefined;
export { default$ as default };

// CoopBudget.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type CoopBudget = rt.Handle<"CoopBudget">;
export declare function debug(self: std.Ref<CoopBudget>): string;
export declare function clone(self: std.Ref<CoopBudget>): CoopBudget;
export declare function new$(passes: number): CoopBudget;
export declare function pollYield(self: std.RefMut<CoopBudget>): std.Call<void>;
export { new$ as new };

// DatagramConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { DatagramDatagram } from "./DatagramDatagram.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramConsumer = rt.Handle<"DatagramConsumer">;
export declare function clone(self: std.Ref<DatagramConsumer>): DatagramConsumer;
export declare function name(self: std.Ref<DatagramConsumer>): std.StrRef;
export declare function info(self: std.Ref<DatagramConsumer>): std.Call<std.Result<DatagramInfo, Error_>>;
export declare function recv(self: std.RefMut<DatagramConsumer>): std.Call<std.Result<DatagramDatagram | undefined, Error_>>;
export declare function priority(self: std.Ref<DatagramConsumer>): number;
export declare function setPriority(self: std.RefMut<DatagramConsumer>, priority: number): void;

// DatagramDatagram.ts
import * as std from "@rust2/std";
import type { Timestamp } from "./Timestamp.ts";
export type DatagramDatagram = {
    timestamp: Timestamp;
    payload: std.Bytes;
};
export declare function debug(self: DatagramDatagram): string;
export declare function eq(a: DatagramDatagram, b: DatagramDatagram): boolean;
export declare function new$(timestamp: Timestamp, payload: Uint8Array | std.Bytes | std.ReadonlyBytes): DatagramDatagram;
export { new$ as new };

// DatagramInfo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type DatagramInfo = rt.Handle<"DatagramInfo">;
export declare function debug(self: DatagramInfo): string;
export declare function clone(self: DatagramInfo): DatagramInfo;
export declare function eq(a: DatagramInfo, b: DatagramInfo): boolean;
export declare function default$(): DatagramInfo;
export declare function timescaleGet(self: DatagramInfo): Timescale | undefined;
export declare function timescaleSet(self: DatagramInfo, value: Timescale | undefined): void;
export declare function priorityGet(self: DatagramInfo): number;
export declare function prioritySet(self: DatagramInfo, value: number): void;
export declare function withTimescale(self: DatagramInfo, timescale: Timescale | undefined): DatagramInfo;
export declare function withPriority(self: DatagramInfo, priority: number): DatagramInfo;
export declare function rescale(self: DatagramInfo, timestamp: Timestamp): std.Result<Timestamp, Error_>;
export { default$ as default };

// DatagramProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { DatagramConsumer } from "./DatagramConsumer.ts";
import type { DatagramDatagram } from "./DatagramDatagram.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramProducer = rt.Handle<"DatagramProducer">;
export declare function clone(self: std.Ref<DatagramProducer>): DatagramProducer;
export declare function name(self: std.Ref<DatagramProducer>): std.StrRef;
export declare function info(self: std.Ref<DatagramProducer>): DatagramInfo;
export declare function write(self: std.RefMut<DatagramProducer>, datagram: DatagramDatagram): std.Result<undefined, Error_>;
export declare function consume(self: std.Ref<DatagramProducer>): DatagramConsumer;
export declare function finish(self: DatagramProducer): void;
export declare function abort(self: DatagramProducer, err: Error_): void;
export declare function priority(self: std.Ref<DatagramProducer>): number | undefined;
export declare function priorityChanged(self: std.RefMut<DatagramProducer>): std.Call<number | undefined>;

// DatagramRequest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { DatagramProducer } from "./DatagramProducer.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramRequest = rt.Handle<"DatagramRequest">;
export declare function name(self: std.Ref<DatagramRequest>): std.StrRef;
export declare function priority(self: std.Ref<DatagramRequest>): number | undefined;
export declare function accept(self: DatagramRequest, info: DatagramInfo): DatagramProducer;
export declare function reject(self: DatagramRequest, err: Error_): void;

// DecodeError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type DecodeError = rt.Handle<"DecodeError">;
export declare function toString(self: std.Ref<DecodeError>): string;
export declare function debug(self: std.Ref<DecodeError>): string;
export declare function clone(self: std.Ref<DecodeError>): DecodeError;

// Driver.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { Waiter } from "./Waiter.ts";
export type Driver = rt.Handle<"Driver">;
export declare function debug(self: std.Ref<Driver>): string;
export declare function poll(self: std.RefMut<Driver>, now: ClockInstant, waiter: std.Ref<Waiter>): std.Result<ClockInstant | undefined, Error_>;

// EncodeError.ts
export type EncodeError = "BoundsExceeded" | "TooLarge" | "Short" | "InvalidState" | "TooMany" | "Version" | "Unsupported";
export declare function toString(self: EncodeError): string;
export declare function debug(self: EncodeError): string;

// Error_.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Retry } from "./Retry.ts";
import type { SessionError } from "./SessionError.ts";
import type { StreamError } from "./StreamError.ts";
import type { TransportMemoryError } from "./TransportMemoryError.ts";
export type Error_ = rt.Handle<"Error_">;
export declare function toString(self: std.Ref<Error_>): string;
export declare function debug(self: std.Ref<Error_>): string;
export declare function clone(self: std.Ref<Error_>): Error_;
export declare function session(self: std.Ref<Error_>): std.Ref<std.Tagged<std.DeepReadonly<SessionError>, "moq_SessionError">> | undefined;
export declare function stream(self: std.Ref<Error_>): std.Ref<std.Tagged<std.DeepReadonly<StreamError>, "moq_StreamError">> | undefined;
export declare function fromTransportError(err: Error_): Error_;
export declare function fromTransportMemoryError(err: TransportMemoryError): Error_;
export declare function retry(self: std.Ref<Error_>): Retry;

// FrameConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameConsumer = rt.Handle<"FrameConsumer">;
export declare function clone(self: std.Ref<FrameConsumer>): FrameConsumer;
export declare function readChunk(self: std.RefMut<FrameConsumer>): std.Call<std.Result<std.Bytes | undefined, Error_>>;
export declare function readAll(self: std.RefMut<FrameConsumer>): std.Call<std.Result<std.Bytes, Error_>>;
export declare function sizeGet(self: std.Ref<FrameConsumer>): std.u64;
export declare function timestampGet(self: std.Ref<FrameConsumer>): Timestamp;

// FrameFrame.ts
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameFrame = {
    timestamp: Timestamp;
    payload: std.Bytes;
    created: ClockInstant;
};
export declare function debug(self: FrameFrame): string;
export declare function new$(timestamp: Timestamp, payload: Uint8Array | std.Bytes | std.ReadonlyBytes): FrameFrame;
export { new$ as new };

// FrameInfo.ts
import * as std from "@rust2/std";
import type { Timestamp } from "./Timestamp.ts";
export type FrameInfo = {
    size: std.u64;
    timestamp: Timestamp;
};
export declare function debug(self: FrameInfo): string;

// FrameProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameProducer = rt.Handle<"FrameProducer">;
export declare function group(self: std.Ref<FrameProducer>): std.Ref<GroupProducer>;
export declare function remaining(self: std.Ref<FrameProducer>): number;
export declare function write(self: std.RefMut<FrameProducer>, chunk: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, Error_>;
export declare function finish(self: FrameProducer): std.Result<GroupProducer, Error_>;
export declare function abort(self: FrameProducer): void;
export declare function sizeGet(self: std.Ref<FrameProducer>): std.u64;
export declare function timestampGet(self: std.Ref<FrameProducer>): Timestamp;

// GoawayConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { GoawayGoaway } from "./GoawayGoaway.ts";
export type GoawayConsumer = rt.Handle<"GoawayConsumer">;
export declare function clone(self: std.Ref<GoawayConsumer>): GoawayConsumer;
export declare function poll(self: std.Ref<GoawayConsumer>): std.Call<std.Result<GoawayGoaway, Error_>>;

// GoawayGoaway.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type GoawayGoaway = rt.Handle<"GoawayGoaway">;
export declare function debug(self: std.Ref<GoawayGoaway>): string;
export declare function clone(self: std.Ref<GoawayGoaway>): GoawayGoaway;
export declare function eq(a: std.Ref<GoawayGoaway>, b: std.Ref<GoawayGoaway>): boolean;
export declare function default$(): GoawayGoaway;
export declare function new$(): GoawayGoaway;
export declare function redirect(uri: std.Str): GoawayGoaway;
export declare function withTimeout(self: GoawayGoaway, timeout: std.Duration | undefined): GoawayGoaway;
export declare function uri(self: std.Ref<GoawayGoaway>): std.StrRef;
export declare function timeout(self: std.Ref<GoawayGoaway>): std.Duration | undefined;
export { default$ as default, new$ as new };

// GroupConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameConsumer } from "./FrameConsumer.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { Timescale } from "./Timescale.ts";
export type GroupConsumer = rt.Handle<"GroupConsumer">;
export declare function clone(self: std.Ref<GroupConsumer>): GroupConsumer;
export declare function timescale(self: std.Ref<GroupConsumer>): Timescale | undefined;
export declare function created(self: std.Ref<GroupConsumer>): ClockInstant;
export declare function index(self: std.Ref<GroupConsumer>): std.u64;
export declare function withRange(self: GroupConsumer, frames: {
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
}): GroupConsumer;
export declare function skipTo(self: std.RefMut<GroupConsumer>, index: std.u64): void;
export declare function frameCount(self: std.Ref<GroupConsumer>): number;
export declare function end(self: std.Ref<GroupConsumer>): std.u64 | undefined;
export declare function nextFrame(self: std.RefMut<GroupConsumer>): std.Call<std.Result<FrameConsumer | undefined, Error_>>;
export declare function readFrame(self: std.RefMut<GroupConsumer>): std.Call<std.Result<FrameFrame | undefined, Error_>>;
export declare function finished(self: std.RefMut<GroupConsumer>): std.Call<std.Result<std.u64, Error_>>;
export declare function startGet(self: std.Ref<GroupConsumer>): std.u64;

// GroupDemand.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type GroupDemand = rt.Handle<"GroupDemand">;
export declare function clone(self: std.Ref<GroupDemand>): GroupDemand;
export declare function start(self: std.Ref<GroupDemand>): std.u64;
export declare function wanted(self: std.Ref<GroupDemand>): boolean;
export declare function wantedChanged(self: std.RefMut<GroupDemand>): std.Call<std.Result<boolean, Error_>>;
export declare function closed(self: std.Ref<GroupDemand>): std.Call<std.Result<undefined, Error_>>;

// GroupFetch.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type GroupFetch = rt.Handle<"GroupFetch">;
export declare function debug(self: std.Ref<GroupFetch>): string;
export declare function clone(self: std.Ref<GroupFetch>): GroupFetch;
export declare function default$(): GroupFetch;
export declare function priorityGet(self: std.Ref<GroupFetch>): number;
export declare function prioritySet(self: std.RefMut<GroupFetch>, value: number): void;
export declare function withPriority(self: GroupFetch, priority: number): GroupFetch;
export { default$ as default };

// GroupFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
export type GroupFinished = rt.Handle<"GroupFinished">;
export declare function frameCount(self: std.Ref<GroupFinished>): number;
export declare function consume(self: std.Ref<GroupFinished>): GroupConsumer;
export declare function startGet(self: std.Ref<GroupFinished>): std.u64;

// GroupInfo.ts
import * as std from "@rust2/std";
export type GroupInfo = {
    start: std.u64;
};
export declare function debug(self: GroupInfo): string;
export declare function eq(a: GroupInfo, b: GroupInfo): boolean;
export declare function hash(self: GroupInfo): std.u64;
export declare function partialCmp(a: GroupInfo, b: GroupInfo): number | undefined;
export declare function cmp(a: GroupInfo, b: GroupInfo): number;

// GroupProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { GroupDemand } from "./GroupDemand.ts";
import type { GroupFinished } from "./GroupFinished.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type GroupProducer = rt.Handle<"GroupProducer">;
export declare function timescale(self: std.Ref<GroupProducer>): Timescale | undefined;
export declare function writeFrame(self: std.RefMut<GroupProducer>, frame: FrameFrame): std.Result<undefined, Error_>;
export declare function createFrame(self: GroupProducer, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finishAt(self: GroupProducer, end: std.u64): std.Result<GroupFinished, Error_>;
export declare function finish(self: GroupProducer): std.Result<GroupFinished, Error_>;
export declare function abort(self: GroupProducer): void;
export declare function skip(self: GroupProducer): void;
export declare function ready(self: std.Ref<GroupProducer>, frame: FrameInfo): std.Call<void>;
export declare function frameCount(self: std.Ref<GroupProducer>): number;
export declare function latest(self: std.Ref<GroupProducer>): Timestamp | undefined;
export declare function consume(self: std.Ref<GroupProducer>): GroupConsumer;
export declare function closed(self: std.Ref<GroupProducer>): std.Call<std.Result<undefined, Error_>>;
export declare function demand(self: std.Ref<GroupProducer>): GroupDemand;
export declare function startGet(self: std.Ref<GroupProducer>): std.u64;

// HangCatalog.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangError } from "./HangError.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type HangCatalog = rt.Handle<"HangCatalog">;
export declare function debug(self: std.Ref<HangCatalog>): string;
export declare function clone(self: std.Ref<HangCatalog>): HangCatalog;
export declare function eq(a: std.Ref<HangCatalog>, b: std.Ref<HangCatalog>): boolean;
export declare function default$(): HangCatalog;
export declare function videoGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogVideo>;
export declare function videoSet(self: std.RefMut<HangCatalog>, value: HangCatalogVideo): void;
export declare function audioGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogAudio>;
export declare function audioSet(self: std.RefMut<HangCatalog>, value: HangCatalogAudio): void;
export declare function syncGet(self: std.Ref<HangCatalog>): HangCatalogTimeline;
export declare function syncSet(self: std.RefMut<HangCatalog>, value: HangCatalogTimeline): void;
export declare function textGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogText>;
export declare function textSet(self: std.RefMut<HangCatalog>, value: HangCatalogText): void;
export declare function jsonGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogJson>;
export declare function jsonSet(self: std.RefMut<HangCatalog>, value: HangCatalogJson): void;
export declare function binaryGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogBinary>;
export declare function binarySet(self: std.RefMut<HangCatalog>, value: HangCatalogBinary): void;
export declare function statsGet(self: std.Ref<HangCatalog>): std.Ref<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>;
export declare function statsSet(self: std.RefMut<HangCatalog>, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: std.Ref<HangCatalog>): std.Ref<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>;
export declare function echoSet(self: std.RefMut<HangCatalog>, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: std.Ref<HangCatalog>): std.Ref<std.Tagged<([std.Str, HangCatalogInclude])[], "moq_map_tuple_string_hang_catalog_Include">>;
export declare function includeSet(self: std.RefMut<HangCatalog>, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function skippedGet(self: std.Ref<HangCatalog>): std.Ref<HangCatalogSkipped>;
export declare function skippedSet(self: std.RefMut<HangCatalog>, value: HangCatalogSkipped): void;
export declare function DEFAULT_NAME(): std.Str;
export declare function defaultTrackInfo(): TrackInfo;
export declare function defaultSubscription(): TrackSubscription;
export declare function checkRenditions(self: std.Ref<HangCatalog>): std.Result<undefined, HangError>;
export declare function withoutExt(self: std.Ref<HangCatalog>): HangCatalog;
export declare function fromSlice(v: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalog, HangError>;
export declare function fromReader(reader: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalog, HangError>;
export declare function toJson(self: std.Ref<HangCatalog>): std.Result<std.Str, HangError>;
export declare function toVec(self: std.Ref<HangCatalog>): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: std.Ref<HangCatalog>, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;
export { default$ as default };

// HangCatalogAac.ts
export type HangCatalogAac = {
    profile: number;
};
export declare function toString(self: HangCatalogAac): string;
export declare function debug(self: HangCatalogAac): string;
export declare function eq(a: HangCatalogAac, b: HangCatalogAac): boolean;

// HangCatalogAudio.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogAudio = rt.Handle<"HangCatalogAudio">;
export declare function debug(self: std.Ref<HangCatalogAudio>): string;
export declare function clone(self: std.Ref<HangCatalogAudio>): HangCatalogAudio;
export declare function eq(a: std.Ref<HangCatalogAudio>, b: std.Ref<HangCatalogAudio>): boolean;
export declare function default$(): HangCatalogAudio;
export declare function renditionsGet(self: std.Ref<HangCatalogAudio>): std.Ref<std.Tagged<([std.Str, HangCatalogAudioConfig])[], "moq_map_tuple_string_hang_catalog_AudioConfig">>;
export declare function renditionsSet(self: std.RefMut<HangCatalogAudio>, value: ([std.Str, HangCatalogAudioConfig])[]): void;
export declare function insert(self: std.RefMut<HangCatalogAudio>, name: std.Str | std.StrRef, config: HangCatalogAudioConfig): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalogAudio>, name: std.Str | std.StrRef): HangCatalogAudioConfig | undefined;
export declare function isEmpty(self: std.Ref<HangCatalogAudio>): boolean;
export declare function enabled(self: std.Ref<HangCatalogAudio>): ([std.Str, HangCatalogAudioConfig])[];
export declare function ranked(self: std.Ref<HangCatalogAudio>): ([std.Str, HangCatalogAudioConfig])[];
export { default$ as default };

// HangCatalogAudioCodec.ts
import * as std from "@rust2/std";
import type { HangCatalogAac } from "./HangCatalogAac.ts";
import type { HangCatalogAudioCodecKind } from "./HangCatalogAudioCodecKind.ts";
export type HangCatalogAudioCodec = {
    tag: "AAC";
    _0: HangCatalogAac;
} | {
    tag: "Opus";
} | {
    tag: "Pcm";
} | {
    tag: "Flac";
} | {
    tag: "Mp3";
} | {
    tag: "Mp2";
} | {
    tag: "Ac3";
} | {
    tag: "Ec3";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogAudioCodec): string;
export declare function debug(self: HangCatalogAudioCodec): string;
export declare function eq(a: HangCatalogAudioCodec, b: HangCatalogAudioCodec): boolean;
export declare function kind(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogAudioCodec>, "moq_hang_catalog_AudioCodec">>): HangCatalogAudioCodecKind;
export declare function asRef(value: HangCatalogAudioCodec): std.OwnedRef<std.Tagged<std.DeepReadonly<HangCatalogAudioCodec>, "moq_hang_catalog_AudioCodec">>;
export declare function asMut(value: HangCatalogAudioCodec): std.OwnedRefMut<std.Tagged<HangCatalogAudioCodec, "moq_hang_catalog_AudioCodec">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogAudioCodec>, "moq_hang_catalog_AudioCodec">>): HangCatalogAudioCodec;

// HangCatalogAudioCodecKind.ts
export type HangCatalogAudioCodecKind = "AAC" | "Opus" | "Unknown" | "Flac" | "Mp3" | "Pcm" | "Ac3" | "Ec3";
export declare function debug(self: HangCatalogAudioCodecKind): string;

// HangCatalogAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioCodec } from "./HangCatalogAudioCodec.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogAudioConfig = rt.Handle<"HangCatalogAudioConfig">;
export declare function debug(self: std.Ref<HangCatalogAudioConfig>): string;
export declare function clone(self: std.Ref<HangCatalogAudioConfig>): HangCatalogAudioConfig;
export declare function eq(a: std.Ref<HangCatalogAudioConfig>, b: std.Ref<HangCatalogAudioConfig>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function broadcastSet(self: std.RefMut<HangCatalogAudioConfig>, value: PathRelative | undefined): void;
export declare function trackGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function trackSet(self: std.RefMut<HangCatalogAudioConfig>, value: std.Str | undefined): void;
export declare function labelGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function labelSet(self: std.RefMut<HangCatalogAudioConfig>, value: std.Str | undefined): void;
export declare function codecGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogAudioCodec>, "moq_hang_catalog_AudioCodec">>;
export declare function codecSet(self: std.RefMut<HangCatalogAudioConfig>, value: HangCatalogAudioCodec): void;
export declare function sampleRateGet(self: std.Ref<HangCatalogAudioConfig>): number;
export declare function sampleRateSet(self: std.RefMut<HangCatalogAudioConfig>, value: number): void;
export declare function channelCountGet(self: std.Ref<HangCatalogAudioConfig>): number;
export declare function channelCountSet(self: std.RefMut<HangCatalogAudioConfig>, value: number): void;
export declare function layoutGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<HangCatalogAudioLayout | undefined, "moq_option_hang_catalog_AudioLayout">>;
export declare function layoutSet(self: std.RefMut<HangCatalogAudioConfig>, value: HangCatalogAudioLayout | undefined): void;
export declare function bitrateGet(self: std.Ref<HangCatalogAudioConfig>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangCatalogAudioConfig>, value: std.u64 | undefined): void;
export declare function enabledGet(self: std.Ref<HangCatalogAudioConfig>): boolean;
export declare function enabledSet(self: std.RefMut<HangCatalogAudioConfig>, value: boolean): void;
export declare function descriptionGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<std.Tagged<std.Bytes | undefined, "moq_option_bytes">>;
export declare function descriptionSet(self: std.RefMut<HangCatalogAudioConfig>, value: Uint8Array | std.Bytes | undefined): void;
export declare function containerGet(self: std.Ref<HangCatalogAudioConfig>): std.Ref<HangCatalogContainer>;
export declare function containerSet(self: std.RefMut<HangCatalogAudioConfig>, value: HangCatalogContainer): void;
export declare function jitterGet(self: std.Ref<HangCatalogAudioConfig>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<HangCatalogAudioConfig>, value: std.Duration | undefined): void;
export declare function warmupGet(self: std.Ref<HangCatalogAudioConfig>): std.Duration | undefined;
export declare function warmupSet(self: std.RefMut<HangCatalogAudioConfig>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<HangCatalogAudioConfig>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<HangCatalogAudioConfig>, value: std.Duration | undefined): void;
export declare function new$(codec: HangCatalogAudioCodec, sampleRate: number, channelCount: number): HangCatalogAudioConfig;
export declare function sameIdentity(self: std.Ref<HangCatalogAudioConfig>, other: std.Ref<HangCatalogAudioConfig>): boolean;
export { new$ as new };

// HangCatalogAudioLayout.ts
import * as std from "@rust2/std";
export type HangCatalogAudioLayout = {
    tag: "Ambisonic";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogAudioLayout): string;
export declare function debug(self: HangCatalogAudioLayout): string;
export declare function eq(a: HangCatalogAudioLayout, b: HangCatalogAudioLayout): boolean;

// HangCatalogAv1.ts
import * as std from "@rust2/std";
export type HangCatalogAv1 = {
    profile: number;
    level: number;
    tier: std.Char;
    bitdepth: number;
    monoChrome: boolean;
    chromaSubsamplingX: boolean;
    chromaSubsamplingY: boolean;
    chromaSamplePosition: number;
    colorPrimaries: number;
    transferCharacteristics: number;
    matrixCoefficients: number;
    fullRange: boolean;
};
export declare function toString(self: HangCatalogAv1): string;
export declare function debug(self: HangCatalogAv1): string;
export declare function eq(a: HangCatalogAv1, b: HangCatalogAv1): boolean;
export declare function default$(): HangCatalogAv1;
export declare function PREFIX(): std.Str;
export { default$ as default };

// HangCatalogBinary.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogBinary = rt.Handle<"HangCatalogBinary">;
export declare function debug(self: std.Ref<HangCatalogBinary>): string;
export declare function clone(self: std.Ref<HangCatalogBinary>): HangCatalogBinary;
export declare function eq(a: std.Ref<HangCatalogBinary>, b: std.Ref<HangCatalogBinary>): boolean;
export declare function default$(): HangCatalogBinary;
export declare function tracksGet(self: std.Ref<HangCatalogBinary>): std.Ref<std.Tagged<([std.Str, HangCatalogBinaryConfig])[], "moq_map_tuple_string_hang_catalog_BinaryConfig">>;
export declare function tracksSet(self: std.RefMut<HangCatalogBinary>, value: ([std.Str, HangCatalogBinaryConfig])[]): void;
export declare function insert(self: std.RefMut<HangCatalogBinary>, name: std.Str | std.StrRef, config: HangCatalogBinaryConfig): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalogBinary>, name: std.Str | std.StrRef): HangCatalogBinaryConfig | undefined;
export declare function isEmpty(self: std.Ref<HangCatalogBinary>): boolean;
export { default$ as default };

// HangCatalogBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogBinaryConfig = rt.Handle<"HangCatalogBinaryConfig">;
export declare function debug(self: std.Ref<HangCatalogBinaryConfig>): string;
export declare function clone(self: std.Ref<HangCatalogBinaryConfig>): HangCatalogBinaryConfig;
export declare function eq(a: std.Ref<HangCatalogBinaryConfig>, b: std.Ref<HangCatalogBinaryConfig>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogBinaryConfig>): std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function broadcastSet(self: std.RefMut<HangCatalogBinaryConfig>, value: PathRelative | undefined): void;
export declare function trackGet(self: std.Ref<HangCatalogBinaryConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function trackSet(self: std.RefMut<HangCatalogBinaryConfig>, value: std.Str | undefined): void;
export declare function modeGet(self: std.Ref<HangCatalogBinaryConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogMode>, "moq_hang_catalog_Mode">>;
export declare function modeSet(self: std.RefMut<HangCatalogBinaryConfig>, value: HangCatalogMode): void;
export declare function mimeGet(self: std.Ref<HangCatalogBinaryConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function mimeSet(self: std.RefMut<HangCatalogBinaryConfig>, value: std.Str | undefined): void;
export declare function bitrateGet(self: std.Ref<HangCatalogBinaryConfig>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangCatalogBinaryConfig>, value: std.u64 | undefined): void;
export declare function jitterGet(self: std.Ref<HangCatalogBinaryConfig>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<HangCatalogBinaryConfig>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<HangCatalogBinaryConfig>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<HangCatalogBinaryConfig>, value: std.Duration | undefined): void;
export declare function extraGet(self: std.Ref<HangCatalogBinaryConfig>): std.Ref<std.Tagged<([std.Str, Json])[], "moq_json_map_tuple_string_Json">>;
export declare function extraSet(self: std.RefMut<HangCatalogBinaryConfig>, value: ([std.Str, Json])[]): void;
export declare function new$(mode: HangCatalogMode): HangCatalogBinaryConfig;
export { new$ as new };

// HangCatalogChromaticity.ts
import * as std from "@rust2/std";
export type HangCatalogChromaticity = {
    x: std.f64;
    y: std.f64;
};
export declare function debug(self: HangCatalogChromaticity): string;
export declare function eq(a: HangCatalogChromaticity, b: HangCatalogChromaticity): boolean;

// HangCatalogClock.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { HangError } from "./HangError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangCatalogClock = rt.Opaque<"HangCatalogClock">;
export declare function debug(self: HangCatalogClock): string;
export declare function eq(a: HangCatalogClock, b: HangCatalogClock): boolean;
export declare function new$(wall: Timestamp): std.Result<HangCatalogClock, HangError>;
export declare function wall(self: HangCatalogClock): Timestamp;
export declare function wallClock(self: HangCatalogClock, pts: Timestamp): std.Result<ClockWall, HangError>;
export { new$ as new };

// HangCatalogColor.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogColorRange } from "./HangCatalogColorRange.ts";
import type { HangCatalogContentLight } from "./HangCatalogContentLight.ts";
import type { HangCatalogMastering } from "./HangCatalogMastering.ts";
export type HangCatalogColor = rt.Handle<"HangCatalogColor">;
export declare function debug(self: std.Ref<HangCatalogColor>): string;
export declare function clone(self: std.Ref<HangCatalogColor>): HangCatalogColor;
export declare function eq(a: std.Ref<HangCatalogColor>, b: std.Ref<HangCatalogColor>): boolean;
export declare function default$(): HangCatalogColor;
export declare function primariesGet(self: std.Ref<HangCatalogColor>): number | undefined;
export declare function primariesSet(self: std.RefMut<HangCatalogColor>, value: number | undefined): void;
export declare function transferGet(self: std.Ref<HangCatalogColor>): number | undefined;
export declare function transferSet(self: std.RefMut<HangCatalogColor>, value: number | undefined): void;
export declare function matrixGet(self: std.Ref<HangCatalogColor>): number | undefined;
export declare function matrixSet(self: std.RefMut<HangCatalogColor>, value: number | undefined): void;
export declare function rangeGet(self: std.Ref<HangCatalogColor>): HangCatalogColorRange | undefined;
export declare function rangeSet(self: std.RefMut<HangCatalogColor>, value: HangCatalogColorRange | undefined): void;
export declare function masteringGet(self: std.Ref<HangCatalogColor>): HangCatalogMastering | undefined;
export declare function masteringSet(self: std.RefMut<HangCatalogColor>, value: HangCatalogMastering | undefined): void;
export declare function contentLightGet(self: std.Ref<HangCatalogColor>): HangCatalogContentLight | undefined;
export declare function contentLightSet(self: std.RefMut<HangCatalogColor>, value: HangCatalogContentLight | undefined): void;
export { default$ as default };

// HangCatalogColorRange.ts
export type HangCatalogColorRange = "Limited" | "Full";
export declare function debug(self: HangCatalogColorRange): string;

// HangCatalogConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangError } from "./HangError.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type HangCatalogConsumer = rt.Handle<"HangCatalogConsumer">;
export declare function new$(track: TrackConsumer, delay: std.Duration): HangCatalogConsumer;
export declare function pollInfo(self: std.RefMut<HangCatalogConsumer>): std.Call<std.Result<TrackInfo, HangError>>;
export declare function pollNext(self: std.RefMut<HangCatalogConsumer>): std.Call<std.Result<MoqJsonTimedCatalog | undefined, HangError>>;
export { new$ as new };

// HangCatalogContainer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangCatalogContainer = rt.Handle<"HangCatalogContainer">;
export declare function debug(self: std.Ref<HangCatalogContainer>): string;
export declare function clone(self: std.Ref<HangCatalogContainer>): HangCatalogContainer;
export declare function eq(a: std.Ref<HangCatalogContainer>, b: std.Ref<HangCatalogContainer>): boolean;
export declare function default$(): HangCatalogContainer;
export { default$ as default };

// HangCatalogContentLight.ts
export type HangCatalogContentLight = {
    maxCll: number;
    maxFall: number;
};
export declare function debug(self: HangCatalogContentLight): string;
export declare function eq(a: HangCatalogContentLight, b: HangCatalogContentLight): boolean;

// HangCatalogDisplay.ts
export type HangCatalogDisplay = {
    width: number;
    height: number;
};
export declare function debug(self: HangCatalogDisplay): string;
export declare function eq(a: HangCatalogDisplay, b: HangCatalogDisplay): boolean;

// HangCatalogEcho.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogEcho = rt.Handle<"HangCatalogEcho">;
export declare function debug(self: std.Ref<HangCatalogEcho>): string;
export declare function clone(self: std.Ref<HangCatalogEcho>): HangCatalogEcho;
export declare function eq(a: std.Ref<HangCatalogEcho>, b: std.Ref<HangCatalogEcho>): boolean;
export declare function pathGet(self: std.Ref<HangCatalogEcho>): std.Ref<PathRelative>;
export declare function pathSet(self: std.RefMut<HangCatalogEcho>, value: PathRelative): void;
export declare function new$(path: PathRelative): HangCatalogEcho;
export { new$ as new };

// HangCatalogExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangError } from "./HangError.ts";
import type { MuxContainerTsExt } from "./MuxContainerTsExt.ts";
export type HangCatalogExt = rt.Handle<"HangCatalogExt">;
export declare function debug(self: std.Ref<HangCatalogExt>): string;
export declare function clone(self: std.Ref<HangCatalogExt>): HangCatalogExt;
export declare function eq(a: std.Ref<HangCatalogExt>, b: std.Ref<HangCatalogExt>): boolean;
export declare function default$(): HangCatalogExt;
export declare function videoGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogVideo>;
export declare function videoSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogVideo): void;
export declare function audioGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogAudio>;
export declare function audioSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogAudio): void;
export declare function syncGet(self: std.Ref<HangCatalogExt>): HangCatalogTimeline;
export declare function syncSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogTimeline): void;
export declare function textGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogText>;
export declare function textSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogText): void;
export declare function jsonGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogJson>;
export declare function jsonSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogJson): void;
export declare function binaryGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogBinary>;
export declare function binarySet(self: std.RefMut<HangCatalogExt>, value: HangCatalogBinary): void;
export declare function statsGet(self: std.Ref<HangCatalogExt>): std.Ref<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>;
export declare function statsSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: std.Ref<HangCatalogExt>): std.Ref<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>;
export declare function echoSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: std.Ref<HangCatalogExt>): std.Ref<std.Tagged<([std.Str, HangCatalogInclude])[], "moq_map_tuple_string_hang_catalog_Include">>;
export declare function includeSet(self: std.RefMut<HangCatalogExt>, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function extGet(self: std.Ref<HangCatalogExt>): std.Ref<MuxContainerTsExt>;
export declare function extSet(self: std.RefMut<HangCatalogExt>, value: MuxContainerTsExt): void;
export declare function skippedGet(self: std.Ref<HangCatalogExt>): std.Ref<HangCatalogSkipped>;
export declare function skippedSet(self: std.RefMut<HangCatalogExt>, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: std.Ref<HangCatalogExt>): std.Result<undefined, HangError>;
export declare function withoutExt(self: std.Ref<HangCatalogExt>): HangCatalog;
export declare function fromSlice(v: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogExt, HangError>;
export declare function fromReader(reader: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogExt, HangError>;
export declare function toJson(self: std.Ref<HangCatalogExt>): std.Result<std.Str, HangError>;
export declare function toVec(self: std.Ref<HangCatalogExt>): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: std.Ref<HangCatalogExt>, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;
export { default$ as default };

// HangCatalogH264.ts
export type HangCatalogH264 = {
    inline: boolean;
    profile: number;
    constraints: number;
    level: number;
};
export declare function toString(self: HangCatalogH264): string;
export declare function debug(self: HangCatalogH264): string;
export declare function eq(a: HangCatalogH264, b: HangCatalogH264): boolean;

// HangCatalogH265.ts
export type HangCatalogH265 = {
    inBand: boolean;
    profileSpace: number;
    profileIdc: number;
    profileCompatibilityFlags: Uint8Array;
    tierFlag: boolean;
    levelIdc: number;
    constraintFlags: Uint8Array;
};
export declare function toString(self: HangCatalogH265): string;
export declare function debug(self: HangCatalogH265): string;
export declare function eq(a: HangCatalogH265, b: HangCatalogH265): boolean;

// HangCatalogInclude.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogInclude = rt.Handle<"HangCatalogInclude">;
export declare function debug(self: std.Ref<HangCatalogInclude>): string;
export declare function clone(self: std.Ref<HangCatalogInclude>): HangCatalogInclude;
export declare function eq(a: std.Ref<HangCatalogInclude>, b: std.Ref<HangCatalogInclude>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogInclude>): std.Ref<PathRelative>;
export declare function broadcastSet(self: std.RefMut<HangCatalogInclude>, value: PathRelative): void;
export declare function new$(broadcast: PathRelative): HangCatalogInclude;
export { new$ as new };

// HangCatalogJson.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogJson = rt.Handle<"HangCatalogJson">;
export declare function debug(self: std.Ref<HangCatalogJson>): string;
export declare function clone(self: std.Ref<HangCatalogJson>): HangCatalogJson;
export declare function eq(a: std.Ref<HangCatalogJson>, b: std.Ref<HangCatalogJson>): boolean;
export declare function default$(): HangCatalogJson;
export declare function tracksGet(self: std.Ref<HangCatalogJson>): std.Ref<std.Tagged<([std.Str, HangCatalogJsonConfig])[], "moq_map_tuple_string_hang_catalog_JsonConfig">>;
export declare function tracksSet(self: std.RefMut<HangCatalogJson>, value: ([std.Str, HangCatalogJsonConfig])[]): void;
export declare function insert(self: std.RefMut<HangCatalogJson>, name: std.Str | std.StrRef, config: HangCatalogJsonConfig): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalogJson>, name: std.Str | std.StrRef): HangCatalogJsonConfig | undefined;
export declare function isEmpty(self: std.Ref<HangCatalogJson>): boolean;
export { default$ as default };

// HangCatalogJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogJsonConfig = rt.Handle<"HangCatalogJsonConfig">;
export declare function debug(self: std.Ref<HangCatalogJsonConfig>): string;
export declare function clone(self: std.Ref<HangCatalogJsonConfig>): HangCatalogJsonConfig;
export declare function eq(a: std.Ref<HangCatalogJsonConfig>, b: std.Ref<HangCatalogJsonConfig>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogJsonConfig>): std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function broadcastSet(self: std.RefMut<HangCatalogJsonConfig>, value: PathRelative | undefined): void;
export declare function trackGet(self: std.Ref<HangCatalogJsonConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function trackSet(self: std.RefMut<HangCatalogJsonConfig>, value: std.Str | undefined): void;
export declare function modeGet(self: std.Ref<HangCatalogJsonConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogMode>, "moq_hang_catalog_Mode">>;
export declare function modeSet(self: std.RefMut<HangCatalogJsonConfig>, value: HangCatalogMode): void;
export declare function schemaGet(self: std.Ref<HangCatalogJsonConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function schemaSet(self: std.RefMut<HangCatalogJsonConfig>, value: std.Str | undefined): void;
export declare function bitrateGet(self: std.Ref<HangCatalogJsonConfig>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangCatalogJsonConfig>, value: std.u64 | undefined): void;
export declare function jitterGet(self: std.Ref<HangCatalogJsonConfig>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<HangCatalogJsonConfig>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<HangCatalogJsonConfig>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<HangCatalogJsonConfig>, value: std.Duration | undefined): void;
export declare function extraGet(self: std.Ref<HangCatalogJsonConfig>): std.Ref<std.Tagged<([std.Str, Json])[], "moq_json_map_tuple_string_Json">>;
export declare function extraSet(self: std.RefMut<HangCatalogJsonConfig>, value: ([std.Str, Json])[]): void;
export declare function new$(mode: HangCatalogMode): HangCatalogJsonConfig;
export { new$ as new };

// HangCatalogMastering.ts
import * as std from "@rust2/std";
import type { HangCatalogChromaticity } from "./HangCatalogChromaticity.ts";
export type HangCatalogMastering = {
    red: HangCatalogChromaticity;
    green: HangCatalogChromaticity;
    blue: HangCatalogChromaticity;
    white: HangCatalogChromaticity;
    maxLuminance: std.f64;
    minLuminance: std.f64;
};
export declare function debug(self: HangCatalogMastering): string;
export declare function eq(a: HangCatalogMastering, b: HangCatalogMastering): boolean;

// HangCatalogMode.ts
import * as std from "@rust2/std";
export type HangCatalogMode = {
    tag: "Snapshot";
} | {
    tag: "Stream";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogMode): string;
export declare function debug(self: HangCatalogMode): string;
export declare function eq(a: HangCatalogMode, b: HangCatalogMode): boolean;
export declare function asRef(value: HangCatalogMode): std.OwnedRef<std.Tagged<std.DeepReadonly<HangCatalogMode>, "moq_hang_catalog_Mode">>;
export declare function asMut(value: HangCatalogMode): std.OwnedRefMut<std.Tagged<HangCatalogMode, "moq_hang_catalog_Mode">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogMode>, "moq_hang_catalog_Mode">>): HangCatalogMode;

// HangCatalogOrientation.ts
export type HangCatalogOrientation = "Landscape" | "Portrait";
export declare function debug(self: HangCatalogOrientation): string;
export declare function of(width: number, height: number): HangCatalogOrientation | undefined;

// HangCatalogPriorities.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangCatalogPriorities = rt.Opaque<"HangCatalogPriorities">;
export declare function debug(self: HangCatalogPriorities): string;
export declare function eq(a: HangCatalogPriorities, b: HangCatalogPriorities): boolean;
export declare function catalogGet(self: HangCatalogPriorities): number;
export declare function catalogSet(self: std.RefMut<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>, value: number): void;
export declare function textGet(self: HangCatalogPriorities): number;
export declare function textSet(self: std.RefMut<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>, value: number): void;
export declare function audioGet(self: HangCatalogPriorities): number;
export declare function audioSet(self: std.RefMut<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>, value: number): void;
export declare function videoGet(self: HangCatalogPriorities): number;
export declare function videoSet(self: std.RefMut<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>, value: number): void;
export declare function asRef(value: HangCatalogPriorities): std.OwnedRef<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>;
export declare function asMut(value: HangCatalogPriorities): std.OwnedRefMut<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>;
export declare function cloneRef(self: std.Ref<std.Tagged<HangCatalogPriorities, "moq_hang_catalog_Priorities">>): HangCatalogPriorities;

// HangCatalogProjection.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangCatalogProjection = rt.Handle<"HangCatalogProjection">;
export declare function debug(self: std.Ref<HangCatalogProjection>): string;
export declare function clone(self: std.Ref<HangCatalogProjection>): HangCatalogProjection;
export declare function eq(a: std.Ref<HangCatalogProjection>, b: std.Ref<HangCatalogProjection>): boolean;
export declare function default$(): HangCatalogProjection;
export { default$ as default };

// HangCatalogSkipped.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangCatalogSkipped = rt.Handle<"HangCatalogSkipped">;
export declare function debug(self: std.Ref<HangCatalogSkipped>): string;
export declare function clone(self: std.Ref<HangCatalogSkipped>): HangCatalogSkipped;
export declare function eq(a: std.Ref<HangCatalogSkipped>, b: std.Ref<HangCatalogSkipped>): boolean;
export declare function default$(): HangCatalogSkipped;
export declare function videoGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function videoSet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function audioGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function audioSet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function textGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function textSet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function jsonGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function jsonSet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function binaryGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function binarySet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function includeGet(self: std.Ref<HangCatalogSkipped>): std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function includeSet(self: std.RefMut<HangCatalogSkipped>, value: ([std.Str, std.u64])[]): void;
export declare function isEmpty(self: std.Ref<HangCatalogSkipped>): boolean;
export declare function version(self: std.Ref<HangCatalogSkipped>): std.u64 | undefined;
export { default$ as default };

// HangCatalogStats.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangCatalogStats = rt.Handle<"HangCatalogStats">;
export declare function debug(self: std.Ref<HangCatalogStats>): string;
export declare function clone(self: std.Ref<HangCatalogStats>): HangCatalogStats;
export declare function eq(a: std.Ref<HangCatalogStats>, b: std.Ref<HangCatalogStats>): boolean;
export declare function trackGet(self: std.Ref<HangCatalogStats>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function trackSet(self: std.RefMut<HangCatalogStats>, value: std.Str): void;
export declare function new$(track: std.Str): HangCatalogStats;
export { new$ as new };

// HangCatalogStereo.ts
import * as std from "@rust2/std";
export type HangCatalogStereo = {
    tag: "Mono";
} | {
    tag: "LeftRight";
} | {
    tag: "TopBottom";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogStereo): string;
export declare function debug(self: HangCatalogStereo): string;
export declare function eq(a: HangCatalogStereo, b: HangCatalogStereo): boolean;

// HangCatalogText.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogText = rt.Handle<"HangCatalogText">;
export declare function debug(self: std.Ref<HangCatalogText>): string;
export declare function clone(self: std.Ref<HangCatalogText>): HangCatalogText;
export declare function eq(a: std.Ref<HangCatalogText>, b: std.Ref<HangCatalogText>): boolean;
export declare function default$(): HangCatalogText;
export declare function renditionsGet(self: std.Ref<HangCatalogText>): std.Ref<std.Tagged<([std.Str, HangCatalogTextConfig])[], "moq_map_tuple_string_hang_catalog_TextConfig">>;
export declare function renditionsSet(self: std.RefMut<HangCatalogText>, value: ([std.Str, HangCatalogTextConfig])[]): void;
export declare function insert(self: std.RefMut<HangCatalogText>, name: std.Str | std.StrRef, config: HangCatalogTextConfig): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalogText>, name: std.Str | std.StrRef): HangCatalogTextConfig | undefined;
export declare function isEmpty(self: std.Ref<HangCatalogText>): boolean;
export { default$ as default };

// HangCatalogTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogTextFormat } from "./HangCatalogTextFormat.ts";
import type { HangCatalogTextRole } from "./HangCatalogTextRole.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogTextConfig = rt.Handle<"HangCatalogTextConfig">;
export declare function debug(self: std.Ref<HangCatalogTextConfig>): string;
export declare function clone(self: std.Ref<HangCatalogTextConfig>): HangCatalogTextConfig;
export declare function eq(a: std.Ref<HangCatalogTextConfig>, b: std.Ref<HangCatalogTextConfig>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function broadcastSet(self: std.RefMut<HangCatalogTextConfig>, value: PathRelative | undefined): void;
export declare function trackGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function trackSet(self: std.RefMut<HangCatalogTextConfig>, value: std.Str | undefined): void;
export declare function formatGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogTextFormat>, "moq_hang_catalog_TextFormat">>;
export declare function formatSet(self: std.RefMut<HangCatalogTextConfig>, value: HangCatalogTextFormat): void;
export declare function roleGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogTextRole>, "moq_hang_catalog_TextRole">>;
export declare function roleSet(self: std.RefMut<HangCatalogTextConfig>, value: HangCatalogTextRole): void;
export declare function langGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function langSet(self: std.RefMut<HangCatalogTextConfig>, value: std.Str | undefined): void;
export declare function labelGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function labelSet(self: std.RefMut<HangCatalogTextConfig>, value: std.Str | undefined): void;
export declare function containerGet(self: std.Ref<HangCatalogTextConfig>): std.Ref<HangCatalogContainer>;
export declare function containerSet(self: std.RefMut<HangCatalogTextConfig>, value: HangCatalogContainer): void;
export declare function jitterGet(self: std.Ref<HangCatalogTextConfig>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<HangCatalogTextConfig>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<HangCatalogTextConfig>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<HangCatalogTextConfig>, value: std.Duration | undefined): void;
export declare function new$(format: HangCatalogTextFormat): HangCatalogTextConfig;
export { new$ as new };

// HangCatalogTextFormat.ts
import * as std from "@rust2/std";
export type HangCatalogTextFormat = {
    tag: "Vtt";
} | {
    tag: "Ttml";
} | {
    tag: "Utf8";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogTextFormat): string;
export declare function debug(self: HangCatalogTextFormat): string;
export declare function eq(a: HangCatalogTextFormat, b: HangCatalogTextFormat): boolean;
export declare function default$(): HangCatalogTextFormat;
export declare function asRef(value: HangCatalogTextFormat): std.OwnedRef<std.Tagged<std.DeepReadonly<HangCatalogTextFormat>, "moq_hang_catalog_TextFormat">>;
export declare function asMut(value: HangCatalogTextFormat): std.OwnedRefMut<std.Tagged<HangCatalogTextFormat, "moq_hang_catalog_TextFormat">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogTextFormat>, "moq_hang_catalog_TextFormat">>): HangCatalogTextFormat;
export { default$ as default };

// HangCatalogTextRole.ts
import * as std from "@rust2/std";
export type HangCatalogTextRole = {
    tag: "Subtitle";
} | {
    tag: "Caption";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogTextRole): string;
export declare function debug(self: HangCatalogTextRole): string;
export declare function eq(a: HangCatalogTextRole, b: HangCatalogTextRole): boolean;
export declare function default$(): HangCatalogTextRole;
export declare function asRef(value: HangCatalogTextRole): std.OwnedRef<std.Tagged<std.DeepReadonly<HangCatalogTextRole>, "moq_hang_catalog_TextRole">>;
export declare function asMut(value: HangCatalogTextRole): std.OwnedRefMut<std.Tagged<HangCatalogTextRole, "moq_hang_catalog_TextRole">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogTextRole>, "moq_hang_catalog_TextRole">>): HangCatalogTextRole;
export { default$ as default };

// HangCatalogTimeline.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogClock } from "./HangCatalogClock.ts";
export type HangCatalogTimeline = rt.Handle<"HangCatalogTimeline">;
export declare function debug(self: HangCatalogTimeline): string;
export declare function clone(self: HangCatalogTimeline): HangCatalogTimeline;
export declare function eq(a: HangCatalogTimeline, b: HangCatalogTimeline): boolean;
export declare function default$(): HangCatalogTimeline;
export declare function clockGet(self: HangCatalogTimeline): HangCatalogClock | undefined;
export declare function clockSet(self: HangCatalogTimeline, value: HangCatalogClock | undefined): void;
export declare function intervalGet(self: HangCatalogTimeline): std.Duration | undefined;
export declare function intervalSet(self: HangCatalogTimeline, value: std.Duration | undefined): void;
export declare function isEmpty(self: HangCatalogTimeline): boolean;
export { default$ as default };

// HangCatalogVideo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
import type { HangCatalogOrientation } from "./HangCatalogOrientation.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangCatalogVideoProperties } from "./HangCatalogVideoProperties.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogVideo = rt.Handle<"HangCatalogVideo">;
export declare function debug(self: std.Ref<HangCatalogVideo>): string;
export declare function clone(self: std.Ref<HangCatalogVideo>): HangCatalogVideo;
export declare function eq(a: std.Ref<HangCatalogVideo>, b: std.Ref<HangCatalogVideo>): boolean;
export declare function default$(): HangCatalogVideo;
export declare function renditionsGet(self: std.Ref<HangCatalogVideo>): std.Ref<std.Tagged<([std.Str, HangCatalogVideoConfig])[], "moq_map_tuple_string_hang_catalog_VideoConfig">>;
export declare function renditionsSet(self: std.RefMut<HangCatalogVideo>, value: ([std.Str, HangCatalogVideoConfig])[]): void;
export declare function displayGet(self: std.Ref<HangCatalogVideo>): std.Ref<std.Tagged<HangCatalogDisplay | undefined, "moq_option_hang_catalog_Display">>;
export declare function displaySet(self: std.RefMut<HangCatalogVideo>, value: HangCatalogDisplay | undefined): void;
export declare function rotationGet(self: std.Ref<HangCatalogVideo>): std.f64 | undefined;
export declare function rotationSet(self: std.RefMut<HangCatalogVideo>, value: std.f64 | undefined): void;
export declare function flipGet(self: std.Ref<HangCatalogVideo>): boolean | undefined;
export declare function flipSet(self: std.RefMut<HangCatalogVideo>, value: boolean | undefined): void;
export declare function insert(self: std.RefMut<HangCatalogVideo>, name: std.Str | std.StrRef, config: HangCatalogVideoConfig): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalogVideo>, name: std.Str | std.StrRef): HangCatalogVideoConfig | undefined;
export declare function isEmpty(self: std.Ref<HangCatalogVideo>): boolean;
export declare function enabled(self: std.Ref<HangCatalogVideo>): ([std.Str, HangCatalogVideoConfig])[];
export declare function ranked(self: std.Ref<HangCatalogVideo>): ([std.Str, HangCatalogVideoConfig])[];
export declare function orientation(self: std.Ref<HangCatalogVideo>, config: std.Ref<HangCatalogVideoConfig>): HangCatalogOrientation | undefined;
export declare function setProperties(self: std.RefMut<HangCatalogVideo>, properties: HangCatalogVideoProperties): std.Result<undefined, HangError>;
export { default$ as default };

// HangCatalogVideoCodec.ts
import * as std from "@rust2/std";
import type { HangCatalogAv1 } from "./HangCatalogAv1.ts";
import type { HangCatalogH264 } from "./HangCatalogH264.ts";
import type { HangCatalogH265 } from "./HangCatalogH265.ts";
import type { HangCatalogVideoCodecKind } from "./HangCatalogVideoCodecKind.ts";
import type { HangCatalogVp9 } from "./HangCatalogVp9.ts";
export type HangCatalogVideoCodec = {
    tag: "H264";
    _0: HangCatalogH264;
} | {
    tag: "H265";
    _0: HangCatalogH265;
} | {
    tag: "VP9";
    _0: HangCatalogVp9;
} | {
    tag: "AV1";
    _0: HangCatalogAv1;
} | {
    tag: "VP8";
} | {
    tag: "Unknown";
    _0: std.Str;
};
export declare function toString(self: HangCatalogVideoCodec): string;
export declare function debug(self: HangCatalogVideoCodec): string;
export declare function eq(a: HangCatalogVideoCodec, b: HangCatalogVideoCodec): boolean;
export declare function kind(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogVideoCodec>, "moq_hang_catalog_VideoCodec">>): HangCatalogVideoCodecKind;
export declare function asRef(value: HangCatalogVideoCodec): std.OwnedRef<std.Tagged<std.DeepReadonly<HangCatalogVideoCodec>, "moq_hang_catalog_VideoCodec">>;
export declare function asMut(value: HangCatalogVideoCodec): std.OwnedRefMut<std.Tagged<HangCatalogVideoCodec, "moq_hang_catalog_VideoCodec">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangCatalogVideoCodec>, "moq_hang_catalog_VideoCodec">>): HangCatalogVideoCodec;

// HangCatalogVideoCodecKind.ts
export type HangCatalogVideoCodecKind = "H264" | "H265" | "VP8" | "VP9" | "AV1" | "Unknown";
export declare function debug(self: HangCatalogVideoCodecKind): string;

// HangCatalogVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogProjection } from "./HangCatalogProjection.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogVideoConfig = rt.Handle<"HangCatalogVideoConfig">;
export declare function debug(self: std.Ref<HangCatalogVideoConfig>): string;
export declare function clone(self: std.Ref<HangCatalogVideoConfig>): HangCatalogVideoConfig;
export declare function eq(a: std.Ref<HangCatalogVideoConfig>, b: std.Ref<HangCatalogVideoConfig>): boolean;
export declare function broadcastGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function broadcastSet(self: std.RefMut<HangCatalogVideoConfig>, value: PathRelative | undefined): void;
export declare function trackGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function trackSet(self: std.RefMut<HangCatalogVideoConfig>, value: std.Str | undefined): void;
export declare function labelGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function labelSet(self: std.RefMut<HangCatalogVideoConfig>, value: std.Str | undefined): void;
export declare function codecGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogVideoCodec>, "moq_hang_catalog_VideoCodec">>;
export declare function codecSet(self: std.RefMut<HangCatalogVideoConfig>, value: HangCatalogVideoCodec): void;
export declare function descriptionGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<std.Bytes | undefined, "moq_option_bytes">>;
export declare function descriptionSet(self: std.RefMut<HangCatalogVideoConfig>, value: Uint8Array | std.Bytes | undefined): void;
export declare function codedWidthGet(self: std.Ref<HangCatalogVideoConfig>): number | undefined;
export declare function codedWidthSet(self: std.RefMut<HangCatalogVideoConfig>, value: number | undefined): void;
export declare function codedHeightGet(self: std.Ref<HangCatalogVideoConfig>): number | undefined;
export declare function codedHeightSet(self: std.RefMut<HangCatalogVideoConfig>, value: number | undefined): void;
export declare function displayAspectWidthGet(self: std.Ref<HangCatalogVideoConfig>): number | undefined;
export declare function displayAspectWidthSet(self: std.RefMut<HangCatalogVideoConfig>, value: number | undefined): void;
export declare function displayAspectHeightGet(self: std.Ref<HangCatalogVideoConfig>): number | undefined;
export declare function displayAspectHeightSet(self: std.RefMut<HangCatalogVideoConfig>, value: number | undefined): void;
export declare function colorGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<HangCatalogColor | undefined, "moq_option_hang_catalog_Color">>;
export declare function colorSet(self: std.RefMut<HangCatalogVideoConfig>, value: HangCatalogColor | undefined): void;
export declare function projectionGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<HangCatalogProjection | undefined, "moq_option_hang_catalog_Projection">>;
export declare function projectionSet(self: std.RefMut<HangCatalogVideoConfig>, value: HangCatalogProjection | undefined): void;
export declare function stereoGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<std.Tagged<HangCatalogStereo | undefined, "moq_option_hang_catalog_Stereo">>;
export declare function stereoSet(self: std.RefMut<HangCatalogVideoConfig>, value: HangCatalogStereo | undefined): void;
export declare function interlacedGet(self: std.Ref<HangCatalogVideoConfig>): boolean;
export declare function interlacedSet(self: std.RefMut<HangCatalogVideoConfig>, value: boolean): void;
export declare function bitrateGet(self: std.Ref<HangCatalogVideoConfig>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangCatalogVideoConfig>, value: std.u64 | undefined): void;
export declare function enabledGet(self: std.Ref<HangCatalogVideoConfig>): boolean;
export declare function enabledSet(self: std.RefMut<HangCatalogVideoConfig>, value: boolean): void;
export declare function preferenceGet(self: std.Ref<HangCatalogVideoConfig>): number;
export declare function preferenceSet(self: std.RefMut<HangCatalogVideoConfig>, value: number): void;
export declare function framerateGet(self: std.Ref<HangCatalogVideoConfig>): std.f64 | undefined;
export declare function framerateSet(self: std.RefMut<HangCatalogVideoConfig>, value: std.f64 | undefined): void;
export declare function reorderGet(self: std.Ref<HangCatalogVideoConfig>): number | undefined;
export declare function reorderSet(self: std.RefMut<HangCatalogVideoConfig>, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: std.Ref<HangCatalogVideoConfig>): boolean | undefined;
export declare function optimizeForLatencySet(self: std.RefMut<HangCatalogVideoConfig>, value: boolean | undefined): void;
export declare function containerGet(self: std.Ref<HangCatalogVideoConfig>): std.Ref<HangCatalogContainer>;
export declare function containerSet(self: std.RefMut<HangCatalogVideoConfig>, value: HangCatalogContainer): void;
export declare function jitterGet(self: std.Ref<HangCatalogVideoConfig>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<HangCatalogVideoConfig>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<HangCatalogVideoConfig>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<HangCatalogVideoConfig>, value: std.Duration | undefined): void;
export declare function new$(codec: HangCatalogVideoCodec): HangCatalogVideoConfig;
export declare function sameIdentity(self: std.Ref<HangCatalogVideoConfig>, other: std.Ref<HangCatalogVideoConfig>): boolean;
export { new$ as new };

// HangCatalogVideoProperties.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
export type HangCatalogVideoProperties = rt.Handle<"HangCatalogVideoProperties">;
export declare function debug(self: std.Ref<HangCatalogVideoProperties>): string;
export declare function clone(self: std.Ref<HangCatalogVideoProperties>): HangCatalogVideoProperties;
export declare function eq(a: std.Ref<HangCatalogVideoProperties>, b: std.Ref<HangCatalogVideoProperties>): boolean;
export declare function default$(): HangCatalogVideoProperties;
export declare function displayGet(self: std.Ref<HangCatalogVideoProperties>): std.Ref<std.Tagged<HangCatalogDisplay | undefined, "moq_option_hang_catalog_Display">>;
export declare function displaySet(self: std.RefMut<HangCatalogVideoProperties>, value: HangCatalogDisplay | undefined): void;
export declare function rotationGet(self: std.Ref<HangCatalogVideoProperties>): std.f64 | undefined;
export declare function rotationSet(self: std.RefMut<HangCatalogVideoProperties>, value: std.f64 | undefined): void;
export declare function flipGet(self: std.Ref<HangCatalogVideoProperties>): boolean | undefined;
export declare function flipSet(self: std.RefMut<HangCatalogVideoProperties>, value: boolean | undefined): void;
export { default$ as default };

// HangCatalogVp9.ts
export type HangCatalogVp9 = {
    profile: number;
    level: number;
    bitDepth: number;
    chromaSubsampling: number;
    colorPrimaries: number;
    transferCharacteristics: number;
    matrixCoefficients: number;
    fullRange: boolean;
};
export declare function toString(self: HangCatalogVp9): string;
export declare function debug(self: HangCatalogVp9): string;
export declare function eq(a: HangCatalogVp9, b: HangCatalogVp9): boolean;
export declare function default$(): HangCatalogVp9;
export { default$ as default };

// HangCatalog_Extra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangCatalog_Extra_ } from "./HangCatalog_Extra_.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalog_Extra = rt.Handle<"HangCatalog_Extra">;
export declare function debug(self: std.Ref<HangCatalog_Extra>): string;
export declare function clone(self: std.Ref<HangCatalog_Extra>): HangCatalog_Extra;
export declare function eq(a: std.Ref<HangCatalog_Extra>, b: std.Ref<HangCatalog_Extra>): boolean;
export declare function default$(): HangCatalog_Extra;
export declare function videoGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogVideo>;
export declare function videoSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogVideo): void;
export declare function audioGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogAudio>;
export declare function audioSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogAudio): void;
export declare function syncGet(self: std.Ref<HangCatalog_Extra>): HangCatalogTimeline;
export declare function syncSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogTimeline): void;
export declare function textGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogText>;
export declare function textSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogText): void;
export declare function jsonGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogJson>;
export declare function jsonSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogJson): void;
export declare function binaryGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogBinary>;
export declare function binarySet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogBinary): void;
export declare function statsGet(self: std.Ref<HangCatalog_Extra>): std.Ref<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>;
export declare function statsSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: std.Ref<HangCatalog_Extra>): std.Ref<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>;
export declare function echoSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: std.Ref<HangCatalog_Extra>): std.Ref<std.Tagged<([std.Str, HangCatalogInclude])[], "moq_map_tuple_string_hang_catalog_Include">>;
export declare function includeSet(self: std.RefMut<HangCatalog_Extra>, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function extGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalog_Extra_>;
export declare function extSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalog_Extra_): void;
export declare function skippedGet(self: std.Ref<HangCatalog_Extra>): std.Ref<HangCatalogSkipped>;
export declare function skippedSet(self: std.RefMut<HangCatalog_Extra>, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: std.Ref<HangCatalog_Extra>): std.Result<undefined, HangError>;
export declare function withoutExt(self: std.Ref<HangCatalog_Extra>): HangCatalog;
export declare function fromSlice(v: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalog_Extra, HangError>;
export declare function fromReader(reader: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalog_Extra, HangError>;
export declare function toJson(self: std.Ref<HangCatalog_Extra>): std.Result<std.Str, HangError>;
export declare function toVec(self: std.Ref<HangCatalog_Extra>): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: std.Ref<HangCatalog_Extra>, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;
export { default$ as default };

// HangCatalog_Extra_.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangError } from "./HangError.ts";
import type { Json } from "./Json.ts";
export type HangCatalog_Extra_ = rt.Handle<"HangCatalog_Extra_">;
export declare function debug(self: std.Ref<HangCatalog_Extra_>): string;
export declare function clone(self: std.Ref<HangCatalog_Extra_>): HangCatalog_Extra_;
export declare function eq(a: std.Ref<HangCatalog_Extra_>, b: std.Ref<HangCatalog_Extra_>): boolean;
export declare function default$(): HangCatalog_Extra_;
export declare function get(self: std.Ref<HangCatalog_Extra_>, name: std.Str | std.StrRef): std.Ref<Json> | undefined;
export declare function iter(self: std.Ref<HangCatalog_Extra_>): ([std.Str, Json])[];
export declare function len(self: std.Ref<HangCatalog_Extra_>): number;
export declare function isEmpty(self: std.Ref<HangCatalog_Extra_>): boolean;
export declare function set(self: std.RefMut<HangCatalog_Extra_>, name: std.Str, value: Json): std.Result<undefined, HangError>;
export declare function remove(self: std.RefMut<HangCatalog_Extra_>, name: std.Str | std.StrRef): Json | undefined;
export { default$ as default };

// HangContainerFrame.ts
import * as std from "@rust2/std";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangError } from "./HangError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangContainerFrame = {
    timestamp: Timestamp;
    payload: std.Bytes;
};
export declare function debug(self: HangContainerFrame): string;
export declare function encode(self: std.Ref<std.Tagged<std.DeepReadonly<HangContainerFrame>, "moq_hang_container_Frame">>, buf: std.Place<Uint8Array>): std.Result<undefined, HangError>;
export declare function decode(buf: Uint8Array | std.Bytes): std.Result<HangContainerFrame, HangError>;
export declare function writeTo(self: std.Ref<std.Tagged<std.DeepReadonly<HangContainerFrame>, "moq_hang_container_Frame">>, group: std.RefMut<GroupProducer>): std.Result<undefined, HangError>;
export declare function asRef(value: HangContainerFrame): std.OwnedRef<std.Tagged<std.DeepReadonly<HangContainerFrame>, "moq_hang_container_Frame">>;
export declare function asMut(value: HangContainerFrame): std.OwnedRefMut<std.Tagged<HangContainerFrame, "moq_hang_container_Frame">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<HangContainerFrame>, "moq_hang_container_Frame">>): HangContainerFrame;

// HangEchoArrival.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangEchoArrival = rt.Handle<"HangEchoArrival">;
export declare function debug(self: std.Ref<HangEchoArrival>): string;
export declare function clone(self: std.Ref<HangEchoArrival>): HangEchoArrival;
export declare function eq(a: std.Ref<HangEchoArrival>, b: std.Ref<HangEchoArrival>): boolean;
export declare function timestampGet(self: std.Ref<HangEchoArrival>): Timestamp;
export declare function timestampSet(self: std.RefMut<HangEchoArrival>, value: Timestamp): void;
export declare function wallGet(self: std.Ref<HangEchoArrival>): ClockWall;
export declare function wallSet(self: std.RefMut<HangEchoArrival>, value: ClockWall): void;
export declare function new$(timestamp: Timestamp, wall: ClockWall): HangEchoArrival;
export { new$ as new };

// HangEchoRendition.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangEchoArrival } from "./HangEchoArrival.ts";
export type HangEchoRendition = rt.Handle<"HangEchoRendition">;
export declare function debug(self: std.Ref<HangEchoRendition>): string;
export declare function clone(self: std.Ref<HangEchoRendition>): HangEchoRendition;
export declare function eq(a: std.Ref<HangEchoRendition>, b: std.Ref<HangEchoRendition>): boolean;
export declare function default$(): HangEchoRendition;
export declare function framesGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function framesSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function bytesGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function bytesSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function decodedGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function decodedSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function lateGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function lateSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function errorsGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function errorsSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function stallsGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function stallsSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function underrunsGet(self: std.Ref<HangEchoRendition>): std.u64;
export declare function underrunsSet(self: std.RefMut<HangEchoRendition>, value: std.u64): void;
export declare function stalledGet(self: std.Ref<HangEchoRendition>): std.Duration;
export declare function stalledSet(self: std.RefMut<HangEchoRendition>, value: std.Duration): void;
export declare function arrivalGet(self: std.Ref<HangEchoRendition>): std.Ref<std.Tagged<HangEchoArrival | undefined, "moq_option_hang_echo_Arrival">>;
export declare function arrivalSet(self: std.RefMut<HangEchoRendition>, value: HangEchoArrival | undefined): void;
export { default$ as default };

// HangEchoSnapshot.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangEchoSnapshot = rt.Handle<"HangEchoSnapshot">;
export declare function debug(self: std.Ref<HangEchoSnapshot>): string;
export declare function clone(self: std.Ref<HangEchoSnapshot>): HangEchoSnapshot;
export declare function eq(a: std.Ref<HangEchoSnapshot>, b: std.Ref<HangEchoSnapshot>): boolean;
export declare function default$(): HangEchoSnapshot;
export declare function transportGet(self: std.Ref<HangEchoSnapshot>): std.Ref<HangStatsTransport>;
export declare function transportSet(self: std.RefMut<HangEchoSnapshot>, value: HangStatsTransport): void;
export declare function renditionsGet(self: std.Ref<HangEchoSnapshot>): std.Ref<std.Tagged<([std.Str, HangEchoRendition])[], "moq_map_tuple_string_hang_echo_Rendition">>;
export declare function renditionsSet(self: std.RefMut<HangEchoSnapshot>, value: ([std.Str, HangEchoRendition])[]): void;
export { default$ as default };

// HangEchoSnapshotString.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangEchoSnapshotString = rt.Handle<"HangEchoSnapshotString">;
export declare function debug(self: std.Ref<HangEchoSnapshotString>): string;
export declare function clone(self: std.Ref<HangEchoSnapshotString>): HangEchoSnapshotString;
export declare function eq(a: std.Ref<HangEchoSnapshotString>, b: std.Ref<HangEchoSnapshotString>): boolean;
export declare function default$(): HangEchoSnapshotString;
export declare function transportGet(self: std.Ref<HangEchoSnapshotString>): std.Ref<HangStatsTransport>;
export declare function transportSet(self: std.RefMut<HangEchoSnapshotString>, value: HangStatsTransport): void;
export declare function renditionsGet(self: std.Ref<HangEchoSnapshotString>): std.Ref<std.Tagged<([std.Str, HangEchoRendition])[], "moq_map_tuple_string_hang_echo_Rendition">>;
export declare function renditionsSet(self: std.RefMut<HangEchoSnapshotString>, value: ([std.Str, HangEchoRendition])[]): void;
export declare function extGet(self: std.Ref<HangEchoSnapshotString>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function extSet(self: std.RefMut<HangEchoSnapshotString>, value: std.Str): void;
export { default$ as default };

// HangError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangError = rt.Handle<"HangError">;
export declare function toString(self: std.Ref<HangError>): string;
export declare function debug(self: std.Ref<HangError>): string;
export declare function clone(self: std.Ref<HangError>): HangError;

// HangHealthConnection.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthConnection = rt.Handle<"HangHealthConnection">;
export declare function debug(self: std.Ref<HangHealthConnection>): string;
export declare function clone(self: std.Ref<HangHealthConnection>): HangHealthConnection;
export declare function eq(a: std.Ref<HangHealthConnection>, b: std.Ref<HangHealthConnection>): boolean;
export declare function default$(): HangHealthConnection;
export declare function verdictGet(self: std.Ref<HangHealthConnection>): HangHealthVerdict;
export declare function verdictSet(self: std.RefMut<HangHealthConnection>, value: HangHealthVerdict): void;
export declare function evidenceGet(self: std.Ref<HangHealthConnection>): std.Ref<std.Tagged<HangHealthEvidence[], "moq_vec_hang_health_Evidence">>;
export declare function evidenceSet(self: std.RefMut<HangHealthConnection>, value: HangHealthEvidence[]): void;
export declare function staleGet(self: std.Ref<HangHealthConnection>): boolean;
export declare function staleSet(self: std.RefMut<HangHealthConnection>, value: boolean): void;
export declare function lostBytesGet(self: std.Ref<HangHealthConnection>): std.u64 | undefined;
export declare function lostBytesSet(self: std.RefMut<HangHealthConnection>, value: std.u64 | undefined): void;
export declare function lostPacketsGet(self: std.Ref<HangHealthConnection>): std.u64 | undefined;
export declare function lostPacketsSet(self: std.RefMut<HangHealthConnection>, value: std.u64 | undefined): void;
export { default$ as default };

// HangHealthEvidence.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthInput } from "./HangHealthInput.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthEvidence = rt.Handle<"HangHealthEvidence">;
export declare function debug(self: std.Ref<HangHealthEvidence>): string;
export declare function clone(self: std.Ref<HangHealthEvidence>): HangHealthEvidence;
export declare function eq(a: std.Ref<HangHealthEvidence>, b: std.Ref<HangHealthEvidence>): boolean;
export declare function inputGet(self: std.Ref<HangHealthEvidence>): HangHealthInput;
export declare function inputSet(self: std.RefMut<HangHealthEvidence>, value: HangHealthInput): void;
export declare function valueGet(self: std.Ref<HangHealthEvidence>): std.f64 | undefined;
export declare function valueSet(self: std.RefMut<HangHealthEvidence>, value: std.f64 | undefined): void;
export declare function verdictGet(self: std.Ref<HangHealthEvidence>): HangHealthVerdict;
export declare function verdictSet(self: std.RefMut<HangHealthEvidence>, value: HangHealthVerdict): void;

// HangHealthInput.ts
export type HangHealthInput = "Rtt" | "Loss" | "Headroom" | "Skipped" | "Late" | "Errors" | "Stalled";
export declare function debug(self: HangHealthInput): string;

// HangHealthLimitsDuration.ts
import * as std from "@rust2/std";
export type HangHealthLimitsDuration = {
    degraded: std.Duration;
    unhealthy: std.Duration;
};
export declare function debug(self: HangHealthLimitsDuration): string;
export declare function eq(a: HangHealthLimitsDuration, b: HangHealthLimitsDuration): boolean;

// HangHealthLimitsF64.ts
import * as std from "@rust2/std";
export type HangHealthLimitsF64 = {
    degraded: std.f64;
    unhealthy: std.f64;
};
export declare function debug(self: HangHealthLimitsF64): string;
export declare function eq(a: HangHealthLimitsF64, b: HangHealthLimitsF64): boolean;

// HangHealthObserver.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Identity } from "./Identity.ts";
import type { Path } from "./Path.ts";
export type HangHealthObserver = rt.Handle<"HangHealthObserver">;
export declare function debug(self: std.Ref<HangHealthObserver>): string;
export declare function clone(self: std.Ref<HangHealthObserver>): HangHealthObserver;
export declare function eq(a: std.Ref<HangHealthObserver>, b: std.Ref<HangHealthObserver>): boolean;
export declare function pathGet(self: std.Ref<HangHealthObserver>): std.Ref<Path>;
export declare function pathSet(self: std.RefMut<HangHealthObserver>, value: Path): void;
export declare function identityGet(self: std.Ref<HangHealthObserver>): std.Ref<std.Tagged<Identity | undefined, "moq_option_Identity">>;
export declare function identitySet(self: std.RefMut<HangHealthObserver>, value: Identity | undefined): void;
export declare function new$(path: Path, identity: Identity | undefined): HangHealthObserver;
export { new$ as new };

// HangHealthPublisherThresholds.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthPublisherThresholds = rt.Handle<"HangHealthPublisherThresholds">;
export declare function debug(self: std.Ref<HangHealthPublisherThresholds>): string;
export declare function clone(self: std.Ref<HangHealthPublisherThresholds>): HangHealthPublisherThresholds;
export declare function eq(a: std.Ref<HangHealthPublisherThresholds>, b: std.Ref<HangHealthPublisherThresholds>): boolean;
export declare function skippedGet(self: std.Ref<HangHealthPublisherThresholds>): HangHealthLimitsF64;
export declare function skippedSet(self: std.RefMut<HangHealthPublisherThresholds>, value: HangHealthLimitsF64): void;

// HangHealthRendition.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthRendition = rt.Handle<"HangHealthRendition">;
export declare function debug(self: std.Ref<HangHealthRendition>): string;
export declare function clone(self: std.Ref<HangHealthRendition>): HangHealthRendition;
export declare function eq(a: std.Ref<HangHealthRendition>, b: std.Ref<HangHealthRendition>): boolean;
export declare function default$(): HangHealthRendition;
export declare function verdictGet(self: std.Ref<HangHealthRendition>): HangHealthVerdict;
export declare function verdictSet(self: std.RefMut<HangHealthRendition>, value: HangHealthVerdict): void;
export declare function evidenceGet(self: std.Ref<HangHealthRendition>): std.Ref<std.Tagged<HangHealthEvidence[], "moq_vec_hang_health_Evidence">>;
export declare function evidenceSet(self: std.RefMut<HangHealthRendition>, value: HangHealthEvidence[]): void;
export declare function framesGet(self: std.Ref<HangHealthRendition>): std.u64 | undefined;
export declare function framesSet(self: std.RefMut<HangHealthRendition>, value: std.u64 | undefined): void;
export declare function bytesGet(self: std.Ref<HangHealthRendition>): std.u64 | undefined;
export declare function bytesSet(self: std.RefMut<HangHealthRendition>, value: std.u64 | undefined): void;
export declare function bitrateGet(self: std.Ref<HangHealthRendition>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangHealthRendition>, value: std.u64 | undefined): void;
export { default$ as default };

// HangHealthReportEchoSnapshotString.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangEchoSnapshotString } from "./HangEchoSnapshotString.ts";
import type { HangHealthObserver } from "./HangHealthObserver.ts";
export type HangHealthReportEchoSnapshotString = rt.Handle<"HangHealthReportEchoSnapshotString">;
export declare function debug(self: std.Ref<HangHealthReportEchoSnapshotString>): string;
export declare function clone(self: std.Ref<HangHealthReportEchoSnapshotString>): HangHealthReportEchoSnapshotString;
export declare function eq(a: std.Ref<HangHealthReportEchoSnapshotString>, b: std.Ref<HangHealthReportEchoSnapshotString>): boolean;
export declare function observerGet(self: std.Ref<HangHealthReportEchoSnapshotString>): std.Ref<HangHealthObserver>;
export declare function observerSet(self: std.RefMut<HangHealthReportEchoSnapshotString>, value: HangHealthObserver): void;
export declare function snapshotGet(self: std.Ref<HangHealthReportEchoSnapshotString>): std.Ref<HangEchoSnapshotString>;
export declare function snapshotSet(self: std.RefMut<HangHealthReportEchoSnapshotString>, value: HangEchoSnapshotString): void;
export declare function new$(observer: HangHealthObserver, snapshot: HangEchoSnapshotString): HangHealthReportEchoSnapshotString;
export { new$ as new };

// HangHealthReportStatsSnapshotString.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthObserver } from "./HangHealthObserver.ts";
import type { HangStatsSnapshotString } from "./HangStatsSnapshotString.ts";
export type HangHealthReportStatsSnapshotString = rt.Handle<"HangHealthReportStatsSnapshotString">;
export declare function debug(self: std.Ref<HangHealthReportStatsSnapshotString>): string;
export declare function clone(self: std.Ref<HangHealthReportStatsSnapshotString>): HangHealthReportStatsSnapshotString;
export declare function eq(a: std.Ref<HangHealthReportStatsSnapshotString>, b: std.Ref<HangHealthReportStatsSnapshotString>): boolean;
export declare function observerGet(self: std.Ref<HangHealthReportStatsSnapshotString>): std.Ref<HangHealthObserver>;
export declare function observerSet(self: std.RefMut<HangHealthReportStatsSnapshotString>, value: HangHealthObserver): void;
export declare function snapshotGet(self: std.Ref<HangHealthReportStatsSnapshotString>): std.Ref<HangStatsSnapshotString>;
export declare function snapshotSet(self: std.RefMut<HangHealthReportStatsSnapshotString>, value: HangStatsSnapshotString): void;
export declare function new$(observer: HangHealthObserver, snapshot: HangStatsSnapshotString): HangHealthReportStatsSnapshotString;
export { new$ as new };

// HangHealthReset.ts
export type HangHealthReset = "Decrease" | "Replaced";
export declare function debug(self: HangHealthReset): string;

// HangHealthRole.ts
export type HangHealthRole = "Publisher" | "Viewer";
export declare function debug(self: HangHealthRole): string;

// HangHealthThresholds.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthPublisherThresholds } from "./HangHealthPublisherThresholds.ts";
import type { HangHealthTransportThresholds } from "./HangHealthTransportThresholds.ts";
import type { HangHealthViewerThresholds } from "./HangHealthViewerThresholds.ts";
export type HangHealthThresholds = rt.Handle<"HangHealthThresholds">;
export declare function debug(self: std.Ref<HangHealthThresholds>): string;
export declare function clone(self: std.Ref<HangHealthThresholds>): HangHealthThresholds;
export declare function eq(a: std.Ref<HangHealthThresholds>, b: std.Ref<HangHealthThresholds>): boolean;
export declare function default$(): HangHealthThresholds;
export declare function staleGet(self: std.Ref<HangHealthThresholds>): std.Duration;
export declare function staleSet(self: std.RefMut<HangHealthThresholds>, value: std.Duration): void;
export declare function transportGet(self: std.Ref<HangHealthThresholds>): std.Ref<HangHealthTransportThresholds>;
export declare function transportSet(self: std.RefMut<HangHealthThresholds>, value: HangHealthTransportThresholds): void;
export declare function publisherGet(self: std.Ref<HangHealthThresholds>): std.Ref<HangHealthPublisherThresholds>;
export declare function publisherSet(self: std.RefMut<HangHealthThresholds>, value: HangHealthPublisherThresholds): void;
export declare function viewerGet(self: std.Ref<HangHealthThresholds>): std.Ref<HangHealthViewerThresholds>;
export declare function viewerSet(self: std.RefMut<HangHealthThresholds>, value: HangHealthViewerThresholds): void;
export { default$ as default };

// HangHealthTransportThresholds.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthLimitsDuration } from "./HangHealthLimitsDuration.ts";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthTransportThresholds = rt.Handle<"HangHealthTransportThresholds">;
export declare function debug(self: std.Ref<HangHealthTransportThresholds>): string;
export declare function clone(self: std.Ref<HangHealthTransportThresholds>): HangHealthTransportThresholds;
export declare function eq(a: std.Ref<HangHealthTransportThresholds>, b: std.Ref<HangHealthTransportThresholds>): boolean;
export declare function rttGet(self: std.Ref<HangHealthTransportThresholds>): HangHealthLimitsDuration;
export declare function rttSet(self: std.RefMut<HangHealthTransportThresholds>, value: HangHealthLimitsDuration): void;
export declare function lossGet(self: std.Ref<HangHealthTransportThresholds>): HangHealthLimitsF64;
export declare function lossSet(self: std.RefMut<HangHealthTransportThresholds>, value: HangHealthLimitsF64): void;
export declare function headroomGet(self: std.Ref<HangHealthTransportThresholds>): HangHealthLimitsF64;
export declare function headroomSet(self: std.RefMut<HangHealthTransportThresholds>, value: HangHealthLimitsF64): void;

// HangHealthVerdict.ts
export type HangHealthVerdict = "Unknown" | "Healthy" | "Degraded" | "Unhealthy";
export declare function debug(self: HangHealthVerdict): string;
export declare function partialCmp(a: HangHealthVerdict, b: HangHealthVerdict): number | undefined;
export declare function cmp(a: HangHealthVerdict, b: HangHealthVerdict): number;
export declare function default$(): HangHealthVerdict;
export { default$ as default };

// HangHealthViewerThresholds.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthViewerThresholds = rt.Handle<"HangHealthViewerThresholds">;
export declare function debug(self: std.Ref<HangHealthViewerThresholds>): string;
export declare function clone(self: std.Ref<HangHealthViewerThresholds>): HangHealthViewerThresholds;
export declare function eq(a: std.Ref<HangHealthViewerThresholds>, b: std.Ref<HangHealthViewerThresholds>): boolean;
export declare function lateGet(self: std.Ref<HangHealthViewerThresholds>): HangHealthLimitsF64;
export declare function lateSet(self: std.RefMut<HangHealthViewerThresholds>, value: HangHealthLimitsF64): void;
export declare function errorsGet(self: std.Ref<HangHealthViewerThresholds>): HangHealthLimitsF64;
export declare function errorsSet(self: std.RefMut<HangHealthViewerThresholds>, value: HangHealthLimitsF64): void;
export declare function stalledGet(self: std.Ref<HangHealthViewerThresholds>): HangHealthLimitsF64;
export declare function stalledSet(self: std.RefMut<HangHealthViewerThresholds>, value: HangHealthLimitsF64): void;

// HangStatsRendition.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangStatsRendition = rt.Handle<"HangStatsRendition">;
export declare function debug(self: std.Ref<HangStatsRendition>): string;
export declare function clone(self: std.Ref<HangStatsRendition>): HangStatsRendition;
export declare function eq(a: std.Ref<HangStatsRendition>, b: std.Ref<HangStatsRendition>): boolean;
export declare function default$(): HangStatsRendition;
export declare function framesGet(self: std.Ref<HangStatsRendition>): std.u64;
export declare function framesSet(self: std.RefMut<HangStatsRendition>, value: std.u64): void;
export declare function bytesGet(self: std.Ref<HangStatsRendition>): std.u64;
export declare function bytesSet(self: std.RefMut<HangStatsRendition>, value: std.u64): void;
export declare function keyframesGet(self: std.Ref<HangStatsRendition>): std.u64;
export declare function keyframesSet(self: std.RefMut<HangStatsRendition>, value: std.u64): void;
export declare function skippedGet(self: std.Ref<HangStatsRendition>): std.u64;
export declare function skippedSet(self: std.RefMut<HangStatsRendition>, value: std.u64): void;
export declare function bitrateGet(self: std.Ref<HangStatsRendition>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<HangStatsRendition>, value: std.u64 | undefined): void;
export { default$ as default };

// HangStatsSnapshot.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangStatsSnapshot = rt.Handle<"HangStatsSnapshot">;
export declare function debug(self: std.Ref<HangStatsSnapshot>): string;
export declare function clone(self: std.Ref<HangStatsSnapshot>): HangStatsSnapshot;
export declare function eq(a: std.Ref<HangStatsSnapshot>, b: std.Ref<HangStatsSnapshot>): boolean;
export declare function default$(): HangStatsSnapshot;
export declare function transportGet(self: std.Ref<HangStatsSnapshot>): std.Ref<HangStatsTransport>;
export declare function transportSet(self: std.RefMut<HangStatsSnapshot>, value: HangStatsTransport): void;
export declare function renditionsGet(self: std.Ref<HangStatsSnapshot>): std.Ref<std.Tagged<([std.Str, HangStatsRendition])[], "moq_map_tuple_string_hang_stats_Rendition">>;
export declare function renditionsSet(self: std.RefMut<HangStatsSnapshot>, value: ([std.Str, HangStatsRendition])[]): void;
export { default$ as default };

// HangStatsSnapshotString.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangStatsSnapshotString = rt.Handle<"HangStatsSnapshotString">;
export declare function debug(self: std.Ref<HangStatsSnapshotString>): string;
export declare function clone(self: std.Ref<HangStatsSnapshotString>): HangStatsSnapshotString;
export declare function eq(a: std.Ref<HangStatsSnapshotString>, b: std.Ref<HangStatsSnapshotString>): boolean;
export declare function default$(): HangStatsSnapshotString;
export declare function transportGet(self: std.Ref<HangStatsSnapshotString>): std.Ref<HangStatsTransport>;
export declare function transportSet(self: std.RefMut<HangStatsSnapshotString>, value: HangStatsTransport): void;
export declare function renditionsGet(self: std.Ref<HangStatsSnapshotString>): std.Ref<std.Tagged<([std.Str, HangStatsRendition])[], "moq_map_tuple_string_hang_stats_Rendition">>;
export declare function renditionsSet(self: std.RefMut<HangStatsSnapshotString>, value: ([std.Str, HangStatsRendition])[]): void;
export declare function extGet(self: std.Ref<HangStatsSnapshotString>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function extSet(self: std.RefMut<HangStatsSnapshotString>, value: std.Str): void;
export { default$ as default };

// HangStatsTransport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type HangStatsTransport = rt.Handle<"HangStatsTransport">;
export declare function debug(self: std.Ref<HangStatsTransport>): string;
export declare function clone(self: std.Ref<HangStatsTransport>): HangStatsTransport;
export declare function eq(a: std.Ref<HangStatsTransport>, b: std.Ref<HangStatsTransport>): boolean;
export declare function default$(): HangStatsTransport;
export declare function rttGet(self: std.Ref<HangStatsTransport>): std.Duration | undefined;
export declare function rttSet(self: std.RefMut<HangStatsTransport>, value: std.Duration | undefined): void;
export declare function rateGet(self: std.Ref<HangStatsTransport>): std.u64 | undefined;
export declare function rateSet(self: std.RefMut<HangStatsTransport>, value: std.u64 | undefined): void;
export declare function lostBytesGet(self: std.Ref<HangStatsTransport>): std.u64 | undefined;
export declare function lostBytesSet(self: std.RefMut<HangStatsTransport>, value: std.u64 | undefined): void;
export declare function lostPacketsGet(self: std.Ref<HangStatsTransport>): std.u64 | undefined;
export declare function lostPacketsSet(self: std.RefMut<HangStatsTransport>, value: std.u64 | undefined): void;
export declare function sentBytesGet(self: std.Ref<HangStatsTransport>): std.u64 | undefined;
export declare function sentBytesSet(self: std.RefMut<HangStatsTransport>, value: std.u64 | undefined): void;
export declare function uptimeGet(self: std.Ref<HangStatsTransport>): std.Duration | undefined;
export declare function uptimeSet(self: std.RefMut<HangStatsTransport>, value: std.Duration | undefined): void;
export declare function ageGet(self: std.Ref<HangStatsTransport>): std.Duration | undefined;
export declare function ageSet(self: std.RefMut<HangStatsTransport>, value: std.Duration | undefined): void;
export { default$ as default };

// Identity.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Identity = rt.Handle<"Identity">;
export declare function toString(self: std.Ref<Identity>): string;
export declare function debug(self: std.Ref<Identity>): string;
export declare function clone(self: std.Ref<Identity>): Identity;
export declare function eq(a: std.Ref<Identity>, b: std.Ref<Identity>): boolean;
export declare function hash(self: std.Ref<Identity>): std.u64;
export declare function partialCmp(a: std.Ref<Identity>, b: std.Ref<Identity>): number | undefined;
export declare function cmp(a: std.Ref<Identity>, b: std.Ref<Identity>): number;
export declare function random(): Identity;
export declare function asStr(self: std.Ref<Identity>): std.StrRef;
export declare function isMinted(self: std.Ref<Identity>): boolean;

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

// InvalidPrefix.ts
import * as std from "@rust2/std";
export type InvalidPrefix = {
    tag: "Wildcard";
    _0: std.Str;
} | {
    tag: "EmptySegment";
} | {
    tag: "InvalidSegment";
    _0: std.Str;
} | {
    tag: "TooManySegments";
};
export declare function toString(self: InvalidPrefix): string;
export declare function debug(self: InvalidPrefix): string;
export declare function eq(a: InvalidPrefix, b: InvalidPrefix): boolean;

// Json.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Json = rt.Handle<"Json">;
export declare function parse(input: std.Str | std.StrRef): std.Result<Json, std.Str>;
export declare function toText(self: std.Ref<Json>): std.Str;

// MetaConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaSubscriber } from "./MetaSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MetaConsumer = rt.Handle<"MetaConsumer">;
export declare function clone(self: std.Ref<MetaConsumer>): MetaConsumer;
export declare function name(self: std.Ref<MetaConsumer>): std.StrRef;
export declare function broadcast(self: std.Ref<MetaConsumer>): std.Ref<BroadcastInfo>;
export declare function subscribe(self: std.Ref<MetaConsumer>, subscription: TrackSubscription | undefined): std.Call<std.Result<MetaSubscriber, Error_>>;

// MetaGroup.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { FrameInfo } from "./FrameInfo.ts";
export type MetaGroup = rt.Handle<"MetaGroup">;
export declare function debug(self: std.Ref<MetaGroup>): string;
export declare function index(self: std.Ref<MetaGroup>): std.u64;
export declare function nextHeader(self: std.RefMut<MetaGroup>): std.Call<std.Result<FrameInfo | undefined, Error_>>;
export declare function startGet(self: std.Ref<MetaGroup>): std.u64;

// MetaSubscriber.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaGroup } from "./MetaGroup.ts";
import type { TrackControl } from "./TrackControl.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MetaSubscriber = rt.Handle<"MetaSubscriber">;
export declare function info(self: std.Ref<MetaSubscriber>): std.Ref<TrackInfo>;
export declare function name(self: std.Ref<MetaSubscriber>): std.StrRef;
export declare function broadcast(self: std.Ref<MetaSubscriber>): std.Ref<BroadcastInfo>;
export declare function control(self: std.Ref<MetaSubscriber>): TrackControl;
export declare function recvGroup(self: std.RefMut<MetaSubscriber>): std.Call<std.Result<MetaGroup | undefined, Error_>>;
export declare function finished(self: std.RefMut<MetaSubscriber>): std.Call<std.Result<TrackPosition, Error_>>;
export declare function update(self: std.RefMut<MetaSubscriber>, subscription: TrackSubscription): std.Result<undefined, Error_>;

// MoqJsonTimedCatalog.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalog = rt.Handle<"MoqJsonTimedCatalog">;
export declare function debug(self: std.Ref<MoqJsonTimedCatalog>): string;
export declare function clone(self: std.Ref<MoqJsonTimedCatalog>): MoqJsonTimedCatalog;
export declare function eq(a: std.Ref<MoqJsonTimedCatalog>, b: std.Ref<MoqJsonTimedCatalog>): boolean;
export declare function valueGet(self: std.Ref<MoqJsonTimedCatalog>): std.Ref<HangCatalog>;
export declare function valueSet(self: std.RefMut<MoqJsonTimedCatalog>, value: HangCatalog): void;
export declare function atGet(self: std.Ref<MoqJsonTimedCatalog>): Timestamp;
export declare function atSet(self: std.RefMut<MoqJsonTimedCatalog>, value: Timestamp): void;
export declare function new$(value: HangCatalog, at: Timestamp): MoqJsonTimedCatalog;
export { new$ as new };

// MoqJsonTimedCatalogExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalogExt = rt.Handle<"MoqJsonTimedCatalogExt">;
export declare function debug(self: std.Ref<MoqJsonTimedCatalogExt>): string;
export declare function clone(self: std.Ref<MoqJsonTimedCatalogExt>): MoqJsonTimedCatalogExt;
export declare function eq(a: std.Ref<MoqJsonTimedCatalogExt>, b: std.Ref<MoqJsonTimedCatalogExt>): boolean;
export declare function valueGet(self: std.Ref<MoqJsonTimedCatalogExt>): std.Ref<HangCatalogExt>;
export declare function valueSet(self: std.RefMut<MoqJsonTimedCatalogExt>, value: HangCatalogExt): void;
export declare function atGet(self: std.Ref<MoqJsonTimedCatalogExt>): Timestamp;
export declare function atSet(self: std.RefMut<MoqJsonTimedCatalogExt>, value: Timestamp): void;
export declare function new$(value: HangCatalogExt, at: Timestamp): MoqJsonTimedCatalogExt;
export { new$ as new };

// MoqJsonTimedCatalogExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalogExtra = rt.Handle<"MoqJsonTimedCatalogExtra">;
export declare function debug(self: std.Ref<MoqJsonTimedCatalogExtra>): string;
export declare function clone(self: std.Ref<MoqJsonTimedCatalogExtra>): MoqJsonTimedCatalogExtra;
export declare function eq(a: std.Ref<MoqJsonTimedCatalogExtra>, b: std.Ref<MoqJsonTimedCatalogExtra>): boolean;
export declare function valueGet(self: std.Ref<MoqJsonTimedCatalogExtra>): std.Ref<HangCatalog_Extra>;
export declare function valueSet(self: std.RefMut<MoqJsonTimedCatalogExtra>, value: HangCatalog_Extra): void;
export declare function atGet(self: std.Ref<MoqJsonTimedCatalogExtra>): Timestamp;
export declare function atSet(self: std.RefMut<MoqJsonTimedCatalogExtra>, value: Timestamp): void;
export declare function new$(value: HangCatalog_Extra, at: Timestamp): MoqJsonTimedCatalogExtra;
export { new$ as new };

// MoqJsonTimedJson.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Json } from "./Json.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedJson = rt.Handle<"MoqJsonTimedJson">;
export declare function debug(self: std.Ref<MoqJsonTimedJson>): string;
export declare function clone(self: std.Ref<MoqJsonTimedJson>): MoqJsonTimedJson;
export declare function eq(a: std.Ref<MoqJsonTimedJson>, b: std.Ref<MoqJsonTimedJson>): boolean;
export declare function valueGet(self: std.Ref<MoqJsonTimedJson>): std.Ref<Json>;
export declare function valueSet(self: std.RefMut<MoqJsonTimedJson>, value: Json): void;
export declare function atGet(self: std.Ref<MoqJsonTimedJson>): Timestamp;
export declare function atSet(self: std.RefMut<MoqJsonTimedJson>, value: Timestamp): void;
export declare function new$(value: Json, at: Timestamp): MoqJsonTimedJson;
export { new$ as new };

// MuxBinding.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxBinding = rt.Handle<"MuxBinding">;
export declare function new$(broadcast: BroadcastConsumer): MuxBinding;
export declare function broadcast(self: std.Ref<MuxBinding>): std.Call<std.Result<BroadcastConsumer, MuxError>>;
export { new$ as new };

// MuxCatalogCatalogFormat.ts
import * as std from "@rust2/std";
export type MuxCatalogCatalogFormat = "Hang" | "Msf";
export declare function debug(self: MuxCatalogCatalogFormat): string;
export declare function default$(): MuxCatalogCatalogFormat;
export declare function DEFAULT(): MuxCatalogCatalogFormat;
export declare function extension(self: MuxCatalogCatalogFormat): std.StrRef;
export declare function detect(name: std.Str | std.StrRef): MuxCatalogCatalogFormat | undefined;
export { default$ as default };

// MuxCatalogConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfigExt } from "./MuxCatalogConfigExt.ts";
import type { MuxCatalogConfigExtra } from "./MuxCatalogConfigExtra.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfig = rt.Handle<"MuxCatalogConfig">;
export declare function clone(self: std.Ref<MuxCatalogConfig>): MuxCatalogConfig;
export declare function default$(): MuxCatalogConfig;
export declare function withCatalogExtra(self: MuxCatalogConfig, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfig, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfig, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfig, clock: MuxClock): MuxCatalogConfig;
export declare function withMaxAge(self: MuxCatalogConfig, maxAge: std.Duration | undefined): MuxCatalogConfig;
export declare function withBandwidth(self: MuxCatalogConfig, bandwidth: BandwidthAllocator): MuxCatalogConfig;
export { default$ as default };

// MuxCatalogConfigExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogConfigExtra } from "./MuxCatalogConfigExtra.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfigExt = rt.Handle<"MuxCatalogConfigExt">;
export declare function clone(self: std.Ref<MuxCatalogConfigExt>): MuxCatalogConfigExt;
export declare function withCatalogExtra(self: MuxCatalogConfigExt, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfigExt, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfigExt, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfigExt, clock: MuxClock): MuxCatalogConfigExt;
export declare function withMaxAge(self: MuxCatalogConfigExt, maxAge: std.Duration | undefined): MuxCatalogConfigExt;
export declare function withBandwidth(self: MuxCatalogConfigExt, bandwidth: BandwidthAllocator): MuxCatalogConfigExt;

// MuxCatalogConfigExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogConfigExt } from "./MuxCatalogConfigExt.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfigExtra = rt.Handle<"MuxCatalogConfigExtra">;
export declare function clone(self: std.Ref<MuxCatalogConfigExtra>): MuxCatalogConfigExtra;
export declare function withCatalogExtra(self: MuxCatalogConfigExtra, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfigExtra, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfigExtra, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfigExtra, clock: MuxClock): MuxCatalogConfigExtra;
export declare function withMaxAge(self: MuxCatalogConfigExtra, maxAge: std.Duration | undefined): MuxCatalogConfigExtra;
export declare function withBandwidth(self: MuxCatalogConfigExtra, bandwidth: BandwidthAllocator): MuxCatalogConfigExtra;

// MuxCatalogConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumer = rt.Handle<"MuxCatalogConsumer">;
export declare function new$(broadcast: std.Ref<BroadcastConsumer>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumer, MuxError>>;
export { new$ as new };

// MuxCatalogConsumerExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumerExt = rt.Handle<"MuxCatalogConsumerExt">;
export declare function new$(broadcast: std.Ref<BroadcastConsumer>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumerExt, MuxError>>;
export { new$ as new };

// MuxCatalogConsumerExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumerExtra = rt.Handle<"MuxCatalogConsumerExtra">;
export declare function new$(broadcast: std.Ref<BroadcastConsumer>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumerExtra, MuxError>>;
export { new$ as new };

// MuxCatalogEstimate.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCatalogEstimate = rt.Handle<"MuxCatalogEstimate">;
export declare function debug(self: std.Ref<MuxCatalogEstimate>): string;
export declare function clone(self: std.Ref<MuxCatalogEstimate>): MuxCatalogEstimate;
export declare function eq(a: std.Ref<MuxCatalogEstimate>, b: std.Ref<MuxCatalogEstimate>): boolean;
export declare function default$(): MuxCatalogEstimate;
export declare function jitterGet(self: std.Ref<MuxCatalogEstimate>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<MuxCatalogEstimate>, value: std.Duration | undefined): void;
export declare function bitrateGet(self: std.Ref<MuxCatalogEstimate>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<MuxCatalogEstimate>, value: std.u64 | undefined): void;
export declare function delayGet(self: std.Ref<MuxCatalogEstimate>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<MuxCatalogEstimate>, value: std.Duration | undefined): void;
export declare function framerateGet(self: std.Ref<MuxCatalogEstimate>): std.f64 | undefined;
export declare function framerateSet(self: std.RefMut<MuxCatalogEstimate>, value: std.f64 | undefined): void;
export declare function withJitter(self: MuxCatalogEstimate, jitter: std.Duration | undefined): MuxCatalogEstimate;
export declare function withBitrate(self: MuxCatalogEstimate, bitrate: std.u64 | undefined): MuxCatalogEstimate;
export declare function withDelay(self: MuxCatalogEstimate, delay: std.Duration | undefined): MuxCatalogEstimate;
export declare function withFramerate(self: MuxCatalogEstimate, framerate: std.f64 | undefined): MuxCatalogEstimate;
export { default$ as default };

// MuxCatalogGuard.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangError } from "./HangError.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogGuard = rt.Handle<"MuxCatalogGuard">;
export declare function commit(self: MuxCatalogGuard): std.Result<undefined, MuxError>;
export declare function videoGet(self: MuxCatalogGuard): HangCatalogVideo;
export declare function videoSet(self: MuxCatalogGuard, value: HangCatalogVideo): void;
export declare function audioGet(self: MuxCatalogGuard): HangCatalogAudio;
export declare function audioSet(self: MuxCatalogGuard, value: HangCatalogAudio): void;
export declare function syncGet(self: MuxCatalogGuard): HangCatalogTimeline;
export declare function syncSet(self: MuxCatalogGuard, value: HangCatalogTimeline): void;
export declare function textGet(self: MuxCatalogGuard): HangCatalogText;
export declare function textSet(self: MuxCatalogGuard, value: HangCatalogText): void;
export declare function jsonGet(self: MuxCatalogGuard): HangCatalogJson;
export declare function jsonSet(self: MuxCatalogGuard, value: HangCatalogJson): void;
export declare function binaryGet(self: MuxCatalogGuard): HangCatalogBinary;
export declare function binarySet(self: MuxCatalogGuard, value: HangCatalogBinary): void;
export declare function statsGet(self: MuxCatalogGuard): HangCatalogStats | undefined;
export declare function statsSet(self: MuxCatalogGuard, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: MuxCatalogGuard): HangCatalogEcho | undefined;
export declare function echoSet(self: MuxCatalogGuard, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: MuxCatalogGuard): ([std.Str, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuard, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function skippedGet(self: MuxCatalogGuard): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuard, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuard): std.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuard): HangCatalog;
export declare function toJson(self: MuxCatalogGuard): std.Result<std.Str, HangError>;
export declare function toVec(self: MuxCatalogGuard): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuard, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;

// MuxCatalogGuardExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangError } from "./HangError.ts";
import type { MuxContainerTsExt } from "./MuxContainerTsExt.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogGuardExt = rt.Handle<"MuxCatalogGuardExt">;
export declare function commit(self: MuxCatalogGuardExt): std.Result<undefined, MuxError>;
export declare function videoGet(self: MuxCatalogGuardExt): HangCatalogVideo;
export declare function videoSet(self: MuxCatalogGuardExt, value: HangCatalogVideo): void;
export declare function audioGet(self: MuxCatalogGuardExt): HangCatalogAudio;
export declare function audioSet(self: MuxCatalogGuardExt, value: HangCatalogAudio): void;
export declare function syncGet(self: MuxCatalogGuardExt): HangCatalogTimeline;
export declare function syncSet(self: MuxCatalogGuardExt, value: HangCatalogTimeline): void;
export declare function textGet(self: MuxCatalogGuardExt): HangCatalogText;
export declare function textSet(self: MuxCatalogGuardExt, value: HangCatalogText): void;
export declare function jsonGet(self: MuxCatalogGuardExt): HangCatalogJson;
export declare function jsonSet(self: MuxCatalogGuardExt, value: HangCatalogJson): void;
export declare function binaryGet(self: MuxCatalogGuardExt): HangCatalogBinary;
export declare function binarySet(self: MuxCatalogGuardExt, value: HangCatalogBinary): void;
export declare function statsGet(self: MuxCatalogGuardExt): HangCatalogStats | undefined;
export declare function statsSet(self: MuxCatalogGuardExt, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: MuxCatalogGuardExt): HangCatalogEcho | undefined;
export declare function echoSet(self: MuxCatalogGuardExt, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: MuxCatalogGuardExt): ([std.Str, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuardExt, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function extGet(self: MuxCatalogGuardExt): MuxContainerTsExt;
export declare function extSet(self: MuxCatalogGuardExt, value: MuxContainerTsExt): void;
export declare function skippedGet(self: MuxCatalogGuardExt): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuardExt, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuardExt): std.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuardExt): HangCatalog;
export declare function toJson(self: MuxCatalogGuardExt): std.Result<std.Str, HangError>;
export declare function toVec(self: MuxCatalogGuardExt): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuardExt, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;

// MuxCatalogGuardExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudio } from "./HangCatalogAudio.ts";
import type { HangCatalogBinary } from "./HangCatalogBinary.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJson } from "./HangCatalogJson.ts";
import type { HangCatalogSkipped } from "./HangCatalogSkipped.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogText } from "./HangCatalogText.ts";
import type { HangCatalogTimeline } from "./HangCatalogTimeline.ts";
import type { HangCatalogVideo } from "./HangCatalogVideo.ts";
import type { HangCatalog_Extra_ } from "./HangCatalog_Extra_.ts";
import type { HangError } from "./HangError.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogGuardExtra = rt.Handle<"MuxCatalogGuardExtra">;
export declare function commit(self: MuxCatalogGuardExtra): std.Result<undefined, MuxError>;
export declare function setSection(self: MuxCatalogGuardExtra, name: std.Str, value: Json): std.Result<undefined, MuxError>;
export declare function removeSection(self: MuxCatalogGuardExtra, name: std.Str | std.StrRef): Json | undefined;
export declare function videoGet(self: MuxCatalogGuardExtra): HangCatalogVideo;
export declare function videoSet(self: MuxCatalogGuardExtra, value: HangCatalogVideo): void;
export declare function audioGet(self: MuxCatalogGuardExtra): HangCatalogAudio;
export declare function audioSet(self: MuxCatalogGuardExtra, value: HangCatalogAudio): void;
export declare function syncGet(self: MuxCatalogGuardExtra): HangCatalogTimeline;
export declare function syncSet(self: MuxCatalogGuardExtra, value: HangCatalogTimeline): void;
export declare function textGet(self: MuxCatalogGuardExtra): HangCatalogText;
export declare function textSet(self: MuxCatalogGuardExtra, value: HangCatalogText): void;
export declare function jsonGet(self: MuxCatalogGuardExtra): HangCatalogJson;
export declare function jsonSet(self: MuxCatalogGuardExtra, value: HangCatalogJson): void;
export declare function binaryGet(self: MuxCatalogGuardExtra): HangCatalogBinary;
export declare function binarySet(self: MuxCatalogGuardExtra, value: HangCatalogBinary): void;
export declare function statsGet(self: MuxCatalogGuardExtra): HangCatalogStats | undefined;
export declare function statsSet(self: MuxCatalogGuardExtra, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: MuxCatalogGuardExtra): HangCatalogEcho | undefined;
export declare function echoSet(self: MuxCatalogGuardExtra, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: MuxCatalogGuardExtra): ([std.Str, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuardExtra, value: ([std.Str, HangCatalogInclude])[]): void;
export declare function extGet(self: MuxCatalogGuardExtra): HangCatalog_Extra_;
export declare function extSet(self: MuxCatalogGuardExtra, value: HangCatalog_Extra_): void;
export declare function skippedGet(self: MuxCatalogGuardExtra): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuardExtra, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuardExtra): std.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuardExtra): HangCatalog;
export declare function toJson(self: MuxCatalogGuardExtra): std.Result<std.Str, HangError>;
export declare function toVec(self: MuxCatalogGuardExtra): std.Result<std.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuardExtra, writer: Uint8Array | std.Bytes): std.Result<undefined, HangError>;

// MuxCatalogHangConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumer = rt.Handle<"MuxCatalogHangConsumer">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumer;
export declare function info(self: std.RefMut<MuxCatalogHangConsumer>): std.Call<std.Result<TrackInfo, MuxError>>;
export declare function next(self: std.RefMut<MuxCatalogHangConsumer>): std.Call<std.Result<MoqJsonTimedCatalog | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogHangConsumer>): std.Stream<std.Result<MoqJsonTimedCatalog, MuxError>>;
export { new$ as new };

// MuxCatalogHangConsumerExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumerExt = rt.Handle<"MuxCatalogHangConsumerExt">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumerExt;
export declare function info(self: std.RefMut<MuxCatalogHangConsumerExt>): std.Call<std.Result<TrackInfo, MuxError>>;
export declare function next(self: std.RefMut<MuxCatalogHangConsumerExt>): std.Call<std.Result<MoqJsonTimedCatalogExt | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogHangConsumerExt>): std.Stream<std.Result<MoqJsonTimedCatalogExt, MuxError>>;
export { new$ as new };

// MuxCatalogHangConsumerExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumerExtra = rt.Handle<"MuxCatalogHangConsumerExtra">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumerExtra;
export declare function info(self: std.RefMut<MuxCatalogHangConsumerExtra>): std.Call<std.Result<TrackInfo, MuxError>>;
export declare function next(self: std.RefMut<MuxCatalogHangConsumerExtra>): std.Call<std.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogHangConsumerExtra>): std.Stream<std.Result<MoqJsonTimedCatalogExtra, MuxError>>;
export { new$ as new };

// MuxCatalogHangWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerKind } from "./MuxContainerKind.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogHangWire = rt.Handle<"MuxCatalogHangWire">;
export declare function legacy(kind: MuxContainerKind): MuxCatalogHangWire;
export declare function cmaf(wire: MuxContainerFmp4Wire): MuxCatalogHangWire;
export declare function loc(kind: MuxContainerKind): MuxCatalogHangWire;
export declare function raw(kind: MuxContainerKind): MuxCatalogHangWire;
export declare function cts(kind: MuxContainerKind): MuxCatalogHangWire;
export declare function new$(container: std.Ref<HangCatalogContainer>, kind: MuxContainerKind): std.Result<MuxCatalogHangWire, MuxError>;
export { new$ as new };

// MuxCatalogMsfConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumer = rt.Handle<"MuxCatalogMsfConsumer">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumer;
export declare function next(self: std.RefMut<MuxCatalogMsfConsumer>): std.Call<std.Result<MoqJsonTimedCatalog | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogMsfConsumer>): std.Stream<std.Result<MoqJsonTimedCatalog, MuxError>>;
export { new$ as new };

// MuxCatalogMsfConsumerExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumerExt = rt.Handle<"MuxCatalogMsfConsumerExt">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumerExt;
export declare function next(self: std.RefMut<MuxCatalogMsfConsumerExt>): std.Call<std.Result<MoqJsonTimedCatalogExt | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogMsfConsumerExt>): std.Stream<std.Result<MoqJsonTimedCatalogExt, MuxError>>;
export { new$ as new };

// MuxCatalogMsfConsumerExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumerExtra = rt.Handle<"MuxCatalogMsfConsumerExtra">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumerExtra;
export declare function next(self: std.RefMut<MuxCatalogMsfConsumerExtra>): std.Call<std.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxCatalogMsfConsumerExtra>): std.Stream<std.Result<MoqJsonTimedCatalogExtra, MuxError>>;
export { new$ as new };

// MuxCatalogMsfError.ts
import * as std from "@rust2/std";
export type MuxCatalogMsfError = {
    tag: "UnresolvableNamespace";
    name: std.Str;
    namespace: std.Str;
} | {
    tag: "InvalidUtf8";
} | {
    tag: "ParseFrame";
} | {
    tag: "MissingCmafInit";
    _0: std.Str;
} | {
    tag: "MalformedInitData";
    _0: std.Str;
} | {
    tag: "MissingVideoCodec";
    _0: std.Str;
} | {
    tag: "MissingAudioCodec";
    _0: std.Str;
} | {
    tag: "UnsupportedPackaging";
    name: std.Str;
    packaging: std.Str;
} | {
    tag: "MissingTextCodec";
    _0: std.Str;
} | {
    tag: "InvalidVideoCodec";
    name: std.Str;
    codec: std.Str;
} | {
    tag: "InvalidAudioCodec";
    name: std.Str;
    codec: std.Str;
} | {
    tag: "MissingAudioParams";
    _0: std.Str;
} | {
    tag: "UnsupportedDerivationPackaging";
    name: std.Str;
    packaging: std.Str;
} | {
    tag: "MalformedAac";
    _0: std.Str;
} | {
    tag: "MalformedOpus";
    _0: std.Str;
} | {
    tag: "MalformedFlac";
    _0: std.Str;
} | {
    tag: "OpusTrailingBytes";
    _0: std.Str;
} | {
    tag: "UnsupportedDerivationCodec";
    _0: std.Str;
} | {
    tag: "MalformedInitSegment";
    _0: std.Str;
} | {
    tag: "MissingInitMoov";
    _0: std.Str;
} | {
    tag: "MissingAudioSampleEntry";
    _0: std.Str;
};
export declare function toString(self: MuxCatalogMsfError): string;
export declare function debug(self: MuxCatalogMsfError): string;

// MuxCatalogProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogGuard } from "./MuxCatalogGuard.ts";
import type { MuxCatalogHangConsumer } from "./MuxCatalogHangConsumer.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxClock } from "./MuxClock.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxJsonConfig } from "./MuxJsonConfig.ts";
import type { MuxJsonOptions } from "./MuxJsonOptions.ts";
import type { MuxJsonSnapshotJson } from "./MuxJsonSnapshotJson.ts";
import type { MuxJsonStreamJson } from "./MuxJsonStreamJson.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogProducer = rt.Handle<"MuxCatalogProducer">;
export declare function clone(self: std.Ref<MuxCatalogProducer>): MuxCatalogProducer;
export declare function new$(broadcast: std.RefMut<BroadcastProducer>, config: MuxCatalogConfig): std.Result<MuxCatalogProducer, MuxError>;
export declare function trackInfo(self: std.Ref<MuxCatalogProducer>, priority: number): TrackInfo;
export declare function timestamp(self: std.Ref<MuxCatalogProducer>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function mutate(self: std.RefMut<MuxCatalogProducer>, f: (a0: std.RefMut<HangCatalog>) => void, timestamp: Timestamp): std.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducer, timestamp: Timestamp): std.Result<MuxCatalogGuard, MuxError>;
export declare function nextTimestamp(self: std.Ref<MuxCatalogProducer>): Timestamp;
export declare function snapshot(self: std.Ref<MuxCatalogProducer>): HangCatalog;
export declare function clock(self: std.Ref<MuxCatalogProducer>): MuxClock;
export declare function timebase(self: std.Ref<MuxCatalogProducer>): MuxCatalogTimebase;
export declare function reserve(self: std.Ref<MuxCatalogProducer>): MuxCatalogReserved;
export declare function videoHangWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: std.Ref<MuxCatalogProducer>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedBinaryConfig(self: std.Ref<MuxCatalogProducer>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedVideoConfig(self: std.Ref<MuxCatalogProducer>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedAudioConfig(self: std.Ref<MuxCatalogProducer>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedTextConfig(self: std.Ref<MuxCatalogProducer>, name: std.Str | std.StrRef): boolean;
export declare function stats(self: std.Ref<MuxCatalogProducer>): ([std.Str, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, config: MuxJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: std.Ref<MuxCatalogProducer>, track: TrackProducer, config: HangCatalogJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: std.Ref<MuxCatalogProducer>): std.Result<MuxCatalogHangConsumer, Error_>;
export declare function abort(self: MuxCatalogProducer, err: Error_): void;
export declare function finish(self: std.RefMut<MuxCatalogProducer>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogProducerExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { MuxCatalogConfigExt } from "./MuxCatalogConfigExt.ts";
import type { MuxCatalogGuardExt } from "./MuxCatalogGuardExt.ts";
import type { MuxCatalogHangConsumerExt } from "./MuxCatalogHangConsumerExt.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxClock } from "./MuxClock.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxJsonConfig } from "./MuxJsonConfig.ts";
import type { MuxJsonOptions } from "./MuxJsonOptions.ts";
import type { MuxJsonSnapshotJson } from "./MuxJsonSnapshotJson.ts";
import type { MuxJsonStreamJson } from "./MuxJsonStreamJson.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogProducerExt = rt.Handle<"MuxCatalogProducerExt">;
export declare function clone(self: std.Ref<MuxCatalogProducerExt>): MuxCatalogProducerExt;
export declare function new$(broadcast: std.RefMut<BroadcastProducer>, config: MuxCatalogConfigExt): std.Result<MuxCatalogProducerExt, MuxError>;
export declare function trackInfo(self: std.Ref<MuxCatalogProducerExt>, priority: number): TrackInfo;
export declare function timestamp(self: std.Ref<MuxCatalogProducerExt>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function mutate(self: std.RefMut<MuxCatalogProducerExt>, f: (a0: std.RefMut<HangCatalogExt>) => void, timestamp: Timestamp): std.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducerExt, timestamp: Timestamp): std.Result<MuxCatalogGuardExt, MuxError>;
export declare function nextTimestamp(self: std.Ref<MuxCatalogProducerExt>): Timestamp;
export declare function snapshot(self: std.Ref<MuxCatalogProducerExt>): HangCatalogExt;
export declare function clock(self: std.Ref<MuxCatalogProducerExt>): MuxClock;
export declare function timebase(self: std.Ref<MuxCatalogProducerExt>): MuxCatalogTimebaseExt;
export declare function reserve(self: std.Ref<MuxCatalogProducerExt>): MuxCatalogReservedExt;
export declare function videoHangWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: std.Ref<MuxCatalogProducerExt>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedBinaryConfig(self: std.Ref<MuxCatalogProducerExt>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedVideoConfig(self: std.Ref<MuxCatalogProducerExt>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedAudioConfig(self: std.Ref<MuxCatalogProducerExt>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedTextConfig(self: std.Ref<MuxCatalogProducerExt>, name: std.Str | std.StrRef): boolean;
export declare function stats(self: std.Ref<MuxCatalogProducerExt>): ([std.Str, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, config: MuxJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: std.Ref<MuxCatalogProducerExt>, track: TrackProducer, config: HangCatalogJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: std.Ref<MuxCatalogProducerExt>): std.Result<MuxCatalogHangConsumerExt, Error_>;
export declare function abort(self: MuxCatalogProducerExt, err: Error_): void;
export declare function finish(self: std.RefMut<MuxCatalogProducerExt>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogProducerExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { MuxCatalogConfigExtra } from "./MuxCatalogConfigExtra.ts";
import type { MuxCatalogGuardExtra } from "./MuxCatalogGuardExtra.ts";
import type { MuxCatalogHangConsumerExtra } from "./MuxCatalogHangConsumerExtra.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxClock } from "./MuxClock.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxJsonConfig } from "./MuxJsonConfig.ts";
import type { MuxJsonOptions } from "./MuxJsonOptions.ts";
import type { MuxJsonSnapshotJson } from "./MuxJsonSnapshotJson.ts";
import type { MuxJsonStreamJson } from "./MuxJsonStreamJson.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogProducerExtra = rt.Handle<"MuxCatalogProducerExtra">;
export declare function clone(self: std.Ref<MuxCatalogProducerExtra>): MuxCatalogProducerExtra;
export declare function new$(broadcast: std.RefMut<BroadcastProducer>, config: MuxCatalogConfigExtra): std.Result<MuxCatalogProducerExtra, MuxError>;
export declare function trackInfo(self: std.Ref<MuxCatalogProducerExtra>, priority: number): TrackInfo;
export declare function timestamp(self: std.Ref<MuxCatalogProducerExtra>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function mutate(self: std.RefMut<MuxCatalogProducerExtra>, f: (a0: std.RefMut<HangCatalog_Extra>) => void, timestamp: Timestamp): std.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducerExtra, timestamp: Timestamp): std.Result<MuxCatalogGuardExtra, MuxError>;
export declare function nextTimestamp(self: std.Ref<MuxCatalogProducerExtra>): Timestamp;
export declare function snapshot(self: std.Ref<MuxCatalogProducerExtra>): HangCatalog_Extra;
export declare function clock(self: std.Ref<MuxCatalogProducerExtra>): MuxClock;
export declare function timebase(self: std.Ref<MuxCatalogProducerExtra>): MuxCatalogTimebaseExtra;
export declare function reserve(self: std.Ref<MuxCatalogProducerExtra>): MuxCatalogReservedExtra;
export declare function videoHangWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedBinaryConfig(self: std.Ref<MuxCatalogProducerExtra>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedVideoConfig(self: std.Ref<MuxCatalogProducerExtra>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedAudioConfig(self: std.Ref<MuxCatalogProducerExtra>, name: std.Str | std.StrRef): boolean;
export declare function isClaimedTextConfig(self: std.Ref<MuxCatalogProducerExtra>, name: std.Str | std.StrRef): boolean;
export declare function stats(self: std.Ref<MuxCatalogProducerExtra>): ([std.Str, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): std.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, config: MuxJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: std.Ref<MuxCatalogProducerExtra>, track: TrackProducer, config: HangCatalogJsonConfig): std.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: std.Ref<MuxCatalogProducerExtra>): std.Result<MuxCatalogHangConsumerExtra, Error_>;
export declare function abort(self: MuxCatalogProducerExtra, err: Error_): void;
export declare function finish(self: std.RefMut<MuxCatalogProducerExtra>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogReserved.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogReserved = rt.Handle<"MuxCatalogReserved">;
export declare function clone(self: std.Ref<MuxCatalogReserved>): MuxCatalogReserved;
export declare function withInterval(self: MuxCatalogReserved, interval: std.Duration | undefined): MuxCatalogReserved;
export declare function trackInfo(self: std.Ref<MuxCatalogReserved>, priority: number): TrackInfo;
export declare function videoHangWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogReserved>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxCatalogReserved>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;

// MuxCatalogReservedExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogReservedExt = rt.Handle<"MuxCatalogReservedExt">;
export declare function clone(self: std.Ref<MuxCatalogReservedExt>): MuxCatalogReservedExt;
export declare function withInterval(self: MuxCatalogReservedExt, interval: std.Duration | undefined): MuxCatalogReservedExt;
export declare function trackInfo(self: std.Ref<MuxCatalogReservedExt>, priority: number): TrackInfo;
export declare function videoHangWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogReservedExt>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxCatalogReservedExt>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;

// MuxCatalogReservedExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerProducerCtsWireAudioConfig } from "./MuxContainerProducerCtsWireAudioConfig.ts";
import type { MuxContainerProducerCtsWireBinaryConfig } from "./MuxContainerProducerCtsWireBinaryConfig.ts";
import type { MuxContainerProducerCtsWireJsonConfig } from "./MuxContainerProducerCtsWireJsonConfig.ts";
import type { MuxContainerProducerCtsWireTextConfig } from "./MuxContainerProducerCtsWireTextConfig.ts";
import type { MuxContainerProducerCtsWireVideoConfig } from "./MuxContainerProducerCtsWireVideoConfig.ts";
import type { MuxContainerProducerFmp4WireAudioConfig } from "./MuxContainerProducerFmp4WireAudioConfig.ts";
import type { MuxContainerProducerFmp4WireBinaryConfig } from "./MuxContainerProducerFmp4WireBinaryConfig.ts";
import type { MuxContainerProducerFmp4WireJsonConfig } from "./MuxContainerProducerFmp4WireJsonConfig.ts";
import type { MuxContainerProducerFmp4WireTextConfig } from "./MuxContainerProducerFmp4WireTextConfig.ts";
import type { MuxContainerProducerFmp4WireVideoConfig } from "./MuxContainerProducerFmp4WireVideoConfig.ts";
import type { MuxContainerProducerHangWireAudioConfig } from "./MuxContainerProducerHangWireAudioConfig.ts";
import type { MuxContainerProducerHangWireBinaryConfig } from "./MuxContainerProducerHangWireBinaryConfig.ts";
import type { MuxContainerProducerHangWireJsonConfig } from "./MuxContainerProducerHangWireJsonConfig.ts";
import type { MuxContainerProducerHangWireTextConfig } from "./MuxContainerProducerHangWireTextConfig.ts";
import type { MuxContainerProducerHangWireVideoConfig } from "./MuxContainerProducerHangWireVideoConfig.ts";
import type { MuxContainerProducerLegacyWireAudioConfig } from "./MuxContainerProducerLegacyWireAudioConfig.ts";
import type { MuxContainerProducerLegacyWireBinaryConfig } from "./MuxContainerProducerLegacyWireBinaryConfig.ts";
import type { MuxContainerProducerLegacyWireJsonConfig } from "./MuxContainerProducerLegacyWireJsonConfig.ts";
import type { MuxContainerProducerLegacyWireTextConfig } from "./MuxContainerProducerLegacyWireTextConfig.ts";
import type { MuxContainerProducerLegacyWireVideoConfig } from "./MuxContainerProducerLegacyWireVideoConfig.ts";
import type { MuxContainerProducerLocWireAudioConfig } from "./MuxContainerProducerLocWireAudioConfig.ts";
import type { MuxContainerProducerLocWireBinaryConfig } from "./MuxContainerProducerLocWireBinaryConfig.ts";
import type { MuxContainerProducerLocWireJsonConfig } from "./MuxContainerProducerLocWireJsonConfig.ts";
import type { MuxContainerProducerLocWireTextConfig } from "./MuxContainerProducerLocWireTextConfig.ts";
import type { MuxContainerProducerLocWireVideoConfig } from "./MuxContainerProducerLocWireVideoConfig.ts";
import type { MuxContainerProducerRawWireAudioConfig } from "./MuxContainerProducerRawWireAudioConfig.ts";
import type { MuxContainerProducerRawWireBinaryConfig } from "./MuxContainerProducerRawWireBinaryConfig.ts";
import type { MuxContainerProducerRawWireJsonConfig } from "./MuxContainerProducerRawWireJsonConfig.ts";
import type { MuxContainerProducerRawWireTextConfig } from "./MuxContainerProducerRawWireTextConfig.ts";
import type { MuxContainerProducerRawWireVideoConfig } from "./MuxContainerProducerRawWireVideoConfig.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCatalogReservedExtra = rt.Handle<"MuxCatalogReservedExtra">;
export declare function clone(self: std.Ref<MuxCatalogReservedExtra>): MuxCatalogReservedExtra;
export declare function withInterval(self: MuxCatalogReservedExtra, interval: std.Duration | undefined): MuxCatalogReservedExtra;
export declare function trackInfo(self: std.Ref<MuxCatalogReservedExtra>, priority: number): TrackInfo;
export declare function videoHangWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): std.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): std.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): std.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): std.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: std.Ref<MuxCatalogReservedExtra>, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): std.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxCatalogReservedExtra>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;

// MuxCatalogTimebase.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebase = rt.Handle<"MuxCatalogTimebase">;
export declare function clone(self: std.Ref<MuxCatalogTimebase>): MuxCatalogTimebase;
export declare function place(self: std.Ref<MuxCatalogTimebase>, pts: Timestamp, wall: ClockWall): std.Result<undefined, MuxError>;
export declare function shift(self: std.Ref<MuxCatalogTimebase>, pts: Timestamp): std.Result<Timestamp, MuxError>;

// MuxCatalogTimebaseExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebaseExt = rt.Handle<"MuxCatalogTimebaseExt">;
export declare function clone(self: std.Ref<MuxCatalogTimebaseExt>): MuxCatalogTimebaseExt;
export declare function place(self: std.Ref<MuxCatalogTimebaseExt>, pts: Timestamp, wall: ClockWall): std.Result<undefined, MuxError>;
export declare function shift(self: std.Ref<MuxCatalogTimebaseExt>, pts: Timestamp): std.Result<Timestamp, MuxError>;

// MuxCatalogTimebaseExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebaseExtra = rt.Handle<"MuxCatalogTimebaseExtra">;
export declare function clone(self: std.Ref<MuxCatalogTimebaseExtra>): MuxCatalogTimebaseExtra;
export declare function place(self: std.Ref<MuxCatalogTimebaseExtra>, pts: Timestamp, wall: ClockWall): std.Result<undefined, MuxError>;
export declare function shift(self: std.Ref<MuxCatalogTimebaseExtra>, pts: Timestamp): std.Result<Timestamp, MuxError>;

// MuxCatalogVideoHint.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
export type MuxCatalogVideoHint = rt.Handle<"MuxCatalogVideoHint">;
export declare function debug(self: std.Ref<MuxCatalogVideoHint>): string;
export declare function clone(self: std.Ref<MuxCatalogVideoHint>): MuxCatalogVideoHint;
export declare function eq(a: std.Ref<MuxCatalogVideoHint>, b: std.Ref<MuxCatalogVideoHint>): boolean;
export declare function default$(): MuxCatalogVideoHint;
export declare function codecGet(self: std.Ref<MuxCatalogVideoHint>): std.Ref<std.Tagged<HangCatalogVideoCodec | undefined, "moq_option_hang_catalog_VideoCodec">>;
export declare function codecSet(self: std.RefMut<MuxCatalogVideoHint>, value: HangCatalogVideoCodec | undefined): void;
export declare function codedWidthGet(self: std.Ref<MuxCatalogVideoHint>): number | undefined;
export declare function codedWidthSet(self: std.RefMut<MuxCatalogVideoHint>, value: number | undefined): void;
export declare function codedHeightGet(self: std.Ref<MuxCatalogVideoHint>): number | undefined;
export declare function codedHeightSet(self: std.RefMut<MuxCatalogVideoHint>, value: number | undefined): void;
export declare function displayAspectWidthGet(self: std.Ref<MuxCatalogVideoHint>): number | undefined;
export declare function displayAspectWidthSet(self: std.RefMut<MuxCatalogVideoHint>, value: number | undefined): void;
export declare function displayAspectHeightGet(self: std.Ref<MuxCatalogVideoHint>): number | undefined;
export declare function displayAspectHeightSet(self: std.RefMut<MuxCatalogVideoHint>, value: number | undefined): void;
export declare function colorGet(self: std.Ref<MuxCatalogVideoHint>): std.Ref<std.Tagged<HangCatalogColor | undefined, "moq_option_hang_catalog_Color">>;
export declare function colorSet(self: std.RefMut<MuxCatalogVideoHint>, value: HangCatalogColor | undefined): void;
export declare function bitrateGet(self: std.Ref<MuxCatalogVideoHint>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<MuxCatalogVideoHint>, value: std.u64 | undefined): void;
export declare function framerateGet(self: std.Ref<MuxCatalogVideoHint>): std.f64 | undefined;
export declare function framerateSet(self: std.RefMut<MuxCatalogVideoHint>, value: std.f64 | undefined): void;
export declare function reorderGet(self: std.Ref<MuxCatalogVideoHint>): number | undefined;
export declare function reorderSet(self: std.RefMut<MuxCatalogVideoHint>, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: std.Ref<MuxCatalogVideoHint>): boolean | undefined;
export declare function optimizeForLatencySet(self: std.RefMut<MuxCatalogVideoHint>, value: boolean | undefined): void;
export declare function jitterGet(self: std.Ref<MuxCatalogVideoHint>): std.Duration | undefined;
export declare function jitterSet(self: std.RefMut<MuxCatalogVideoHint>, value: std.Duration | undefined): void;
export declare function delayGet(self: std.Ref<MuxCatalogVideoHint>): std.Duration | undefined;
export declare function delaySet(self: std.RefMut<MuxCatalogVideoHint>, value: std.Duration | undefined): void;
export declare function containerGet(self: std.Ref<MuxCatalogVideoHint>): std.Ref<HangCatalogContainer>;
export declare function containerSet(self: std.RefMut<MuxCatalogVideoHint>, value: HangCatalogContainer): void;
export declare function preferenceGet(self: std.Ref<MuxCatalogVideoHint>): number;
export declare function preferenceSet(self: std.RefMut<MuxCatalogVideoHint>, value: number): void;
export declare function apply(self: std.Ref<MuxCatalogVideoHint>, config: std.RefMut<HangCatalogVideoConfig>): void;
export { default$ as default };

// MuxClock.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { HangCatalogClock } from "./HangCatalogClock.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxClock = rt.Handle<"MuxClock">;
export declare function debug(self: std.Ref<MuxClock>): string;
export declare function clone(self: std.Ref<MuxClock>): MuxClock;
export declare function eq(a: std.Ref<MuxClock>, b: std.Ref<MuxClock>): boolean;
export declare function default$(): MuxClock;
export declare function TIMESCALE(): Timescale;
export declare function new$(): MuxClock;
export declare function at(epoch: ClockInstant, wall: ClockWall): std.Result<MuxClock, MuxError>;
export declare function now(self: std.Ref<MuxClock>): Timestamp;
export declare function capture(self: std.Ref<MuxClock>, at: ClockInstant): std.Result<Timestamp, MuxError>;
export declare function timescale(self: std.Ref<MuxClock>): Timescale;
export declare function wall(self: std.Ref<MuxClock>): HangCatalogClock | undefined;
export declare function wallClock(self: std.Ref<MuxClock>, pts: Timestamp): std.Result<ClockWall, MuxError>;
export { default$ as default, new$ as new };

// MuxCodecAacAdtsError.ts
export type MuxCodecAacAdtsError = {
    tag: "Truncated";
} | {
    tag: "Syncword";
} | {
    tag: "SampleRate";
} | {
    tag: "FrameLength";
} | {
    tag: "PacketLength";
} | {
    tag: "ObjectType";
    _0: number;
} | {
    tag: "Rate";
    _0: number;
} | {
    tag: "ChannelConfig";
    _0: number;
} | {
    tag: "TooLarge";
    _0: number;
};
export declare function toString(self: MuxCodecAacAdtsError): string;
export declare function debug(self: MuxCodecAacAdtsError): string;
export declare function eq(a: MuxCodecAacAdtsError, b: MuxCodecAacAdtsError): boolean;

// MuxCodecAacAdtsHeader.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecAacAdtsError } from "./MuxCodecAacAdtsError.ts";
export type MuxCodecAacAdtsHeader = rt.Handle<"MuxCodecAacAdtsHeader">;
export declare function debug(self: MuxCodecAacAdtsHeader): string;
export declare function clone(self: MuxCodecAacAdtsHeader): MuxCodecAacAdtsHeader;
export declare function objectTypeGet(self: MuxCodecAacAdtsHeader): number;
export declare function objectTypeSet(self: MuxCodecAacAdtsHeader, value: number): void;
export declare function sampleRateGet(self: MuxCodecAacAdtsHeader): number;
export declare function sampleRateSet(self: MuxCodecAacAdtsHeader, value: number): void;
export declare function channelConfigGet(self: MuxCodecAacAdtsHeader): number;
export declare function channelConfigSet(self: MuxCodecAacAdtsHeader, value: number): void;
export declare function blocksGet(self: MuxCodecAacAdtsHeader): number;
export declare function blocksSet(self: MuxCodecAacAdtsHeader, value: number): void;
export declare function parse(data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxCodecAacAdtsHeader, MuxCodecAacAdtsError>;
export declare function payload(self: MuxCodecAacAdtsHeader, packet: std.ReadonlyBytes): std.Result<std.ReadonlyBytes, MuxCodecAacAdtsError>;

// MuxCodecAacConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecAacError } from "./MuxCodecAacError.ts";
export type MuxCodecAacConfig = rt.Handle<"MuxCodecAacConfig">;
export declare function profileGet(self: std.Ref<MuxCodecAacConfig>): number;
export declare function profileSet(self: std.RefMut<MuxCodecAacConfig>, value: number): void;
export declare function sampleRateGet(self: std.Ref<MuxCodecAacConfig>): number;
export declare function sampleRateSet(self: std.RefMut<MuxCodecAacConfig>, value: number): void;
export declare function channelCountGet(self: std.Ref<MuxCodecAacConfig>): number;
export declare function channelCountSet(self: std.RefMut<MuxCodecAacConfig>, value: number): void;
export declare function new$(profile: number, sampleRate: number, channelCount: number): MuxCodecAacConfig;
export declare function parse(buf: std.Place<std.Bytes>): std.Result<MuxCodecAacConfig, MuxCodecAacError>;
export declare function encode(self: std.Ref<MuxCodecAacConfig>): std.Result<std.Bytes, MuxCodecAacError>;
export { new$ as new };

// MuxCodecAacError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCodecAacError = rt.Handle<"MuxCodecAacError">;
export declare function toString(self: std.Ref<MuxCodecAacError>): string;
export declare function debug(self: std.Ref<MuxCodecAacError>): string;
export declare function clone(self: std.Ref<MuxCodecAacError>): MuxCodecAacError;

// MuxCodecAacImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxContainerFinishedHangWireAudioConfig } from "./MuxContainerFinishedHangWireAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecAacImport = rt.Handle<"MuxCodecAacImport">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): std.Result<MuxCodecAacImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): std.Result<MuxCodecAacImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): std.Result<MuxCodecAacImport, MuxError>;
export declare function name(self: std.Ref<MuxCodecAacImport>): std.StrRef;
export declare function demand(self: std.Ref<MuxCodecAacImport>): TrackDemand;
export declare function finish(self: MuxCodecAacImport): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecAacImport, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecAacImport>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecAacImport>): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecAacImport>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;

// MuxCodecAnnexbError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCodecAnnexbError = rt.Handle<"MuxCodecAnnexbError">;
export declare function toString(self: std.Ref<MuxCodecAnnexbError>): string;
export declare function debug(self: std.Ref<MuxCodecAnnexbError>): string;
export declare function clone(self: std.Ref<MuxCodecAnnexbError>): MuxCodecAnnexbError;

// MuxCodecAv1Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecAv1Import = rt.Handle<"MuxCodecAv1Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): std.Result<MuxCodecAv1Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): std.Result<MuxCodecAv1Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): std.Result<MuxCodecAv1Import, MuxError>;
export declare function initialize(self: std.RefMut<MuxCodecAv1Import>, buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function demand(self: std.Ref<MuxCodecAv1Import>): TrackDemand;
export declare function finish(self: MuxCodecAv1Import): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecAv1Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecAv1Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecAv1Import>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxCodecAv1Import>, enabled: boolean): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecAv1Import>, frames: MuxContainerFrame[]): std.Result<undefined, MuxError>;

// MuxCodecAv1Split.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecAv1Split = rt.Handle<"MuxCodecAv1Split">;
export declare function default$(): MuxCodecAv1Split;
export declare function new$(): MuxCodecAv1Split;
export declare function decode(self: std.RefMut<MuxCodecAv1Split>, data: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: std.RefMut<MuxCodecAv1Split>, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: std.RefMut<MuxCodecAv1Split>): void;
export { default$ as default, new$ as new };

// MuxCodecFlacConfig.ts
import * as std from "@rust2/std";
import type { MuxCodecFlacError } from "./MuxCodecFlacError.ts";
export type MuxCodecFlacConfig = {
    minBlockSize: number;
    maxBlockSize: number;
    minFrameSize: number;
    maxFrameSize: number;
    sampleRate: number;
    channelCount: number;
    bitsPerSample: number;
    totalSamples: std.u64;
    md5: Uint8Array;
};
export declare function debug(self: MuxCodecFlacConfig): string;
export declare function eq(a: MuxCodecFlacConfig, b: MuxCodecFlacConfig): boolean;
export declare function parseStreamInfo(buf: std.Place<std.Bytes>): std.Result<MuxCodecFlacConfig, MuxCodecFlacError>;
export declare function parse(buf: std.Place<std.Bytes>): std.Result<MuxCodecFlacConfig, MuxCodecFlacError>;
export declare function encodeStreamInfo(self: std.Ref<std.Tagged<std.DeepReadonly<MuxCodecFlacConfig>, "moq_mux_codec_flac_Config">>): std.Bytes;
export declare function description(self: std.Ref<std.Tagged<std.DeepReadonly<MuxCodecFlacConfig>, "moq_mux_codec_flac_Config">>): std.Bytes;
export declare function asRef(value: MuxCodecFlacConfig): std.OwnedRef<std.Tagged<std.DeepReadonly<MuxCodecFlacConfig>, "moq_mux_codec_flac_Config">>;
export declare function asMut(value: MuxCodecFlacConfig): std.OwnedRefMut<std.Tagged<MuxCodecFlacConfig, "moq_mux_codec_flac_Config">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<MuxCodecFlacConfig>, "moq_mux_codec_flac_Config">>): MuxCodecFlacConfig;

// MuxCodecFlacError.ts
export type MuxCodecFlacError = "Short" | "InvalidMarker" | "MissingStreamInfo";
export declare function toString(self: MuxCodecFlacError): string;
export declare function debug(self: MuxCodecFlacError): string;

// MuxCodecFlacImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxContainerFinishedHangWireAudioConfig } from "./MuxContainerFinishedHangWireAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecFlacImport = rt.Handle<"MuxCodecFlacImport">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): std.Result<MuxCodecFlacImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): std.Result<MuxCodecFlacImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): std.Result<MuxCodecFlacImport, MuxError>;
export declare function demand(self: std.Ref<MuxCodecFlacImport>): TrackDemand;
export declare function finish(self: MuxCodecFlacImport): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecFlacImport, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecFlacImport>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecFlacImport>): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecFlacImport>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;

// MuxCodecH264Avc1.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Avc1 = rt.Handle<"MuxCodecH264Avc1">;
export declare function default$(): MuxCodecH264Avc1;
export declare function new$(): MuxCodecH264Avc1;
export declare function avcc(self: std.Ref<MuxCodecH264Avc1>): std.ReadonlyBytes | undefined;
export declare function transform(self: std.RefMut<MuxCodecH264Avc1>, payload: Uint8Array | std.Bytes): std.Result<std.Bytes | undefined, MuxCodecH264Error>;
export { default$ as default, new$ as new };

// MuxCodecH264Avcc.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Avcc = rt.Handle<"MuxCodecH264Avcc">;
export declare function debug(self: std.Ref<MuxCodecH264Avcc>): string;
export declare function clone(self: std.Ref<MuxCodecH264Avcc>): MuxCodecH264Avcc;
export declare function profileGet(self: std.Ref<MuxCodecH264Avcc>): number;
export declare function profileSet(self: std.RefMut<MuxCodecH264Avcc>, value: number): void;
export declare function constraintsGet(self: std.Ref<MuxCodecH264Avcc>): number;
export declare function constraintsSet(self: std.RefMut<MuxCodecH264Avcc>, value: number): void;
export declare function levelGet(self: std.Ref<MuxCodecH264Avcc>): number;
export declare function levelSet(self: std.RefMut<MuxCodecH264Avcc>, value: number): void;
export declare function lengthSizeGet(self: std.Ref<MuxCodecH264Avcc>): number;
export declare function lengthSizeSet(self: std.RefMut<MuxCodecH264Avcc>, value: number): void;
export declare function spsGet(self: std.Ref<MuxCodecH264Avcc>): std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function spsSet(self: std.RefMut<MuxCodecH264Avcc>, value: std.Bytes[]): void;
export declare function ppsGet(self: std.Ref<MuxCodecH264Avcc>): std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function ppsSet(self: std.RefMut<MuxCodecH264Avcc>, value: std.Bytes[]): void;
export declare function codedWidthGet(self: std.Ref<MuxCodecH264Avcc>): number | undefined;
export declare function codedWidthSet(self: std.RefMut<MuxCodecH264Avcc>, value: number | undefined): void;
export declare function codedHeightGet(self: std.Ref<MuxCodecH264Avcc>): number | undefined;
export declare function codedHeightSet(self: std.RefMut<MuxCodecH264Avcc>, value: number | undefined): void;
export declare function parse(avcc: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxCodecH264Avcc, MuxCodecH264Error>;

// MuxCodecH264Error.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCodecH264Error = rt.Handle<"MuxCodecH264Error">;
export declare function toString(self: std.Ref<MuxCodecH264Error>): string;
export declare function debug(self: std.Ref<MuxCodecH264Error>): string;
export declare function clone(self: std.Ref<MuxCodecH264Error>): MuxCodecH264Error;

// MuxCodecH264Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecH264Import = rt.Handle<"MuxCodecH264Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): std.Result<MuxCodecH264Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): std.Result<MuxCodecH264Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): std.Result<MuxCodecH264Import, MuxError>;
export declare function initialize(self: std.RefMut<MuxCodecH264Import>, buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function name(self: std.Ref<MuxCodecH264Import>): std.StrRef;
export declare function demand(self: std.Ref<MuxCodecH264Import>): TrackDemand;
export declare function track(self: std.Ref<MuxCodecH264Import>): std.Ref<TrackProducer>;
export declare function finish(self: MuxCodecH264Import): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecH264Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecH264Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecH264Import>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxCodecH264Import>, enabled: boolean): std.Result<undefined, MuxError>;
export declare function reportSkipped(self: std.Ref<MuxCodecH264Import>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxCodecH264Import>, bitrate: BandwidthRate): void;
export declare function observeReorder(self: std.RefMut<MuxCodecH264Import>, reorder: std.Duration): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecH264Import>, frames: MuxContainerFrame[]): std.Result<undefined, MuxError>;

// MuxCodecH264Split.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecH264Split = rt.Handle<"MuxCodecH264Split">;
export declare function default$(): MuxCodecH264Split;
export declare function new$(): MuxCodecH264Split;
export declare function decode(self: std.RefMut<MuxCodecH264Split>, data: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: std.RefMut<MuxCodecH264Split>, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: std.RefMut<MuxCodecH264Split>): void;
export { default$ as default, new$ as new };

// MuxCodecH264Sps.ts
import * as std from "@rust2/std";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Sps = {
    profile: number;
    constraints: number;
    level: number;
    codedWidth: number;
    codedHeight: number;
};
export declare function debug(self: MuxCodecH264Sps): string;
export declare function parse(nal: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxCodecH264Sps, MuxCodecH264Error>;

// MuxCodecH265Error.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCodecH265Error = rt.Handle<"MuxCodecH265Error">;
export declare function toString(self: std.Ref<MuxCodecH265Error>): string;
export declare function debug(self: std.Ref<MuxCodecH265Error>): string;
export declare function clone(self: std.Ref<MuxCodecH265Error>): MuxCodecH265Error;

// MuxCodecH265Hvc1.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecH265Error } from "./MuxCodecH265Error.ts";
export type MuxCodecH265Hvc1 = rt.Handle<"MuxCodecH265Hvc1">;
export declare function default$(): MuxCodecH265Hvc1;
export declare function new$(): MuxCodecH265Hvc1;
export declare function hvcc(self: std.Ref<MuxCodecH265Hvc1>): std.ReadonlyBytes | undefined;
export declare function transform(self: std.RefMut<MuxCodecH265Hvc1>, payload: Uint8Array | std.Bytes): std.Result<std.Bytes | undefined, MuxCodecH265Error>;
export { default$ as default, new$ as new };

// MuxCodecH265Hvcc.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecH265Error } from "./MuxCodecH265Error.ts";
export type MuxCodecH265Hvcc = rt.Handle<"MuxCodecH265Hvcc">;
export declare function debug(self: std.Ref<MuxCodecH265Hvcc>): string;
export declare function clone(self: std.Ref<MuxCodecH265Hvcc>): MuxCodecH265Hvcc;
export declare function lengthSizeGet(self: std.Ref<MuxCodecH265Hvcc>): number;
export declare function lengthSizeSet(self: std.RefMut<MuxCodecH265Hvcc>, value: number): void;
export declare function vpsGet(self: std.Ref<MuxCodecH265Hvcc>): std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function vpsSet(self: std.RefMut<MuxCodecH265Hvcc>, value: std.Bytes[]): void;
export declare function spsGet(self: std.Ref<MuxCodecH265Hvcc>): std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function spsSet(self: std.RefMut<MuxCodecH265Hvcc>, value: std.Bytes[]): void;
export declare function ppsGet(self: std.Ref<MuxCodecH265Hvcc>): std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function ppsSet(self: std.RefMut<MuxCodecH265Hvcc>, value: std.Bytes[]): void;
export declare function parse(hvcc: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxCodecH265Hvcc, MuxCodecH265Error>;

// MuxCodecH265Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecH265Import = rt.Handle<"MuxCodecH265Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): std.Result<MuxCodecH265Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): std.Result<MuxCodecH265Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): std.Result<MuxCodecH265Import, MuxError>;
export declare function initialize(self: std.RefMut<MuxCodecH265Import>, buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function name(self: std.Ref<MuxCodecH265Import>): std.StrRef;
export declare function demand(self: std.Ref<MuxCodecH265Import>): TrackDemand;
export declare function track(self: std.Ref<MuxCodecH265Import>): std.Ref<TrackProducer>;
export declare function finish(self: MuxCodecH265Import): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecH265Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecH265Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecH265Import>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxCodecH265Import>, enabled: boolean): std.Result<undefined, MuxError>;
export declare function reportSkipped(self: std.Ref<MuxCodecH265Import>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxCodecH265Import>, bitrate: BandwidthRate): void;
export declare function observeReorder(self: std.RefMut<MuxCodecH265Import>, reorder: std.Duration): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecH265Import>, frames: MuxContainerFrame[]): std.Result<undefined, MuxError>;

// MuxCodecH265Split.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecH265Split = rt.Handle<"MuxCodecH265Split">;
export declare function default$(): MuxCodecH265Split;
export declare function new$(): MuxCodecH265Split;
export declare function decode(self: std.RefMut<MuxCodecH265Split>, data: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: std.RefMut<MuxCodecH265Split>, pts: Timestamp | undefined): std.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: std.RefMut<MuxCodecH265Split>): void;
export { default$ as default, new$ as new };

// MuxCodecLegacyError.ts
export type MuxCodecLegacyError = {
    tag: "Ac3HeaderTooShort";
} | {
    tag: "Ac3MissingSyncWord";
} | {
    tag: "Ac3InvalidFrameSizeCode";
} | {
    tag: "Ac3UnsupportedBsid";
    _0: number;
} | {
    tag: "Ac3ReservedSampleRate";
} | {
    tag: "Eac3HeaderTooShort";
} | {
    tag: "Eac3MissingSyncWord";
} | {
    tag: "Eac3NotEac3Bsid";
    _0: number;
} | {
    tag: "Eac3ReservedStreamType";
} | {
    tag: "Eac3DependentSubstream";
} | {
    tag: "Eac3AdditionalSubstream";
    _0: number;
} | {
    tag: "Eac3FrameShorterThanHeader";
    _0: number;
} | {
    tag: "Eac3ReservedSampleRate";
} | {
    tag: "Mp2HeaderTooShort";
} | {
    tag: "Mp2MissingSync";
} | {
    tag: "Mp2ReservedVersion";
} | {
    tag: "Mp2NotLayerII";
} | {
    tag: "Mp2ReservedSampleRate";
} | {
    tag: "Mp2InvalidBitrate";
};
export declare function toString(self: MuxCodecLegacyError): string;
export declare function debug(self: MuxCodecLegacyError): string;

// MuxCodecMp3Config.ts
import * as std from "@rust2/std";
import type { MuxCodecMp3Error } from "./MuxCodecMp3Error.ts";
export type MuxCodecMp3Config = {
    sampleRate: number;
    channelCount: number;
};
export declare function parse(data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxCodecMp3Config, MuxCodecMp3Error>;

// MuxCodecMp3Error.ts
export type MuxCodecMp3Error = "HeaderTooShort" | "MissingSync" | "ReservedVersion" | "NotLayer3" | "ReservedSampleRate";
export declare function toString(self: MuxCodecMp3Error): string;
export declare function debug(self: MuxCodecMp3Error): string;

// MuxCodecMp3Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxContainerFinishedHangWireAudioConfig } from "./MuxContainerFinishedHangWireAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecMp3Import = rt.Handle<"MuxCodecMp3Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): std.Result<MuxCodecMp3Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): std.Result<MuxCodecMp3Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): std.Result<MuxCodecMp3Import, MuxError>;
export declare function demand(self: std.Ref<MuxCodecMp3Import>): TrackDemand;
export declare function finish(self: MuxCodecMp3Import): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecMp3Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecMp3Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecMp3Import>): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecMp3Import>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;

// MuxCodecOpusConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCodecOpusError } from "./MuxCodecOpusError.ts";
import type { MuxCodecOpusMapping } from "./MuxCodecOpusMapping.ts";
export type MuxCodecOpusConfig = rt.Handle<"MuxCodecOpusConfig">;
export declare function debug(self: MuxCodecOpusConfig): string;
export declare function clone(self: MuxCodecOpusConfig): MuxCodecOpusConfig;
export declare function eq(a: MuxCodecOpusConfig, b: MuxCodecOpusConfig): boolean;
export declare function sampleRateGet(self: MuxCodecOpusConfig): number;
export declare function sampleRateSet(self: MuxCodecOpusConfig, value: number): void;
export declare function channelCountGet(self: MuxCodecOpusConfig): number;
export declare function channelCountSet(self: MuxCodecOpusConfig, value: number): void;
export declare function preSkipGet(self: MuxCodecOpusConfig): number;
export declare function preSkipSet(self: MuxCodecOpusConfig, value: number): void;
export declare function outputGainGet(self: MuxCodecOpusConfig): number;
export declare function outputGainSet(self: MuxCodecOpusConfig, value: number): void;
export declare function mappingGet(self: MuxCodecOpusConfig): MuxCodecOpusMapping | undefined;
export declare function mappingSet(self: MuxCodecOpusConfig, value: MuxCodecOpusMapping | undefined): void;
export declare function new$(sampleRate: number, channelCount: number): MuxCodecOpusConfig;
export declare function withPreSkip(self: MuxCodecOpusConfig, preSkip: number): MuxCodecOpusConfig;
export declare function parse(buf: std.Place<std.Bytes>): std.Result<MuxCodecOpusConfig, MuxCodecOpusError>;
export declare function encode(self: MuxCodecOpusConfig): std.Result<std.Bytes, MuxCodecOpusError>;
export { new$ as new };

// MuxCodecOpusError.ts
export type MuxCodecOpusError = {
    tag: "HeadTooShort";
} | {
    tag: "InvalidSignature";
} | {
    tag: "UnsupportedVersion";
    _0: number;
} | {
    tag: "UnsupportedChannelCount";
    _0: number;
} | {
    tag: "MappingTableTooShort";
} | {
    tag: "InvalidMappingTable";
} | {
    tag: "UnsupportedMappingFamily";
    _0: number;
};
export declare function toString(self: MuxCodecOpusError): string;
export declare function debug(self: MuxCodecOpusError): string;

// MuxCodecOpusImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxContainerFinishedHangWireAudioConfig } from "./MuxContainerFinishedHangWireAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecOpusImport = rt.Handle<"MuxCodecOpusImport">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): std.Result<MuxCodecOpusImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): std.Result<MuxCodecOpusImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): std.Result<MuxCodecOpusImport, MuxError>;
export declare function name(self: std.Ref<MuxCodecOpusImport>): std.StrRef;
export declare function demand(self: std.Ref<MuxCodecOpusImport>): TrackDemand;
export declare function finish(self: MuxCodecOpusImport): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecOpusImport, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecOpusImport>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecOpusImport>): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecOpusImport>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;

// MuxCodecOpusMapping.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxCodecOpusMapping = rt.Opaque<"MuxCodecOpusMapping">;
export declare function debug(self: MuxCodecOpusMapping): string;
export declare function eq(a: MuxCodecOpusMapping, b: MuxCodecOpusMapping): boolean;
export declare function family(self: MuxCodecOpusMapping): number;
export declare function streams(self: MuxCodecOpusMapping): number;
export declare function coupled(self: MuxCodecOpusMapping): number;
export declare function table(self: std.Ref<std.Tagged<MuxCodecOpusMapping, "moq_mux_codec_opus_Mapping">>): std.ReadonlyBytes;
export declare function asRef(value: MuxCodecOpusMapping): std.OwnedRef<std.Tagged<MuxCodecOpusMapping, "moq_mux_codec_opus_Mapping">>;
export declare function asMut(value: MuxCodecOpusMapping): std.OwnedRefMut<std.Tagged<MuxCodecOpusMapping, "moq_mux_codec_opus_Mapping">>;
export declare function cloneRef(self: std.Ref<std.Tagged<MuxCodecOpusMapping, "moq_mux_codec_opus_Mapping">>): MuxCodecOpusMapping;

// MuxCodecVp8Error.ts
export type MuxCodecVp8Error = "FrameTooShort" | "KeyframeHeaderTooShort" | "StartCodeMismatch" | "EmptyFrame";
export declare function toString(self: MuxCodecVp8Error): string;
export declare function debug(self: MuxCodecVp8Error): string;

// MuxCodecVp8Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecVp8Import = rt.Handle<"MuxCodecVp8Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp8Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp8Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp8Import, MuxError>;
export declare function initialize(self: std.RefMut<MuxCodecVp8Import>, buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecVp8Import>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function demand(self: std.Ref<MuxCodecVp8Import>): TrackDemand;
export declare function finish(self: MuxCodecVp8Import): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecVp8Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecVp8Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecVp8Import>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxCodecVp8Import>, enabled: boolean): std.Result<undefined, MuxError>;

// MuxCodecVp9Error.ts
export type MuxCodecVp9Error = "InvalidFrameMarker" | "InvalidSyncCode" | "Truncated" | "EmptyFrame";
export declare function toString(self: MuxCodecVp9Error): string;
export declare function debug(self: MuxCodecVp9Error): string;

// MuxCodecVp9Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackProducer } from "./TrackProducer.ts";
export type MuxCodecVp9Import = rt.Handle<"MuxCodecVp9Import">;
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp9Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp9Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): std.Result<MuxCodecVp9Import, MuxError>;
export declare function initialize(self: std.RefMut<MuxCodecVp9Import>, buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxCodecVp9Import>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function demand(self: std.Ref<MuxCodecVp9Import>): TrackDemand;
export declare function finish(self: MuxCodecVp9Import): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecVp9Import, err: Error_): void;
export declare function cut(self: std.RefMut<MuxCodecVp9Import>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxCodecVp9Import>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxCodecVp9Import>, enabled: boolean): std.Result<undefined, MuxError>;

// MuxContainerConsumerCtsWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerCtsWire = rt.Handle<"MuxContainerConsumerCtsWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerCtsWire): MuxContainerConsumerCtsWire;
export declare function arrival(self: std.Ref<MuxContainerConsumerCtsWire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerCtsWire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerCtsWire>): std.Call<std.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerCtsWire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerCtsWire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerFmp4Wire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerFmp4Wire = rt.Handle<"MuxContainerConsumerFmp4Wire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerFmp4Wire): MuxContainerConsumerFmp4Wire;
export declare function arrival(self: std.Ref<MuxContainerConsumerFmp4Wire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerFmp4Wire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerFmp4Wire>): std.Call<std.Result<MuxContainerRead | undefined, MuxContainerFmp4Error>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerFmp4Wire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerFmp4Wire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerHangWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerHangWire = rt.Handle<"MuxContainerConsumerHangWire">;
export declare function new$(track: TrackSubscriber, format: MuxCatalogHangWire): MuxContainerConsumerHangWire;
export declare function arrival(self: std.Ref<MuxContainerConsumerHangWire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerHangWire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerHangWire>): std.Call<std.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerHangWire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerHangWire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerLegacyWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerLegacyWire = rt.Handle<"MuxContainerConsumerLegacyWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerLegacyWire): MuxContainerConsumerLegacyWire;
export declare function arrival(self: std.Ref<MuxContainerConsumerLegacyWire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerLegacyWire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerLegacyWire>): std.Call<std.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerLegacyWire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerLegacyWire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerLocWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerLocWire = rt.Handle<"MuxContainerConsumerLocWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerLocWire): MuxContainerConsumerLocWire;
export declare function arrival(self: std.Ref<MuxContainerConsumerLocWire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerLocWire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerLocWire>): std.Call<std.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerLocWire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerLocWire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerRawWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerRawWire = rt.Handle<"MuxContainerConsumerRawWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerRawWire): MuxContainerConsumerRawWire;
export declare function arrival(self: std.Ref<MuxContainerConsumerRawWire>): ClockInstant | undefined;
export declare function backlog(self: std.Ref<MuxContainerConsumerRawWire>): ClockInstant | undefined;
export declare function read(self: std.RefMut<MuxContainerConsumerRawWire>): std.Call<std.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: std.Ref<MuxContainerConsumerRawWire>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function setDelay(self: std.RefMut<MuxContainerConsumerRawWire>, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerCtsWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerCtsWire = {
    _0: MuxContainerKind;
};

// MuxContainerDelay.ts
import * as std from "@rust2/std";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerDelay = {
    min: std.Duration | undefined;
    max: std.Duration | undefined;
};
export declare function debug(self: MuxContainerDelay): string;
export declare function eq(a: MuxContainerDelay, b: MuxContainerDelay): boolean;
export declare function default$(): MuxContainerDelay;
export declare function withMin(self: MuxContainerDelay, min: std.Duration | undefined): MuxContainerDelay;
export declare function withMax(self: MuxContainerDelay, max: std.Duration | undefined): MuxContainerDelay;
export declare function subscription(self: MuxContainerDelay, subscription: TrackSubscription): TrackSubscription;
export declare function update(self: MuxContainerDelay, current: std.Ref<TrackSubscription>, subscription: TrackSubscription): TrackSubscription;
export { default$ as default };

// MuxContainerFinishedCtsWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWire = rt.Handle<"MuxContainerFinishedCtsWire">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWire, err: Error_): void;

// MuxContainerFinishedCtsWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireAudioConfig = rt.Handle<"MuxContainerFinishedCtsWireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireAudioConfig, err: Error_): void;

// MuxContainerFinishedCtsWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireBinaryConfig = rt.Handle<"MuxContainerFinishedCtsWireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedCtsWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireJsonConfig = rt.Handle<"MuxContainerFinishedCtsWireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireJsonConfig, err: Error_): void;

// MuxContainerFinishedCtsWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireTextConfig = rt.Handle<"MuxContainerFinishedCtsWireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireTextConfig, err: Error_): void;

// MuxContainerFinishedCtsWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireVideoConfig = rt.Handle<"MuxContainerFinishedCtsWireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedCtsWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedCtsWireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedCtsWireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedCtsWireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedCtsWireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireVideoConfig, err: Error_): void;

// MuxContainerFinishedFmp4Wire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4Wire = rt.Handle<"MuxContainerFinishedFmp4Wire">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4Wire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4Wire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4Wire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4Wire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4Wire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4Wire, err: Error_): void;

// MuxContainerFinishedFmp4WireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireAudioConfig = rt.Handle<"MuxContainerFinishedFmp4WireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4WireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4WireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4WireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4WireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4WireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireAudioConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireBinaryConfig = rt.Handle<"MuxContainerFinishedFmp4WireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4WireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4WireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4WireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4WireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4WireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireBinaryConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireJsonConfig = rt.Handle<"MuxContainerFinishedFmp4WireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4WireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4WireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4WireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4WireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4WireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireJsonConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireTextConfig = rt.Handle<"MuxContainerFinishedFmp4WireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4WireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4WireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4WireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4WireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4WireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireTextConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireVideoConfig = rt.Handle<"MuxContainerFinishedFmp4WireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedFmp4WireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedFmp4WireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedFmp4WireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedFmp4WireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedFmp4WireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireVideoConfig, err: Error_): void;

// MuxContainerFinishedHangWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWire = rt.Handle<"MuxContainerFinishedHangWire">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWire, err: Error_): void;

// MuxContainerFinishedHangWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireAudioConfig = rt.Handle<"MuxContainerFinishedHangWireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireAudioConfig, err: Error_): void;

// MuxContainerFinishedHangWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireBinaryConfig = rt.Handle<"MuxContainerFinishedHangWireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedHangWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireJsonConfig = rt.Handle<"MuxContainerFinishedHangWireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireJsonConfig, err: Error_): void;

// MuxContainerFinishedHangWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireTextConfig = rt.Handle<"MuxContainerFinishedHangWireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireTextConfig, err: Error_): void;

// MuxContainerFinishedHangWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireVideoConfig = rt.Handle<"MuxContainerFinishedHangWireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedHangWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedHangWireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedHangWireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedHangWireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedHangWireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireVideoConfig, err: Error_): void;

// MuxContainerFinishedLegacyWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWire = rt.Handle<"MuxContainerFinishedLegacyWire">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWire, err: Error_): void;

// MuxContainerFinishedLegacyWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireAudioConfig = rt.Handle<"MuxContainerFinishedLegacyWireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireAudioConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireBinaryConfig = rt.Handle<"MuxContainerFinishedLegacyWireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireJsonConfig = rt.Handle<"MuxContainerFinishedLegacyWireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireJsonConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireTextConfig = rt.Handle<"MuxContainerFinishedLegacyWireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireTextConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireVideoConfig = rt.Handle<"MuxContainerFinishedLegacyWireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLegacyWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLegacyWireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLegacyWireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLegacyWireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLegacyWireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireVideoConfig, err: Error_): void;

// MuxContainerFinishedLocWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWire = rt.Handle<"MuxContainerFinishedLocWire">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWire, err: Error_): void;

// MuxContainerFinishedLocWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireAudioConfig = rt.Handle<"MuxContainerFinishedLocWireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireAudioConfig, err: Error_): void;

// MuxContainerFinishedLocWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireBinaryConfig = rt.Handle<"MuxContainerFinishedLocWireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedLocWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireJsonConfig = rt.Handle<"MuxContainerFinishedLocWireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireJsonConfig, err: Error_): void;

// MuxContainerFinishedLocWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireTextConfig = rt.Handle<"MuxContainerFinishedLocWireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireTextConfig, err: Error_): void;

// MuxContainerFinishedLocWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireVideoConfig = rt.Handle<"MuxContainerFinishedLocWireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedLocWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedLocWireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedLocWireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedLocWireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedLocWireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireVideoConfig, err: Error_): void;

// MuxContainerFinishedRawWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWire = rt.Handle<"MuxContainerFinishedRawWire">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWire>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWire>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWire>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWire>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWire, err: Error_): void;

// MuxContainerFinishedRawWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireAudioConfig = rt.Handle<"MuxContainerFinishedRawWireAudioConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWireAudioConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWireAudioConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWireAudioConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWireAudioConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireAudioConfig, err: Error_): void;

// MuxContainerFinishedRawWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireBinaryConfig = rt.Handle<"MuxContainerFinishedRawWireBinaryConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWireBinaryConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWireBinaryConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWireBinaryConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedRawWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireJsonConfig = rt.Handle<"MuxContainerFinishedRawWireJsonConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWireJsonConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWireJsonConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWireJsonConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWireJsonConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireJsonConfig, err: Error_): void;

// MuxContainerFinishedRawWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireTextConfig = rt.Handle<"MuxContainerFinishedRawWireTextConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWireTextConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWireTextConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWireTextConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWireTextConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireTextConfig, err: Error_): void;

// MuxContainerFinishedRawWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireVideoConfig = rt.Handle<"MuxContainerFinishedRawWireVideoConfig">;
export declare function name(self: std.Ref<MuxContainerFinishedRawWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerFinishedRawWireVideoConfig>): TrackDemand;
export declare function info(self: std.Ref<MuxContainerFinishedRawWireVideoConfig>): std.Ref<TrackInfo>;
export declare function consume(self: std.Ref<MuxContainerFinishedRawWireVideoConfig>): TrackSubscriber;
export declare function estimate(self: std.Ref<MuxContainerFinishedRawWireVideoConfig>): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireVideoConfig, err: Error_): void;

// MuxContainerFlvFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFlvFinished = rt.Handle<"MuxContainerFlvFinished">;
export declare function abort(self: MuxContainerFlvFinished, err: Error_): void;

// MuxContainerFlvFinishedExt.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFlvFinishedExt = rt.Handle<"MuxContainerFlvFinishedExt">;
export declare function abort(self: MuxContainerFlvFinishedExt, err: Error_): void;

// MuxContainerFlvFinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFlvFinishedExtra = rt.Handle<"MuxContainerFlvFinishedExtra">;
export declare function abort(self: MuxContainerFlvFinishedExtra, err: Error_): void;

// MuxContainerFlvImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerFlvFinished } from "./MuxContainerFlvFinished.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerFlvImport = rt.Handle<"MuxContainerFlvImport">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): MuxContainerFlvImport;
export declare function withTimebase(self: MuxContainerFlvImport, timebase: MuxCatalogTimebase): MuxContainerFlvImport;
export declare function withContainer(self: MuxContainerFlvImport, container: HangCatalogContainer): MuxContainerFlvImport;
export declare function decode(self: std.RefMut<MuxContainerFlvImport>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImport): std.Result<MuxContainerFlvFinished, MuxError>;
export declare function abort(self: MuxContainerFlvImport, err: Error_): void;
export { new$ as new };

// MuxContainerFlvImportExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerFlvFinishedExt } from "./MuxContainerFlvFinishedExt.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerFlvImportExt = rt.Handle<"MuxContainerFlvImportExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): MuxContainerFlvImportExt;
export declare function withTimebase(self: MuxContainerFlvImportExt, timebase: MuxCatalogTimebaseExt): MuxContainerFlvImportExt;
export declare function withContainer(self: MuxContainerFlvImportExt, container: HangCatalogContainer): MuxContainerFlvImportExt;
export declare function decode(self: std.RefMut<MuxContainerFlvImportExt>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImportExt): std.Result<MuxContainerFlvFinishedExt, MuxError>;
export declare function abort(self: MuxContainerFlvImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerFlvImportExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerFlvFinishedExtra } from "./MuxContainerFlvFinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerFlvImportExtra = rt.Handle<"MuxContainerFlvImportExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): MuxContainerFlvImportExtra;
export declare function withTimebase(self: MuxContainerFlvImportExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerFlvImportExtra;
export declare function withContainer(self: MuxContainerFlvImportExtra, container: HangCatalogContainer): MuxContainerFlvImportExtra;
export declare function decode(self: std.RefMut<MuxContainerFlvImportExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImportExtra): std.Result<MuxContainerFlvFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerFlvImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerFmp4Chunk.ts
import * as std from "@rust2/std";
import type { MuxContainerFmp4Fragment } from "./MuxContainerFmp4Fragment.ts";
export type MuxContainerFmp4Chunk = {
    tag: "Init";
    _0: std.Bytes;
} | {
    tag: "Fragment";
    _0: MuxContainerFmp4Fragment;
};
export declare function debug(self: MuxContainerFmp4Chunk): string;
export declare function data(self: std.Ref<std.Tagged<std.DeepReadonly<MuxContainerFmp4Chunk>, "moq_mux_container_fmp4_Chunk">>): std.ReadonlyBytes;
export declare function intoData(self: MuxContainerFmp4Chunk): std.Bytes;
export declare function init(self: MuxContainerFmp4Chunk): std.Bytes | undefined;
export declare function fragment(self: MuxContainerFmp4Chunk): MuxContainerFmp4Fragment | undefined;
export declare function asRef(value: MuxContainerFmp4Chunk): std.OwnedRef<std.Tagged<std.DeepReadonly<MuxContainerFmp4Chunk>, "moq_mux_container_fmp4_Chunk">>;
export declare function asMut(value: MuxContainerFmp4Chunk): std.OwnedRefMut<std.Tagged<MuxContainerFmp4Chunk, "moq_mux_container_fmp4_Chunk">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<MuxContainerFmp4Chunk>, "moq_mux_container_fmp4_Chunk">>): MuxContainerFmp4Chunk;

// MuxContainerFmp4Error.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerFmp4Error = rt.Handle<"MuxContainerFmp4Error">;
export declare function toString(self: std.Ref<MuxContainerFmp4Error>): string;
export declare function debug(self: std.Ref<MuxContainerFmp4Error>): string;
export declare function clone(self: std.Ref<MuxContainerFmp4Error>): MuxContainerFmp4Error;

// MuxContainerFmp4Finished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFmp4Finished = rt.Handle<"MuxContainerFmp4Finished">;
export declare function abort(self: MuxContainerFmp4Finished, err: Error_): void;

// MuxContainerFmp4FinishedExt.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFmp4FinishedExt = rt.Handle<"MuxContainerFmp4FinishedExt">;
export declare function abort(self: MuxContainerFmp4FinishedExt, err: Error_): void;

// MuxContainerFmp4FinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerFmp4FinishedExtra = rt.Handle<"MuxContainerFmp4FinishedExtra">;
export declare function abort(self: MuxContainerFmp4FinishedExtra, err: Error_): void;

// MuxContainerFmp4Fragment.ts
import * as std from "@rust2/std";
export type MuxContainerFmp4Fragment = {
    data: std.Bytes;
    independent: boolean;
    duration: std.Duration;
};
export declare function debug(self: MuxContainerFmp4Fragment): string;

// MuxContainerFmp4Import.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerFmp4Finished } from "./MuxContainerFmp4Finished.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4Import = rt.Handle<"MuxContainerFmp4Import">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): MuxContainerFmp4Import;
export declare function cut(self: std.RefMut<MuxContainerFmp4Import>): std.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4Import, timebase: MuxCatalogTimebase): MuxContainerFmp4Import;
export declare function withSelect(self: MuxContainerFmp4Import, select: MuxSelectBroadcast): MuxContainerFmp4Import;
export declare function withCmaf(self: MuxContainerFmp4Import, cmaf: boolean): MuxContainerFmp4Import;
export declare function decode(self: std.RefMut<MuxContainerFmp4Import>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4Import): std.Result<MuxContainerFmp4Finished, MuxError>;
export declare function abort(self: MuxContainerFmp4Import, err: Error_): void;
export declare function rejoin(self: std.RefMut<MuxContainerFmp4Import>): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerFmp4Import>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4ImportExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerFmp4FinishedExt } from "./MuxContainerFmp4FinishedExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4ImportExt = rt.Handle<"MuxContainerFmp4ImportExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): MuxContainerFmp4ImportExt;
export declare function cut(self: std.RefMut<MuxContainerFmp4ImportExt>): std.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4ImportExt, timebase: MuxCatalogTimebaseExt): MuxContainerFmp4ImportExt;
export declare function withSelect(self: MuxContainerFmp4ImportExt, select: MuxSelectBroadcast): MuxContainerFmp4ImportExt;
export declare function withCmaf(self: MuxContainerFmp4ImportExt, cmaf: boolean): MuxContainerFmp4ImportExt;
export declare function decode(self: std.RefMut<MuxContainerFmp4ImportExt>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4ImportExt): std.Result<MuxContainerFmp4FinishedExt, MuxError>;
export declare function abort(self: MuxContainerFmp4ImportExt, err: Error_): void;
export declare function rejoin(self: std.RefMut<MuxContainerFmp4ImportExt>): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerFmp4ImportExt>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4ImportExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerFmp4FinishedExtra } from "./MuxContainerFmp4FinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4ImportExtra = rt.Handle<"MuxContainerFmp4ImportExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): MuxContainerFmp4ImportExtra;
export declare function cut(self: std.RefMut<MuxContainerFmp4ImportExtra>): std.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4ImportExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerFmp4ImportExtra;
export declare function withSelect(self: MuxContainerFmp4ImportExtra, select: MuxSelectBroadcast): MuxContainerFmp4ImportExtra;
export declare function withCmaf(self: MuxContainerFmp4ImportExtra, cmaf: boolean): MuxContainerFmp4ImportExtra;
export declare function decode(self: std.RefMut<MuxContainerFmp4ImportExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4ImportExtra): std.Result<MuxContainerFmp4FinishedExtra, MuxError>;
export declare function abort(self: MuxContainerFmp4ImportExtra, err: Error_): void;
export declare function rejoin(self: std.RefMut<MuxContainerFmp4ImportExtra>): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerFmp4ImportExtra>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4Muxer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerFmp4Muxer = rt.Handle<"MuxContainerFmp4Muxer">;
export declare function video(config: std.Ref<HangCatalogVideoConfig>): std.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function audio(config: std.Ref<HangCatalogAudioConfig>): std.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function timescale(self: std.Ref<MuxContainerFmp4Muxer>): Timescale;
export declare function withTimescale(self: MuxContainerFmp4Muxer, timescale: Timescale): std.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function read(self: std.RefMut<MuxContainerFmp4Muxer>, group: std.RefMut<GroupConsumer>): std.Call<std.Result<MuxContainerFrame[], MuxError>>;
export declare function pictureSize(self: std.RefMut<MuxContainerFmp4Muxer>, keyframe: std.DeepReadonly<MuxContainerFrame> | std.Ref<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>): std.Result<[number, number] | undefined, MuxError>;
export declare function init(self: std.Ref<MuxContainerFmp4Muxer>): std.Result<std.Bytes | undefined, MuxError>;
export declare function fragment(self: std.Ref<MuxContainerFmp4Muxer>, sequence: number, frames: readonly std.DeepReadonly<MuxContainerFrame>[] | std.Slice<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>, end: Timestamp | undefined): std.Result<std.Bytes, MuxError>;

// MuxContainerFmp4Wire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
export type MuxContainerFmp4Wire = rt.Handle<"MuxContainerFmp4Wire">;
export declare function fromInit(initData: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxContainerFmp4Wire, MuxContainerFmp4Error>;

// MuxContainerFrame.ts
import * as std from "@rust2/std";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerFrame = {
    timestamp: Timestamp;
    decode: Timestamp | undefined;
    duration: Timestamp | undefined;
    payload: std.Bytes;
    keyframe: boolean;
};
export declare function debug(self: MuxContainerFrame): string;
export declare function asRef(value: MuxContainerFrame): std.OwnedRef<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>;
export declare function asMut(value: MuxContainerFrame): std.OwnedRefMut<std.Tagged<MuxContainerFrame, "moq_mux_container_Frame">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>): MuxContainerFrame;

// MuxContainerGroupConsumerCtsWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerCtsWire = rt.Handle<"MuxContainerGroupConsumerCtsWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerCtsWire): MuxContainerGroupConsumerCtsWire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerCtsWire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerCtsWire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerFmp4Wire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
export type MuxContainerGroupConsumerFmp4Wire = rt.Handle<"MuxContainerGroupConsumerFmp4Wire">;
export declare function new$(group: GroupConsumer, format: MuxContainerFmp4Wire): MuxContainerGroupConsumerFmp4Wire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerFmp4Wire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerFmp4Wire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxContainerFmp4Error>>;
export { new$ as new };

// MuxContainerGroupConsumerHangWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerHangWire = rt.Handle<"MuxContainerGroupConsumerHangWire">;
export declare function new$(group: GroupConsumer, format: MuxCatalogHangWire): MuxContainerGroupConsumerHangWire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerHangWire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerHangWire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerLegacyWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerLegacyWire = rt.Handle<"MuxContainerGroupConsumerLegacyWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerLegacyWire): MuxContainerGroupConsumerLegacyWire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerLegacyWire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerLegacyWire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerLocWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerLocWire = rt.Handle<"MuxContainerGroupConsumerLocWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerLocWire): MuxContainerGroupConsumerLocWire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerLocWire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerLocWire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerRawWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerRawWire = rt.Handle<"MuxContainerGroupConsumerRawWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerRawWire): MuxContainerGroupConsumerRawWire;
export declare function start(self: std.Ref<MuxContainerGroupConsumerRawWire>): std.u64;
export declare function read(self: std.RefMut<MuxContainerGroupConsumerRawWire>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGuardAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioCodec } from "./HangCatalogAudioCodec.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardAudioConfig = rt.Handle<"MuxContainerGuardAudioConfig">;
export declare function commit(self: MuxContainerGuardAudioConfig): std.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardAudioConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardAudioConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardAudioConfig): std.Str | undefined;
export declare function trackSet(self: MuxContainerGuardAudioConfig, value: std.Str | undefined): void;
export declare function labelGet(self: MuxContainerGuardAudioConfig): std.Str | undefined;
export declare function labelSet(self: MuxContainerGuardAudioConfig, value: std.Str | undefined): void;
export declare function codecGet(self: MuxContainerGuardAudioConfig): HangCatalogAudioCodec;
export declare function codecSet(self: MuxContainerGuardAudioConfig, value: HangCatalogAudioCodec): void;
export declare function sampleRateGet(self: MuxContainerGuardAudioConfig): number;
export declare function sampleRateSet(self: MuxContainerGuardAudioConfig, value: number): void;
export declare function channelCountGet(self: MuxContainerGuardAudioConfig): number;
export declare function channelCountSet(self: MuxContainerGuardAudioConfig, value: number): void;
export declare function layoutGet(self: MuxContainerGuardAudioConfig): HangCatalogAudioLayout | undefined;
export declare function layoutSet(self: MuxContainerGuardAudioConfig, value: HangCatalogAudioLayout | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardAudioConfig): std.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardAudioConfig, value: std.u64 | undefined): void;
export declare function enabledGet(self: MuxContainerGuardAudioConfig): boolean;
export declare function enabledSet(self: MuxContainerGuardAudioConfig, value: boolean): void;
export declare function descriptionGet(self: MuxContainerGuardAudioConfig): std.Bytes | undefined;
export declare function descriptionSet(self: MuxContainerGuardAudioConfig, value: Uint8Array | std.Bytes | undefined): void;
export declare function containerGet(self: MuxContainerGuardAudioConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardAudioConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardAudioConfig): std.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardAudioConfig, value: std.Duration | undefined): void;
export declare function warmupGet(self: MuxContainerGuardAudioConfig): std.Duration | undefined;
export declare function warmupSet(self: MuxContainerGuardAudioConfig, value: std.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardAudioConfig): std.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardAudioConfig, value: std.Duration | undefined): void;
export declare function sameIdentity(self: MuxContainerGuardAudioConfig, other: std.Ref<HangCatalogAudioConfig>): boolean;

// MuxContainerGuardBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardBinaryConfig = rt.Handle<"MuxContainerGuardBinaryConfig">;
export declare function commit(self: MuxContainerGuardBinaryConfig): std.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardBinaryConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardBinaryConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardBinaryConfig): std.Str | undefined;
export declare function trackSet(self: MuxContainerGuardBinaryConfig, value: std.Str | undefined): void;
export declare function modeGet(self: MuxContainerGuardBinaryConfig): HangCatalogMode;
export declare function modeSet(self: MuxContainerGuardBinaryConfig, value: HangCatalogMode): void;
export declare function mimeGet(self: MuxContainerGuardBinaryConfig): std.Str | undefined;
export declare function mimeSet(self: MuxContainerGuardBinaryConfig, value: std.Str | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardBinaryConfig): std.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardBinaryConfig, value: std.u64 | undefined): void;
export declare function jitterGet(self: MuxContainerGuardBinaryConfig): std.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardBinaryConfig, value: std.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardBinaryConfig): std.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardBinaryConfig, value: std.Duration | undefined): void;
export declare function extraGet(self: MuxContainerGuardBinaryConfig): ([std.Str, Json])[];
export declare function extraSet(self: MuxContainerGuardBinaryConfig, value: ([std.Str, Json])[]): void;

// MuxContainerGuardJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardJsonConfig = rt.Handle<"MuxContainerGuardJsonConfig">;
export declare function commit(self: MuxContainerGuardJsonConfig): std.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardJsonConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardJsonConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardJsonConfig): std.Str | undefined;
export declare function trackSet(self: MuxContainerGuardJsonConfig, value: std.Str | undefined): void;
export declare function modeGet(self: MuxContainerGuardJsonConfig): HangCatalogMode;
export declare function modeSet(self: MuxContainerGuardJsonConfig, value: HangCatalogMode): void;
export declare function schemaGet(self: MuxContainerGuardJsonConfig): std.Str | undefined;
export declare function schemaSet(self: MuxContainerGuardJsonConfig, value: std.Str | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardJsonConfig): std.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardJsonConfig, value: std.u64 | undefined): void;
export declare function jitterGet(self: MuxContainerGuardJsonConfig): std.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardJsonConfig, value: std.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardJsonConfig): std.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardJsonConfig, value: std.Duration | undefined): void;
export declare function extraGet(self: MuxContainerGuardJsonConfig): ([std.Str, Json])[];
export declare function extraSet(self: MuxContainerGuardJsonConfig, value: ([std.Str, Json])[]): void;

// MuxContainerGuardTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogTextFormat } from "./HangCatalogTextFormat.ts";
import type { HangCatalogTextRole } from "./HangCatalogTextRole.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardTextConfig = rt.Handle<"MuxContainerGuardTextConfig">;
export declare function commit(self: MuxContainerGuardTextConfig): std.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardTextConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardTextConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardTextConfig): std.Str | undefined;
export declare function trackSet(self: MuxContainerGuardTextConfig, value: std.Str | undefined): void;
export declare function formatGet(self: MuxContainerGuardTextConfig): HangCatalogTextFormat;
export declare function formatSet(self: MuxContainerGuardTextConfig, value: HangCatalogTextFormat): void;
export declare function roleGet(self: MuxContainerGuardTextConfig): HangCatalogTextRole;
export declare function roleSet(self: MuxContainerGuardTextConfig, value: HangCatalogTextRole): void;
export declare function langGet(self: MuxContainerGuardTextConfig): std.Str | undefined;
export declare function langSet(self: MuxContainerGuardTextConfig, value: std.Str | undefined): void;
export declare function labelGet(self: MuxContainerGuardTextConfig): std.Str | undefined;
export declare function labelSet(self: MuxContainerGuardTextConfig, value: std.Str | undefined): void;
export declare function containerGet(self: MuxContainerGuardTextConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardTextConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardTextConfig): std.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardTextConfig, value: std.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardTextConfig): std.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardTextConfig, value: std.Duration | undefined): void;

// MuxContainerGuardUnit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGuardUnit = rt.Handle<"MuxContainerGuardUnit">;
export declare function commit(self: MuxContainerGuardUnit): std.Result<undefined, MuxError>;

// MuxContainerGuardVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogProjection } from "./HangCatalogProjection.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardVideoConfig = rt.Handle<"MuxContainerGuardVideoConfig">;
export declare function commit(self: MuxContainerGuardVideoConfig): std.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardVideoConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardVideoConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardVideoConfig): std.Str | undefined;
export declare function trackSet(self: MuxContainerGuardVideoConfig, value: std.Str | undefined): void;
export declare function labelGet(self: MuxContainerGuardVideoConfig): std.Str | undefined;
export declare function labelSet(self: MuxContainerGuardVideoConfig, value: std.Str | undefined): void;
export declare function codecGet(self: MuxContainerGuardVideoConfig): HangCatalogVideoCodec;
export declare function codecSet(self: MuxContainerGuardVideoConfig, value: HangCatalogVideoCodec): void;
export declare function descriptionGet(self: MuxContainerGuardVideoConfig): std.Bytes | undefined;
export declare function descriptionSet(self: MuxContainerGuardVideoConfig, value: Uint8Array | std.Bytes | undefined): void;
export declare function codedWidthGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function codedWidthSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function codedHeightGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function codedHeightSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function displayAspectWidthGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function displayAspectWidthSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function displayAspectHeightGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function displayAspectHeightSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function colorGet(self: MuxContainerGuardVideoConfig): HangCatalogColor | undefined;
export declare function colorSet(self: MuxContainerGuardVideoConfig, value: HangCatalogColor | undefined): void;
export declare function projectionGet(self: MuxContainerGuardVideoConfig): HangCatalogProjection | undefined;
export declare function projectionSet(self: MuxContainerGuardVideoConfig, value: HangCatalogProjection | undefined): void;
export declare function stereoGet(self: MuxContainerGuardVideoConfig): HangCatalogStereo | undefined;
export declare function stereoSet(self: MuxContainerGuardVideoConfig, value: HangCatalogStereo | undefined): void;
export declare function interlacedGet(self: MuxContainerGuardVideoConfig): boolean;
export declare function interlacedSet(self: MuxContainerGuardVideoConfig, value: boolean): void;
export declare function bitrateGet(self: MuxContainerGuardVideoConfig): std.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardVideoConfig, value: std.u64 | undefined): void;
export declare function enabledGet(self: MuxContainerGuardVideoConfig): boolean;
export declare function enabledSet(self: MuxContainerGuardVideoConfig, value: boolean): void;
export declare function preferenceGet(self: MuxContainerGuardVideoConfig): number;
export declare function preferenceSet(self: MuxContainerGuardVideoConfig, value: number): void;
export declare function framerateGet(self: MuxContainerGuardVideoConfig): std.f64 | undefined;
export declare function framerateSet(self: MuxContainerGuardVideoConfig, value: std.f64 | undefined): void;
export declare function reorderGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function reorderSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: MuxContainerGuardVideoConfig): boolean | undefined;
export declare function optimizeForLatencySet(self: MuxContainerGuardVideoConfig, value: boolean | undefined): void;
export declare function containerGet(self: MuxContainerGuardVideoConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardVideoConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardVideoConfig): std.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardVideoConfig, value: std.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardVideoConfig): std.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardVideoConfig, value: std.Duration | undefined): void;
export declare function sameIdentity(self: MuxContainerGuardVideoConfig, other: std.Ref<HangCatalogVideoConfig>): boolean;

// MuxContainerJoin.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerJoin = rt.Handle<"MuxContainerJoin">;
export declare function debug(self: MuxContainerJoin): string;
export declare function clone(self: MuxContainerJoin): MuxContainerJoin;
export declare function default$(): MuxContainerJoin;
export declare function DEFAULT(): std.Duration;
export declare function new$(span: std.Duration): MuxContainerJoin;
export declare function fill(self: MuxContainerJoin, start: Timestamp, end: Timestamp): Timestamp | undefined;
export declare function opens(self: MuxContainerJoin, start: Timestamp): boolean;
export declare function full(self: MuxContainerJoin, start: Timestamp, end: Timestamp): boolean;
export declare function reset(self: MuxContainerJoin): void;
export { default$ as default, new$ as new };

// MuxContainerKind.ts
export type MuxContainerKind = "Audio" | "Video" | "Data";
export declare function debug(self: MuxContainerKind): string;

// MuxContainerLegacyWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerLegacyWire = {
    _0: MuxContainerKind;
};

// MuxContainerLocWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerLocWire = {
    _0: MuxContainerKind;
};

// MuxContainerMkvFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerMkvFinished = rt.Handle<"MuxContainerMkvFinished">;
export declare function abort(self: MuxContainerMkvFinished, err: Error_): void;

// MuxContainerMkvFinishedExt.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerMkvFinishedExt = rt.Handle<"MuxContainerMkvFinishedExt">;
export declare function abort(self: MuxContainerMkvFinishedExt, err: Error_): void;

// MuxContainerMkvFinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerMkvFinishedExtra = rt.Handle<"MuxContainerMkvFinishedExtra">;
export declare function abort(self: MuxContainerMkvFinishedExtra, err: Error_): void;

// MuxContainerMkvImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerMkvFinished } from "./MuxContainerMkvFinished.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerMkvImport = rt.Handle<"MuxContainerMkvImport">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): MuxContainerMkvImport;
export declare function withTimebase(self: MuxContainerMkvImport, timebase: MuxCatalogTimebase): MuxContainerMkvImport;
export declare function withContainer(self: MuxContainerMkvImport, container: HangCatalogContainer): MuxContainerMkvImport;
export declare function decode(self: std.RefMut<MuxContainerMkvImport>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImport): std.Result<MuxContainerMkvFinished, MuxError>;
export declare function abort(self: MuxContainerMkvImport, err: Error_): void;
export { new$ as new };

// MuxContainerMkvImportExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerMkvFinishedExt } from "./MuxContainerMkvFinishedExt.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerMkvImportExt = rt.Handle<"MuxContainerMkvImportExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): MuxContainerMkvImportExt;
export declare function withTimebase(self: MuxContainerMkvImportExt, timebase: MuxCatalogTimebaseExt): MuxContainerMkvImportExt;
export declare function withContainer(self: MuxContainerMkvImportExt, container: HangCatalogContainer): MuxContainerMkvImportExt;
export declare function decode(self: std.RefMut<MuxContainerMkvImportExt>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImportExt): std.Result<MuxContainerMkvFinishedExt, MuxError>;
export declare function abort(self: MuxContainerMkvImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerMkvImportExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerMkvFinishedExtra } from "./MuxContainerMkvFinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerMkvImportExtra = rt.Handle<"MuxContainerMkvImportExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): MuxContainerMkvImportExtra;
export declare function withTimebase(self: MuxContainerMkvImportExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerMkvImportExtra;
export declare function withContainer(self: MuxContainerMkvImportExtra, container: HangCatalogContainer): MuxContainerMkvImportExtra;
export declare function decode(self: std.RefMut<MuxContainerMkvImportExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImportExtra): std.Result<MuxContainerMkvFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerMkvImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerMp4Chapter.ts
import * as std from "@rust2/std";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerMp4Chapter = {
    time: Timestamp;
    title: std.Str;
};
export declare function debug(self: MuxContainerMp4Chapter): string;
export declare function eq(a: MuxContainerMp4Chapter, b: MuxContainerMp4Chapter): boolean;

// MuxContainerMp4Finish.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerMp4Finish = rt.Handle<"MuxContainerMp4Finish">;
export declare function debug(self: std.Ref<MuxContainerMp4Finish>): string;
export declare function clone(self: std.Ref<MuxContainerMp4Finish>): MuxContainerMp4Finish;

// MuxContainerPlayout.ts
import * as std from "@rust2/std";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerConsumerCtsWire } from "./MuxContainerConsumerCtsWire.ts";
import type { MuxContainerConsumerFmp4Wire } from "./MuxContainerConsumerFmp4Wire.ts";
import type { MuxContainerConsumerHangWire } from "./MuxContainerConsumerHangWire.ts";
import type { MuxContainerConsumerLegacyWire } from "./MuxContainerConsumerLegacyWire.ts";
import type { MuxContainerConsumerLocWire } from "./MuxContainerConsumerLocWire.ts";
import type { MuxContainerConsumerRawWire } from "./MuxContainerConsumerRawWire.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerPlayout = {
    delay: MuxContainerDelay;
    warmup: std.Duration;
};
export declare function debug(self: MuxContainerPlayout): string;
export declare function eq(a: MuxContainerPlayout, b: MuxContainerPlayout): boolean;
export declare function default$(): MuxContainerPlayout;
export declare function new$(delay: MuxContainerDelay, warmup: std.Duration): MuxContainerPlayout;
export declare function subscription(self: MuxContainerPlayout, subscription: TrackSubscription): TrackSubscription;
export declare function consumerHangWire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxCatalogHangWire): MuxContainerConsumerHangWire;
export declare function consumerCtsWire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxContainerCtsWire): MuxContainerConsumerCtsWire;
export declare function consumerFmp4Wire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxContainerFmp4Wire): MuxContainerConsumerFmp4Wire;
export declare function consumerLegacyWire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxContainerLegacyWire): MuxContainerConsumerLegacyWire;
export declare function consumerLocWire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxContainerLocWire): MuxContainerConsumerLocWire;
export declare function consumerRawWire(self: MuxContainerPlayout, track: TrackSubscriber, format: MuxContainerRawWire): MuxContainerConsumerRawWire;
export { default$ as default, new$ as new };

// MuxContainerProducerCtsWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFinishedCtsWire } from "./MuxContainerFinishedCtsWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWire = rt.Handle<"MuxContainerProducerCtsWire">;
export declare function new$(track: TrackProducer, container: MuxContainerCtsWire): MuxContainerProducerCtsWire;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWire>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWire, duration: std.Duration): MuxContainerProducerCtsWire;
export declare function withBandwidth(self: MuxContainerProducerCtsWire, allocator: BandwidthAllocator): MuxContainerProducerCtsWire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWire): std.Result<MuxContainerFinishedCtsWire, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWire, err: Error_): std.Result<MuxContainerFinishedCtsWire, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerCtsWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedCtsWireAudioConfig } from "./MuxContainerFinishedCtsWireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWireAudioConfig = rt.Handle<"MuxContainerProducerCtsWireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireAudioConfig, duration: std.Duration): MuxContainerProducerCtsWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireAudioConfig): std.Result<MuxContainerFinishedCtsWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireAudioConfig, err: Error_): std.Result<MuxContainerFinishedCtsWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWireAudioConfig>): TrackRequests;

// MuxContainerProducerCtsWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedCtsWireBinaryConfig } from "./MuxContainerFinishedCtsWireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWireBinaryConfig = rt.Handle<"MuxContainerProducerCtsWireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireBinaryConfig, duration: std.Duration): MuxContainerProducerCtsWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireBinaryConfig): std.Result<MuxContainerFinishedCtsWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedCtsWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWireBinaryConfig>): TrackRequests;

// MuxContainerProducerCtsWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedCtsWireJsonConfig } from "./MuxContainerFinishedCtsWireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWireJsonConfig = rt.Handle<"MuxContainerProducerCtsWireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireJsonConfig, duration: std.Duration): MuxContainerProducerCtsWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireJsonConfig): std.Result<MuxContainerFinishedCtsWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireJsonConfig, err: Error_): std.Result<MuxContainerFinishedCtsWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWireJsonConfig>): TrackRequests;

// MuxContainerProducerCtsWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedCtsWireTextConfig } from "./MuxContainerFinishedCtsWireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWireTextConfig = rt.Handle<"MuxContainerProducerCtsWireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireTextConfig, duration: std.Duration): MuxContainerProducerCtsWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireTextConfig): std.Result<MuxContainerFinishedCtsWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireTextConfig, err: Error_): std.Result<MuxContainerFinishedCtsWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWireTextConfig>): TrackRequests;

// MuxContainerProducerCtsWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedCtsWireVideoConfig } from "./MuxContainerFinishedCtsWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerCtsWireVideoConfig = rt.Handle<"MuxContainerProducerCtsWireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireVideoConfig, duration: std.Duration): MuxContainerProducerCtsWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerCtsWireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireVideoConfig): std.Result<MuxContainerFinishedCtsWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireVideoConfig, err: Error_): std.Result<MuxContainerFinishedCtsWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerCtsWireVideoConfig>): TrackRequests;

// MuxContainerProducerFmp4Wire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4Wire } from "./MuxContainerFinishedFmp4Wire.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4Wire = rt.Handle<"MuxContainerProducerFmp4Wire">;
export declare function new$(track: TrackProducer, container: MuxContainerFmp4Wire): MuxContainerProducerFmp4Wire;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4Wire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4Wire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4Wire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4Wire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4Wire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4Wire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4Wire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4Wire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4Wire>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4Wire, duration: std.Duration): MuxContainerProducerFmp4Wire;
export declare function withBandwidth(self: MuxContainerProducerFmp4Wire, allocator: BandwidthAllocator): MuxContainerProducerFmp4Wire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4Wire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4Wire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4Wire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4Wire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4Wire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4Wire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4Wire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4Wire): std.Result<MuxContainerFinishedFmp4Wire, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4Wire, err: Error_): std.Result<MuxContainerFinishedFmp4Wire, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4Wire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4Wire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4Wire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4Wire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4Wire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4Wire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4Wire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4Wire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4Wire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4Wire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerFmp4WireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4WireAudioConfig } from "./MuxContainerFinishedFmp4WireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4WireAudioConfig = rt.Handle<"MuxContainerProducerFmp4WireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireAudioConfig, duration: std.Duration): MuxContainerProducerFmp4WireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4WireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireAudioConfig): std.Result<MuxContainerFinishedFmp4WireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireAudioConfig, err: Error_): std.Result<MuxContainerFinishedFmp4WireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4WireAudioConfig>): TrackRequests;

// MuxContainerProducerFmp4WireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4WireBinaryConfig } from "./MuxContainerFinishedFmp4WireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4WireBinaryConfig = rt.Handle<"MuxContainerProducerFmp4WireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireBinaryConfig, duration: std.Duration): MuxContainerProducerFmp4WireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4WireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireBinaryConfig): std.Result<MuxContainerFinishedFmp4WireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedFmp4WireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4WireBinaryConfig>): TrackRequests;

// MuxContainerProducerFmp4WireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4WireJsonConfig } from "./MuxContainerFinishedFmp4WireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4WireJsonConfig = rt.Handle<"MuxContainerProducerFmp4WireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireJsonConfig, duration: std.Duration): MuxContainerProducerFmp4WireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4WireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireJsonConfig): std.Result<MuxContainerFinishedFmp4WireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireJsonConfig, err: Error_): std.Result<MuxContainerFinishedFmp4WireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4WireJsonConfig>): TrackRequests;

// MuxContainerProducerFmp4WireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4WireTextConfig } from "./MuxContainerFinishedFmp4WireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4WireTextConfig = rt.Handle<"MuxContainerProducerFmp4WireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireTextConfig, duration: std.Duration): MuxContainerProducerFmp4WireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4WireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireTextConfig): std.Result<MuxContainerFinishedFmp4WireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireTextConfig, err: Error_): std.Result<MuxContainerFinishedFmp4WireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4WireTextConfig>): TrackRequests;

// MuxContainerProducerFmp4WireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedFmp4WireVideoConfig } from "./MuxContainerFinishedFmp4WireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerFmp4WireVideoConfig = rt.Handle<"MuxContainerProducerFmp4WireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireVideoConfig, duration: std.Duration): MuxContainerProducerFmp4WireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerFmp4WireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireVideoConfig): std.Result<MuxContainerFinishedFmp4WireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireVideoConfig, err: Error_): std.Result<MuxContainerFinishedFmp4WireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerFmp4WireVideoConfig>): TrackRequests;

// MuxContainerProducerHangWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerFinishedHangWire } from "./MuxContainerFinishedHangWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWire = rt.Handle<"MuxContainerProducerHangWire">;
export declare function new$(track: TrackProducer, container: MuxCatalogHangWire): MuxContainerProducerHangWire;
export declare function set(self: std.RefMut<MuxContainerProducerHangWire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWire>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWire, duration: std.Duration): MuxContainerProducerHangWire;
export declare function withBandwidth(self: MuxContainerProducerHangWire, allocator: BandwidthAllocator): MuxContainerProducerHangWire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWire): std.Result<MuxContainerFinishedHangWire, MuxError>;
export declare function fail(self: MuxContainerProducerHangWire, err: Error_): std.Result<MuxContainerFinishedHangWire, MuxError>;
export declare function abort(self: MuxContainerProducerHangWire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerHangWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedHangWireAudioConfig } from "./MuxContainerFinishedHangWireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWireAudioConfig = rt.Handle<"MuxContainerProducerHangWireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireAudioConfig, duration: std.Duration): MuxContainerProducerHangWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireAudioConfig): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireAudioConfig, err: Error_): std.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWireAudioConfig>): TrackRequests;

// MuxContainerProducerHangWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedHangWireBinaryConfig } from "./MuxContainerFinishedHangWireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWireBinaryConfig = rt.Handle<"MuxContainerProducerHangWireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireBinaryConfig, duration: std.Duration): MuxContainerProducerHangWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireBinaryConfig): std.Result<MuxContainerFinishedHangWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedHangWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWireBinaryConfig>): TrackRequests;

// MuxContainerProducerHangWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedHangWireJsonConfig } from "./MuxContainerFinishedHangWireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWireJsonConfig = rt.Handle<"MuxContainerProducerHangWireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireJsonConfig, duration: std.Duration): MuxContainerProducerHangWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireJsonConfig): std.Result<MuxContainerFinishedHangWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireJsonConfig, err: Error_): std.Result<MuxContainerFinishedHangWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWireJsonConfig>): TrackRequests;

// MuxContainerProducerHangWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedHangWireTextConfig } from "./MuxContainerFinishedHangWireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWireTextConfig = rt.Handle<"MuxContainerProducerHangWireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireTextConfig, duration: std.Duration): MuxContainerProducerHangWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireTextConfig): std.Result<MuxContainerFinishedHangWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireTextConfig, err: Error_): std.Result<MuxContainerFinishedHangWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWireTextConfig>): TrackRequests;

// MuxContainerProducerHangWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedHangWireVideoConfig } from "./MuxContainerFinishedHangWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerHangWireVideoConfig = rt.Handle<"MuxContainerProducerHangWireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireVideoConfig, duration: std.Duration): MuxContainerProducerHangWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerHangWireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireVideoConfig): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireVideoConfig, err: Error_): std.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerHangWireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerHangWireVideoConfig>): TrackRequests;

// MuxContainerProducerLegacyWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWire } from "./MuxContainerFinishedLegacyWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWire = rt.Handle<"MuxContainerProducerLegacyWire">;
export declare function new$(track: TrackProducer, container: MuxContainerLegacyWire): MuxContainerProducerLegacyWire;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWire>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWire, duration: std.Duration): MuxContainerProducerLegacyWire;
export declare function withBandwidth(self: MuxContainerProducerLegacyWire, allocator: BandwidthAllocator): MuxContainerProducerLegacyWire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWire): std.Result<MuxContainerFinishedLegacyWire, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWire, err: Error_): std.Result<MuxContainerFinishedLegacyWire, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerLegacyWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWireAudioConfig } from "./MuxContainerFinishedLegacyWireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWireAudioConfig = rt.Handle<"MuxContainerProducerLegacyWireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireAudioConfig, duration: std.Duration): MuxContainerProducerLegacyWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireAudioConfig): std.Result<MuxContainerFinishedLegacyWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireAudioConfig, err: Error_): std.Result<MuxContainerFinishedLegacyWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWireAudioConfig>): TrackRequests;

// MuxContainerProducerLegacyWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWireBinaryConfig } from "./MuxContainerFinishedLegacyWireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWireBinaryConfig = rt.Handle<"MuxContainerProducerLegacyWireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireBinaryConfig, duration: std.Duration): MuxContainerProducerLegacyWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireBinaryConfig): std.Result<MuxContainerFinishedLegacyWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedLegacyWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWireBinaryConfig>): TrackRequests;

// MuxContainerProducerLegacyWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWireJsonConfig } from "./MuxContainerFinishedLegacyWireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWireJsonConfig = rt.Handle<"MuxContainerProducerLegacyWireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireJsonConfig, duration: std.Duration): MuxContainerProducerLegacyWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireJsonConfig): std.Result<MuxContainerFinishedLegacyWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireJsonConfig, err: Error_): std.Result<MuxContainerFinishedLegacyWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWireJsonConfig>): TrackRequests;

// MuxContainerProducerLegacyWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWireTextConfig } from "./MuxContainerFinishedLegacyWireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWireTextConfig = rt.Handle<"MuxContainerProducerLegacyWireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireTextConfig, duration: std.Duration): MuxContainerProducerLegacyWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireTextConfig): std.Result<MuxContainerFinishedLegacyWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireTextConfig, err: Error_): std.Result<MuxContainerFinishedLegacyWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWireTextConfig>): TrackRequests;

// MuxContainerProducerLegacyWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLegacyWireVideoConfig } from "./MuxContainerFinishedLegacyWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLegacyWireVideoConfig = rt.Handle<"MuxContainerProducerLegacyWireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireVideoConfig, duration: std.Duration): MuxContainerProducerLegacyWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLegacyWireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireVideoConfig): std.Result<MuxContainerFinishedLegacyWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireVideoConfig, err: Error_): std.Result<MuxContainerFinishedLegacyWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLegacyWireVideoConfig>): TrackRequests;

// MuxContainerProducerLocWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWire } from "./MuxContainerFinishedLocWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWire = rt.Handle<"MuxContainerProducerLocWire">;
export declare function new$(track: TrackProducer, container: MuxContainerLocWire): MuxContainerProducerLocWire;
export declare function set(self: std.RefMut<MuxContainerProducerLocWire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWire>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWire, duration: std.Duration): MuxContainerProducerLocWire;
export declare function withBandwidth(self: MuxContainerProducerLocWire, allocator: BandwidthAllocator): MuxContainerProducerLocWire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWire): std.Result<MuxContainerFinishedLocWire, MuxError>;
export declare function fail(self: MuxContainerProducerLocWire, err: Error_): std.Result<MuxContainerFinishedLocWire, MuxError>;
export declare function abort(self: MuxContainerProducerLocWire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerLocWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWireAudioConfig } from "./MuxContainerFinishedLocWireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWireAudioConfig = rt.Handle<"MuxContainerProducerLocWireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireAudioConfig, duration: std.Duration): MuxContainerProducerLocWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireAudioConfig): std.Result<MuxContainerFinishedLocWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireAudioConfig, err: Error_): std.Result<MuxContainerFinishedLocWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWireAudioConfig>): TrackRequests;

// MuxContainerProducerLocWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWireBinaryConfig } from "./MuxContainerFinishedLocWireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWireBinaryConfig = rt.Handle<"MuxContainerProducerLocWireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireBinaryConfig, duration: std.Duration): MuxContainerProducerLocWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireBinaryConfig): std.Result<MuxContainerFinishedLocWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedLocWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWireBinaryConfig>): TrackRequests;

// MuxContainerProducerLocWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWireJsonConfig } from "./MuxContainerFinishedLocWireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWireJsonConfig = rt.Handle<"MuxContainerProducerLocWireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireJsonConfig, duration: std.Duration): MuxContainerProducerLocWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireJsonConfig): std.Result<MuxContainerFinishedLocWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireJsonConfig, err: Error_): std.Result<MuxContainerFinishedLocWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWireJsonConfig>): TrackRequests;

// MuxContainerProducerLocWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWireTextConfig } from "./MuxContainerFinishedLocWireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWireTextConfig = rt.Handle<"MuxContainerProducerLocWireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireTextConfig, duration: std.Duration): MuxContainerProducerLocWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireTextConfig): std.Result<MuxContainerFinishedLocWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireTextConfig, err: Error_): std.Result<MuxContainerFinishedLocWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWireTextConfig>): TrackRequests;

// MuxContainerProducerLocWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedLocWireVideoConfig } from "./MuxContainerFinishedLocWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerLocWireVideoConfig = rt.Handle<"MuxContainerProducerLocWireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireVideoConfig, duration: std.Duration): MuxContainerProducerLocWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerLocWireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireVideoConfig): std.Result<MuxContainerFinishedLocWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireVideoConfig, err: Error_): std.Result<MuxContainerFinishedLocWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerLocWireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerLocWireVideoConfig>): TrackRequests;

// MuxContainerProducerRawWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWire } from "./MuxContainerFinishedRawWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardUnit } from "./MuxContainerGuardUnit.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWire = rt.Handle<"MuxContainerProducerRawWire">;
export declare function new$(track: TrackProducer, container: MuxContainerRawWire): MuxContainerProducerRawWire;
export declare function set(self: std.RefMut<MuxContainerProducerRawWire>): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWire>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWire): std.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWire>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWire>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWire>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWire>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWire>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWire>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWire>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWire, duration: std.Duration): MuxContainerProducerRawWire;
export declare function withBandwidth(self: MuxContainerProducerRawWire, allocator: BandwidthAllocator): MuxContainerProducerRawWire;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWire>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWire>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWire>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWire>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWire>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWire>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWire>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWire): std.Result<MuxContainerFinishedRawWire, MuxError>;
export declare function fail(self: MuxContainerProducerRawWire, err: Error_): std.Result<MuxContainerFinishedRawWire, MuxError>;
export declare function abort(self: MuxContainerProducerRawWire, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWire>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWire>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWire>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWire>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWire>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWire>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWire>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWire>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWire>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWire>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWire>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWire>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWire>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWire>): TrackRequests;
export { new$ as new };

// MuxContainerProducerRawWireAudioConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWireAudioConfig } from "./MuxContainerFinishedRawWireAudioConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardAudioConfig } from "./MuxContainerGuardAudioConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWireAudioConfig = rt.Handle<"MuxContainerProducerRawWireAudioConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, config: HangCatalogAudioConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireAudioConfig): std.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireAudioConfig, duration: std.Duration): MuxContainerProducerRawWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireAudioConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWireAudioConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireAudioConfig): std.Result<MuxContainerFinishedRawWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireAudioConfig, err: Error_): std.Result<MuxContainerFinishedRawWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireAudioConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWireAudioConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWireAudioConfig>): TrackRequests;

// MuxContainerProducerRawWireBinaryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWireBinaryConfig } from "./MuxContainerFinishedRawWireBinaryConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardBinaryConfig } from "./MuxContainerGuardBinaryConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWireBinaryConfig = rt.Handle<"MuxContainerProducerRawWireBinaryConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, config: HangCatalogBinaryConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireBinaryConfig): std.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireBinaryConfig, duration: std.Duration): MuxContainerProducerRawWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireBinaryConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWireBinaryConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireBinaryConfig): std.Result<MuxContainerFinishedRawWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireBinaryConfig, err: Error_): std.Result<MuxContainerFinishedRawWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireBinaryConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWireBinaryConfig>): TrackRequests;

// MuxContainerProducerRawWireJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWireJsonConfig } from "./MuxContainerFinishedRawWireJsonConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardJsonConfig } from "./MuxContainerGuardJsonConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWireJsonConfig = rt.Handle<"MuxContainerProducerRawWireJsonConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, config: HangCatalogJsonConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireJsonConfig): std.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireJsonConfig, duration: std.Duration): MuxContainerProducerRawWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireJsonConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWireJsonConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireJsonConfig): std.Result<MuxContainerFinishedRawWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireJsonConfig, err: Error_): std.Result<MuxContainerFinishedRawWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireJsonConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWireJsonConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWireJsonConfig>): TrackRequests;

// MuxContainerProducerRawWireTextConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWireTextConfig } from "./MuxContainerFinishedRawWireTextConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardTextConfig } from "./MuxContainerGuardTextConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWireTextConfig = rt.Handle<"MuxContainerProducerRawWireTextConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, config: HangCatalogTextConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireTextConfig): std.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWireTextConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWireTextConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWireTextConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWireTextConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireTextConfig, duration: std.Duration): MuxContainerProducerRawWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireTextConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWireTextConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWireTextConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWireTextConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWireTextConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWireTextConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWireTextConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireTextConfig): std.Result<MuxContainerFinishedRawWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireTextConfig, err: Error_): std.Result<MuxContainerFinishedRawWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireTextConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWireTextConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWireTextConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWireTextConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWireTextConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWireTextConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWireTextConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWireTextConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWireTextConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWireTextConfig>): TrackRequests;

// MuxContainerProducerRawWireVideoConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { MuxContainerFinishedRawWireVideoConfig } from "./MuxContainerFinishedRawWireVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerGuardVideoConfig } from "./MuxContainerGuardVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerProducerRawWireVideoConfig = rt.Handle<"MuxContainerProducerRawWireVideoConfig">;
export declare function set(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, config: HangCatalogVideoConfig): std.Result<undefined, MuxError>;
export declare function setBitrate(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, bitrate: std.u64): std.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireVideoConfig): std.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, hint: Timestamp | undefined): std.Result<Timestamp, MuxError>;
export declare function name(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): std.StrRef;
export declare function demand(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackDemand;
export declare function estimate(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): MuxCatalogEstimate;
export declare function reorder(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, delay: std.Duration): void;
export declare function history(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, until: Timestamp): void;
export declare function needsKeyframe(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireVideoConfig, duration: std.Duration): MuxContainerProducerRawWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireVideoConfig;
export declare function reportSkipped(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, frames: std.u64): void;
export declare function reportBitrate(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, bitrate: BandwidthRate): void;
export declare function track(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): std.Ref<TrackProducer>;
export declare function liveEdge(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): Timestamp | undefined;
export declare function write(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, frame: MuxContainerFrame): std.Result<undefined, MuxError>;
export declare function cut(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxContainerProducerRawWireVideoConfig>): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireVideoConfig): std.Result<MuxContainerFinishedRawWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireVideoConfig, err: Error_): std.Result<MuxContainerFinishedRawWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireVideoConfig, err: Error_): void;
export declare function consume(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackSubscriber;
export declare function broadcast(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function finished(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackPosition | undefined;
export declare function closed(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): boolean;
export declare function largest(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackAbortHandle;
export declare function subscribe(self: std.Ref<MuxContainerProducerRawWireVideoConfig>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackSubscription | undefined;
export declare function requests(self: std.Ref<MuxContainerProducerRawWireVideoConfig>): TrackRequests;

// MuxContainerRawWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerRawWire = {
    _0: MuxContainerKind;
};

// MuxContainerRead.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerRead = rt.Handle<"MuxContainerRead">;
export declare function debug(self: std.Ref<MuxContainerRead>): string;
export declare function clone(self: std.Ref<MuxContainerRead>): MuxContainerRead;

// MuxContainerReorderError.ts
import * as std from "@rust2/std";
export type MuxContainerReorderError = {
    tag: "Depth";
    reorder: number;
    max: number;
    codec: std.Str;
} | {
    tag: "Deepened";
    declared: number;
    reorder: number;
} | {
    tag: "Reordered";
    _0: number;
} | {
    tag: "Presentation";
} | {
    tag: "Tie";
} | {
    tag: "Undrained";
};
export declare function toString(self: MuxContainerReorderError): string;
export declare function debug(self: MuxContainerReorderError): string;
export declare function eq(a: MuxContainerReorderError, b: MuxContainerReorderError): boolean;

// MuxContainerTimestampRewind.ts
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerTimestampRewind = {
    timestamp: Timestamp;
    floor: Timestamp;
};
export declare function toString(self: MuxContainerTimestampRewind): string;
export declare function debug(self: MuxContainerTimestampRewind): string;
export declare function eq(a: MuxContainerTimestampRewind, b: MuxContainerTimestampRewind): boolean;

// MuxContainerTsDescriptor.ts
import * as std from "@rust2/std";
export type MuxContainerTsDescriptor = {
    tag: number;
    data: std.Bytes;
};
export declare function debug(self: MuxContainerTsDescriptor): string;
export declare function eq(a: MuxContainerTsDescriptor, b: MuxContainerTsDescriptor): boolean;

// MuxContainerTsError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsError = rt.Handle<"MuxContainerTsError">;
export declare function toString(self: std.Ref<MuxContainerTsError>): string;
export declare function debug(self: std.Ref<MuxContainerTsError>): string;
export declare function clone(self: std.Ref<MuxContainerTsError>): MuxContainerTsError;

// MuxContainerTsExportConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogConsumer } from "./MuxCatalogConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsStatsExport } from "./MuxContainerTsStatsExport.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSource } from "./MuxSource.ts";
export type MuxContainerTsExportConsumer = rt.Handle<"MuxContainerTsExportConsumer">;
export declare function new$(source: MuxSource, catalog: MuxCatalogConsumer, delay: std.Duration): MuxContainerTsExportConsumer;
export declare function withMuxRate(self: MuxContainerTsExportConsumer, muxRate: std.u64): MuxContainerTsExportConsumer;
export declare function next(self: std.RefMut<MuxContainerTsExportConsumer>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function stats(self: std.Ref<MuxContainerTsExportConsumer>): MuxContainerTsStatsExport;
export declare function discontinuity(self: std.Ref<MuxContainerTsExportConsumer>): std.u64;
export declare function follow(self: MuxContainerTsExportConsumer, broadcast: BroadcastConsumer, catalog: MuxCatalogConsumer): std.Result<MuxContainerTsExportConsumer, MuxError>;
export declare function values(self: std.RefMut<MuxContainerTsExportConsumer>): std.Stream<std.Result<MuxContainerFrame, MuxError>>;
export { new$ as new };

// MuxContainerTsExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsMpegts } from "./MuxContainerTsMpegts.ts";
export type MuxContainerTsExt = rt.Handle<"MuxContainerTsExt">;
export declare function debug(self: std.Ref<MuxContainerTsExt>): string;
export declare function clone(self: std.Ref<MuxContainerTsExt>): MuxContainerTsExt;
export declare function eq(a: std.Ref<MuxContainerTsExt>, b: std.Ref<MuxContainerTsExt>): boolean;
export declare function default$(): MuxContainerTsExt;
export declare function mpegtsGet(self: std.Ref<MuxContainerTsExt>): std.Ref<MuxContainerTsMpegts>;
export declare function mpegtsSet(self: std.RefMut<MuxContainerTsExt>, value: MuxContainerTsMpegts): void;
export { default$ as default };

// MuxContainerTsFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinished = rt.Handle<"MuxContainerTsFinished">;
export declare function stats(self: std.Ref<MuxContainerTsFinished>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinished, err: Error_): void;

// MuxContainerTsFinishedExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinishedExt = rt.Handle<"MuxContainerTsFinishedExt">;
export declare function stats(self: std.Ref<MuxContainerTsFinishedExt>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinishedExt, err: Error_): void;

// MuxContainerTsFinishedExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinishedExtra = rt.Handle<"MuxContainerTsFinishedExtra">;
export declare function stats(self: std.Ref<MuxContainerTsFinishedExtra>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinishedExtra, err: Error_): void;

// MuxContainerTsFollower.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsExportConsumer } from "./MuxContainerTsExportConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsFollower = rt.Handle<"MuxContainerTsFollower">;
export declare function new$(export_: MuxContainerTsExportConsumer): std.Result<MuxContainerTsFollower, MuxError>;
export declare function withFollow(self: MuxContainerTsFollower, follow: std.Duration): MuxContainerTsFollower;
export declare function withStitch(self: MuxContainerTsFollower, stitch: boolean): MuxContainerTsFollower;
export declare function export$(self: std.Ref<MuxContainerTsFollower>): std.Ref<MuxContainerTsExportConsumer>;
export declare function next(self: std.RefMut<MuxContainerTsFollower>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxContainerTsFollower>): std.Stream<std.Result<MuxContainerFrame, MuxError>>;
export { export$ as export, new$ as new };

// MuxContainerTsFollowerRelease.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsRelease } from "./MuxContainerTsRelease.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsFollowerRelease = rt.Handle<"MuxContainerTsFollowerRelease">;
export declare function new$(export_: MuxContainerTsRelease): std.Result<MuxContainerTsFollowerRelease, MuxError>;
export declare function withFollow(self: MuxContainerTsFollowerRelease, follow: std.Duration): MuxContainerTsFollowerRelease;
export declare function withStitch(self: MuxContainerTsFollowerRelease, stitch: boolean): MuxContainerTsFollowerRelease;
export declare function export$(self: std.Ref<MuxContainerTsFollowerRelease>): std.Ref<MuxContainerTsRelease>;
export declare function next(self: std.RefMut<MuxContainerTsFollowerRelease>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxContainerTsFollowerRelease>): std.Stream<std.Result<MuxContainerFrame, MuxError>>;
export { export$ as export, new$ as new };

// MuxContainerTsFraming.ts
export type MuxContainerTsFraming = "Section";
export declare function debug(self: MuxContainerTsFraming): string;
export declare function default$(): MuxContainerTsFraming;
export { default$ as default };

// MuxContainerTsImport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsFinished } from "./MuxContainerTsFinished.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsImport = rt.Handle<"MuxContainerTsImport">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): MuxContainerTsImport;
export declare function withTimebase(self: MuxContainerTsImport, timebase: MuxCatalogTimebase): MuxContainerTsImport;
export declare function withProgram(self: MuxContainerTsImport, program: number): MuxContainerTsImport;
export declare function withContainer(self: MuxContainerTsImport, container: HangCatalogContainer): MuxContainerTsImport;
export declare function decode(self: std.RefMut<MuxContainerTsImport>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImport): std.Result<MuxContainerTsFinished, MuxContainerTsError>;
export declare function stats(self: std.Ref<MuxContainerTsImport>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImport, err: Error_): void;
export { new$ as new };

// MuxContainerTsImportExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsFinishedExt } from "./MuxContainerTsFinishedExt.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsImportExt = rt.Handle<"MuxContainerTsImportExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): MuxContainerTsImportExt;
export declare function withTimebase(self: MuxContainerTsImportExt, timebase: MuxCatalogTimebaseExt): MuxContainerTsImportExt;
export declare function withProgram(self: MuxContainerTsImportExt, program: number): MuxContainerTsImportExt;
export declare function withContainer(self: MuxContainerTsImportExt, container: HangCatalogContainer): MuxContainerTsImportExt;
export declare function decode(self: std.RefMut<MuxContainerTsImportExt>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImportExt): std.Result<MuxContainerTsFinishedExt, MuxContainerTsError>;
export declare function stats(self: std.Ref<MuxContainerTsImportExt>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerTsImportExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsFinishedExtra } from "./MuxContainerTsFinishedExtra.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsImportExtra = rt.Handle<"MuxContainerTsImportExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): MuxContainerTsImportExtra;
export declare function withTimebase(self: MuxContainerTsImportExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerTsImportExtra;
export declare function withProgram(self: MuxContainerTsImportExtra, program: number): MuxContainerTsImportExtra;
export declare function withContainer(self: MuxContainerTsImportExtra, container: HangCatalogContainer): MuxContainerTsImportExtra;
export declare function decode(self: std.RefMut<MuxContainerTsImportExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImportExtra): std.Result<MuxContainerTsFinishedExtra, MuxContainerTsError>;
export declare function stats(self: std.Ref<MuxContainerTsImportExtra>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerTsMpegts.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Json } from "./Json.ts";
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsPassthroughTrack } from "./MuxContainerTsPassthroughTrack.ts";
import type { MuxContainerTsProgram } from "./MuxContainerTsProgram.ts";
import type { MuxContainerTsSiEntry } from "./MuxContainerTsSiEntry.ts";
import type { MuxContainerTsTrack } from "./MuxContainerTsTrack.ts";
export type MuxContainerTsMpegts = rt.Handle<"MuxContainerTsMpegts">;
export declare function debug(self: std.Ref<MuxContainerTsMpegts>): string;
export declare function clone(self: std.Ref<MuxContainerTsMpegts>): MuxContainerTsMpegts;
export declare function eq(a: std.Ref<MuxContainerTsMpegts>, b: std.Ref<MuxContainerTsMpegts>): boolean;
export declare function default$(): MuxContainerTsMpegts;
export declare function tracksGet(self: std.Ref<MuxContainerTsMpegts>): std.Ref<std.Tagged<([std.Str, MuxContainerTsTrack])[], "moq_map_tuple_string_mux_container_ts_Track">>;
export declare function tracksSet(self: std.RefMut<MuxContainerTsMpegts>, value: ([std.Str, MuxContainerTsTrack])[]): void;
export declare function programDescriptorsGet(self: std.Ref<MuxContainerTsMpegts>): std.Ref<std.Tagged<MuxContainerTsDescriptor[], "moq_vec_mux_container_ts_Descriptor">>;
export declare function programDescriptorsSet(self: std.RefMut<MuxContainerTsMpegts>, value: MuxContainerTsDescriptor[]): void;
export declare function programGet(self: std.Ref<MuxContainerTsMpegts>): std.Ref<std.Tagged<MuxContainerTsProgram | undefined, "moq_option_mux_container_ts_Program">>;
export declare function programSet(self: std.RefMut<MuxContainerTsMpegts>, value: MuxContainerTsProgram | undefined): void;
export declare function siGet(self: std.Ref<MuxContainerTsMpegts>): std.Ref<std.Tagged<([number, ([number, MuxContainerTsSiEntry])[]])[], "moq_map_tuple_u16_map_tuple_u8_mux_container_ts_SiEntry">>;
export declare function siSet(self: std.RefMut<MuxContainerTsMpegts>, value: ([number, ([number, MuxContainerTsSiEntry])[]])[]): void;
export declare function muxRateGet(self: std.Ref<MuxContainerTsMpegts>): std.u64 | undefined;
export declare function muxRateSet(self: std.RefMut<MuxContainerTsMpegts>, value: std.u64 | undefined): void;
export declare function passthroughGet(self: std.Ref<MuxContainerTsMpegts>): std.Ref<std.Tagged<MuxContainerTsPassthroughTrack | undefined, "moq_option_mux_container_ts_PassthroughTrack">>;
export declare function passthroughSet(self: std.RefMut<MuxContainerTsMpegts>, value: MuxContainerTsPassthroughTrack | undefined): void;
export declare function deserialize(deserializer: Json): std.Result<MuxContainerTsMpegts, std.Str>;
export declare function isEmpty(self: std.Ref<MuxContainerTsMpegts>): boolean;
export { default$ as default };

// MuxContainerTsPassthrough.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerTsPassthroughFinished } from "./MuxContainerTsPassthroughFinished.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthrough = rt.Handle<"MuxContainerTsPassthrough">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): std.Result<MuxContainerTsPassthrough, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthrough, timebase: MuxCatalogTimebaseExt): MuxContainerTsPassthrough;
export declare function withPcrPid(self: MuxContainerTsPassthrough, pid: number): MuxContainerTsPassthrough;
export declare function track(self: std.Ref<MuxContainerTsPassthrough>): std.StrRef;
export declare function decode(self: std.RefMut<MuxContainerTsPassthrough>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthrough): std.Result<MuxContainerTsPassthroughFinished, MuxError>;
export declare function abort(self: MuxContainerTsPassthrough, err: Error_): void;
export { new$ as new };

// MuxContainerTsPassthroughExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerTsPassthroughFinishedExtra } from "./MuxContainerTsPassthroughFinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthroughExtra = rt.Handle<"MuxContainerTsPassthroughExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): std.Result<MuxContainerTsPassthroughExtra, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthroughExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerTsPassthroughExtra;
export declare function withPcrPid(self: MuxContainerTsPassthroughExtra, pid: number): MuxContainerTsPassthroughExtra;
export declare function track(self: std.Ref<MuxContainerTsPassthroughExtra>): std.StrRef;
export declare function decode(self: std.RefMut<MuxContainerTsPassthroughExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthroughExtra): std.Result<MuxContainerTsPassthroughFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerTsPassthroughExtra, err: Error_): void;
export { new$ as new };

// MuxContainerTsPassthroughFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinished = rt.Handle<"MuxContainerTsPassthroughFinished">;
export declare function track(self: std.Ref<MuxContainerTsPassthroughFinished>): std.StrRef;
export declare function abort(self: MuxContainerTsPassthroughFinished, err: Error_): void;

// MuxContainerTsPassthroughFinishedExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinishedExtra = rt.Handle<"MuxContainerTsPassthroughFinishedExtra">;
export declare function track(self: std.Ref<MuxContainerTsPassthroughFinishedExtra>): std.StrRef;
export declare function abort(self: MuxContainerTsPassthroughFinishedExtra, err: Error_): void;

// MuxContainerTsPassthroughFinishedUnit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinishedUnit = rt.Handle<"MuxContainerTsPassthroughFinishedUnit">;
export declare function track(self: std.Ref<MuxContainerTsPassthroughFinishedUnit>): std.StrRef;
export declare function abort(self: MuxContainerTsPassthroughFinishedUnit, err: Error_): void;

// MuxContainerTsPassthroughTrack.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsPassthroughTrack = rt.Handle<"MuxContainerTsPassthroughTrack">;
export declare function debug(self: std.Ref<MuxContainerTsPassthroughTrack>): string;
export declare function clone(self: std.Ref<MuxContainerTsPassthroughTrack>): MuxContainerTsPassthroughTrack;
export declare function eq(a: std.Ref<MuxContainerTsPassthroughTrack>, b: std.Ref<MuxContainerTsPassthroughTrack>): boolean;
export declare function trackGet(self: std.Ref<MuxContainerTsPassthroughTrack>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function trackSet(self: std.RefMut<MuxContainerTsPassthroughTrack>, value: std.Str): void;
export declare function pcrPidGet(self: std.Ref<MuxContainerTsPassthroughTrack>): number | undefined;
export declare function pcrPidSet(self: std.RefMut<MuxContainerTsPassthroughTrack>, value: number | undefined): void;
export declare function randomAccessGet(self: std.Ref<MuxContainerTsPassthroughTrack>): boolean;
export declare function randomAccessSet(self: std.RefMut<MuxContainerTsPassthroughTrack>, value: boolean): void;
export declare function new$(track: std.Str): MuxContainerTsPassthroughTrack;
export { new$ as new };

// MuxContainerTsPassthroughUnit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerTsPassthroughFinishedUnit } from "./MuxContainerTsPassthroughFinishedUnit.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthroughUnit = rt.Handle<"MuxContainerTsPassthroughUnit">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): std.Result<MuxContainerTsPassthroughUnit, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthroughUnit, timebase: MuxCatalogTimebase): MuxContainerTsPassthroughUnit;
export declare function withPcrPid(self: MuxContainerTsPassthroughUnit, pid: number): MuxContainerTsPassthroughUnit;
export declare function track(self: std.Ref<MuxContainerTsPassthroughUnit>): std.StrRef;
export declare function decode(self: std.RefMut<MuxContainerTsPassthroughUnit>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthroughUnit): std.Result<MuxContainerTsPassthroughFinishedUnit, MuxError>;
export declare function abort(self: MuxContainerTsPassthroughUnit, err: Error_): void;
export { new$ as new };

// MuxContainerTsPesPacket.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsPesPacket = rt.Handle<"MuxContainerTsPesPacket">;
export declare function debug(self: std.Ref<MuxContainerTsPesPacket>): string;
export declare function clone(self: std.Ref<MuxContainerTsPesPacket>): MuxContainerTsPesPacket;
export declare function eq(a: std.Ref<MuxContainerTsPesPacket>, b: std.Ref<MuxContainerTsPesPacket>): boolean;
export declare function default$(): MuxContainerTsPesPacket;
export declare function streamTypeGet(self: std.Ref<MuxContainerTsPesPacket>): number;
export declare function streamTypeSet(self: std.RefMut<MuxContainerTsPesPacket>, value: number): void;
export declare function new$(streamType: number): MuxContainerTsPesPacket;
export { default$ as default, new$ as new };

// MuxContainerTsProgram.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsProgram = rt.Handle<"MuxContainerTsProgram">;
export declare function debug(self: std.Ref<MuxContainerTsProgram>): string;
export declare function clone(self: std.Ref<MuxContainerTsProgram>): MuxContainerTsProgram;
export declare function eq(a: std.Ref<MuxContainerTsProgram>, b: std.Ref<MuxContainerTsProgram>): boolean;
export declare function default$(): MuxContainerTsProgram;
export declare function transportStreamIdGet(self: std.Ref<MuxContainerTsProgram>): number;
export declare function transportStreamIdSet(self: std.RefMut<MuxContainerTsProgram>, value: number): void;
export declare function programNumberGet(self: std.Ref<MuxContainerTsProgram>): number;
export declare function programNumberSet(self: std.RefMut<MuxContainerTsProgram>, value: number): void;
export declare function pmtPidGet(self: std.Ref<MuxContainerTsProgram>): number;
export declare function pmtPidSet(self: std.RefMut<MuxContainerTsProgram>, value: number): void;
export { default$ as default };

// MuxContainerTsPrograms.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsProgramsFinished } from "./MuxContainerTsProgramsFinished.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Path } from "./Path.ts";
export type MuxContainerTsPrograms = rt.Handle<"MuxContainerTsPrograms">;
export declare function new$(origin: OriginProducer, name: Path, config: MuxCatalogConfig): MuxContainerTsPrograms;
export declare function decode(self: std.RefMut<MuxContainerTsPrograms>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxContainerTsError>;
export declare function stats(self: std.Ref<MuxContainerTsPrograms>): MuxContainerTsStatsSnapshot;
export declare function finish(self: MuxContainerTsPrograms): std.Result<MuxContainerTsProgramsFinished, MuxContainerTsError>;
export declare function abort(self: MuxContainerTsPrograms, err: Error_): void;
export { new$ as new };

// MuxContainerTsProgramsFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsProgramsFinished = rt.Handle<"MuxContainerTsProgramsFinished">;
export declare function broadcasts(self: std.Ref<MuxContainerTsProgramsFinished>): BroadcastProducer[];
export declare function stats(self: std.Ref<MuxContainerTsProgramsFinished>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsProgramsFinished, err: Error_): void;

// MuxContainerTsRelease.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSource } from "./MuxSource.ts";
export type MuxContainerTsRelease = rt.Handle<"MuxContainerTsRelease">;
export declare function new$(source: MuxSource, catalogFormat: MuxCatalogCatalogFormat, delay: std.Duration): std.Call<std.Result<MuxContainerTsRelease, MuxError>>;
export declare function dropped(self: std.Ref<MuxContainerTsRelease>): std.u64;
export declare function drift(self: std.Ref<MuxContainerTsRelease>): std.f64 | undefined;
export declare function outOfTolerance(self: std.Ref<MuxContainerTsRelease>): std.u64;
export declare function stats(self: std.Ref<MuxContainerTsRelease>): MuxContainerTsStatsRelease;
export declare function next(self: std.RefMut<MuxContainerTsRelease>): std.Call<std.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxContainerTsRelease>): std.Stream<std.Result<MuxContainerFrame, MuxError>>;
export { new$ as new };

// MuxContainerTsRepublish.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogProducerExt } from "./MuxCatalogProducerExt.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsRepublishFinished } from "./MuxContainerTsRepublishFinished.ts";
import type { MuxContainerTsRepublished } from "./MuxContainerTsRepublished.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Path } from "./Path.ts";
export type MuxContainerTsRepublish = rt.Handle<"MuxContainerTsRepublish">;
export declare function new$(origin: OriginProducer, name: Path, identity: Identity, config: MuxCatalogConfig): std.Result<MuxContainerTsRepublish, MuxContainerTsError>;
export declare function withProgram(self: MuxContainerTsRepublish, program: number): MuxContainerTsRepublish;
export declare function broadcast(self: std.Ref<MuxContainerTsRepublish>): std.Ref<BroadcastProducer>;
export declare function catalog(self: std.Ref<MuxContainerTsRepublish>): std.Ref<MuxCatalogProducerExt>;
export declare function identity(self: std.Ref<MuxContainerTsRepublish>): Identity;
export declare function decode(self: std.RefMut<MuxContainerTsRepublish>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<MuxContainerTsRepublished | undefined, MuxContainerTsError>;
export declare function stats(self: std.Ref<MuxContainerTsRepublish>): MuxContainerTsStatsSnapshot;
export declare function finish(self: MuxContainerTsRepublish): std.Result<MuxContainerTsRepublishFinished, MuxContainerTsError>;
export declare function abort(self: MuxContainerTsRepublish, err: Error_): void;
export { new$ as new };

// MuxContainerTsRepublishFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsRepublishFinished = rt.Handle<"MuxContainerTsRepublishFinished">;
export declare function broadcast(self: std.Ref<MuxContainerTsRepublishFinished>): std.Ref<BroadcastProducer>;
export declare function stats(self: std.Ref<MuxContainerTsRepublishFinished>): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsRepublishFinished, err: Error_): void;

// MuxContainerTsRepublished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { MuxContainerTsStep } from "./MuxContainerTsStep.ts";
export type MuxContainerTsRepublished = rt.Handle<"MuxContainerTsRepublished">;
export declare function debug(self: std.Ref<MuxContainerTsRepublished>): string;
export declare function clone(self: std.Ref<MuxContainerTsRepublished>): MuxContainerTsRepublished;
export declare function stepGet(self: std.Ref<MuxContainerTsRepublished>): MuxContainerTsStep;
export declare function stepSet(self: std.RefMut<MuxContainerTsRepublished>, value: MuxContainerTsStep): void;
export declare function statsGet(self: std.Ref<MuxContainerTsRepublished>): std.Ref<MuxContainerTsStatsSnapshot>;
export declare function statsSet(self: std.RefMut<MuxContainerTsRepublished>, value: MuxContainerTsStatsSnapshot): void;

// MuxContainerTsSiEntry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsSiEntry = rt.Handle<"MuxContainerTsSiEntry">;
export declare function debug(self: std.Ref<MuxContainerTsSiEntry>): string;
export declare function clone(self: std.Ref<MuxContainerTsSiEntry>): MuxContainerTsSiEntry;
export declare function eq(a: std.Ref<MuxContainerTsSiEntry>, b: std.Ref<MuxContainerTsSiEntry>): boolean;
export declare function default$(): MuxContainerTsSiEntry;
export declare function trackGet(self: std.Ref<MuxContainerTsSiEntry>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function trackSet(self: std.RefMut<MuxContainerTsSiEntry>, value: std.Str): void;
export declare function intervalGet(self: std.Ref<MuxContainerTsSiEntry>): std.Duration | undefined;
export declare function intervalSet(self: std.RefMut<MuxContainerTsSiEntry>, value: std.Duration | undefined): void;
export { default$ as default };

// MuxContainerTsStatsClass.ts
export type MuxContainerTsStatsClass = "Audio" | "Video" | "Data";
export declare function debug(self: MuxContainerTsStatsClass): string;
export declare function default$(): MuxContainerTsStatsClass;
export { default$ as default };

// MuxContainerTsStatsExport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
export type MuxContainerTsStatsExport = rt.Handle<"MuxContainerTsStatsExport">;
export declare function debug(self: std.Ref<MuxContainerTsStatsExport>): string;
export declare function clone(self: std.Ref<MuxContainerTsStatsExport>): MuxContainerTsStatsExport;
export declare function eq(a: std.Ref<MuxContainerTsStatsExport>, b: std.Ref<MuxContainerTsStatsExport>): boolean;
export declare function default$(): MuxContainerTsStatsExport;
export declare function streamsGet(self: std.Ref<MuxContainerTsStatsExport>): std.Ref<std.Tagged<([number, MuxContainerTsStatsStream])[], "moq_map_tuple_u16_mux_container_ts_stats_Stream">>;
export declare function streamsSet(self: std.RefMut<MuxContainerTsStatsExport>, value: ([number, MuxContainerTsStatsStream])[]): void;
export declare function releaseGet(self: std.Ref<MuxContainerTsStatsExport>): std.Ref<MuxContainerTsStatsRelease>;
export declare function releaseSet(self: std.RefMut<MuxContainerTsStatsExport>, value: MuxContainerTsStatsRelease): void;
export { default$ as default };

// MuxContainerTsStatsLog.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsStatsLog = rt.Handle<"MuxContainerTsStatsLog">;
export declare function default$(): MuxContainerTsStatsLog;
export declare function INTERVAL(): std.Duration;
export declare function sample(self: std.RefMut<MuxContainerTsStatsLog>, latest: MuxContainerTsStatsSnapshot): void;
export declare function finish(self: std.Ref<MuxContainerTsStatsLog>, latest: std.Ref<MuxContainerTsStatsSnapshot>): void;
export { default$ as default };

// MuxContainerTsStatsRelease.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxContainerTsStatsRelease = rt.Handle<"MuxContainerTsStatsRelease">;
export declare function debug(self: std.Ref<MuxContainerTsStatsRelease>): string;
export declare function clone(self: std.Ref<MuxContainerTsStatsRelease>): MuxContainerTsStatsRelease;
export declare function eq(a: std.Ref<MuxContainerTsStatsRelease>, b: std.Ref<MuxContainerTsStatsRelease>): boolean;
export declare function default$(): MuxContainerTsStatsRelease;
export declare function droppedGet(self: std.Ref<MuxContainerTsStatsRelease>): std.u64;
export declare function droppedSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.u64): void;
export declare function trimmedGet(self: std.Ref<MuxContainerTsStatsRelease>): std.u64;
export declare function trimmedSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.u64): void;
export declare function gapsGet(self: std.Ref<MuxContainerTsStatsRelease>): std.u64;
export declare function gapsSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.u64): void;
export declare function marginGet(self: std.Ref<MuxContainerTsStatsRelease>): std.i64 | undefined;
export declare function marginSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.i64 | undefined): void;
export declare function offsetGet(self: std.Ref<MuxContainerTsStatsRelease>): std.i64 | undefined;
export declare function offsetSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.i64 | undefined): void;
export declare function driftGet(self: std.Ref<MuxContainerTsStatsRelease>): std.f64 | undefined;
export declare function driftSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.f64 | undefined): void;
export declare function outOfToleranceGet(self: std.Ref<MuxContainerTsStatsRelease>): std.u64;
export declare function outOfToleranceSet(self: std.RefMut<MuxContainerTsStatsRelease>, value: std.u64): void;
export { default$ as default };

// MuxContainerTsStatsReport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsStatsReport = rt.Handle<"MuxContainerTsStatsReport">;
export declare function debug(self: std.Ref<MuxContainerTsStatsReport>): string;
export declare function clone(self: std.Ref<MuxContainerTsStatsReport>): MuxContainerTsStatsReport;
export declare function eq(a: std.Ref<MuxContainerTsStatsReport>, b: std.Ref<MuxContainerTsStatsReport>): boolean;
export declare function default$(): MuxContainerTsStatsReport;
export declare function mpegtsGet(self: std.Ref<MuxContainerTsStatsReport>): std.Ref<std.Tagged<MuxContainerTsStatsSnapshot | undefined, "moq_option_mux_container_ts_stats_Snapshot">>;
export declare function mpegtsSet(self: std.RefMut<MuxContainerTsStatsReport>, value: MuxContainerTsStatsSnapshot | undefined): void;
export declare function releaseGet(self: std.Ref<MuxContainerTsStatsReport>): std.Ref<std.Tagged<MuxContainerTsStatsRelease | undefined, "moq_option_mux_container_ts_stats_Release">>;
export declare function releaseSet(self: std.RefMut<MuxContainerTsStatsReport>, value: MuxContainerTsStatsRelease | undefined): void;
export { default$ as default };

// MuxContainerTsStatsSnapshot.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
export type MuxContainerTsStatsSnapshot = rt.Handle<"MuxContainerTsStatsSnapshot">;
export declare function debug(self: std.Ref<MuxContainerTsStatsSnapshot>): string;
export declare function clone(self: std.Ref<MuxContainerTsStatsSnapshot>): MuxContainerTsStatsSnapshot;
export declare function eq(a: std.Ref<MuxContainerTsStatsSnapshot>, b: std.Ref<MuxContainerTsStatsSnapshot>): boolean;
export declare function default$(): MuxContainerTsStatsSnapshot;
export declare function streamsGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.Ref<std.Tagged<([number, MuxContainerTsStatsStream])[], "moq_map_tuple_u16_mux_container_ts_stats_Stream">>;
export declare function streamsSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: ([number, MuxContainerTsStatsStream])[]): void;
export declare function crcErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function crcErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function tsSyncLossGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function tsSyncLossSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function syncByteErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function syncByteErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function patErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function patErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function continuityCountErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function continuityCountErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function pmtErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function pmtErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function transportErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function transportErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function pcrRepetitionErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function pcrRepetitionErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function pcrDiscontinuityIndicatorErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function pcrDiscontinuityIndicatorErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function ptsErrorGet(self: std.Ref<MuxContainerTsStatsSnapshot>): std.u64;
export declare function ptsErrorSet(self: std.RefMut<MuxContainerTsStatsSnapshot>, value: std.u64): void;
export declare function isEmpty(self: std.Ref<MuxContainerTsStatsSnapshot>): boolean;
export { default$ as default };

// MuxContainerTsStatsStream.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsStatsClass } from "./MuxContainerTsStatsClass.ts";
export type MuxContainerTsStatsStream = rt.Handle<"MuxContainerTsStatsStream">;
export declare function debug(self: std.Ref<MuxContainerTsStatsStream>): string;
export declare function clone(self: std.Ref<MuxContainerTsStatsStream>): MuxContainerTsStatsStream;
export declare function eq(a: std.Ref<MuxContainerTsStatsStream>, b: std.Ref<MuxContainerTsStatsStream>): boolean;
export declare function default$(): MuxContainerTsStatsStream;
export declare function trackGet(self: std.Ref<MuxContainerTsStatsStream>): std.Ref<std.Tagged<std.Str, "String">>;
export declare function trackSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.Str): void;
export declare function classGet(self: std.Ref<MuxContainerTsStatsStream>): MuxContainerTsStatsClass;
export declare function classSet(self: std.RefMut<MuxContainerTsStatsStream>, value: MuxContainerTsStatsClass): void;
export declare function unitsGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function unitsSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function quietGet(self: std.Ref<MuxContainerTsStatsStream>): std.Duration | undefined;
export declare function quietSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.Duration | undefined): void;
export declare function resyncsGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function resyncsSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function discardedGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function discardedSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function unconfirmedGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function unconfirmedSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function damagedGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function damagedSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function unplacedGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function unplacedSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function refusedGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function refusedSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function continuityCountErrorGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function continuityCountErrorSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function transportErrorGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function transportErrorSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export declare function ptsErrorGet(self: std.Ref<MuxContainerTsStatsStream>): std.u64;
export declare function ptsErrorSet(self: std.RefMut<MuxContainerTsStatsStream>, value: std.u64): void;
export { default$ as default };

// MuxContainerTsStep.ts
import * as std from "@rust2/std";
export type MuxContainerTsStep = {
    tag: "Rewind";
    by: std.Duration;
    flagged: boolean;
} | {
    tag: "Leap";
    by: std.Duration;
} | {
    tag: "Identity";
    transportStreamId: number;
    programNumber: number;
};
export declare function toString(self: MuxContainerTsStep): string;
export declare function debug(self: MuxContainerTsStep): string;
export declare function eq(a: MuxContainerTsStep, b: MuxContainerTsStep): boolean;

// MuxContainerTsTrack.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsPesPacket } from "./MuxContainerTsPesPacket.ts";
import type { MuxContainerTsVerbatim } from "./MuxContainerTsVerbatim.ts";
export type MuxContainerTsTrack = rt.Handle<"MuxContainerTsTrack">;
export declare function debug(self: std.Ref<MuxContainerTsTrack>): string;
export declare function clone(self: std.Ref<MuxContainerTsTrack>): MuxContainerTsTrack;
export declare function eq(a: std.Ref<MuxContainerTsTrack>, b: std.Ref<MuxContainerTsTrack>): boolean;
export declare function default$(): MuxContainerTsTrack;
export declare function pidGet(self: std.Ref<MuxContainerTsTrack>): number;
export declare function pidSet(self: std.RefMut<MuxContainerTsTrack>, value: number): void;
export declare function descriptorsGet(self: std.Ref<MuxContainerTsTrack>): std.Ref<std.Tagged<MuxContainerTsDescriptor[], "moq_vec_mux_container_ts_Descriptor">>;
export declare function descriptorsSet(self: std.RefMut<MuxContainerTsTrack>, value: MuxContainerTsDescriptor[]): void;
export declare function verbatimGet(self: std.Ref<MuxContainerTsTrack>): std.Ref<std.Tagged<MuxContainerTsVerbatim | undefined, "moq_option_mux_container_ts_Verbatim">>;
export declare function verbatimSet(self: std.RefMut<MuxContainerTsTrack>, value: MuxContainerTsVerbatim | undefined): void;
export declare function pesPacketGet(self: std.Ref<MuxContainerTsTrack>): std.Ref<std.Tagged<MuxContainerTsPesPacket | undefined, "moq_option_mux_container_ts_PesPacket">>;
export declare function pesPacketSet(self: std.RefMut<MuxContainerTsTrack>, value: MuxContainerTsPesPacket | undefined): void;
export declare function new$(pid: number): MuxContainerTsTrack;
export { default$ as default, new$ as new };

// MuxContainerTsVerbatim.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxContainerTsFraming } from "./MuxContainerTsFraming.ts";
export type MuxContainerTsVerbatim = rt.Handle<"MuxContainerTsVerbatim">;
export declare function debug(self: std.Ref<MuxContainerTsVerbatim>): string;
export declare function clone(self: std.Ref<MuxContainerTsVerbatim>): MuxContainerTsVerbatim;
export declare function eq(a: std.Ref<MuxContainerTsVerbatim>, b: std.Ref<MuxContainerTsVerbatim>): boolean;
export declare function default$(): MuxContainerTsVerbatim;
export declare function streamTypeGet(self: std.Ref<MuxContainerTsVerbatim>): number;
export declare function streamTypeSet(self: std.RefMut<MuxContainerTsVerbatim>, value: number): void;
export declare function framingGet(self: std.Ref<MuxContainerTsVerbatim>): MuxContainerTsFraming;
export declare function framingSet(self: std.RefMut<MuxContainerTsVerbatim>, value: MuxContainerTsFraming): void;
export declare function new$(streamType: number, framing: MuxContainerTsFraming): MuxContainerTsVerbatim;
export { default$ as default, new$ as new };

// MuxError.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxError = rt.Handle<"MuxError">;
export declare function toString(self: std.Ref<MuxError>): string;
export declare function debug(self: std.Ref<MuxError>): string;
export declare function clone(self: std.Ref<MuxError>): MuxError;

// MuxFollowIdentities.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxFollowIdentities = rt.Handle<"MuxFollowIdentities">;
export declare function next(self: std.RefMut<MuxFollowIdentities>): std.Call<std.Result<BroadcastConsumer | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxFollowIdentities>): std.Stream<std.Result<BroadcastConsumer, MuxError>>;

// MuxImportAudioFormat.ts
import * as std from "@rust2/std";
export type MuxImportAudioFormat = "Aac" | "Opus" | "Flac" | "Mp3";
export declare function toString(self: MuxImportAudioFormat): string;
export declare function debug(self: MuxImportAudioFormat): string;
export declare function trackSuffix(self: MuxImportAudioFormat): std.StrRef;

// MuxImportAudioInit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxImportAudioFormat } from "./MuxImportAudioFormat.ts";
export type MuxImportAudioInit = rt.Handle<"MuxImportAudioInit">;
export declare function debug(self: std.Ref<MuxImportAudioInit>): string;
export declare function clone(self: std.Ref<MuxImportAudioInit>): MuxImportAudioInit;
export declare function eq(a: std.Ref<MuxImportAudioInit>, b: std.Ref<MuxImportAudioInit>): boolean;
export declare function formatGet(self: std.Ref<MuxImportAudioInit>): MuxImportAudioFormat;
export declare function formatSet(self: std.RefMut<MuxImportAudioInit>, value: MuxImportAudioFormat): void;
export declare function dataGet(self: std.Ref<MuxImportAudioInit>): std.ReadonlyBytes;
export declare function dataSet(self: std.RefMut<MuxImportAudioInit>, value: Uint8Array | std.Bytes): void;
export declare function labelGet(self: std.Ref<MuxImportAudioInit>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function labelSet(self: std.RefMut<MuxImportAudioInit>, value: std.Str | undefined): void;
export declare function containerGet(self: std.Ref<MuxImportAudioInit>): std.Ref<HangCatalogContainer>;
export declare function containerSet(self: std.RefMut<MuxImportAudioInit>, value: HangCatalogContainer): void;
export declare function bitrateGet(self: std.Ref<MuxImportAudioInit>): std.u64 | undefined;
export declare function bitrateSet(self: std.RefMut<MuxImportAudioInit>, value: std.u64 | undefined): void;
export declare function new$(format: MuxImportAudioFormat, data: Uint8Array | std.Bytes): MuxImportAudioInit;
export { new$ as new };

// MuxImportContainerFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxImportContainerFinished = rt.Handle<"MuxImportContainerFinished">;
export declare function abort(self: MuxImportContainerFinished, err: Error_): void;

// MuxImportContainerFinishedExt.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxImportContainerFinishedExt = rt.Handle<"MuxImportContainerFinishedExt">;
export declare function abort(self: MuxImportContainerFinishedExt, err: Error_): void;

// MuxImportContainerFinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxImportContainerFinishedExtra = rt.Handle<"MuxImportContainerFinishedExtra">;
export declare function abort(self: MuxImportContainerFinishedExtra, err: Error_): void;

// MuxImportContainerFormat.ts
export type MuxImportContainerFormat = "Fmp4" | "Mkv" | "Ts" | "Flv";
export declare function toString(self: MuxImportContainerFormat): string;
export declare function debug(self: MuxImportContainerFormat): string;

// MuxImportContainerInit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInit = rt.Handle<"MuxImportContainerInit">;
export declare function debug(self: std.Ref<MuxImportContainerInit>): string;
export declare function clone(self: std.Ref<MuxImportContainerInit>): MuxImportContainerInit;
export declare function formatGet(self: std.Ref<MuxImportContainerInit>): MuxImportContainerFormat;
export declare function formatSet(self: std.RefMut<MuxImportContainerInit>, value: MuxImportContainerFormat): void;
export declare function dataGet(self: std.Ref<MuxImportContainerInit>): std.ReadonlyBytes;
export declare function dataSet(self: std.RefMut<MuxImportContainerInit>, value: Uint8Array | std.Bytes): void;
export declare function timebaseGet(self: std.Ref<MuxImportContainerInit>): std.Ref<std.Tagged<MuxCatalogTimebase | undefined, "moq_option_mux_catalog_Timebase">>;
export declare function timebaseSet(self: std.RefMut<MuxImportContainerInit>, value: MuxCatalogTimebase | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | std.Bytes): MuxImportContainerInit;
export declare function withTimebase(self: MuxImportContainerInit, timebase: MuxCatalogTimebase | undefined): MuxImportContainerInit;
export { new$ as new };

// MuxImportContainerInitExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInitExt = rt.Handle<"MuxImportContainerInitExt">;
export declare function debug(self: std.Ref<MuxImportContainerInitExt>): string;
export declare function clone(self: std.Ref<MuxImportContainerInitExt>): MuxImportContainerInitExt;
export declare function formatGet(self: std.Ref<MuxImportContainerInitExt>): MuxImportContainerFormat;
export declare function formatSet(self: std.RefMut<MuxImportContainerInitExt>, value: MuxImportContainerFormat): void;
export declare function dataGet(self: std.Ref<MuxImportContainerInitExt>): std.ReadonlyBytes;
export declare function dataSet(self: std.RefMut<MuxImportContainerInitExt>, value: Uint8Array | std.Bytes): void;
export declare function timebaseGet(self: std.Ref<MuxImportContainerInitExt>): std.Ref<std.Tagged<MuxCatalogTimebaseExt | undefined, "moq_option_mux_catalog_Timebase_Ext">>;
export declare function timebaseSet(self: std.RefMut<MuxImportContainerInitExt>, value: MuxCatalogTimebaseExt | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | std.Bytes): MuxImportContainerInitExt;
export declare function withTimebase(self: MuxImportContainerInitExt, timebase: MuxCatalogTimebaseExt | undefined): MuxImportContainerInitExt;
export { new$ as new };

// MuxImportContainerInitExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInitExtra = rt.Handle<"MuxImportContainerInitExtra">;
export declare function debug(self: std.Ref<MuxImportContainerInitExtra>): string;
export declare function clone(self: std.Ref<MuxImportContainerInitExtra>): MuxImportContainerInitExtra;
export declare function formatGet(self: std.Ref<MuxImportContainerInitExtra>): MuxImportContainerFormat;
export declare function formatSet(self: std.RefMut<MuxImportContainerInitExtra>, value: MuxImportContainerFormat): void;
export declare function dataGet(self: std.Ref<MuxImportContainerInitExtra>): std.ReadonlyBytes;
export declare function dataSet(self: std.RefMut<MuxImportContainerInitExtra>, value: Uint8Array | std.Bytes): void;
export declare function timebaseGet(self: std.Ref<MuxImportContainerInitExtra>): std.Ref<std.Tagged<MuxCatalogTimebaseExtra | undefined, "moq_option_mux_catalog_Timebase_Extra">>;
export declare function timebaseSet(self: std.RefMut<MuxImportContainerInitExtra>, value: MuxCatalogTimebaseExtra | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | std.Bytes): MuxImportContainerInitExtra;
export declare function withTimebase(self: MuxImportContainerInitExtra, timebase: MuxCatalogTimebaseExtra | undefined): MuxImportContainerInitExtra;
export { new$ as new };

// MuxImportDemuxer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinished } from "./MuxImportContainerFinished.ts";
import type { MuxImportContainerInit } from "./MuxImportContainerInit.ts";
export type MuxImportDemuxer = rt.Handle<"MuxImportDemuxer">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved, init: std.Ref<MuxImportContainerInit>): std.Result<MuxImportDemuxer, MuxError>;
export declare function decode(self: std.RefMut<MuxImportDemuxer>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxer): std.Result<MuxImportContainerFinished, MuxError>;
export declare function abort(self: MuxImportDemuxer, err: Error_): void;
export declare function cut(self: std.RefMut<MuxImportDemuxer>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportDemuxerExt.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinishedExt } from "./MuxImportContainerFinishedExt.ts";
import type { MuxImportContainerInitExt } from "./MuxImportContainerInitExt.ts";
export type MuxImportDemuxerExt = rt.Handle<"MuxImportDemuxerExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt, init: std.Ref<MuxImportContainerInitExt>): std.Result<MuxImportDemuxerExt, MuxError>;
export declare function decode(self: std.RefMut<MuxImportDemuxerExt>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxerExt): std.Result<MuxImportContainerFinishedExt, MuxError>;
export declare function abort(self: MuxImportDemuxerExt, err: Error_): void;
export declare function cut(self: std.RefMut<MuxImportDemuxerExt>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportDemuxerExtra.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinishedExtra } from "./MuxImportContainerFinishedExtra.ts";
import type { MuxImportContainerInitExtra } from "./MuxImportContainerInitExtra.ts";
export type MuxImportDemuxerExtra = rt.Handle<"MuxImportDemuxerExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra, init: std.Ref<MuxImportContainerInitExtra>): std.Result<MuxImportDemuxerExtra, MuxError>;
export declare function decode(self: std.RefMut<MuxImportDemuxerExtra>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxerExtra): std.Result<MuxImportContainerFinishedExtra, MuxError>;
export declare function abort(self: MuxImportDemuxerExtra, err: Error_): void;
export declare function cut(self: std.RefMut<MuxImportDemuxerExtra>): std.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportFormat.ts
import * as std from "@rust2/std";
import type { MuxImportAudioFormat } from "./MuxImportAudioFormat.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
import type { MuxImportKind } from "./MuxImportKind.ts";
import type { MuxImportVideoFormat } from "./MuxImportVideoFormat.ts";
export type MuxImportFormat = {
    tag: "Audio";
    _0: MuxImportAudioFormat;
} | {
    tag: "Video";
    _0: MuxImportVideoFormat;
} | {
    tag: "Container";
    _0: MuxImportContainerFormat;
};
export declare function toString(self: MuxImportFormat): string;
export declare function debug(self: MuxImportFormat): string;
export declare function eq(a: MuxImportFormat, b: MuxImportFormat): boolean;
export declare function hash(self: MuxImportFormat): std.u64;
export declare function kind(self: MuxImportFormat): MuxImportKind;

// MuxImportKind.ts
import * as std from "@rust2/std";
export type MuxImportKind = "Audio" | "Video" | "Container";
export declare function debug(self: MuxImportKind): string;
export declare function name(self: MuxImportKind): std.StrRef;

// MuxImportTrack.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportAudioInit } from "./MuxImportAudioInit.ts";
import type { MuxImportTrackFinished } from "./MuxImportTrackFinished.ts";
import type { MuxImportVideoInit } from "./MuxImportVideoInit.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackRequest } from "./TrackRequest.ts";
export type MuxImportTrack = rt.Handle<"MuxImportTrack">;
export declare function audioExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportAudioInit): std.Result<MuxImportTrack, MuxError>;
export declare function audioExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportAudioInit): std.Result<MuxImportTrack, MuxError>;
export declare function audioUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportAudioInit): std.Result<MuxImportTrack, MuxError>;
export declare function videoExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportVideoInit): std.Result<MuxImportTrack, MuxError>;
export declare function videoExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportVideoInit): std.Result<MuxImportTrack, MuxError>;
export declare function videoUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportVideoInit): std.Result<MuxImportTrack, MuxError>;
export declare function decode(self: std.RefMut<MuxImportTrack>, frame: Uint8Array | std.Bytes | std.ReadonlyBytes, pts: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function finish(self: MuxImportTrack): std.Result<MuxImportTrackFinished, MuxError>;
export declare function abort(self: MuxImportTrack, err: Error_): void;
export declare function cut(self: std.RefMut<MuxImportTrack>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function discontinuity(self: std.RefMut<MuxImportTrack>): std.Result<undefined, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxImportTrack>, enabled: boolean): std.Result<undefined, MuxError>;
export declare function demand(self: std.Ref<MuxImportTrack>): TrackDemand;
export declare function name(self: std.Ref<MuxImportTrack>): std.Str;

// MuxImportTrackFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type MuxImportTrackFinished = rt.Handle<"MuxImportTrackFinished">;
export declare function name(self: std.Ref<MuxImportTrackFinished>): std.StrRef;
export declare function abort(self: MuxImportTrackFinished, err: Error_): void;

// MuxImportTrackStream.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportTrackFinished } from "./MuxImportTrackFinished.ts";
import type { MuxImportVideoInit } from "./MuxImportVideoInit.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackRequest } from "./TrackRequest.ts";
export type MuxImportTrackStream = rt.Handle<"MuxImportTrackStream">;
export declare function videoExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportVideoInit): std.Result<MuxImportTrackStream, MuxError>;
export declare function videoExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportVideoInit): std.Result<MuxImportTrackStream, MuxError>;
export declare function videoUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportVideoInit): std.Result<MuxImportTrackStream, MuxError>;
export declare function initialize(self: std.RefMut<MuxImportTrackStream>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function decode(self: std.RefMut<MuxImportTrackStream>, data: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<undefined, MuxError>;
export declare function finish(self: MuxImportTrackStream): std.Result<MuxImportTrackFinished, MuxError>;
export declare function setEnabled(self: std.RefMut<MuxImportTrackStream>, enabled: boolean): std.Result<undefined, MuxError>;
export declare function abort(self: MuxImportTrackStream, err: Error_): void;
export declare function cut(self: std.RefMut<MuxImportTrackStream>, end: Timestamp | undefined): std.Result<undefined, MuxError>;
export declare function demand(self: std.Ref<MuxImportTrackStream>): TrackDemand;
export declare function name(self: std.Ref<MuxImportTrackStream>): std.Str;

// MuxImportVideoFormat.ts
import * as std from "@rust2/std";
export type MuxImportVideoFormat = "Avc1" | "H264" | "Hvc1" | "H265" | "Av01" | "Vp8" | "Vp9";
export declare function toString(self: MuxImportVideoFormat): string;
export declare function debug(self: MuxImportVideoFormat): string;
export declare function trackSuffix(self: MuxImportVideoFormat): std.StrRef;

// MuxImportVideoInit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxImportVideoFormat } from "./MuxImportVideoFormat.ts";
export type MuxImportVideoInit = rt.Handle<"MuxImportVideoInit">;
export declare function debug(self: std.Ref<MuxImportVideoInit>): string;
export declare function clone(self: std.Ref<MuxImportVideoInit>): MuxImportVideoInit;
export declare function eq(a: std.Ref<MuxImportVideoInit>, b: std.Ref<MuxImportVideoInit>): boolean;
export declare function formatGet(self: std.Ref<MuxImportVideoInit>): MuxImportVideoFormat;
export declare function formatSet(self: std.RefMut<MuxImportVideoInit>, value: MuxImportVideoFormat): void;
export declare function dataGet(self: std.Ref<MuxImportVideoInit>): std.ReadonlyBytes;
export declare function dataSet(self: std.RefMut<MuxImportVideoInit>, value: Uint8Array | std.Bytes): void;
export declare function labelGet(self: std.Ref<MuxImportVideoInit>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function labelSet(self: std.RefMut<MuxImportVideoInit>, value: std.Str | undefined): void;
export declare function hintGet(self: std.Ref<MuxImportVideoInit>): std.Ref<MuxCatalogVideoHint>;
export declare function hintSet(self: std.RefMut<MuxImportVideoInit>, value: MuxCatalogVideoHint): void;
export declare function priorityGet(self: std.Ref<MuxImportVideoInit>): number;
export declare function prioritySet(self: std.RefMut<MuxImportVideoInit>, value: number): void;
export declare function new$(format: MuxImportVideoFormat, data: Uint8Array | std.Bytes): MuxImportVideoInit;
export { new$ as new };

// MuxIngest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthLimit } from "./BandwidthLimit.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
export type MuxIngest = rt.Handle<"MuxIngest">;
export declare function debug(self: std.Ref<MuxIngest>): string;
export declare function clone(self: std.Ref<MuxIngest>): MuxIngest;
export declare function default$(): MuxIngest;
export declare function maxAgeGet(self: std.Ref<MuxIngest>): std.Duration | undefined;
export declare function maxAgeSet(self: std.RefMut<MuxIngest>, value: std.Duration | undefined): void;
export declare function bandwidthGet(self: std.Ref<MuxIngest>): std.Ref<BandwidthAllocator>;
export declare function bandwidthSet(self: std.RefMut<MuxIngest>, value: BandwidthAllocator): void;
export declare function lingerGet(self: std.Ref<MuxIngest>): std.Duration;
export declare function lingerSet(self: std.RefMut<MuxIngest>, value: std.Duration): void;
export declare function rateGet(self: std.Ref<MuxIngest>): std.Ref<std.Tagged<BandwidthLimit | undefined, "moq_option_bandwidth_Limit">>;
export declare function rateSet(self: std.RefMut<MuxIngest>, value: BandwidthLimit | undefined): void;
export declare function catalog(self: std.Ref<MuxIngest>): MuxCatalogConfig;
export { default$ as default };

// MuxJsonConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxJsonConfig = rt.Handle<"MuxJsonConfig">;
export declare function debug(self: std.Ref<MuxJsonConfig>): string;
export declare function clone(self: std.Ref<MuxJsonConfig>): MuxJsonConfig;
export declare function default$(): MuxJsonConfig;
export declare function schemaGet(self: std.Ref<MuxJsonConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function schemaSet(self: std.RefMut<MuxJsonConfig>, value: std.Str | undefined): void;
export declare function withSchema(self: MuxJsonConfig, schema: std.Str): MuxJsonConfig;
export { default$ as default };

// MuxJsonConsumerJson.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { MoqJsonTimedJson } from "./MoqJsonTimedJson.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
export type MuxJsonConsumerJson = rt.Handle<"MuxJsonConsumerJson">;
export declare function fromTrack(track: TrackConsumer, config: std.Ref<HangCatalogJsonConfig>): std.Call<std.Result<MuxJsonConsumerJson, MuxError>>;
export declare function mode(self: std.Ref<MuxJsonConsumerJson>): std.Ref<std.Tagged<std.DeepReadonly<HangCatalogMode>, "moq_hang_catalog_Mode">>;
export declare function next(self: std.RefMut<MuxJsonConsumerJson>): std.Call<std.Result<MoqJsonTimedJson | undefined, MuxError>>;
export declare function latest(self: std.RefMut<MuxJsonConsumerJson>): std.Call<std.Result<MoqJsonTimedJson | undefined, MuxError>>;
export declare function values(self: std.RefMut<MuxJsonConsumerJson>): std.Stream<std.Result<MoqJsonTimedJson, MuxError>>;

// MuxJsonOptions.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type MuxJsonOptions = rt.Handle<"MuxJsonOptions">;
export declare function debug(self: std.Ref<MuxJsonOptions>): string;
export declare function clone(self: std.Ref<MuxJsonOptions>): MuxJsonOptions;
export declare function default$(): MuxJsonOptions;
export declare function deltasGet(self: std.Ref<MuxJsonOptions>): boolean;
export declare function deltasSet(self: std.RefMut<MuxJsonOptions>, value: boolean): void;
export declare function withDeltas(self: MuxJsonOptions, deltas: boolean): MuxJsonOptions;
export { default$ as default };

// MuxJsonSnapshotJson.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxJsonSnapshotJson = rt.Handle<"MuxJsonSnapshotJson">;
export declare function name(self: std.Ref<MuxJsonSnapshotJson>): std.StrRef;
export declare function consume(self: std.Ref<MuxJsonSnapshotJson>): TrackSubscriber;
export declare function demand(self: std.Ref<MuxJsonSnapshotJson>): TrackDemand;
export declare function refresh(self: std.Ref<MuxJsonSnapshotJson>): std.Call<std.Result<undefined, MuxError>>;
export declare function update(self: std.RefMut<MuxJsonSnapshotJson>, value: std.Ref<Json>, timestamp: Timestamp): std.Result<undefined, MuxError>;
export declare function finish(self: MuxJsonSnapshotJson): std.Result<undefined, MuxError>;
export declare function abort(self: MuxJsonSnapshotJson, err: Error_): std.Result<undefined, MuxError>;

// MuxJsonStreamJson.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxJsonStreamJson = rt.Handle<"MuxJsonStreamJson">;
export declare function name(self: std.Ref<MuxJsonStreamJson>): std.StrRef;
export declare function consume(self: std.Ref<MuxJsonStreamJson>): TrackSubscriber;
export declare function demand(self: std.Ref<MuxJsonStreamJson>): TrackDemand;
export declare function append(self: std.RefMut<MuxJsonStreamJson>, value: std.Ref<Json>, timestamp: Timestamp): std.Result<undefined, MuxError>;
export declare function finish(self: MuxJsonStreamJson): std.Result<undefined, MuxError>;
export declare function abort(self: MuxJsonStreamJson, err: Error_): std.Result<undefined, MuxError>;

// MuxLingerUnit.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
export type MuxLingerUnit = rt.Handle<"MuxLingerUnit">;
export declare function DEFAULT(): std.Duration;
export declare function new$(broadcasts: BroadcastProducer[], duration: std.Duration): MuxLingerUnit;
export declare function wait(self: MuxLingerUnit): std.Call<void>;
export { new$ as new };

// MuxPacer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxPacer = rt.Handle<"MuxPacer">;
export declare function default$(): MuxPacer;
export declare function withLead(self: MuxPacer, lead: std.Duration): MuxPacer;
export declare function withDelay(self: MuxPacer, delay: std.Duration): MuxPacer;
export declare function pace(self: std.RefMut<MuxPacer>, ts: Timestamp, now: ClockInstant): ClockInstant;
export declare function due(self: std.Ref<MuxPacer>, ts: Timestamp): ClockInstant | undefined;
export declare function slack(self: std.Ref<MuxPacer>): std.Duration;
export declare function hurry(self: std.RefMut<MuxPacer>, ts: Timestamp, now: ClockInstant): ClockInstant;
export { default$ as default };

// MuxRateControl.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxRatePolicy } from "./MuxRatePolicy.ts";
import type { MuxRateTarget } from "./MuxRateTarget.ts";
export type MuxRateControl = rt.Handle<"MuxRateControl">;
export declare function debug(self: std.Ref<MuxRateControl>): string;
export declare function clone(self: std.Ref<MuxRateControl>): MuxRateControl;
export declare function new$(policy: MuxRatePolicy): MuxRateControl;
export declare function target(self: std.Ref<MuxRateControl>): MuxRateTarget;
export declare function setProbed(self: std.RefMut<MuxRateControl>, probed: boolean): void;
export declare function update(self: std.RefMut<MuxRateControl>, estimate: BandwidthRate | undefined, now: ClockInstant): MuxRateTarget | undefined;
export { new$ as new };

// MuxRateGrant.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxRatePolicy } from "./MuxRatePolicy.ts";
import type { MuxRateTarget } from "./MuxRateTarget.ts";
export type MuxRateGrant = rt.Handle<"MuxRateGrant">;
export declare function new$(grant: BandwidthConsumer, policy: MuxRatePolicy): MuxRateGrant;
export declare function assume(self: std.RefMut<MuxRateGrant>, target: MuxRateTarget): void;
export declare function policy(self: std.Ref<MuxRateGrant>): std.Ref<MuxRatePolicy>;
export declare function setPolicy(self: std.RefMut<MuxRateGrant>, policy: MuxRatePolicy): void;
export declare function next(self: std.RefMut<MuxRateGrant>): std.Call<std.Result<MuxRateTarget, Error_>>;
export declare function failed(self: std.RefMut<MuxRateGrant>): void;
export { new$ as new };

// MuxRatePolicy.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type MuxRatePolicy = rt.Handle<"MuxRatePolicy">;
export declare function debug(self: std.Ref<MuxRatePolicy>): string;
export declare function clone(self: std.Ref<MuxRatePolicy>): MuxRatePolicy;
export declare function eq(a: std.Ref<MuxRatePolicy>, b: std.Ref<MuxRatePolicy>): boolean;
export declare function maxGet(self: std.Ref<MuxRatePolicy>): BandwidthRate;
export declare function maxSet(self: std.RefMut<MuxRatePolicy>, value: BandwidthRate): void;
export declare function minGet(self: std.Ref<MuxRatePolicy>): BandwidthRate;
export declare function minSet(self: std.RefMut<MuxRatePolicy>, value: BandwidthRate): void;
export declare function lowerGet(self: std.Ref<MuxRatePolicy>): BandwidthRate | undefined;
export declare function lowerSet(self: std.RefMut<MuxRatePolicy>, value: BandwidthRate | undefined): void;
export declare function new$(max: BandwidthRate): MuxRatePolicy;
export { new$ as new };

// MuxRateTarget.ts
import type { BandwidthRate } from "./BandwidthRate.ts";
export type MuxRateTarget = {
    tag: "Enabled";
    _0: BandwidthRate;
} | {
    tag: "Disabled";
};
export declare function debug(self: MuxRateTarget): string;
export declare function eq(a: MuxRateTarget, b: MuxRateTarget): boolean;

// MuxSelectAudio.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogAudioCodecKind } from "./HangCatalogAudioCodecKind.ts";
export type MuxSelectAudio = rt.Handle<"MuxSelectAudio">;
export declare function debug(self: std.Ref<MuxSelectAudio>): string;
export declare function clone(self: std.Ref<MuxSelectAudio>): MuxSelectAudio;
export declare function default$(): MuxSelectAudio;
export declare function name(self: MuxSelectAudio, name: std.Str): MuxSelectAudio;
export declare function codec(self: MuxSelectAudio, codec: HangCatalogAudioCodecKind): MuxSelectAudio;
export { default$ as default };

// MuxSelectBroadcast.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxSelectAudio } from "./MuxSelectAudio.ts";
import type { MuxSelectVideo } from "./MuxSelectVideo.ts";
export type MuxSelectBroadcast = rt.Handle<"MuxSelectBroadcast">;
export declare function debug(self: std.Ref<MuxSelectBroadcast>): string;
export declare function clone(self: std.Ref<MuxSelectBroadcast>): MuxSelectBroadcast;
export declare function default$(): MuxSelectBroadcast;
export declare function video(self: MuxSelectBroadcast, video: MuxSelectVideo): MuxSelectBroadcast;
export declare function audio(self: MuxSelectBroadcast, audio: MuxSelectAudio): MuxSelectBroadcast;
export declare function hasVideo(self: std.Ref<MuxSelectBroadcast>): boolean;
export declare function hasAudio(self: std.Ref<MuxSelectBroadcast>): boolean;
export declare function retainExtra(self: std.Ref<MuxSelectBroadcast>, catalog: std.RefMut<HangCatalog_Extra>): void;
export declare function retainExt(self: std.Ref<MuxSelectBroadcast>, catalog: std.RefMut<HangCatalogExt>): void;
export declare function retainUnit(self: std.Ref<MuxSelectBroadcast>, catalog: std.RefMut<HangCatalog>): void;
export { default$ as default };

// MuxSelectVideo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { HangCatalogVideoCodecKind } from "./HangCatalogVideoCodecKind.ts";
export type MuxSelectVideo = rt.Handle<"MuxSelectVideo">;
export declare function debug(self: std.Ref<MuxSelectVideo>): string;
export declare function clone(self: std.Ref<MuxSelectVideo>): MuxSelectVideo;
export declare function default$(): MuxSelectVideo;
export declare function name(self: MuxSelectVideo, name: std.Str): MuxSelectVideo;
export declare function codec(self: MuxSelectVideo, codec: HangCatalogVideoCodecKind): MuxSelectVideo;
export { default$ as default };

// MuxSource.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { MuxBinding } from "./MuxBinding.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxCatalogConsumer } from "./MuxCatalogConsumer.ts";
import type { MuxCatalogConsumerExt } from "./MuxCatalogConsumerExt.ts";
import type { MuxCatalogConsumerExtra } from "./MuxCatalogConsumerExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxFollowIdentities } from "./MuxFollowIdentities.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { Path } from "./Path.ts";
import type { PathRelative } from "./PathRelative.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxSource = rt.Handle<"MuxSource">;
export declare function clone(self: std.Ref<MuxSource>): MuxSource;
export declare function new$(origin: OriginConsumer, broadcast: BroadcastConsumer): MuxSource;
export declare function stats(self: std.Ref<MuxSource>): ([std.Str, HangEchoRendition])[];
export declare function broadcast(self: std.Ref<MuxSource>): BroadcastConsumer;
export declare function catalogExtra(self: std.Ref<MuxSource>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumerExtra, MuxError>>;
export declare function catalogExt(self: std.Ref<MuxSource>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumerExt, MuxError>>;
export declare function catalogUnit(self: std.Ref<MuxSource>, format: MuxCatalogCatalogFormat): std.Call<std.Result<MuxCatalogConsumer, MuxError>>;
export declare function resolveReference(self: std.Ref<MuxSource>, rel: PathRelative | undefined): Path | undefined;
export declare function resolve(self: std.Ref<MuxSource>, rel: PathRelative | undefined): std.Call<std.Result<BroadcastConsumer, MuxError>>;
export declare function bind(self: std.Ref<MuxSource>, rel: PathRelative | undefined): std.Result<MuxBinding, MuxError>;
export declare function subscribeTrack(self: std.Ref<MuxSource>, rel: PathRelative | undefined, name: std.StrRef): std.Call<std.Result<TrackSubscriber, MuxError>>;
export declare function follow(self: std.Ref<MuxSource>, rel: PathRelative | undefined): std.Result<MuxFollowIdentities, MuxError>;
export { new$ as new };

// MuxSyncConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxSyncSchedule } from "./MuxSyncSchedule.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncConsumer = rt.Handle<"MuxSyncConsumer">;
export declare function clone(self: std.Ref<MuxSyncConsumer>): MuxSyncConsumer;
export declare function delay(self: std.Ref<MuxSyncConsumer>): std.Duration;
export declare function due(self: std.Ref<MuxSyncConsumer>, timestamp: Timestamp): ClockInstant | undefined;
export declare function position(self: std.Ref<MuxSyncConsumer>, at: ClockInstant): std.Duration | undefined;
export declare function schedule(self: std.Ref<MuxSyncConsumer>): MuxSyncSchedule;
export declare function changed(self: std.Ref<MuxSyncConsumer>, seen: MuxSyncSchedule): std.Call<MuxSyncSchedule>;
export declare function present(self: std.Ref<MuxSyncConsumer>, timestamps: Timestamp[], now: ClockInstant): number | undefined;

// MuxSyncProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerKind } from "./MuxContainerKind.ts";
import type { MuxSyncConsumer } from "./MuxSyncConsumer.ts";
import type { MuxSyncTrack } from "./MuxSyncTrack.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncProducer = rt.Handle<"MuxSyncProducer">;
export declare function clone(self: std.Ref<MuxSyncProducer>): MuxSyncProducer;
export declare function new$(delay: std.Duration): MuxSyncProducer;
export declare function reset(self: MuxSyncProducer, delay: std.Duration): MuxSyncProducer;
export declare function consume(self: std.Ref<MuxSyncProducer>): MuxSyncConsumer;
export declare function track(self: std.Ref<MuxSyncProducer>, kind: MuxContainerKind): MuxSyncTrack;
export declare function due(self: std.Ref<MuxSyncProducer>, timestamp: Timestamp): ClockInstant | undefined;
export { new$ as new };

// MuxSyncSchedule.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncSchedule = rt.Handle<"MuxSyncSchedule">;
export declare function debug(self: MuxSyncSchedule): string;
export declare function clone(self: MuxSyncSchedule): MuxSyncSchedule;
export declare function eq(a: MuxSyncSchedule, b: MuxSyncSchedule): boolean;
export declare function delay(self: MuxSyncSchedule): std.Duration;
export declare function due(self: MuxSyncSchedule, timestamp: Timestamp): ClockInstant | undefined;

// MuxSyncTrack.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncTrack = rt.Handle<"MuxSyncTrack">;
export declare function received(self: std.Ref<MuxSyncTrack>, timestamp: Timestamp, now: ClockInstant): boolean;
export declare function reset(self: std.Ref<MuxSyncTrack>): void;
export declare function setTarget(self: std.Ref<MuxSyncTrack>, target: std.Duration): boolean;
export declare function delayChanged(self: std.Ref<MuxSyncTrack>, seen: std.Duration): std.Call<std.Duration>;

// OriginClaim.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthCredential } from "./AuthCredential.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginRequest } from "./OriginRequest.ts";
export type OriginClaim = rt.Handle<"OriginClaim">;
export declare function clone(self: std.Ref<OriginClaim>): OriginClaim;
export declare function identity(self: std.Ref<OriginClaim>): Identity;
export declare function announce(self: std.Ref<OriginClaim>): std.Result<undefined, Error_>;
export declare function withdraw(self: std.Ref<OriginClaim>): void;
export declare function isAnnounced(self: std.Ref<OriginClaim>): boolean;
export declare function setCost(self: std.Ref<OriginClaim>, cost: OriginCost): std.Result<undefined, Error_>;
export declare function setAuth(self: std.Ref<OriginClaim>, auth: AuthCredential | undefined): std.Result<undefined, Error_>;
export declare function requested(self: std.Ref<OriginClaim>): std.Call<OriginRequest | undefined>;

// OriginConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { CachePool } from "./CachePool.ts";
export type OriginConfig = rt.Handle<"OriginConfig">;
export declare function debug(self: std.Ref<OriginConfig>): string;
export declare function clone(self: std.Ref<OriginConfig>): OriginConfig;
export declare function default$(): OriginConfig;
export declare function maxHopsGet(self: std.Ref<OriginConfig>): std.NonZero<number>;
export declare function maxHopsSet(self: std.RefMut<OriginConfig>, value: std.NonZero<number>): void;
export declare function poolGet(self: std.Ref<OriginConfig>): std.Ref<CachePool>;
export declare function poolSet(self: std.RefMut<OriginConfig>, value: CachePool): void;
export declare function cacheDurationGet(self: std.Ref<OriginConfig>): std.Duration | undefined;
export declare function cacheDurationSet(self: std.RefMut<OriginConfig>, value: std.Duration | undefined): void;
export declare function proxyGet(self: std.Ref<OriginConfig>): boolean;
export declare function proxySet(self: std.RefMut<OriginConfig>, value: boolean): void;
export { default$ as default };

// OriginConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AnnounceConsumer } from "./AnnounceConsumer.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { OriginFollowing } from "./OriginFollowing.ts";
import type { OriginRoutes } from "./OriginRoutes.ts";
import type { Path } from "./Path.ts";
import type { Prefixes } from "./Prefixes.ts";
import type { StatsSession } from "./StatsSession.ts";
export type OriginConsumer = rt.Handle<"OriginConsumer">;
export declare function clone(self: std.Ref<OriginConsumer>): OriginConsumer;
export declare function node(self: std.Ref<OriginConsumer>): std.NonZero<std.u64>;
export declare function local(self: OriginConsumer): OriginConsumer;
export declare function withHidden(self: OriginConsumer, hidden: boolean): OriginConsumer;
export declare function covering(self: OriginConsumer): OriginConsumer;
export declare function exclude(self: std.Ref<OriginConsumer>, prefix: std.Str): std.Result<OriginConsumer, Error_>;
export declare function withStats(self: OriginConsumer, session: StatsSession): OriginConsumer;
export declare function announced(self: std.Ref<OriginConsumer>): AnnounceConsumer;
export declare function routes(self: std.Ref<OriginConsumer>): OriginRoutes;
export declare function consume(self: std.Ref<OriginConsumer>): OriginConsumer;
export declare function follow(self: std.Ref<OriginConsumer>, path: std.Str, identity: Identity | undefined): std.Result<OriginFollowing, Error_>;
export declare function scope(self: std.Ref<OriginConsumer>, root: std.Str, prefixes: std.Ref<Prefixes>): std.Result<OriginConsumer, Error_>;
export declare function request(self: std.Ref<OriginConsumer>, path: std.Str, identity: Identity | undefined): std.Call<std.Result<BroadcastConsumer, Error_>>;
export declare function root(self: std.Ref<OriginConsumer>): std.Ref<Path>;
export declare function allowed(self: std.Ref<OriginConsumer>): Prefixes;
export declare function absolute(self: std.Ref<OriginConsumer>, path: std.Str): std.Result<Path, Error_>;

// OriginCost.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type OriginCost = rt.Opaque<"OriginCost">;
export declare function debug(self: OriginCost): string;
export declare function eq(a: OriginCost, b: OriginCost): boolean;
export declare function partialCmp(a: OriginCost, b: OriginCost): number | undefined;
export declare function cmp(a: OriginCost, b: OriginCost): number;
export declare function default$(): OriginCost;
export declare function new$(cost: std.u64): OriginCost;
export declare function value(self: OriginCost): std.u64;
export { default$ as default, new$ as new };

// OriginDriver.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { Waiter } from "./Waiter.ts";
export type OriginDriver = rt.Handle<"OriginDriver">;
export declare function poll(self: std.RefMut<OriginDriver>, now: ClockInstant, waiter: std.Ref<Waiter>): std.Result<ClockInstant | undefined, Error_>;

// OriginFollowing.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { Error_ } from "./Error_.ts";
export type OriginFollowing = rt.Handle<"OriginFollowing">;
export declare function available(self: std.RefMut<OriginFollowing>): std.Call<std.Result<BroadcastConsumer | undefined, Error_>>;

// OriginLink.ts
export type OriginLink = "Local" | "Peer" | "Upstream";
export declare function debug(self: OriginLink): string;
export declare function default$(): OriginLink;
export { default$ as default };

// OriginPriority.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type OriginPriority = rt.Opaque<"OriginPriority">;
export declare function debug(self: OriginPriority): string;
export declare function eq(a: OriginPriority, b: OriginPriority): boolean;
export declare function hash(self: OriginPriority): std.u64;
export declare function partialCmp(a: OriginPriority, b: OriginPriority): number | undefined;
export declare function cmp(a: OriginPriority, b: OriginPriority): number;
export declare function default$(): OriginPriority;
export declare function new$(priority: number): OriginPriority;
export declare function value(self: OriginPriority): number;
export { default$ as default, new$ as new };

// OriginProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { OriginClaim } from "./OriginClaim.ts";
import type { OriginConfig } from "./OriginConfig.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginDriver } from "./OriginDriver.ts";
import type { OriginLink } from "./OriginLink.ts";
import type { OriginPriority } from "./OriginPriority.ts";
import type { OriginRoute } from "./OriginRoute.ts";
import type { OriginRouteOptions } from "./OriginRouteOptions.ts";
import type { Path } from "./Path.ts";
import type { Prefixes } from "./Prefixes.ts";
import type { StatsSession } from "./StatsSession.ts";
export type OriginProducer = rt.Handle<"OriginProducer">;
export declare function clone(self: std.Ref<OriginProducer>): OriginProducer;
export declare function new$(config: OriginConfig): [OriginProducer, OriginDriver];
export declare function withStats(self: OriginProducer, session: StatsSession): OriginProducer;
export declare function withLink(self: OriginProducer, link: OriginLink): OriginProducer;
export declare function withPriority(self: OriginProducer, priority: OriginPriority): OriginProducer;
export declare function config(self: std.Ref<OriginProducer>): OriginConfig;
export declare function node(self: std.Ref<OriginProducer>): std.NonZero<std.u64>;
export declare function isOwn(self: std.Ref<OriginProducer>, id: std.NonZero<std.u64>): boolean;
export declare function route(self: std.Ref<OriginProducer>, path: std.Str, options: OriginRouteOptions): std.Result<OriginRoute, Error_>;
export declare function claim(self: std.Ref<OriginProducer>, prefix: std.Str, options: OriginRouteOptions): std.Result<OriginClaim, Error_>;
export declare function scope(self: std.Ref<OriginProducer>, root: std.Str, prefixes: std.Ref<Prefixes>): std.Result<OriginProducer, Error_>;
export declare function exclude(self: std.Ref<OriginProducer>, prefix: std.Str): std.Result<OriginProducer, Error_>;
export declare function mount(self: std.Ref<OriginProducer>, at: std.Str, target: std.Str): std.Result<OriginProducer, Error_>;
export declare function consume(self: std.Ref<OriginProducer>): OriginConsumer;
export declare function root(self: std.Ref<OriginProducer>): std.Ref<Path>;
export declare function allowed(self: std.Ref<OriginProducer>): Prefixes;
export declare function absolute(self: std.Ref<OriginProducer>, path: std.Str): std.Result<Path, Error_>;
export { new$ as new };

// OriginRequest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginRoute } from "./OriginRoute.ts";
import type { OriginRouteOptions } from "./OriginRouteOptions.ts";
import type { Path } from "./Path.ts";
export type OriginRequest = rt.Handle<"OriginRequest">;
export declare function path(self: std.Ref<OriginRequest>): std.Ref<Path>;
export declare function route(self: OriginRequest, options: OriginRouteOptions): std.Result<OriginRoute, Error_>;
export declare function serveProducer(self: OriginRequest, broadcast: std.Ref<BroadcastProducer>): void;
export declare function serveConsumer(self: OriginRequest, broadcast: std.Ref<BroadcastConsumer>): void;
export declare function reject(self: OriginRequest, err: Error_): void;
export declare function unwanted(self: std.Ref<OriginRequest>): std.Call<void>;

// OriginRoute.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthCredential } from "./AuthCredential.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRoute = rt.Handle<"OriginRoute">;
export declare function clone(self: std.Ref<OriginRoute>): OriginRoute;
export declare function broadcast(self: std.Ref<OriginRoute>): std.Ref<BroadcastProducer>;
export declare function identity(self: std.Ref<OriginRoute>): Identity;
export declare function announce(self: std.Ref<OriginRoute>): std.Result<undefined, Error_>;
export declare function withdraw(self: std.Ref<OriginRoute>): void;
export declare function isAnnounced(self: std.Ref<OriginRoute>): boolean;
export declare function setCost(self: std.Ref<OriginRoute>, cost: OriginCost): std.Result<undefined, Error_>;
export declare function setAuth(self: std.Ref<OriginRoute>, auth: AuthCredential | undefined): std.Result<undefined, Error_>;

// OriginRouteEvent.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AnnounceAnnounce } from "./AnnounceAnnounce.ts";
import type { OriginRouteKind } from "./OriginRouteKind.ts";
export type OriginRouteEvent = rt.Handle<"OriginRouteEvent">;
export declare function debug(self: std.Ref<OriginRouteEvent>): string;
export declare function clone(self: std.Ref<OriginRouteEvent>): OriginRouteEvent;
export declare function kindGet(self: std.Ref<OriginRouteEvent>): OriginRouteKind;
export declare function kindSet(self: std.RefMut<OriginRouteEvent>, value: OriginRouteKind): void;
export declare function announceGet(self: std.Ref<OriginRouteEvent>): std.Ref<AnnounceAnnounce>;
export declare function announceSet(self: std.RefMut<OriginRouteEvent>, value: AnnounceAnnounce): void;

// OriginRouteInfo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRouteInfo = rt.Handle<"OriginRouteInfo">;
export declare function debug(self: std.Ref<OriginRouteInfo>): string;
export declare function clone(self: std.Ref<OriginRouteInfo>): OriginRouteInfo;
export declare function eq(a: std.Ref<OriginRouteInfo>, b: std.Ref<OriginRouteInfo>): boolean;
export declare function identity(self: std.Ref<OriginRouteInfo>): std.Ref<Identity>;
export declare function cost(self: std.Ref<OriginRouteInfo>): OriginCost;
export declare function available(self: std.Ref<OriginRouteInfo>): boolean;
export declare function draining(self: std.Ref<OriginRouteInfo>): boolean;

// OriginRouteKind.ts
export type OriginRouteKind = "Start" | "Update" | "End" | "Offline" | "Restart";
export declare function debug(self: OriginRouteKind): string;

// OriginRouteOptions.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthCredential } from "./AuthCredential.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRouteOptions = rt.Handle<"OriginRouteOptions">;
export declare function debug(self: std.Ref<OriginRouteOptions>): string;
export declare function clone(self: std.Ref<OriginRouteOptions>): OriginRouteOptions;
export declare function default$(): OriginRouteOptions;
export declare function hidden(): OriginRouteOptions;
export declare function withCost(self: OriginRouteOptions, cost: OriginCost): OriginRouteOptions;
export declare function withAuth(self: OriginRouteOptions, auth: AuthCredential): OriginRouteOptions;
export declare function withIdentity(self: OriginRouteOptions, identity: Identity, epoch: std.u64): OriginRouteOptions;
export { default$ as default };

// OriginRoutes.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { OriginRouteEvent } from "./OriginRouteEvent.ts";
import type { Path } from "./Path.ts";
export type OriginRoutes = rt.Handle<"OriginRoutes">;
export declare function next(self: std.RefMut<OriginRoutes>): std.Call<OriginRouteEvent | undefined>;
export declare function tryNext(self: std.RefMut<OriginRoutes>): OriginRouteEvent | undefined;
export declare function isClosed(self: std.Ref<OriginRoutes>): boolean;
export declare function pollSynced(self: std.Ref<OriginRoutes>): std.Call<void>;
export declare function root(self: std.Ref<OriginRoutes>): std.Ref<Path>;
export declare function absolute(self: std.Ref<OriginRoutes>, prefix: std.Str): std.Result<Path, Error_>;
export declare function values(self: std.RefMut<OriginRoutes>): std.Stream<OriginRouteEvent>;

// Park.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Waiter } from "./Waiter.ts";
export type Park = rt.Handle<"Park">;
export declare function debug(self: std.Ref<Park>): string;
export declare function clone(self: std.Ref<Park>): Park;
export declare function default$(): Park;
export declare function new$(waiter: Waiter): Park;
export declare function hold(self: std.RefMut<Park>, cx: () => void): std.Ref<Waiter>;
export { default$ as default, new$ as new };

// Path.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { PathError } from "./PathError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type Path = rt.Handle<"Path">;
export declare function toString(self: std.Ref<Path>): string;
export declare function debug(self: std.Ref<Path>): string;
export declare function clone(self: std.Ref<Path>): Path;
export declare function eq(a: std.Ref<Path>, b: std.Ref<Path>): boolean;
export declare function hash(self: std.Ref<Path>): std.u64;
export declare function partialCmp(a: std.Ref<Path>, b: std.Ref<Path>): number | undefined;
export declare function cmp(a: std.Ref<Path>, b: std.Ref<Path>): number;
export declare function default$(): Path;
export declare function new$(s: std.Str | std.StrRef): std.Result<Path, PathError>;
export declare function fromStatic(s: std.StaticStr): Path;
export declare function hasPrefix(self: std.Ref<Path>, prefix: std.Ref<Path>): boolean;
export declare function stripPrefix(self: std.Ref<Path>, prefix: std.Ref<Path>): Path | undefined;
export declare function head(self: std.Ref<Path>, n: number): Path | undefined;
export declare function asStr(self: std.Ref<Path>): std.StrRef;
export declare function empty(): Path;
export declare function isEmpty(self: std.Ref<Path>): boolean;
export declare function len(self: std.Ref<Path>): number;
export declare function join(self: std.Ref<Path>, other: std.Ref<Path>): std.Result<Path, PathError>;
export declare function resolve(self: std.Ref<Path>, rel: std.Ref<PathRelative>): std.Result<Path, PathError>;
export declare function tryResolve(self: std.Ref<Path>, rel: std.Ref<PathRelative>): Path | undefined;
export declare function relative(self: std.Ref<Path>, base: std.Ref<Path>): PathRelative | undefined;
export { default$ as default, new$ as new };

// PathError.ts
export type PathError = "TooLong" | "EmptySegment" | "InvalidEscape" | "TooDeep";
export declare function toString(self: PathError): string;
export declare function debug(self: PathError): string;

// PathRelative.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { PathError } from "./PathError.ts";
export type PathRelative = rt.Handle<"PathRelative">;
export declare function toString(self: std.Ref<PathRelative>): string;
export declare function debug(self: std.Ref<PathRelative>): string;
export declare function clone(self: std.Ref<PathRelative>): PathRelative;
export declare function eq(a: std.Ref<PathRelative>, b: std.Ref<PathRelative>): boolean;
export declare function hash(self: std.Ref<PathRelative>): std.u64;
export declare function default$(): PathRelative;
export declare function new$(s: std.Str | std.StrRef): std.Result<PathRelative, PathError>;
export declare function asStr(self: std.Ref<PathRelative>): std.StrRef;
export declare function empty(): PathRelative;
export declare function isEmpty(self: std.Ref<PathRelative>): boolean;
export declare function len(self: std.Ref<PathRelative>): number;
export { default$ as default, new$ as new };

// Prefix.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { InvalidPrefix } from "./InvalidPrefix.ts";
export type Prefix = rt.Handle<"Prefix">;
export declare function toString(self: std.Ref<Prefix>): string;
export declare function debug(self: std.Ref<Prefix>): string;
export declare function clone(self: std.Ref<Prefix>): Prefix;
export declare function eq(a: std.Ref<Prefix>, b: std.Ref<Prefix>): boolean;
export declare function hash(self: std.Ref<Prefix>): std.u64;
export declare function partialCmp(a: std.Ref<Prefix>, b: std.Ref<Prefix>): number | undefined;
export declare function cmp(a: std.Ref<Prefix>, b: std.Ref<Prefix>): number;
export declare function default$(): Prefix;
export declare function all(): Prefix;
export declare function asStr(self: std.Ref<Prefix>): std.StrRef;
export declare function isEmpty(self: std.Ref<Prefix>): boolean;
export declare function matches(self: std.Ref<Prefix>, path: std.Str | std.StrRef): boolean;
export declare function overlaps(self: std.Ref<Prefix>, path: std.Str | std.StrRef): boolean;
export declare function rooted(self: std.Ref<Prefix>, root: std.Str | std.StrRef): std.Result<Prefix, InvalidPrefix>;
export declare function rebase(self: std.Ref<Prefix>, root: std.Str | std.StrRef): Prefix | undefined;
export { default$ as default };

// Prefixes.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { InvalidPrefix } from "./InvalidPrefix.ts";
import type { Prefix } from "./Prefix.ts";
export type Prefixes = rt.Handle<"Prefixes">;
export declare function debug(self: std.Ref<Prefixes>): string;
export declare function clone(self: std.Ref<Prefixes>): Prefixes;
export declare function eq(a: std.Ref<Prefixes>, b: std.Ref<Prefixes>): boolean;
export declare function hash(self: std.Ref<Prefixes>): std.u64;
export declare function default$(): Prefixes;
export declare function new$(): Prefixes;
export declare function all(): Prefixes;
export declare function insert(self: std.RefMut<Prefixes>, prefix: Prefix): boolean;
export declare function matches(self: std.Ref<Prefixes>, path: std.Str | std.StrRef): boolean;
export declare function covers(self: std.Ref<Prefixes>, other: std.Ref<Prefixes>): boolean;
export declare function overlaps(self: std.Ref<Prefixes>, path: std.Str | std.StrRef): boolean;
export declare function intersect(self: std.Ref<Prefixes>, other: std.Ref<Prefixes>): Prefixes;
export declare function rebase(self: std.Ref<Prefixes>, root: std.Str | std.StrRef): Prefixes;
export declare function rooted(self: std.Ref<Prefixes>, root: std.Str | std.StrRef): std.Result<Prefixes, InvalidPrefix>;
export declare function iter(self: std.Ref<Prefixes>): Prefix[];
export declare function len(self: std.Ref<Prefixes>): number;
export declare function isEmpty(self: std.Ref<Prefixes>): boolean;
export { default$ as default, new$ as new };

// ReconnectBackoff.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type ReconnectBackoff = rt.Handle<"ReconnectBackoff">;
export declare function debug(self: ReconnectBackoff): string;
export declare function clone(self: ReconnectBackoff): ReconnectBackoff;
export declare function eq(a: ReconnectBackoff, b: ReconnectBackoff): boolean;
export declare function default$(): ReconnectBackoff;
export declare function initialGet(self: ReconnectBackoff): std.Duration;
export declare function initialSet(self: ReconnectBackoff, value: std.Duration): void;
export declare function multiplierGet(self: ReconnectBackoff): number;
export declare function multiplierSet(self: ReconnectBackoff, value: number): void;
export declare function maxGet(self: ReconnectBackoff): std.Duration | undefined;
export declare function maxSet(self: ReconnectBackoff, value: std.Duration | undefined): void;
export declare function healthyGet(self: ReconnectBackoff): std.Duration;
export declare function healthySet(self: ReconnectBackoff, value: std.Duration): void;
export declare function timeoutGet(self: ReconnectBackoff): std.Duration | undefined;
export declare function timeoutSet(self: ReconnectBackoff, value: std.Duration | undefined): void;
export { default$ as default };

// ReconnectConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ReconnectBackoff } from "./ReconnectBackoff.ts";
import type { ReconnectHandover } from "./ReconnectHandover.ts";
import type { ReconnectRestart } from "./ReconnectRestart.ts";
export type ReconnectConfig = rt.Handle<"ReconnectConfig">;
export declare function debug(self: ReconnectConfig): string;
export declare function clone(self: ReconnectConfig): ReconnectConfig;
export declare function eq(a: ReconnectConfig, b: ReconnectConfig): boolean;
export declare function default$(): ReconnectConfig;
export declare function backoffGet(self: ReconnectConfig): ReconnectBackoff;
export declare function backoffSet(self: ReconnectConfig, value: ReconnectBackoff): void;
export declare function goawayGet(self: ReconnectConfig): ReconnectHandover;
export declare function goawaySet(self: ReconnectConfig, value: ReconnectHandover): void;
export declare function restartGet(self: ReconnectConfig): ReconnectRestart;
export declare function restartSet(self: ReconnectConfig, value: ReconnectRestart): void;
export declare function timeoutGet(self: ReconnectConfig): std.Duration | undefined;
export declare function timeoutSet(self: ReconnectConfig, value: std.Duration | undefined): void;
export declare function onceGet(self: ReconnectConfig): boolean;
export declare function onceSet(self: ReconnectConfig, value: boolean): void;
export declare function pinnedGet(self: ReconnectConfig): boolean;
export declare function pinnedSet(self: ReconnectConfig, value: boolean): void;
export { default$ as default };

// ReconnectConfigError.ts
export type ReconnectConfigError = "Empty" | "Healthy";
export declare function toString(self: ReconnectConfigError): string;
export declare function debug(self: ReconnectConfigError): string;

// ReconnectHandover.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ReconnectRedirect } from "./ReconnectRedirect.ts";
export type ReconnectHandover = rt.Handle<"ReconnectHandover">;
export declare function debug(self: ReconnectHandover): string;
export declare function clone(self: ReconnectHandover): ReconnectHandover;
export declare function eq(a: ReconnectHandover, b: ReconnectHandover): boolean;
export declare function default$(): ReconnectHandover;
export declare function redirectGet(self: ReconnectHandover): ReconnectRedirect;
export declare function redirectSet(self: ReconnectHandover, value: ReconnectRedirect): void;
export declare function handoverGet(self: ReconnectHandover): std.Duration;
export declare function handoverSet(self: ReconnectHandover, value: std.Duration): void;
export { default$ as default };

// ReconnectRedirect.ts
export type ReconnectRedirect = "Follow" | "SameHost" | "Ignore";
export declare function debug(self: ReconnectRedirect): string;
export declare function default$(): ReconnectRedirect;
export { default$ as default };

// ReconnectRestart.ts
export type ReconnectRestart = "Redial" | "Handoff";
export declare function debug(self: ReconnectRestart): string;
export declare function default$(): ReconnectRestart;
export { default$ as default };

// ReconnectVerdict.ts
export type ReconnectVerdict = "Retry" | "Unusable" | "Settled";
export declare function debug(self: ReconnectVerdict): string;

// Retry.ts
export type Retry = "Same" | "Reroute" | "Never";
export declare function debug(self: Retry): string;

// Server.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Driver } from "./Driver.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { ServerHandshake } from "./ServerHandshake.ts";
import type { Session } from "./Session.ts";
import type { SessionLimits } from "./SessionLimits.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { TransportMemorySession } from "./TransportMemorySession.ts";
import type { Versions } from "./Versions.ts";
export type Server = rt.Handle<"Server">;
export declare function clone(self: std.Ref<Server>): Server;
export declare function default$(): Server;
export declare function new$(): Server;
export declare function withPublisherProducer(self: Server, publish: std.Ref<OriginProducer>): Server;
export declare function withPublisherConsumer(self: Server, publish: std.Ref<OriginConsumer>): Server;
export declare function withSubscriber(self: Server, subscribe: OriginProducer): Server;
export declare function withAllocator(self: Server, allocator: BandwidthAllocator): Server;
export declare function withStats(self: Server, stats: StatsSession): Server;
export declare function withLimits(self: Server, limits: SessionLimits): Server;
export declare function withVersions(self: Server, versions: Versions): Server;
export declare function withImplementation(self: Server, implementation: std.Str): Server;
export declare function withTimeout(self: Server, timeout: std.Duration | undefined): Server;
export declare function deadline(self: std.Ref<Server>, arrived: ClockInstant): ClockInstant | undefined;
export declare function withReceiveWindow(self: Server, window: std.NonZero<std.u64>): Server;
export declare function withCost(self: Server, cost: OriginCost): Server;
export declare function acceptSession(self: std.Ref<Server>, now: ClockInstant, session: TransportMemorySession): std.Call<std.Result<[Session, Driver], Error_>>;
export declare function handshakeSession(self: std.Ref<Server>, now: ClockInstant, session: TransportMemorySession): std.Call<std.Result<ServerHandshake, Error_>>;
export { default$ as default, new$ as new };

// ServerHandshake.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthHandle } from "./AuthHandle.ts";
import type { AuthRequests } from "./AuthRequests.ts";
import type { Driver } from "./Driver.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Session } from "./Session.ts";
import type { SessionLimits } from "./SessionLimits.ts";
import type { SetupRole } from "./SetupRole.ts";
import type { SetupToken } from "./SetupToken.ts";
import type { StatsSession } from "./StatsSession.ts";
export type ServerHandshake = rt.Handle<"ServerHandshake">;
export declare function path(self: std.Ref<ServerHandshake>): std.StrRef;
export declare function role(self: std.Ref<ServerHandshake>): SetupRole | undefined;
export declare function peerNode(self: std.Ref<ServerHandshake>): std.NonZero<std.u64> | undefined;
export declare function peerImplementation(self: std.Ref<ServerHandshake>): std.StrRef | undefined;
export declare function auth(self: std.Ref<ServerHandshake>): AuthHandle;
export declare function requests(self: std.RefMut<ServerHandshake>): AuthRequests;
export declare function token(self: std.Ref<ServerHandshake>): std.Ref<std.Tagged<std.DeepReadonly<SetupToken>, "moq_setup_Token">> | undefined;
export declare function withPublisherProducer(self: ServerHandshake, publish: std.Ref<OriginProducer>): ServerHandshake;
export declare function withPublisherConsumer(self: ServerHandshake, publish: std.Ref<OriginConsumer>): ServerHandshake;
export declare function withSubscriber(self: ServerHandshake, subscribe: OriginProducer): ServerHandshake;
export declare function withPeerNode(self: ServerHandshake, node: std.NonZero<std.u64>): ServerHandshake;
export declare function withStats(self: ServerHandshake, stats: StatsSession): ServerHandshake;
export declare function withLimits(self: ServerHandshake, limits: SessionLimits): ServerHandshake;
export declare function withCost(self: ServerHandshake, cost: OriginCost): ServerHandshake;
export declare function withReceiveWindow(self: ServerHandshake, window: std.NonZero<std.u64>): ServerHandshake;
export declare function expired(self: std.RefMut<ServerHandshake>): std.Call<void>;
export declare function ok(self: ServerHandshake): std.Call<std.Result<[Session, Driver], Error_>>;
export declare function close(self: ServerHandshake, err: Error_): void;

// Session.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AuthHandle } from "./AuthHandle.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthViewers } from "./BandwidthViewers.ts";
import type { Error_ } from "./Error_.ts";
import type { GoawayConsumer } from "./GoawayConsumer.ts";
import type { GoawayGoaway } from "./GoawayGoaway.ts";
import type { SessionStats } from "./SessionStats.ts";
import type { TransportLiveness } from "./TransportLiveness.ts";
import type { Version } from "./Version.ts";
export type Session = rt.Handle<"Session">;
export declare function debug(self: std.Ref<Session>): string;
export declare function clone(self: std.Ref<Session>): Session;
export declare function eq(a: std.Ref<Session>, b: std.Ref<Session>): boolean;
export declare function version(self: std.Ref<Session>): Version;
export declare function peerImplementation(self: std.Ref<Session>): std.Call<std.Str | undefined>;
export declare function sendBandwidth(self: std.Ref<Session>): BandwidthConsumer | undefined;
export declare function allocator(self: std.Ref<Session>): BandwidthAllocator;
export declare function recvBandwidth(self: std.Ref<Session>): BandwidthConsumer | undefined;
export declare function viewers(self: std.Ref<Session>): BandwidthViewers;
export declare function stats(self: std.Ref<Session>): SessionStats;
export declare function abort(self: std.Ref<Session>, err: Error_): void;
export declare function close(self: Session): std.Call<std.Result<undefined, Error_>>;
export declare function closed(self: std.Ref<Session>): std.Call<Error_>;
export declare function goaway(self: std.Ref<Session>, goaway: GoawayGoaway): std.Result<undefined, Error_>;
export declare function draining(self: std.Ref<Session>): GoawayConsumer;
export declare function idle(self: std.Ref<Session>): std.Call<void>;
export declare function liveness(self: std.Ref<Session>): TransportLiveness | undefined;
export declare function livenessChanged(self: std.Ref<Session>, last: TransportLiveness): std.Call<TransportLiveness | undefined>;
export declare function auth(self: std.Ref<Session>): AuthHandle;

// SessionError.ts
import * as std from "@rust2/std";
export type SessionError = {
    tag: "Cancel";
} | {
    tag: "Internal";
} | {
    tag: "Unauthorized";
} | {
    tag: "Expired";
} | {
    tag: "ProtocolViolation";
} | {
    tag: "TooManyRequests";
} | {
    tag: "GoawayTimeout";
} | {
    tag: "Timeout";
} | {
    tag: "Version";
} | {
    tag: "MalformedAuthToken";
} | {
    tag: "App";
    _0: number;
} | {
    tag: "Unknown";
    _0: number;
} | {
    tag: "Unsupported";
};
export declare function toString(self: SessionError): string;
export declare function debug(self: SessionError): string;
export declare function eq(a: SessionError, b: SessionError): boolean;
export declare function toCode(self: std.Ref<std.Tagged<std.DeepReadonly<SessionError>, "moq_SessionError">>): number;
export declare function fromCode(code: number): SessionError;
export declare function asRef(value: SessionError): std.OwnedRef<std.Tagged<std.DeepReadonly<SessionError>, "moq_SessionError">>;
export declare function asMut(value: SessionError): std.OwnedRefMut<std.Tagged<SessionError, "moq_SessionError">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<SessionError>, "moq_SessionError">>): SessionError;

// SessionLimits.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type SessionLimits = rt.Handle<"SessionLimits">;
export declare function debug(self: SessionLimits): string;
export declare function clone(self: SessionLimits): SessionLimits;
export declare function eq(a: SessionLimits, b: SessionLimits): boolean;
export declare function default$(): SessionLimits;
export declare function announcesGet(self: SessionLimits): number;
export declare function announcesSet(self: SessionLimits, value: number): void;
export declare function liveEdgesGet(self: SessionLimits): std.u64 | undefined;
export declare function liveEdgesSet(self: SessionLimits, value: std.u64 | undefined): void;
export { default$ as default };

// SessionStats.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type SessionStats = rt.Handle<"SessionStats">;
export declare function debug(self: SessionStats): string;
export declare function clone(self: SessionStats): SessionStats;
export declare function eq(a: SessionStats, b: SessionStats): boolean;
export declare function default$(): SessionStats;
export declare function rttGet(self: SessionStats): std.Duration | undefined;
export declare function rttSet(self: SessionStats, value: std.Duration | undefined): void;
export declare function estimatedSendRateGet(self: SessionStats): BandwidthRate | undefined;
export declare function estimatedSendRateSet(self: SessionStats, value: BandwidthRate | undefined): void;
export declare function bytesSentGet(self: SessionStats): std.u64 | undefined;
export declare function bytesSentSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function bytesReceivedGet(self: SessionStats): std.u64 | undefined;
export declare function bytesReceivedSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function bytesLostGet(self: SessionStats): std.u64 | undefined;
export declare function bytesLostSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function packetsSentGet(self: SessionStats): std.u64 | undefined;
export declare function packetsSentSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function packetsReceivedGet(self: SessionStats): std.u64 | undefined;
export declare function packetsReceivedSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function packetsLostGet(self: SessionStats): std.u64 | undefined;
export declare function packetsLostSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function streamsEvictedGet(self: SessionStats): std.u64 | undefined;
export declare function streamsEvictedSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function creditStallsGet(self: SessionStats): std.u64 | undefined;
export declare function creditStallsSet(self: SessionStats, value: std.u64 | undefined): void;
export declare function creditStalledGet(self: SessionStats): std.Duration | undefined;
export declare function creditStalledSet(self: SessionStats, value: std.Duration | undefined): void;
export declare function ageGet(self: SessionStats): std.Duration | undefined;
export declare function ageSet(self: SessionStats, value: std.Duration | undefined): void;
export declare function datagramsUnroutedGet(self: SessionStats): std.u64 | undefined;
export declare function datagramsUnroutedSet(self: SessionStats, value: std.u64 | undefined): void;
export { default$ as default };

// SetupRole.ts
import * as std from "@rust2/std";
export type SetupRole = "Publisher" | "Subscriber";
export declare function toString(self: SetupRole): string;
export declare function debug(self: SetupRole): string;
export declare function asStr(self: SetupRole): std.StrRef;

// SetupToken.ts
import * as std from "@rust2/std";
export type SetupToken = {
    kind: std.u64;
    value: Uint8Array;
};
export declare function debug(self: SetupToken): string;
export declare function eq(a: SetupToken, b: SetupToken): boolean;
export declare function asRef(value: SetupToken): std.OwnedRef<std.Tagged<std.DeepReadonly<SetupToken>, "moq_setup_Token">>;
export declare function asMut(value: SetupToken): std.OwnedRefMut<std.Tagged<SetupToken, "moq_setup_Token">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<SetupToken>, "moq_setup_Token">>): SetupToken;

// StatsActivity.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type StatsActivity = rt.Opaque<"StatsActivity">;
export declare function debug(self: StatsActivity): string;
export declare function eq(a: StatsActivity, b: StatsActivity): boolean;
export declare function default$(): StatsActivity;
export declare function idleGet(self: StatsActivity): std.u64;
export declare function idleSet(self: std.RefMut<std.Tagged<StatsActivity, "moq_stats_Activity">>, value: std.u64): void;
export declare function activeGet(self: StatsActivity): std.u64;
export declare function activeSet(self: std.RefMut<std.Tagged<StatsActivity, "moq_stats_Activity">>, value: std.u64): void;
export declare function asRef(value: StatsActivity): std.OwnedRef<std.Tagged<StatsActivity, "moq_stats_Activity">>;
export declare function asMut(value: StatsActivity): std.OwnedRefMut<std.Tagged<StatsActivity, "moq_stats_Activity">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsActivity, "moq_stats_Activity">>): StatsActivity;
export { default$ as default };

// StatsAnnounced.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
export type StatsAnnounced = rt.Handle<"StatsAnnounced">;
export declare function debug(self: StatsAnnounced): string;
export declare function clone(self: StatsAnnounced): StatsAnnounced;
export declare function eq(a: StatsAnnounced, b: StatsAnnounced): boolean;
export declare function default$(): StatsAnnounced;
export declare function publisherGet(self: StatsAnnounced): ClockWall | undefined;
export declare function publisherSet(self: StatsAnnounced, value: ClockWall | undefined): void;
export declare function subscriberGet(self: StatsAnnounced): ClockWall | undefined;
export declare function subscriberSet(self: StatsAnnounced, value: ClockWall | undefined): void;
export { default$ as default };

// StatsBill.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type StatsBill = rt.Handle<"StatsBill">;
export declare function debug(self: std.Ref<StatsBill>): string;
export declare function clone(self: std.Ref<StatsBill>): StatsBill;
export declare function default$(): StatsBill;
export declare function deliver(self: std.Ref<StatsBill>, bytes: std.u64): void;
export { default$ as default };

// StatsConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Prefix } from "./Prefix.ts";
import type { Prefixes } from "./Prefixes.ts";
export type StatsConfig = rt.Handle<"StatsConfig">;
export declare function debug(self: std.Ref<StatsConfig>): string;
export declare function clone(self: std.Ref<StatsConfig>): StatsConfig;
export declare function default$(): StatsConfig;
export declare function excludeGet(self: std.Ref<StatsConfig>): std.Ref<Prefixes>;
export declare function excludeSet(self: std.RefMut<StatsConfig>, value: Prefixes): void;
export declare function excludeRootedGet(self: std.Ref<StatsConfig>): std.Ref<Prefixes>;
export declare function excludeRootedSet(self: std.RefMut<StatsConfig>, value: Prefixes): void;
export declare function new$(): StatsConfig;
export declare function withExclude(self: StatsConfig, prefix: Prefix): StatsConfig;
export declare function withExcludeRooted(self: StatsConfig, prefix: Prefix): StatsConfig;
export { default$ as default, new$ as new };

// StatsContent.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type StatsContent = rt.Opaque<"StatsContent">;
export declare function debug(self: StatsContent): string;
export declare function eq(a: StatsContent, b: StatsContent): boolean;
export declare function default$(): StatsContent;
export declare function bytesGet(self: StatsContent): std.u64;
export declare function bytesSet(self: std.RefMut<std.Tagged<StatsContent, "moq_stats_Content">>, value: std.u64): void;
export declare function framesGet(self: StatsContent): std.u64;
export declare function framesSet(self: std.RefMut<std.Tagged<StatsContent, "moq_stats_Content">>, value: std.u64): void;
export declare function groupsGet(self: StatsContent): std.u64;
export declare function groupsSet(self: std.RefMut<std.Tagged<StatsContent, "moq_stats_Content">>, value: std.u64): void;
export declare function asRef(value: StatsContent): std.OwnedRef<std.Tagged<StatsContent, "moq_stats_Content">>;
export declare function asMut(value: StatsContent): std.OwnedRefMut<std.Tagged<StatsContent, "moq_stats_Content">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsContent, "moq_stats_Content">>): StatsContent;
export { default$ as default };

// StatsFailure.ts
import * as std from "@rust2/std";
export type StatsFailure = "IdleTimeout" | "Transport" | "Application" | "Expired";
export declare function debug(self: StatsFailure): string;
export declare function ALL(): StatsFailure[];
export declare function asStr(self: StatsFailure): std.StrRef;

// StatsFailures.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsFailure } from "./StatsFailure.ts";
export type StatsFailures = rt.Opaque<"StatsFailures">;
export declare function debug(self: StatsFailures): string;
export declare function eq(a: StatsFailures, b: StatsFailures): boolean;
export declare function default$(): StatsFailures;
export declare function idleTimeoutGet(self: StatsFailures): std.u64;
export declare function idleTimeoutSet(self: std.RefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>, value: std.u64): void;
export declare function transportGet(self: StatsFailures): std.u64;
export declare function transportSet(self: std.RefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>, value: std.u64): void;
export declare function applicationGet(self: StatsFailures): std.u64;
export declare function applicationSet(self: std.RefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>, value: std.u64): void;
export declare function expiredGet(self: StatsFailures): std.u64;
export declare function expiredSet(self: std.RefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>, value: std.u64): void;
export declare function count(self: StatsFailures, kind: StatsFailure): std.u64;
export declare function add(self: std.RefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>, other: StatsFailures): void;
export declare function regressed(self: StatsFailures, previous: StatsFailures): boolean;
export declare function asRef(value: StatsFailures): std.OwnedRef<std.Tagged<StatsFailures, "moq_stats_Failures">>;
export declare function asMut(value: StatsFailures): std.OwnedRefMut<std.Tagged<StatsFailures, "moq_stats_Failures">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsFailures, "moq_stats_Failures">>): StatsFailures;
export { default$ as default };

// StatsHandle.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsRefusal } from "./StatsRefusal.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { StatsSessionInfo } from "./StatsSessionInfo.ts";
export type StatsHandle = rt.Handle<"StatsHandle">;
export declare function clone(self: std.Ref<StatsHandle>): StatsHandle;
export declare function default$(): StatsHandle;
export declare function refuse(self: std.Ref<StatsHandle>, refusal: StatsRefusal): void;
export declare function session(self: std.Ref<StatsHandle>, session: StatsSessionInfo): StatsSession;
export declare function request(self: std.Ref<StatsHandle>, request: StatsSessionInfo): StatsSession;
export { default$ as default };

// StatsMessage.ts
import * as std from "@rust2/std";
export type StatsMessage = "Session" | "Announce" | "TrackInfo" | "Subscribe" | "Fetch" | "Probe" | "Auth" | "Goaway" | "Other";
export declare function debug(self: StatsMessage): string;
export declare function asStr(self: StatsMessage): std.StrRef;

// StatsPresence.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsFailures } from "./StatsFailures.ts";
import type { StatsRefusals } from "./StatsRefusals.ts";
import type { StatsRoutes } from "./StatsRoutes.ts";
export type StatsPresence = rt.Opaque<"StatsPresence">;
export declare function debug(self: StatsPresence): string;
export declare function eq(a: StatsPresence, b: StatsPresence): boolean;
export declare function default$(): StatsPresence;
export declare function sessionsRefusedGet(self: StatsPresence): StatsRefusals;
export declare function sessionsRefusedSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: StatsRefusals): void;
export declare function sessionsFailedGet(self: StatsPresence): StatsFailures;
export declare function sessionsFailedSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: StatsFailures): void;
export declare function requestsGet(self: StatsPresence): std.u64;
export declare function requestsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function sessionsStartedGet(self: StatsPresence): std.u64;
export declare function sessionsStartedSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function sessionsEndedGet(self: StatsPresence): std.u64;
export declare function sessionsEndedSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function sentBytesGet(self: StatsPresence): std.u64;
export declare function sentBytesSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function receivedBytesGet(self: StatsPresence): std.u64;
export declare function receivedBytesSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function announcesPeakGet(self: StatsPresence): std.u64;
export declare function announcesPeakSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function subscriptionsPeakGet(self: StatsPresence): std.u64;
export declare function subscriptionsPeakSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function wireTxGet(self: StatsPresence): std.u64;
export declare function wireTxSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function wireRxGet(self: StatsPresence): std.u64;
export declare function wireRxSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function wireLostGet(self: StatsPresence): std.u64;
export declare function wireLostSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function creditStallsGet(self: StatsPresence): std.u64;
export declare function creditStallsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function creditStalledUsGet(self: StatsPresence): std.u64;
export declare function creditStalledUsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function creditHeldReadersUsGet(self: StatsPresence): std.u64;
export declare function creditHeldReadersUsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function creditHeldEvictedUsGet(self: StatsPresence): std.u64;
export declare function creditHeldEvictedUsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function cwndBlockedUsGet(self: StatsPresence): std.u64;
export declare function cwndBlockedUsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function pacingBlockedUsGet(self: StatsPresence): std.u64;
export declare function pacingBlockedUsSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: std.u64): void;
export declare function routesGet(self: StatsPresence): StatsRoutes;
export declare function routesSet(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, value: StatsRoutes): void;
export declare function rebaseWire(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, start: StatsPresence): void;
export declare function add(self: std.RefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>, other: StatsPresence): void;
export declare function active(self: StatsPresence): std.u64;
export declare function asRef(value: StatsPresence): std.OwnedRef<std.Tagged<StatsPresence, "moq_stats_Presence">>;
export declare function asMut(value: StatsPresence): std.OwnedRefMut<std.Tagged<StatsPresence, "moq_stats_Presence">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsPresence, "moq_stats_Presence">>): StatsPresence;
export { default$ as default };

// StatsRefusal.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
import type { StatsRefusalKind } from "./StatsRefusalKind.ts";
export type StatsRefusal = rt.Handle<"StatsRefusal">;
export declare function debug(self: std.Ref<StatsRefusal>): string;
export declare function clone(self: std.Ref<StatsRefusal>): StatsRefusal;
export declare function labelGet(self: std.Ref<StatsRefusal>): std.Ref<Path>;
export declare function labelSet(self: std.RefMut<StatsRefusal>, value: Path): void;
export declare function reasonGet(self: std.Ref<StatsRefusal>): StatsRefusalKind;
export declare function reasonSet(self: std.RefMut<StatsRefusal>, value: StatsRefusalKind): void;
export declare function new$(label: Path, reason: StatsRefusalKind): StatsRefusal;
export { new$ as new };

// StatsRefusalKind.ts
import * as std from "@rust2/std";
export type StatsRefusalKind = "Refused" | "Unavailable" | "Request" | "Forbidden" | "Membership" | "Expired";
export declare function debug(self: StatsRefusalKind): string;
export declare function ALL(): StatsRefusalKind[];
export declare function asStr(self: StatsRefusalKind): std.StrRef;

// StatsRefusals.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsRefusalKind } from "./StatsRefusalKind.ts";
export type StatsRefusals = rt.Opaque<"StatsRefusals">;
export declare function debug(self: StatsRefusals): string;
export declare function eq(a: StatsRefusals, b: StatsRefusals): boolean;
export declare function default$(): StatsRefusals;
export declare function refusedGet(self: StatsRefusals): std.u64;
export declare function refusedSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function unavailableGet(self: StatsRefusals): std.u64;
export declare function unavailableSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function requestGet(self: StatsRefusals): std.u64;
export declare function requestSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function forbiddenGet(self: StatsRefusals): std.u64;
export declare function forbiddenSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function membershipGet(self: StatsRefusals): std.u64;
export declare function membershipSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function expiredGet(self: StatsRefusals): std.u64;
export declare function expiredSet(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, value: std.u64): void;
export declare function count(self: StatsRefusals, kind: StatsRefusalKind): std.u64;
export declare function add(self: std.RefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>, other: StatsRefusals): void;
export declare function regressed(self: StatsRefusals, previous: StatsRefusals): boolean;
export declare function asRef(value: StatsRefusals): std.OwnedRef<std.Tagged<StatsRefusals, "moq_stats_Refusals">>;
export declare function asMut(value: StatsRefusals): std.OwnedRefMut<std.Tagged<StatsRefusals, "moq_stats_Refusals">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsRefusals, "moq_stats_Refusals">>): StatsRefusals;
export { default$ as default };

// StatsRegistry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { ClockInstant } from "./ClockInstant.ts";
import type { StatsConfig } from "./StatsConfig.ts";
import type { StatsHandle } from "./StatsHandle.ts";
import type { StatsReport } from "./StatsReport.ts";
import type { StatsSnapshot } from "./StatsSnapshot.ts";
import type { StatsTier } from "./StatsTier.ts";
export type StatsRegistry = rt.Handle<"StatsRegistry">;
export declare function clone(self: std.Ref<StatsRegistry>): StatsRegistry;
export declare function default$(): StatsRegistry;
export declare function new$(config: StatsConfig): StatsRegistry;
export declare function disabled(): StatsRegistry;
export declare function isEnabled(self: std.Ref<StatsRegistry>): boolean;
export declare function tier(self: std.Ref<StatsRegistry>, tier: StatsTier): StatsHandle;
export declare function snapshot(self: std.Ref<StatsRegistry>): StatsSnapshot;
export declare function report(self: std.Ref<StatsRegistry>, report: std.RefMut<StatsReport>, now: ClockInstant): void;
export { default$ as default, new$ as new };

// StatsReport.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsSessionEntry } from "./StatsSessionEntry.ts";
import type { StatsTrafficEntry } from "./StatsTrafficEntry.ts";
export type StatsReport = rt.Handle<"StatsReport">;
export declare function debug(self: std.Ref<StatsReport>): string;
export declare function clone(self: std.Ref<StatsReport>): StatsReport;
export declare function default$(): StatsReport;
export declare function trafficGet(self: std.Ref<StatsReport>): std.Ref<std.Tagged<StatsTrafficEntry[], "moq_vec_stats_TrafficEntry">>;
export declare function trafficSet(self: std.RefMut<StatsReport>, value: StatsTrafficEntry[]): void;
export declare function sessionsGet(self: std.Ref<StatsReport>): std.Ref<std.Tagged<StatsSessionEntry[], "moq_vec_stats_SessionEntry">>;
export declare function sessionsSet(self: std.RefMut<StatsReport>, value: StatsSessionEntry[]): void;
export { default$ as default };

// StatsRole.ts
import * as std from "@rust2/std";
export type StatsRole = "Publisher" | "Subscriber";
export declare function debug(self: StatsRole): string;
export declare function asStr(self: StatsRole): std.StrRef;

// StatsRouteClose.ts
import * as std from "@rust2/std";
export type StatsRouteClose = "Stalled" | "Overrun" | "Malformed" | "Role" | "Unasked" | "Other";
export declare function debug(self: StatsRouteClose): string;
export declare function ALL(): StatsRouteClose[];
export declare function asStr(self: StatsRouteClose): std.StrRef;

// StatsRouteCloses.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsRouteClose } from "./StatsRouteClose.ts";
export type StatsRouteCloses = rt.Opaque<"StatsRouteCloses">;
export declare function debug(self: StatsRouteCloses): string;
export declare function eq(a: StatsRouteCloses, b: StatsRouteCloses): boolean;
export declare function default$(): StatsRouteCloses;
export declare function stalledGet(self: StatsRouteCloses): std.u64;
export declare function stalledSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function overrunGet(self: StatsRouteCloses): std.u64;
export declare function overrunSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function malformedGet(self: StatsRouteCloses): std.u64;
export declare function malformedSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function roleGet(self: StatsRouteCloses): std.u64;
export declare function roleSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function unaskedGet(self: StatsRouteCloses): std.u64;
export declare function unaskedSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function otherGet(self: StatsRouteCloses): std.u64;
export declare function otherSet(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, value: std.u64): void;
export declare function count(self: StatsRouteCloses, kind: StatsRouteClose): std.u64;
export declare function total(self: StatsRouteCloses): std.u64;
export declare function add(self: std.RefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>, other: StatsRouteCloses): void;
export declare function regressed(self: StatsRouteCloses, previous: StatsRouteCloses): boolean;
export declare function asRef(value: StatsRouteCloses): std.OwnedRef<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>;
export declare function asMut(value: StatsRouteCloses): std.OwnedRefMut<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsRouteCloses, "moq_stats_RouteCloses">>): StatsRouteCloses;
export { default$ as default };

// StatsRouteRefusal.ts
import * as std from "@rust2/std";
export type StatsRouteRefusal = "Path" | "Scope" | "Looped";
export declare function debug(self: StatsRouteRefusal): string;
export declare function ALL(): StatsRouteRefusal[];
export declare function asStr(self: StatsRouteRefusal): std.StrRef;

// StatsRouteRefusals.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsRouteRefusal } from "./StatsRouteRefusal.ts";
export type StatsRouteRefusals = rt.Opaque<"StatsRouteRefusals">;
export declare function debug(self: StatsRouteRefusals): string;
export declare function eq(a: StatsRouteRefusals, b: StatsRouteRefusals): boolean;
export declare function default$(): StatsRouteRefusals;
export declare function pathGet(self: StatsRouteRefusals): std.u64;
export declare function pathSet(self: std.RefMut<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>, value: std.u64): void;
export declare function scopeGet(self: StatsRouteRefusals): std.u64;
export declare function scopeSet(self: std.RefMut<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>, value: std.u64): void;
export declare function loopedGet(self: StatsRouteRefusals): std.u64;
export declare function loopedSet(self: std.RefMut<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>, value: std.u64): void;
export declare function count(self: StatsRouteRefusals, kind: StatsRouteRefusal): std.u64;
export declare function total(self: StatsRouteRefusals): std.u64;
export declare function add(self: std.RefMut<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>, other: StatsRouteRefusals): void;
export declare function regressed(self: StatsRouteRefusals, previous: StatsRouteRefusals): boolean;
export declare function asRef(value: StatsRouteRefusals): std.OwnedRef<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>;
export declare function asMut(value: StatsRouteRefusals): std.OwnedRefMut<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsRouteRefusals, "moq_stats_RouteRefusals">>): StatsRouteRefusals;
export { default$ as default };

// StatsRoutes.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsRouteCloses } from "./StatsRouteCloses.ts";
import type { StatsRouteRefusals } from "./StatsRouteRefusals.ts";
import type { StatsWithdrawals } from "./StatsWithdrawals.ts";
export type StatsRoutes = rt.Opaque<"StatsRoutes">;
export declare function debug(self: StatsRoutes): string;
export declare function eq(a: StatsRoutes, b: StatsRoutes): boolean;
export declare function default$(): StatsRoutes;
export declare function changedGet(self: StatsRoutes): std.u64;
export declare function changedSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: std.u64): void;
export declare function rewrittenGet(self: StatsRoutes): std.u64;
export declare function rewrittenSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: std.u64): void;
export declare function sentGet(self: StatsRoutes): StatsWithdrawals;
export declare function sentSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: StatsWithdrawals): void;
export declare function receivedGet(self: StatsRoutes): StatsWithdrawals;
export declare function receivedSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: StatsWithdrawals): void;
export declare function refusedGet(self: StatsRoutes): StatsRouteRefusals;
export declare function refusedSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: StatsRouteRefusals): void;
export declare function closedGet(self: StatsRoutes): StatsRouteCloses;
export declare function closedSet(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, value: StatsRouteCloses): void;
export declare function add(self: std.RefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>, other: StatsRoutes): void;
export declare function regressed(self: StatsRoutes, previous: StatsRoutes): boolean;
export declare function asRef(value: StatsRoutes): std.OwnedRef<std.Tagged<StatsRoutes, "moq_stats_Routes">>;
export declare function asMut(value: StatsRoutes): std.OwnedRefMut<std.Tagged<StatsRoutes, "moq_stats_Routes">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsRoutes, "moq_stats_Routes">>): StatsRoutes;
export { default$ as default };

// StatsSession.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsWire } from "./StatsWire.ts";
import type { TransportWire } from "./TransportWire.ts";
export type StatsSession = rt.Handle<"StatsSession">;
export declare function clone(self: std.Ref<StatsSession>): StatsSession;
export declare function default$(): StatsSession;
export declare function wire(self: std.Ref<StatsSession>, counters: TransportWire): StatsWire;
export declare function retag(self: std.Ref<StatsSession>, tier: StatsTier, label: Path): void;
export { default$ as default };

// StatsSessionEntry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { StatsTier } from "./StatsTier.ts";
export type StatsSessionEntry = rt.Handle<"StatsSessionEntry">;
export declare function debug(self: std.Ref<StatsSessionEntry>): string;
export declare function clone(self: std.Ref<StatsSessionEntry>): StatsSessionEntry;
export declare function tierGet(self: std.Ref<StatsSessionEntry>): std.Ref<StatsTier>;
export declare function tierSet(self: std.RefMut<StatsSessionEntry>, value: StatsTier): void;
export declare function rootGet(self: std.Ref<StatsSessionEntry>): std.Ref<Path>;
export declare function rootSet(self: std.RefMut<StatsSessionEntry>, value: Path): void;
export declare function labelGet(self: std.Ref<StatsSessionEntry>): std.Ref<Path>;
export declare function labelSet(self: std.RefMut<StatsSessionEntry>, value: Path): void;
export declare function presenceGet(self: std.Ref<StatsSessionEntry>): StatsPresence;
export declare function presenceSet(self: std.RefMut<StatsSessionEntry>, value: StatsPresence): void;
export declare function closedGet(self: std.Ref<StatsSessionEntry>): boolean;
export declare function closedSet(self: std.RefMut<StatsSessionEntry>, value: boolean): void;

// StatsSessionInfo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
export type StatsSessionInfo = rt.Handle<"StatsSessionInfo">;
export declare function debug(self: std.Ref<StatsSessionInfo>): string;
export declare function clone(self: std.Ref<StatsSessionInfo>): StatsSessionInfo;
export declare function labelGet(self: std.Ref<StatsSessionInfo>): std.Ref<Path>;
export declare function labelSet(self: std.RefMut<StatsSessionInfo>, value: Path): void;
export declare function rootGet(self: std.Ref<StatsSessionInfo>): std.Ref<Path>;
export declare function rootSet(self: std.RefMut<StatsSessionInfo>, value: Path): void;
export declare function new$(label: Path): StatsSessionInfo;
export declare function withRoot(self: StatsSessionInfo, root: Path): StatsSessionInfo;
export { new$ as new };

// StatsSnapshot.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsActivity } from "./StatsActivity.ts";
import type { StatsMessage } from "./StatsMessage.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { StatsRole } from "./StatsRole.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsTotals } from "./StatsTotals.ts";
import type { StatsTraffic } from "./StatsTraffic.ts";
export type StatsSnapshot = rt.Handle<"StatsSnapshot">;
export declare function debug(self: std.Ref<StatsSnapshot>): string;
export declare function clone(self: std.Ref<StatsSnapshot>): StatsSnapshot;
export declare function eq(a: std.Ref<StatsSnapshot>, b: std.Ref<StatsSnapshot>): boolean;
export declare function default$(): StatsSnapshot;
export declare function control(self: std.Ref<StatsSnapshot>): ([StatsTier, StatsMessage, StatsTotals])[];
export declare function traffic(self: std.Ref<StatsSnapshot>): ([StatsTier, StatsRole, StatsTraffic])[];
export declare function sessions(self: std.Ref<StatsSnapshot>): ([StatsTier, StatsPresence])[];
export declare function activity(self: std.Ref<StatsSnapshot>): ([StatsTier, StatsActivity])[];
export { default$ as default };

// StatsTier.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
export type StatsTier = rt.Handle<"StatsTier">;
export declare function toString(self: std.Ref<StatsTier>): string;
export declare function debug(self: std.Ref<StatsTier>): string;
export declare function clone(self: std.Ref<StatsTier>): StatsTier;
export declare function eq(a: std.Ref<StatsTier>, b: std.Ref<StatsTier>): boolean;
export declare function hash(self: std.Ref<StatsTier>): std.u64;
export declare function default$(): StatsTier;
export declare function new$(label: Path): StatsTier;
export declare function label(self: std.Ref<StatsTier>): std.Ref<Path>;
export declare function asStr(self: std.Ref<StatsTier>): std.StrRef;
export { default$ as default, new$ as new };

// StatsTotals.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type StatsTotals = rt.Opaque<"StatsTotals">;
export declare function debug(self: StatsTotals): string;
export declare function eq(a: StatsTotals, b: StatsTotals): boolean;
export declare function default$(): StatsTotals;
export declare function txGet(self: StatsTotals): std.u64;
export declare function txSet(self: std.RefMut<std.Tagged<StatsTotals, "moq_stats_Totals">>, value: std.u64): void;
export declare function rxGet(self: StatsTotals): std.u64;
export declare function rxSet(self: std.RefMut<std.Tagged<StatsTotals, "moq_stats_Totals">>, value: std.u64): void;
export declare function txMessagesGet(self: StatsTotals): std.u64;
export declare function txMessagesSet(self: std.RefMut<std.Tagged<StatsTotals, "moq_stats_Totals">>, value: std.u64): void;
export declare function rxMessagesGet(self: StatsTotals): std.u64;
export declare function rxMessagesSet(self: std.RefMut<std.Tagged<StatsTotals, "moq_stats_Totals">>, value: std.u64): void;
export declare function asRef(value: StatsTotals): std.OwnedRef<std.Tagged<StatsTotals, "moq_stats_Totals">>;
export declare function asMut(value: StatsTotals): std.OwnedRefMut<std.Tagged<StatsTotals, "moq_stats_Totals">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsTotals, "moq_stats_Totals">>): StatsTotals;
export { default$ as default };

// StatsTraffic.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsContent } from "./StatsContent.ts";
export type StatsTraffic = rt.Opaque<"StatsTraffic">;
export declare function debug(self: StatsTraffic): string;
export declare function eq(a: StatsTraffic, b: StatsTraffic): boolean;
export declare function default$(): StatsTraffic;
export declare function announcesStartedGet(self: StatsTraffic): std.u64;
export declare function announcesStartedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function announcesEndedGet(self: StatsTraffic): std.u64;
export declare function announcesEndedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function announcedBytesGet(self: StatsTraffic): std.u64;
export declare function announcedBytesSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function broadcastsStartedGet(self: StatsTraffic): std.u64;
export declare function broadcastsStartedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function broadcastsEndedGet(self: StatsTraffic): std.u64;
export declare function broadcastsEndedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function subscriptionsStartedGet(self: StatsTraffic): std.u64;
export declare function subscriptionsStartedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function subscriptionsEndedGet(self: StatsTraffic): std.u64;
export declare function subscriptionsEndedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function fetchesGet(self: StatsTraffic): std.u64;
export declare function fetchesSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function bytesGet(self: StatsTraffic): std.u64;
export declare function bytesSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function framesGet(self: StatsTraffic): std.u64;
export declare function framesSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function groupsGet(self: StatsTraffic): std.u64;
export declare function groupsSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function datagramsGet(self: StatsTraffic): std.u64;
export declare function datagramsSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function inflatedGet(self: StatsTraffic): std.u64;
export declare function inflatedSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: std.u64): void;
export declare function staleGet(self: StatsTraffic): StatsContent;
export declare function staleSet(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, value: StatsContent): void;
export declare function add(self: std.RefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>, other: StatsTraffic): void;
export declare function activeBroadcasts(self: StatsTraffic): std.u64;
export declare function activeSubscriptions(self: StatsTraffic): std.u64;
export declare function isIdle(self: StatsTraffic): boolean;
export declare function asRef(value: StatsTraffic): std.OwnedRef<std.Tagged<StatsTraffic, "moq_stats_Traffic">>;
export declare function asMut(value: StatsTraffic): std.OwnedRefMut<std.Tagged<StatsTraffic, "moq_stats_Traffic">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsTraffic, "moq_stats_Traffic">>): StatsTraffic;
export { default$ as default };

// StatsTrafficEntry.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Path } from "./Path.ts";
import type { StatsAnnounced } from "./StatsAnnounced.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsTraffic } from "./StatsTraffic.ts";
export type StatsTrafficEntry = rt.Handle<"StatsTrafficEntry">;
export declare function debug(self: std.Ref<StatsTrafficEntry>): string;
export declare function clone(self: std.Ref<StatsTrafficEntry>): StatsTrafficEntry;
export declare function pathGet(self: std.Ref<StatsTrafficEntry>): std.Ref<Path>;
export declare function pathSet(self: std.RefMut<StatsTrafficEntry>, value: Path): void;
export declare function tierGet(self: std.Ref<StatsTrafficEntry>): std.Ref<StatsTier>;
export declare function tierSet(self: std.RefMut<StatsTrafficEntry>, value: StatsTier): void;
export declare function publisherGet(self: std.Ref<StatsTrafficEntry>): StatsTraffic;
export declare function publisherSet(self: std.RefMut<StatsTrafficEntry>, value: StatsTraffic): void;
export declare function subscriberGet(self: std.Ref<StatsTrafficEntry>): StatsTraffic;
export declare function subscriberSet(self: std.RefMut<StatsTrafficEntry>, value: StatsTraffic): void;
export declare function announcedGet(self: std.Ref<StatsTrafficEntry>): StatsAnnounced;
export declare function announcedSet(self: std.RefMut<StatsTrafficEntry>, value: StatsAnnounced): void;
export declare function closedGet(self: std.Ref<StatsTrafficEntry>): boolean;
export declare function closedSet(self: std.RefMut<StatsTrafficEntry>, value: boolean): void;

// StatsWire.ts
import * as rt from "./rt.ts";
export type StatsWire = rt.Handle<"StatsWire">;
export declare function default$(): StatsWire;
export { default$ as default };

// StatsWithdrawal.ts
import * as std from "@rust2/std";
export type StatsWithdrawal = "Dead" | "Drain";
export declare function debug(self: StatsWithdrawal): string;
export declare function ALL(): StatsWithdrawal[];
export declare function asStr(self: StatsWithdrawal): std.StrRef;

// StatsWithdrawals.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { StatsWithdrawal } from "./StatsWithdrawal.ts";
export type StatsWithdrawals = rt.Opaque<"StatsWithdrawals">;
export declare function debug(self: StatsWithdrawals): string;
export declare function eq(a: StatsWithdrawals, b: StatsWithdrawals): boolean;
export declare function default$(): StatsWithdrawals;
export declare function deadGet(self: StatsWithdrawals): std.u64;
export declare function deadSet(self: std.RefMut<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>, value: std.u64): void;
export declare function drainGet(self: StatsWithdrawals): std.u64;
export declare function drainSet(self: std.RefMut<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>, value: std.u64): void;
export declare function count(self: StatsWithdrawals, kind: StatsWithdrawal): std.u64;
export declare function total(self: StatsWithdrawals): std.u64;
export declare function add(self: std.RefMut<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>, other: StatsWithdrawals): void;
export declare function regressed(self: StatsWithdrawals, previous: StatsWithdrawals): boolean;
export declare function asRef(value: StatsWithdrawals): std.OwnedRef<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>;
export declare function asMut(value: StatsWithdrawals): std.OwnedRefMut<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>;
export declare function cloneRef(self: std.Ref<std.Tagged<StatsWithdrawals, "moq_stats_Withdrawals">>): StatsWithdrawals;
export { default$ as default };

// StreamError.ts
import * as std from "@rust2/std";
import type { SessionError } from "./SessionError.ts";
export type StreamError = {
    tag: "Session";
    _0: SessionError;
} | {
    tag: "Internal";
} | {
    tag: "Cancel";
} | {
    tag: "DeliveryTimeout";
} | {
    tag: "NotSupported";
} | {
    tag: "ControlTimeout";
} | {
    tag: "GoingAway";
} | {
    tag: "TooFarBehind";
} | {
    tag: "MalformedTrack";
} | {
    tag: "NotFound";
} | {
    tag: "Unroutable";
} | {
    tag: "Old";
} | {
    tag: "Evicted";
} | {
    tag: "WrongSize";
} | {
    tag: "FrameTooLarge";
} | {
    tag: "GroupTooLarge";
} | {
    tag: "TimestampMismatch";
} | {
    tag: "Skip";
} | {
    tag: "Unauthorized";
} | {
    tag: "App";
    _0: number;
} | {
    tag: "Unknown";
    _0: number;
};
export declare function toString(self: StreamError): string;
export declare function debug(self: StreamError): string;
export declare function eq(a: StreamError, b: StreamError): boolean;
export declare function toCode(self: std.Ref<std.Tagged<std.DeepReadonly<StreamError>, "moq_StreamError">>): number;
export declare function fromCode(code: number): StreamError;
export declare function asRef(value: StreamError): std.OwnedRef<std.Tagged<std.DeepReadonly<StreamError>, "moq_StreamError">>;
export declare function asMut(value: StreamError): std.OwnedRefMut<std.Tagged<StreamError, "moq_StreamError">>;
export declare function cloneRef(self: std.Ref<std.Tagged<std.DeepReadonly<StreamError>, "moq_StreamError">>): StreamError;

// TimeOverflow.ts
import * as rt from "./rt.ts";
export type TimeOverflow = rt.Opaque<"TimeOverflow">;
export declare function toString(self: TimeOverflow): string;
export declare function debug(self: TimeOverflow): string;
export declare function eq(a: TimeOverflow, b: TimeOverflow): boolean;

// Timescale.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TimeOverflow } from "./TimeOverflow.ts";
export type Timescale = rt.Opaque<"Timescale">;
export declare function toString(self: Timescale): string;
export declare function debug(self: Timescale): string;
export declare function eq(a: Timescale, b: Timescale): boolean;
export declare function hash(self: Timescale): std.u64;
export declare function partialCmp(a: Timescale, b: Timescale): number | undefined;
export declare function cmp(a: Timescale, b: Timescale): number;
export declare function SECOND(): Timescale;
export declare function MILLI(): Timescale;
export declare function MICRO(): Timescale;
export declare function NANO(): Timescale;
export declare function new$(unitsPerSecond: std.u64): std.Result<Timescale, TimeOverflow>;
export declare function asU64(self: Timescale): std.u64;
export { new$ as new };

// Timestamp.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TimeOverflow } from "./TimeOverflow.ts";
import type { Timescale } from "./Timescale.ts";
export type Timestamp = rt.Opaque<"Timestamp">;
export declare function debug(self: Timestamp): string;
export declare function eq(a: Timestamp, b: Timestamp): boolean;
export declare function hash(self: Timestamp): std.u64;
export declare function partialCmp(a: Timestamp, b: Timestamp): number | undefined;
export declare function ZERO(): Timestamp;
export declare function new$(value: std.u64, scale: Timescale): std.Result<Timestamp, TimeOverflow>;
export declare function unscaled(key: std.u64): Timestamp;
export declare function fromScale(value: std.u64, unitsPerSecond: std.u64): std.Result<Timestamp, TimeOverflow>;
export declare function fromSecs(seconds: std.u64): std.Result<Timestamp, TimeOverflow>;
export declare function fromMillis(millis: std.u64): std.Result<Timestamp, TimeOverflow>;
export declare function fromMicros(micros: std.u64): std.Result<Timestamp, TimeOverflow>;
export declare function fromNanos(nanos: std.u64): std.Result<Timestamp, TimeOverflow>;
export declare function value(self: Timestamp): std.u64;
export declare function scale(self: Timestamp): Timescale | undefined;
export declare function isZero(self: Timestamp): boolean;
export declare function convert(self: Timestamp, newScale: Timescale): std.Result<Timestamp, TimeOverflow>;
export declare function asScale(self: Timestamp, target: Timescale): std.Result<std.u128, TimeOverflow>;
export declare function asSecs(self: Timestamp): std.Result<std.u64, TimeOverflow>;
export declare function asMillis(self: Timestamp): std.Result<std.u128, TimeOverflow>;
export declare function asMicros(self: Timestamp): std.Result<std.u128, TimeOverflow>;
export declare function asNanos(self: Timestamp): std.Result<std.u128, TimeOverflow>;
export declare function checkedAdd(self: Timestamp, rhs: Timestamp): std.Result<Timestamp, TimeOverflow>;
export declare function checkedSub(self: Timestamp, rhs: Timestamp): std.Result<Timestamp, TimeOverflow>;
export { new$ as new };

// TrackAbortHandle.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type TrackAbortHandle = rt.Handle<"TrackAbortHandle">;
export declare function clone(self: std.Ref<TrackAbortHandle>): TrackAbortHandle;
export declare function isClosed(self: std.Ref<TrackAbortHandle>): boolean;
export declare function abort(self: std.Ref<TrackAbortHandle>, err: Error_): void;

// TrackCompression.ts
export type TrackCompression = "None" | "Deflate";
export declare function debug(self: TrackCompression): string;
export declare function default$(): TrackCompression;
export { default$ as default };

// TrackConsumer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { GroupFetch } from "./GroupFetch.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackConsumer = rt.Handle<"TrackConsumer">;
export declare function clone(self: std.Ref<TrackConsumer>): TrackConsumer;
export declare function unmetered(self: TrackConsumer): TrackConsumer;
export declare function name(self: std.Ref<TrackConsumer>): std.StrRef;
export declare function broadcast(self: std.Ref<TrackConsumer>): std.Ref<BroadcastInfo>;
export declare function subscribe(self: std.Ref<TrackConsumer>, subscription: TrackSubscription | undefined): std.Call<std.Result<TrackSubscriber, Error_>>;
export declare function fetchGroup(self: std.Ref<TrackConsumer>, key: std.u64, options: GroupFetch | undefined): std.Call<std.Result<GroupConsumer, Error_>>;
export declare function info(self: std.Ref<TrackConsumer>): std.Call<std.Result<TrackInfo, Error_>>;
export declare function largest(self: std.RefMut<TrackConsumer>): std.Call<TrackPosition | undefined>;

// TrackControl.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackControl = rt.Handle<"TrackControl">;
export declare function clone(self: std.Ref<TrackControl>): TrackControl;
export declare function subscription(self: std.Ref<TrackControl>): TrackSubscription;
export declare function update(self: std.Ref<TrackControl>, subscription: TrackSubscription): std.Result<undefined, Error_>;
export declare function refresh(self: std.Ref<TrackControl>): std.Call<std.Result<undefined, Error_>>;

// TrackDemand.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
export type TrackDemand = rt.Handle<"TrackDemand">;
export declare function clone(self: std.Ref<TrackDemand>): TrackDemand;
export declare function name(self: std.Ref<TrackDemand>): std.StrRef;
export declare function wanted(self: std.Ref<TrackDemand>): boolean;
export declare function wantedChanged(self: std.RefMut<TrackDemand>): std.Call<std.Result<boolean, Error_>>;
export declare function refresh(self: std.Ref<TrackDemand>): std.Call<std.Result<undefined, Error_>>;
export declare function closed(self: std.Ref<TrackDemand>): std.Call<std.Result<undefined, Error_>>;

// TrackFillGroups.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackOrder } from "./TrackOrder.ts";
import type { TrackPosition } from "./TrackPosition.ts";
export type TrackFillGroups = rt.Handle<"TrackFillGroups">;
export declare function clone(self: std.Ref<TrackFillGroups>): TrackFillGroups;
export declare function start(self: std.Ref<TrackFillGroups>): TrackPosition;
export declare function floor(self: std.Ref<TrackFillGroups>): std.u64;
export declare function isTimeStart(self: std.Ref<TrackFillGroups>): boolean;
export declare function frameStart(self: std.Ref<TrackFillGroups>, key: std.u64): std.u64;
export declare function end(self: std.Ref<TrackFillGroups>): std.u64;
export declare function priority(self: std.Ref<TrackFillGroups>): number;
export declare function order(self: std.Ref<TrackFillGroups>): TrackOrder;
export declare function accept(self: std.Ref<TrackFillGroups>, key: std.u64, info: TrackInfo | undefined): std.Result<GroupProducer | undefined, Error_>;
export declare function dropGroups(self: std.Ref<TrackFillGroups>, groups: {
    start: std.u64;
    end: std.u64;
}): void;
export declare function refuseGroups(self: std.Ref<TrackFillGroups>, groups: {
    start: std.u64;
    end: std.u64;
}, err: Error_): void;
export declare function isWanted(self: std.Ref<TrackFillGroups>, key: std.u64): boolean;
export declare function unwanted(self: std.Ref<TrackFillGroups>, key: std.u64): std.Call<void>;
export declare function wanted(self: std.Ref<TrackFillGroups>): std.u64 | undefined;
export declare function wantedChanged(self: std.RefMut<TrackFillGroups>): std.Call<std.u64 | undefined>;

// TrackFinished.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackFinished = rt.Handle<"TrackFinished">;
export declare function name(self: std.Ref<TrackFinished>): std.StrRef;
export declare function broadcast(self: std.Ref<TrackFinished>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<TrackFinished>): std.Ref<TrackInfo>;
export declare function requests(self: std.Ref<TrackFinished>): TrackRequests;
export declare function abort(self: TrackFinished, err: Error_): std.Result<undefined, Error_>;
export declare function closed(self: std.Ref<TrackFinished>): std.Call<std.Result<undefined, Error_>>;
export declare function consume(self: std.Ref<TrackFinished>): TrackConsumer;
export declare function subscribe(self: std.Ref<TrackFinished>, subscription: TrackSubscription | undefined): TrackSubscriber;

// TrackInfo.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackCompression } from "./TrackCompression.ts";
import type { TrackRefresh } from "./TrackRefresh.ts";
export type TrackInfo = rt.Handle<"TrackInfo">;
export declare function debug(self: std.Ref<TrackInfo>): string;
export declare function clone(self: std.Ref<TrackInfo>): TrackInfo;
export declare function eq(a: std.Ref<TrackInfo>, b: std.Ref<TrackInfo>): boolean;
export declare function default$(): TrackInfo;
export declare function timescaleGet(self: std.Ref<TrackInfo>): Timescale | undefined;
export declare function timescaleSet(self: std.RefMut<TrackInfo>, value: Timescale | undefined): void;
export declare function maxAgeGet(self: std.Ref<TrackInfo>): std.Duration | undefined;
export declare function maxAgeSet(self: std.RefMut<TrackInfo>, value: std.Duration | undefined): void;
export declare function priorityGet(self: std.Ref<TrackInfo>): number;
export declare function prioritySet(self: std.RefMut<TrackInfo>, value: number): void;
export declare function compressionGet(self: std.Ref<TrackInfo>): TrackCompression;
export declare function compressionSet(self: std.RefMut<TrackInfo>, value: TrackCompression): void;
export declare function refreshGet(self: std.Ref<TrackInfo>): TrackRefresh;
export declare function refreshSet(self: std.RefMut<TrackInfo>, value: TrackRefresh): void;
export declare function withTimescale(self: TrackInfo, timescale: Timescale | undefined): TrackInfo;
export declare function withMaxAge(self: TrackInfo, maxAge: std.Duration | undefined): TrackInfo;
export declare function withPriority(self: TrackInfo, priority: number): TrackInfo;
export declare function withCompression(self: TrackInfo, compression: TrackCompression): TrackInfo;
export declare function withRefresh(self: TrackInfo, refresh: TrackRefresh): TrackInfo;
export declare function rescale(self: std.Ref<TrackInfo>, timestamp: Timestamp): std.Result<Timestamp, Error_>;
export declare function rescaleIn(self: std.Ref<TrackInfo>, timestamp: Timestamp, key: std.u64): std.Result<Timestamp, Error_>;
export { default$ as default };

// TrackItem.ts
import * as rt from "./rt.ts";
export type TrackItem = rt.Handle<"TrackItem">;

// TrackOrder.ts
export type TrackOrder = "Ascending" | "Descending";
export declare function debug(self: TrackOrder): string;
export declare function partialCmp(a: TrackOrder, b: TrackOrder): number | undefined;
export declare function cmp(a: TrackOrder, b: TrackOrder): number;
export declare function default$(): TrackOrder;
export { default$ as default };

// TrackOrdered.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { TrackControl } from "./TrackControl.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackItem } from "./TrackItem.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackOrdered = rt.Handle<"TrackOrdered">;
export declare function info(self: std.Ref<TrackOrdered>): std.Ref<TrackInfo>;
export declare function name(self: std.Ref<TrackOrdered>): std.StrRef;
export declare function broadcast(self: std.Ref<TrackOrdered>): std.Ref<BroadcastInfo>;
export declare function nextGroup(self: std.RefMut<TrackOrdered>): std.Call<std.Result<GroupConsumer | undefined, Error_>>;
export declare function nextItem(self: std.RefMut<TrackOrdered>): std.Call<std.Result<TrackItem | undefined, Error_>>;
export declare function control(self: std.Ref<TrackOrdered>): TrackControl;
export declare function refresh(self: std.Ref<TrackOrdered>): std.Call<std.Result<undefined, Error_>>;
export declare function subscription(self: std.Ref<TrackOrdered>): TrackSubscription;
export declare function update(self: std.RefMut<TrackOrdered>, subscription: TrackSubscription): std.Result<undefined, Error_>;
export declare function finished(self: std.RefMut<TrackOrdered>): std.Call<std.Result<TrackPosition, Error_>>;
export declare function largest(self: std.RefMut<TrackOrdered>): std.Call<TrackPosition | undefined>;
export declare function isSkipped(self: std.Ref<TrackOrdered>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function isClone(self: std.Ref<TrackOrdered>, other: std.Ref<TrackOrdered>): boolean;

// TrackPosition.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TrackPosition = rt.Opaque<"TrackPosition">;
export declare function debug(self: TrackPosition): string;
export declare function eq(a: TrackPosition, b: TrackPosition): boolean;
export declare function hash(self: TrackPosition): std.u64;
export declare function partialCmp(a: TrackPosition, b: TrackPosition): number | undefined;
export declare function cmp(a: TrackPosition, b: TrackPosition): number;
export declare function default$(): TrackPosition;
export declare function groupGet(self: TrackPosition): std.u64;
export declare function groupSet(self: std.RefMut<std.Tagged<TrackPosition, "moq_track_Position">>, value: std.u64): void;
export declare function frameGet(self: TrackPosition): std.u64;
export declare function frameSet(self: std.RefMut<std.Tagged<TrackPosition, "moq_track_Position">>, value: std.u64): void;
export declare function new$(group: std.u64, frame: std.u64): TrackPosition;
export declare function group(group: std.u64): TrackPosition;
export declare function asRef(value: TrackPosition): std.OwnedRef<std.Tagged<TrackPosition, "moq_track_Position">>;
export declare function asMut(value: TrackPosition): std.OwnedRefMut<std.Tagged<TrackPosition, "moq_track_Position">>;
export declare function cloneRef(self: std.Ref<std.Tagged<TrackPosition, "moq_track_Position">>): TrackPosition;
export { default$ as default, new$ as new };

// TrackProducer.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { TrackAbortHandle } from "./TrackAbortHandle.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackFinished } from "./TrackFinished.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackProducer = rt.Handle<"TrackProducer">;
export declare function clone(self: std.Ref<TrackProducer>): TrackProducer;
export declare function name(self: std.Ref<TrackProducer>): std.StrRef;
export declare function broadcast(self: std.Ref<TrackProducer>): std.Ref<BroadcastInfo>;
export declare function info(self: std.Ref<TrackProducer>): std.Ref<TrackInfo>;
export declare function appendGroup(self: std.Ref<TrackProducer>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function appendFrame(self: std.Ref<TrackProducer>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function writeFrame(self: std.RefMut<TrackProducer>, frame: FrameFrame): std.Result<undefined, Error_>;
export declare function finish(self: TrackProducer): std.Result<TrackFinished, Error_>;
export declare function fail(self: TrackProducer, err: Error_): std.Result<TrackFinished, Error_>;
export declare function finishAt(self: std.RefMut<TrackProducer>, end: TrackPosition): std.Result<undefined, Error_>;
export declare function finished(self: std.Ref<TrackProducer>): TrackPosition | undefined;
export declare function abort(self: TrackProducer, err: Error_): std.Result<undefined, Error_>;
export declare function abandon(self: TrackProducer): void;
export declare function closed(self: std.Ref<TrackProducer>): std.Call<std.Result<undefined, Error_>>;
export declare function isClosed(self: std.Ref<TrackProducer>): boolean;
export declare function largest(self: std.Ref<TrackProducer>): TrackPosition | undefined;
export declare function isClone(self: std.Ref<TrackProducer>, other: std.Ref<TrackProducer>): boolean;
export declare function abortHandle(self: std.Ref<TrackProducer>): TrackAbortHandle;
export declare function demand(self: std.Ref<TrackProducer>): TrackDemand;
export declare function consume(self: std.Ref<TrackProducer>): TrackConsumer;
export declare function subscribe(self: std.Ref<TrackProducer>, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: std.Ref<TrackProducer>): TrackSubscription | undefined;
export declare function subscriptionChanged(self: std.RefMut<TrackProducer>): std.Call<std.Result<TrackSubscription | undefined, Error_>>;
export declare function requests(self: std.Ref<TrackProducer>): TrackRequests;

// TrackRange.ts
import * as std from "@rust2/std";
import type { TrackOrder } from "./TrackOrder.ts";
import type { TrackStart } from "./TrackStart.ts";
export type TrackRange = {
    start: TrackStart;
    end: std.u64 | undefined;
    priority: number;
    order: TrackOrder;
};
export declare function debug(self: TrackRange): string;
export declare function eq(a: TrackRange, b: TrackRange): boolean;
export declare function hash(self: TrackRange): std.u64;
export declare function partialCmp(a: TrackRange, b: TrackRange): number | undefined;
export declare function cmp(a: TrackRange, b: TrackRange): number;
export declare function default$(): TrackRange;
export declare function withPriority(self: TrackRange, priority: number): TrackRange;
export declare function withOrder(self: TrackRange, order: TrackOrder): TrackRange;
export declare function ALL(): TrackRange;
export { default$ as default };

// TrackRefresh.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TrackRefresh = rt.Handle<"TrackRefresh">;
export declare function debug(self: TrackRefresh): string;
export declare function clone(self: TrackRefresh): TrackRefresh;
export declare function eq(a: TrackRefresh, b: TrackRefresh): boolean;
export declare function hash(self: TrackRefresh): std.u64;
export declare function default$(): TrackRefresh;
export declare function ratioGet(self: TrackRefresh): number | undefined;
export declare function ratioSet(self: TrackRefresh, value: number | undefined): void;
export declare function intervalGet(self: TrackRefresh): std.Duration | undefined;
export declare function intervalSet(self: TrackRefresh, value: std.Duration | undefined): void;
export declare function withRatio(self: TrackRefresh, ratio: number | undefined): TrackRefresh;
export declare function withInterval(self: TrackRefresh, interval: std.Duration | undefined): TrackRefresh;
export { default$ as default };

// TrackRequest.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackRequest = rt.Handle<"TrackRequest">;
export declare function name(self: std.Ref<TrackRequest>): std.StrRef;
export declare function consume(self: std.Ref<TrackRequest>): TrackConsumer;
export declare function requests(self: std.Ref<TrackRequest>): TrackRequests;
export declare function demand(self: std.Ref<TrackRequest>): TrackDemand;
export declare function accept(self: TrackRequest, info: TrackInfo | undefined): TrackProducer;
export declare function reject(self: TrackRequest, err: Error_): void;
export declare function subscription(self: std.Ref<TrackRequest>): TrackSubscription | undefined;
export declare function subscriptionChanged(self: std.RefMut<TrackRequest>): std.Call<TrackSubscription | undefined>;

// TrackRequests.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackFillGroups } from "./TrackFillGroups.ts";
export type TrackRequests = rt.Handle<"TrackRequests">;
export declare function clone(self: std.Ref<TrackRequests>): TrackRequests;
export declare function name(self: std.Ref<TrackRequests>): std.StrRef;
export declare function requestedFill(self: std.Ref<TrackRequests>): std.Call<std.Result<TrackFillGroups, Error_>>;
export declare function demand(self: std.Ref<TrackRequests>): TrackDemand;
export declare function createGroup(self: std.Ref<TrackRequests>, frame: FrameFrame): std.Result<GroupProducer, Error_>;
export declare function claimGroup(self: std.Ref<TrackRequests>, frame: FrameFrame): std.Result<GroupProducer | undefined, Error_>;
export declare function createFrame(self: std.Ref<TrackRequests>, frame: FrameInfo): std.Result<FrameProducer, Error_>;
export declare function hasGroup(self: std.Ref<TrackRequests>, start: std.u64): boolean;
export declare function dropGroups(self: std.Ref<TrackRequests>, groups: {
    start: std.u64;
    end: std.u64;
}): void;
export declare function skipGroups(self: std.Ref<TrackRequests>, groups: {
    start: std.u64;
    end: std.u64;
}): void;

// TrackStart.ts
import * as std from "@rust2/std";
export type TrackStart = {
    tag: "Oldest";
} | {
    tag: "Time";
    _0: std.u64;
} | {
    tag: "Live";
    min: std.Duration | undefined;
    max: std.Duration | undefined;
};
export declare function debug(self: TrackStart): string;
export declare function eq(a: TrackStart, b: TrackStart): boolean;
export declare function hash(self: TrackStart): std.u64;
export declare function partialCmp(a: TrackStart, b: TrackStart): number | undefined;
export declare function cmp(a: TrackStart, b: TrackStart): number;
export declare function LATEST(): TrackStart;

// TrackSubscriber.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { StatsBill } from "./StatsBill.ts";
import type { TrackControl } from "./TrackControl.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackOrdered } from "./TrackOrdered.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackSubscriber = rt.Handle<"TrackSubscriber">;
export declare function bill(self: std.RefMut<TrackSubscriber>): StatsBill;
export declare function info(self: std.Ref<TrackSubscriber>): std.Ref<TrackInfo>;
export declare function name(self: std.Ref<TrackSubscriber>): std.StrRef;
export declare function broadcast(self: std.Ref<TrackSubscriber>): std.Ref<BroadcastInfo>;
export declare function control(self: std.Ref<TrackSubscriber>): TrackControl;
export declare function recvGroup(self: std.RefMut<TrackSubscriber>): std.Call<std.Result<GroupConsumer | undefined, Error_>>;
export declare function ordered(self: TrackSubscriber): TrackOrdered;
export declare function isClone(self: std.Ref<TrackSubscriber>, other: std.Ref<TrackSubscriber>): boolean;
export declare function floor(self: std.Ref<TrackSubscriber>): std.u64 | undefined;
export declare function isSkipped(self: std.Ref<TrackSubscriber>, groups: {
    start: std.u64;
    end: std.u64;
}): boolean;
export declare function finished(self: std.RefMut<TrackSubscriber>): std.Call<std.Result<TrackPosition, Error_>>;
export declare function withRange(self: TrackSubscriber, groups: {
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
}): TrackSubscriber;
export declare function subscription(self: std.Ref<TrackSubscriber>): TrackSubscription;
export declare function update(self: std.RefMut<TrackSubscriber>, subscription: TrackSubscription): std.Result<undefined, Error_>;
export declare function largest(self: std.RefMut<TrackSubscriber>): std.Call<TrackPosition | undefined>;
export declare function newestGroup(self: std.RefMut<TrackSubscriber>): std.Call<std.Result<GroupConsumer | undefined, Error_>>;
export declare function refresh(self: std.Ref<TrackSubscriber>): std.Call<std.Result<undefined, Error_>>;

// TrackSubscription.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TrackRange } from "./TrackRange.ts";
export type TrackSubscription = rt.Handle<"TrackSubscription">;
export declare function debug(self: std.Ref<TrackSubscription>): string;
export declare function clone(self: std.Ref<TrackSubscription>): TrackSubscription;
export declare function eq(a: std.Ref<TrackSubscription>, b: std.Ref<TrackSubscription>): boolean;
export declare function default$(): TrackSubscription;
export declare function rangesGet(self: std.Ref<TrackSubscription>): std.Ref<std.Tagged<TrackRange[], "moq_vec_track_Range">>;
export declare function rangesSet(self: std.RefMut<TrackSubscription>, value: TrackRange[]): void;
export declare function withRanges(self: TrackSubscription, ranges: TrackRange[]): TrackSubscription;
export { default$ as default };

// TransportAddress.ts
export type TransportAddress = "Uri" | "Setup";
export declare function debug(self: TransportAddress): string;

// TransportCloseKind.ts
export type TransportCloseKind = "Transport" | "IdleTimeout" | "Closed" | "Evicted";
export declare function debug(self: TransportCloseKind): string;
export declare function default$(): TransportCloseKind;
export { default$ as default };

// TransportLimits.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TransportLimits = rt.Opaque<"TransportLimits">;
export declare function debug(self: TransportLimits): string;
export declare function eq(a: TransportLimits, b: TransportLimits): boolean;
export declare function default$(): TransportLimits;
export declare function receiveWindowGet(self: TransportLimits): std.NonZero<std.u64> | undefined;
export declare function receiveWindowSet(self: std.RefMut<std.Tagged<TransportLimits, "moq_transport_Limits">>, value: std.NonZero<std.u64> | undefined): void;
export declare function asRef(value: TransportLimits): std.OwnedRef<std.Tagged<TransportLimits, "moq_transport_Limits">>;
export declare function asMut(value: TransportLimits): std.OwnedRefMut<std.Tagged<TransportLimits, "moq_transport_Limits">>;
export declare function cloneRef(self: std.Ref<std.Tagged<TransportLimits, "moq_transport_Limits">>): TransportLimits;
export { default$ as default };

// TransportLimitsError.ts
import * as std from "@rust2/std";
export type TransportLimitsError = {
    tag: "Unsupported";
} | {
    tag: "Refused";
    _0: std.Str;
};
export declare function toString(self: TransportLimitsError): string;
export declare function debug(self: TransportLimitsError): string;
export declare function eq(a: TransportLimitsError, b: TransportLimitsError): boolean;

// TransportLiveness.ts
export type TransportLiveness = "Live" | "Stale";
export declare function debug(self: TransportLiveness): string;
export declare function default$(): TransportLiveness;
export { default$ as default };

// TransportMemoryCloser.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TransportMemoryCloser = rt.Handle<"TransportMemoryCloser">;
export declare function clone(self: std.Ref<TransportMemoryCloser>): TransportMemoryCloser;
export declare function close(self: std.Ref<TransportMemoryCloser>, code: number, reason: std.Str | std.StrRef): void;
export declare function isClosed(self: std.Ref<TransportMemoryCloser>): boolean;

// TransportMemoryConfig.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TransportMemoryConfig = rt.Handle<"TransportMemoryConfig">;
export declare function debug(self: std.Ref<TransportMemoryConfig>): string;
export declare function clone(self: std.Ref<TransportMemoryConfig>): TransportMemoryConfig;
export declare function default$(): TransportMemoryConfig;
export declare function streamBufferGet(self: std.Ref<TransportMemoryConfig>): number;
export declare function streamBufferSet(self: std.RefMut<TransportMemoryConfig>, value: number): void;
export declare function protocolGet(self: std.Ref<TransportMemoryConfig>): std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function protocolSet(self: std.RefMut<TransportMemoryConfig>, value: std.Str | undefined): void;
export declare function maxConcurrentUniStreamsGet(self: std.Ref<TransportMemoryConfig>): number | undefined;
export declare function maxConcurrentUniStreamsSet(self: std.RefMut<TransportMemoryConfig>, value: number | undefined): void;
export declare function maxConcurrentBiStreamsGet(self: std.Ref<TransportMemoryConfig>): number | undefined;
export declare function maxConcurrentBiStreamsSet(self: std.RefMut<TransportMemoryConfig>, value: number | undefined): void;
export declare function latencyGet(self: std.Ref<TransportMemoryConfig>): std.Duration;
export declare function latencySet(self: std.RefMut<TransportMemoryConfig>, value: std.Duration): void;
export { default$ as default };

// TransportMemoryError.ts
import * as std from "@rust2/std";
export type TransportMemoryError = {
    tag: "Session";
    code: number;
    reason: std.Str;
} | {
    tag: "Reset";
    _0: number;
} | {
    tag: "Stopped";
    _0: number;
} | {
    tag: "Closed";
};
export declare function toString(self: TransportMemoryError): string;
export declare function debug(self: TransportMemoryError): string;

// TransportMemorySession.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { TransportMemoryCloser } from "./TransportMemoryCloser.ts";
export type TransportMemorySession = rt.Handle<"TransportMemorySession">;
export declare function clone(self: std.Ref<TransportMemorySession>): TransportMemorySession;
export declare function closer(self: std.Ref<TransportMemorySession>): TransportMemoryCloser;

// TransportMetrics.ts
export interface TransportMetrics {
    close?(): void;
}

// TransportProbe.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type TransportProbe = rt.Handle<"TransportProbe">;
export declare function debug(self: std.Ref<TransportProbe>): string;
export declare function clone(self: std.Ref<TransportProbe>): TransportProbe;
export declare function default$(): TransportProbe;
export declare function new$(): TransportProbe;
export declare function target(self: std.Ref<TransportProbe>): BandwidthRate;
export declare function setTarget(self: std.Ref<TransportProbe>, rate: BandwidthRate): void;
export { default$ as default, new$ as new };

// TransportReceiveWindow.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TransportReceiveWindow = rt.Opaque<"TransportReceiveWindow">;
export declare function debug(self: TransportReceiveWindow): string;
export declare function eq(a: TransportReceiveWindow, b: TransportReceiveWindow): boolean;
export declare function connectionGet(self: TransportReceiveWindow): std.NonZero<std.u64> | undefined;
export declare function connectionSet(self: std.RefMut<std.Tagged<TransportReceiveWindow, "moq_transport_ReceiveWindow">>, value: std.NonZero<std.u64> | undefined): void;
export declare function streamGet(self: TransportReceiveWindow): std.u64;
export declare function streamSet(self: std.RefMut<std.Tagged<TransportReceiveWindow, "moq_transport_ReceiveWindow">>, value: std.u64): void;
export declare function new$(connection: std.NonZero<std.u64> | undefined, stream: std.u64): TransportReceiveWindow;
export declare function asRef(value: TransportReceiveWindow): std.OwnedRef<std.Tagged<TransportReceiveWindow, "moq_transport_ReceiveWindow">>;
export declare function asMut(value: TransportReceiveWindow): std.OwnedRefMut<std.Tagged<TransportReceiveWindow, "moq_transport_ReceiveWindow">>;
export declare function cloneRef(self: std.Ref<std.Tagged<TransportReceiveWindow, "moq_transport_ReceiveWindow">>): TransportReceiveWindow;
export { new$ as new };

// TransportWire.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type TransportWire = rt.Handle<"TransportWire">;
export declare function debug(self: std.Ref<TransportWire>): string;
export declare function clone(self: std.Ref<TransportWire>): TransportWire;
export declare function default$(): TransportWire;
export declare function new$(): TransportWire;
export declare function sentBytes(self: std.Ref<TransportWire>): std.u64;
export declare function receivedBytes(self: std.Ref<TransportWire>): std.u64;
export declare function setSentBytes(self: std.Ref<TransportWire>, total: std.u64): void;
export declare function setReceivedBytes(self: std.Ref<TransportWire>, total: std.u64): void;
export declare function lostBytes(self: std.Ref<TransportWire>): std.u64;
export declare function setLostBytes(self: std.Ref<TransportWire>, total: std.u64): void;
export declare function cwndBlocked(self: std.Ref<TransportWire>): std.Duration;
export declare function pacingBlocked(self: std.Ref<TransportWire>): std.Duration;
export declare function setCongestionBlocked(self: std.Ref<TransportWire>, cwnd: std.Duration, pacing: std.Duration): void;
export declare function creditStalls(self: std.Ref<TransportWire>): std.u64;
export declare function creditStalled(self: std.Ref<TransportWire>): std.Duration;
export declare function setCreditStalls(self: std.Ref<TransportWire>, stalls: std.u64, stalled: std.Duration): void;
export declare function creditHeldReaders(self: std.Ref<TransportWire>): std.Duration;
export declare function creditHeldEvicted(self: std.Ref<TransportWire>): std.Duration;
export declare function setCreditHeld(self: std.Ref<TransportWire>, readers: std.Duration, evicted: std.Duration): void;
export { default$ as default, new$ as new };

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

// Version.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
export type Version = rt.Handle<"Version">;
export declare function toString(self: Version): string;
export declare function debug(self: Version): string;
export declare function clone(self: Version): Version;
export declare function eq(a: Version, b: Version): boolean;
export declare function hash(self: Version): std.u64;
export declare function ALL(): Version[];
export declare function hasRequestPath(self: Version): boolean;
export declare function asStr(self: Version): std.StrRef;
export declare function alpn(self: Version): std.StrRef;
export declare function isLite(self: Version): boolean;

// Versions.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Version } from "./Version.ts";
export type Versions = rt.Handle<"Versions">;
export declare function debug(self: std.Ref<Versions>): string;
export declare function clone(self: std.Ref<Versions>): Versions;
export declare function default$(): Versions;
export declare function alpns(self: std.Ref<Versions>): std.Str[];
export declare function filter(self: std.Ref<Versions>, other: std.Ref<Versions>): Versions | undefined;
export declare function select(self: std.Ref<Versions>, version: Version): Version | undefined;
export declare function contains(self: std.Ref<Versions>, version: Version): boolean;
export declare function iter(self: std.Ref<Versions>): Version[];
export { default$ as default };

// Waiter.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { WaiterList } from "./WaiterList.ts";
export type Waiter = rt.Handle<"Waiter">;
export declare function clone(self: std.Ref<Waiter>): Waiter;
export declare function new$(waker: () => void): Waiter;
export declare function noop(): Waiter;
export declare function isNoop(self: std.Ref<Waiter>): boolean;
export declare function register(self: std.Ref<Waiter>, list: std.RefMut<WaiterList>): void;
export declare function waker(self: std.Ref<Waiter>): std.Waker;
export declare function context(self: std.Ref<Waiter>): std.Waker;
export declare function batch(self: std.Ref<Waiter>, poll: () => std.Str): std.Str;
export declare function pollFuture(future: Promise<unknown>): std.Call<void>;
export { new$ as new };

// WaiterList.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { Waiter } from "./Waiter.ts";
export type WaiterList = rt.Handle<"WaiterList">;
export declare function debug(self: std.Ref<WaiterList>): string;
export declare function default$(): WaiterList;
export declare function new$(): WaiterList;
export declare function register(self: std.RefMut<WaiterList>, waiter: std.Ref<Waiter>): void;
export declare function take(self: std.RefMut<WaiterList>): WaiterList;
export declare function isEmpty(self: std.Ref<WaiterList>): boolean;
export declare function wake(self: std.RefMut<WaiterList>): void;
export { default$ as default, new$ as new };

// glue.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { AnnounceEvent } from "./AnnounceEvent.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthRequest } from "./AuthRequest.ts";
import type { BandwidthCap } from "./BandwidthCap.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastKind } from "./BroadcastKind.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { BroadcastTracksEvent } from "./BroadcastTracksEvent.ts";
import type { ClockElapsed } from "./ClockElapsed.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockMissedTickBehavior } from "./ClockMissedTickBehavior.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { DatagramDatagram } from "./DatagramDatagram.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { DatagramRequest } from "./DatagramRequest.ts";
import type { Driver } from "./Driver.ts";
import type { EncodeError } from "./EncodeError.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameConsumer } from "./FrameConsumer.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { GoawayGoaway } from "./GoawayGoaway.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { GroupInfo } from "./GroupInfo.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogAac } from "./HangCatalogAac.ts";
import type { HangCatalogAudioCodec } from "./HangCatalogAudioCodec.ts";
import type { HangCatalogAudioCodecKind } from "./HangCatalogAudioCodecKind.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogAv1 } from "./HangCatalogAv1.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogChromaticity } from "./HangCatalogChromaticity.ts";
import type { HangCatalogClock } from "./HangCatalogClock.ts";
import type { HangCatalogColorRange } from "./HangCatalogColorRange.ts";
import type { HangCatalogContentLight } from "./HangCatalogContentLight.ts";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalogH264 } from "./HangCatalogH264.ts";
import type { HangCatalogH265 } from "./HangCatalogH265.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogMastering } from "./HangCatalogMastering.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { HangCatalogOrientation } from "./HangCatalogOrientation.ts";
import type { HangCatalogPriorities } from "./HangCatalogPriorities.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogTextFormat } from "./HangCatalogTextFormat.ts";
import type { HangCatalogTextRole } from "./HangCatalogTextRole.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoCodecKind } from "./HangCatalogVideoCodecKind.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangCatalogVp9 } from "./HangCatalogVp9.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { HangContainerFrame } from "./HangContainerFrame.ts";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangError } from "./HangError.ts";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangHealthInput } from "./HangHealthInput.ts";
import type { HangHealthLimitsDuration } from "./HangHealthLimitsDuration.ts";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
import type { HangHealthReset } from "./HangHealthReset.ts";
import type { HangHealthRole } from "./HangHealthRole.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { InvalidPrefix } from "./InvalidPrefix.ts";
import type { Json } from "./Json.ts";
import type { MetaGroup } from "./MetaGroup.ts";
import type { MetaSubscriber } from "./MetaSubscriber.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MoqJsonTimedJson } from "./MoqJsonTimedJson.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxCatalogConsumer } from "./MuxCatalogConsumer.ts";
import type { MuxCatalogConsumerExt } from "./MuxCatalogConsumerExt.ts";
import type { MuxCatalogConsumerExtra } from "./MuxCatalogConsumerExtra.ts";
import type { MuxCatalogMsfError } from "./MuxCatalogMsfError.ts";
import type { MuxCodecAacAdtsError } from "./MuxCodecAacAdtsError.ts";
import type { MuxCodecFlacConfig } from "./MuxCodecFlacConfig.ts";
import type { MuxCodecFlacError } from "./MuxCodecFlacError.ts";
import type { MuxCodecH264Sps } from "./MuxCodecH264Sps.ts";
import type { MuxCodecLegacyError } from "./MuxCodecLegacyError.ts";
import type { MuxCodecMp3Config } from "./MuxCodecMp3Config.ts";
import type { MuxCodecMp3Error } from "./MuxCodecMp3Error.ts";
import type { MuxCodecOpusError } from "./MuxCodecOpusError.ts";
import type { MuxCodecOpusMapping } from "./MuxCodecOpusMapping.ts";
import type { MuxCodecVp8Error } from "./MuxCodecVp8Error.ts";
import type { MuxCodecVp9Error } from "./MuxCodecVp9Error.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerFmp4Chunk } from "./MuxContainerFmp4Chunk.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
import type { MuxContainerFmp4Fragment } from "./MuxContainerFmp4Fragment.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerKind } from "./MuxContainerKind.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerMp4Chapter } from "./MuxContainerMp4Chapter.ts";
import type { MuxContainerPlayout } from "./MuxContainerPlayout.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxContainerReorderError } from "./MuxContainerReorderError.ts";
import type { MuxContainerTimestampRewind } from "./MuxContainerTimestampRewind.ts";
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsFraming } from "./MuxContainerTsFraming.ts";
import type { MuxContainerTsRelease } from "./MuxContainerTsRelease.ts";
import type { MuxContainerTsSiEntry } from "./MuxContainerTsSiEntry.ts";
import type { MuxContainerTsStatsClass } from "./MuxContainerTsStatsClass.ts";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
import type { MuxContainerTsStep } from "./MuxContainerTsStep.ts";
import type { MuxContainerTsTrack } from "./MuxContainerTsTrack.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportAudioFormat } from "./MuxImportAudioFormat.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
import type { MuxImportFormat } from "./MuxImportFormat.ts";
import type { MuxImportKind } from "./MuxImportKind.ts";
import type { MuxImportVideoFormat } from "./MuxImportVideoFormat.ts";
import type { MuxJsonConsumerJson } from "./MuxJsonConsumerJson.ts";
import type { MuxRateTarget } from "./MuxRateTarget.ts";
import type { MuxSyncSchedule } from "./MuxSyncSchedule.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginLink } from "./OriginLink.ts";
import type { OriginPriority } from "./OriginPriority.ts";
import type { OriginRequest } from "./OriginRequest.ts";
import type { OriginRouteEvent } from "./OriginRouteEvent.ts";
import type { OriginRouteKind } from "./OriginRouteKind.ts";
import type { PathError } from "./PathError.ts";
import type { Prefix } from "./Prefix.ts";
import type { ReconnectConfigError } from "./ReconnectConfigError.ts";
import type { ReconnectRedirect } from "./ReconnectRedirect.ts";
import type { ReconnectRestart } from "./ReconnectRestart.ts";
import type { ReconnectVerdict } from "./ReconnectVerdict.ts";
import type { Retry } from "./Retry.ts";
import type { ServerHandshake } from "./ServerHandshake.ts";
import type { Session } from "./Session.ts";
import type { SessionError } from "./SessionError.ts";
import type { SetupRole } from "./SetupRole.ts";
import type { SetupToken } from "./SetupToken.ts";
import type { StatsActivity } from "./StatsActivity.ts";
import type { StatsContent } from "./StatsContent.ts";
import type { StatsFailure } from "./StatsFailure.ts";
import type { StatsFailures } from "./StatsFailures.ts";
import type { StatsMessage } from "./StatsMessage.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { StatsRefusalKind } from "./StatsRefusalKind.ts";
import type { StatsRefusals } from "./StatsRefusals.ts";
import type { StatsRole } from "./StatsRole.ts";
import type { StatsRouteClose } from "./StatsRouteClose.ts";
import type { StatsRouteCloses } from "./StatsRouteCloses.ts";
import type { StatsRouteRefusal } from "./StatsRouteRefusal.ts";
import type { StatsRouteRefusals } from "./StatsRouteRefusals.ts";
import type { StatsRoutes } from "./StatsRoutes.ts";
import type { StatsSessionEntry } from "./StatsSessionEntry.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsTotals } from "./StatsTotals.ts";
import type { StatsTraffic } from "./StatsTraffic.ts";
import type { StatsTrafficEntry } from "./StatsTrafficEntry.ts";
import type { StatsWithdrawal } from "./StatsWithdrawal.ts";
import type { StatsWithdrawals } from "./StatsWithdrawals.ts";
import type { StreamError } from "./StreamError.ts";
import type { TimeOverflow } from "./TimeOverflow.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackCompression } from "./TrackCompression.ts";
import type { TrackFillGroups } from "./TrackFillGroups.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackItem } from "./TrackItem.ts";
import type { TrackOrder } from "./TrackOrder.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackRange } from "./TrackRange.ts";
import type { TrackRequest } from "./TrackRequest.ts";
import type { TrackStart } from "./TrackStart.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
import type { TransportAddress } from "./TransportAddress.ts";
import type { TransportCloseKind } from "./TransportCloseKind.ts";
import type { TransportLimits } from "./TransportLimits.ts";
import type { TransportLimitsError } from "./TransportLimitsError.ts";
import type { TransportLiveness } from "./TransportLiveness.ts";
import type { TransportMemoryError } from "./TransportMemoryError.ts";
import type { TransportReceiveWindow } from "./TransportReceiveWindow.ts";
import type { Version } from "./Version.ts";
import type { Waiter } from "./Waiter.ts";
export declare function e_EncodeError(v: EncodeError): number;
export declare function e_Retry(v: Retry): number;
export declare function e_broadcast_Kind(v: BroadcastKind): number;
export declare function e_clock_MissedTickBehavior(v: ClockMissedTickBehavior): number;
export declare function e_hang_catalog_AudioCodecKind(v: HangCatalogAudioCodecKind): number;
export declare function e_hang_catalog_ColorRange(v: HangCatalogColorRange): number;
export declare function e_hang_catalog_Orientation(v: HangCatalogOrientation): number;
export declare function e_hang_catalog_VideoCodecKind(v: HangCatalogVideoCodecKind): number;
export declare function e_hang_health_Input(v: HangHealthInput): number;
export declare function e_hang_health_Reset(v: HangHealthReset): number;
export declare function e_hang_health_Role(v: HangHealthRole): number;
export declare function e_hang_health_Verdict(v: HangHealthVerdict): number;
export declare function e_mux_catalog_CatalogFormat(v: MuxCatalogCatalogFormat): number;
export declare function e_mux_codec_flac_Error(v: MuxCodecFlacError): number;
export declare function e_mux_codec_mp3_Error(v: MuxCodecMp3Error): number;
export declare function e_mux_codec_vp8_Error(v: MuxCodecVp8Error): number;
export declare function e_mux_codec_vp9_Error(v: MuxCodecVp9Error): number;
export declare function e_mux_container_Kind(v: MuxContainerKind): number;
export declare function e_mux_container_ts_Framing(v: MuxContainerTsFraming): number;
export declare function e_mux_container_ts_stats_Class(v: MuxContainerTsStatsClass): number;
export declare function e_mux_import_AudioFormat(v: MuxImportAudioFormat): number;
export declare function e_mux_import_ContainerFormat(v: MuxImportContainerFormat): number;
export declare function e_mux_import_Kind(v: MuxImportKind): number;
export declare function e_mux_import_VideoFormat(v: MuxImportVideoFormat): number;
export declare function e_origin_Link(v: OriginLink): number;
export declare function e_origin_RouteKind(v: OriginRouteKind): number;
export declare function e_path_Error(v: PathError): number;
export declare function e_reconnect_ConfigError(v: ReconnectConfigError): number;
export declare function e_reconnect_Redirect(v: ReconnectRedirect): number;
export declare function e_reconnect_Restart(v: ReconnectRestart): number;
export declare function e_reconnect_Verdict(v: ReconnectVerdict): number;
export declare function e_setup_Role(v: SetupRole): number;
export declare function e_stats_Failure(v: StatsFailure): number;
export declare function e_stats_Message(v: StatsMessage): number;
export declare function e_stats_RefusalKind(v: StatsRefusalKind): number;
export declare function e_stats_Role(v: StatsRole): number;
export declare function e_stats_RouteClose(v: StatsRouteClose): number;
export declare function e_stats_RouteRefusal(v: StatsRouteRefusal): number;
export declare function e_stats_Withdrawal(v: StatsWithdrawal): number;
export declare function e_track_Compression(v: TrackCompression): number;
export declare function e_track_Order(v: TrackOrder): number;
export declare function e_transport_Address(v: TransportAddress): number;
export declare function e_transport_CloseKind(v: TransportCloseKind): number;
export declare function e_transport_Liveness(v: TransportLiveness): number;
export declare function f0(): number;
export declare function f1(): number;
export declare function f2(): number;
export declare function f3(): number;
export declare function f4(): number;
export declare function f_EncodeError(c: number): EncodeError;
export declare function f_Retry(c: number): Retry;
export declare function f_clock_MissedTickBehavior(c: number): ClockMissedTickBehavior;
export declare function f_hang_catalog_AudioCodecKind(c: number): HangCatalogAudioCodecKind;
export declare function f_hang_catalog_ColorRange(c: number): HangCatalogColorRange;
export declare function f_hang_catalog_Orientation(c: number): HangCatalogOrientation;
export declare function f_hang_catalog_VideoCodecKind(c: number): HangCatalogVideoCodecKind;
export declare function f_hang_health_Input(c: number): HangHealthInput;
export declare function f_hang_health_Verdict(c: number): HangHealthVerdict;
export declare function f_mux_catalog_CatalogFormat(c: number): MuxCatalogCatalogFormat;
export declare function f_mux_codec_flac_Error(c: number): MuxCodecFlacError;
export declare function f_mux_codec_mp3_Error(c: number): MuxCodecMp3Error;
export declare function f_mux_container_ts_Framing(c: number): MuxContainerTsFraming;
export declare function f_mux_container_ts_stats_Class(c: number): MuxContainerTsStatsClass;
export declare function f_mux_import_AudioFormat(c: number): MuxImportAudioFormat;
export declare function f_mux_import_ContainerFormat(c: number): MuxImportContainerFormat;
export declare function f_mux_import_Kind(c: number): MuxImportKind;
export declare function f_mux_import_VideoFormat(c: number): MuxImportVideoFormat;
export declare function f_origin_Link(c: number): OriginLink;
export declare function f_origin_RouteKind(c: number): OriginRouteKind;
export declare function f_path_Error(c: number): PathError;
export declare function f_reconnect_Redirect(c: number): ReconnectRedirect;
export declare function f_reconnect_Restart(c: number): ReconnectRestart;
export declare function f_setup_Role(c: number): SetupRole;
export declare function f_stats_Failure(c: number): StatsFailure;
export declare function f_stats_Message(c: number): StatsMessage;
export declare function f_stats_RefusalKind(c: number): StatsRefusalKind;
export declare function f_stats_Role(c: number): StatsRole;
export declare function f_stats_RouteClose(c: number): StatsRouteClose;
export declare function f_stats_RouteRefusal(c: number): StatsRouteRefusal;
export declare function f_stats_Withdrawal(c: number): StatsWithdrawal;
export declare function f_track_Compression(c: number): TrackCompression;
export declare function f_track_Order(c: number): TrackOrder;
export declare function f_transport_CloseKind(c: number): TransportCloseKind;
export declare function f_transport_Liveness(c: number): TransportLiveness;
export declare const k_Client: rt.Kind;
export declare const k_DecodeError: rt.Kind;
export declare const k_Driver: rt.Kind;
export declare const k_Error: rt.Kind;
export declare const k_Identity: rt.Kind;
export declare const k_Instant: rt.Kind;
export declare const k_Json: rt.Kind;
export declare const k_Park: rt.Kind;
export declare const k_Path: rt.Kind;
export declare const k_Prefix: rt.Kind;
export declare const k_Prefixes: rt.Kind;
export declare const k_Server: rt.Kind;
export declare const k_Session: rt.Kind;
export declare const k_Url: rt.Kind;
export declare const k_Version: rt.Kind;
export declare const k_Versions: rt.Kind;
export declare const k_Waiter: rt.Kind;
export declare const k_WaiterList: rt.Kind;
export declare const k_announce_Announce: rt.Kind;
export declare const k_announce_Consumer: rt.Kind;
export declare const k_announce_Event: rt.Kind;
export declare const k_auth_Credential: rt.Kind;
export declare const k_auth_Grant: rt.Kind;
export declare const k_auth_Handle: rt.Kind;
export declare const k_auth_Issued: rt.Kind;
export declare const k_auth_Request: rt.Kind;
export declare const k_auth_Requests: rt.Kind;
export declare const k_auth_Watch: rt.Kind;
export declare const k_bandwidth_Allocator: rt.Kind;
export declare const k_bandwidth_Cap: rt.Kind;
export declare const k_bandwidth_Consumer: rt.Kind;
export declare const k_bandwidth_Demand: rt.Kind;
export declare const k_bandwidth_Limit: rt.Kind;
export declare const k_bandwidth_Producer: rt.Kind;
export declare const k_bandwidth_Reservation: rt.Kind;
export declare const k_bandwidth_Viewer: rt.Kind;
export declare const k_bandwidth_Viewers: rt.Kind;
export declare const k_bandwidth_Weak: rt.Kind;
export declare const k_broadcast_Consumer: rt.Kind;
export declare const k_broadcast_DatagramRequests: rt.Kind;
export declare const k_broadcast_Demand: rt.Kind;
export declare const k_broadcast_Info: rt.Kind;
export declare const k_broadcast_Lister: rt.Kind;
export declare const k_broadcast_Producer: rt.Kind;
export declare const k_broadcast_Requests: rt.Kind;
export declare const k_broadcast_Tracks: rt.Kind;
export declare const k_broadcast_TracksEvent: rt.Kind;
export declare const k_cache_Config: rt.Kind;
export declare const k_cache_Pool: rt.Kind;
export declare const k_cache_PoolWeak: rt.Kind;
export declare const k_clock_Clock: rt.Kind;
export declare const k_clock_Deadline: rt.Kind;
export declare const k_clock_Deadlines: rt.Kind;
export declare const k_clock_Entered: rt.Kind;
export declare const k_clock_Interval: rt.Kind;
export declare const k_clock_Manual: rt.Kind;
export declare const k_clock_Rng: rt.Kind;
export declare const k_clock_WallMap: rt.Kind;
export declare const k_coop_Budget: rt.Kind;
export declare const k_datagram_Consumer: rt.Kind;
export declare const k_datagram_Info: rt.Kind;
export declare const k_datagram_Producer: rt.Kind;
export declare const k_datagram_Request: rt.Kind;
export declare const k_frame_Consumer: rt.Kind;
export declare const k_frame_Producer: rt.Kind;
export declare const k_goaway_Consumer: rt.Kind;
export declare const k_goaway_Goaway: rt.Kind;
export declare const k_group_Consumer: rt.Kind;
export declare const k_group_Demand: rt.Kind;
export declare const k_group_Fetch: rt.Kind;
export declare const k_group_Finished: rt.Kind;
export declare const k_group_Producer: rt.Kind;
export declare const k_hang_Catalog: rt.Kind;
export declare const k_hang_Catalog_Ext: rt.Kind;
export declare const k_hang_Catalog_Extra: rt.Kind;
export declare const k_hang_Error: rt.Kind;
export declare const k_hang_catalog_Audio: rt.Kind;
export declare const k_hang_catalog_AudioConfig: rt.Kind;
export declare const k_hang_catalog_Binary: rt.Kind;
export declare const k_hang_catalog_BinaryConfig: rt.Kind;
export declare const k_hang_catalog_Color: rt.Kind;
export declare const k_hang_catalog_Consumer: rt.Kind;
export declare const k_hang_catalog_Container: rt.Kind;
export declare const k_hang_catalog_Echo: rt.Kind;
export declare const k_hang_catalog_Extra: rt.Kind;
export declare const k_hang_catalog_Include: rt.Kind;
export declare const k_hang_catalog_Json: rt.Kind;
export declare const k_hang_catalog_JsonConfig: rt.Kind;
export declare const k_hang_catalog_Projection: rt.Kind;
export declare const k_hang_catalog_Skipped: rt.Kind;
export declare const k_hang_catalog_Stats: rt.Kind;
export declare const k_hang_catalog_Text: rt.Kind;
export declare const k_hang_catalog_TextConfig: rt.Kind;
export declare const k_hang_catalog_Timeline: rt.Kind;
export declare const k_hang_catalog_Video: rt.Kind;
export declare const k_hang_catalog_VideoConfig: rt.Kind;
export declare const k_hang_catalog_VideoProperties: rt.Kind;
export declare const k_hang_echo_Arrival: rt.Kind;
export declare const k_hang_echo_Rendition: rt.Kind;
export declare const k_hang_echo_Snapshot: rt.Kind;
export declare const k_hang_echo_Snapshot_string: rt.Kind;
export declare const k_hang_health_Connection: rt.Kind;
export declare const k_hang_health_Evidence: rt.Kind;
export declare const k_hang_health_Observer: rt.Kind;
export declare const k_hang_health_PublisherThresholds: rt.Kind;
export declare const k_hang_health_Rendition: rt.Kind;
export declare const k_hang_health_Report_echo_Snapshot_string: rt.Kind;
export declare const k_hang_health_Report_stats_Snapshot_string: rt.Kind;
export declare const k_hang_health_Thresholds: rt.Kind;
export declare const k_hang_health_TransportThresholds: rt.Kind;
export declare const k_hang_health_ViewerThresholds: rt.Kind;
export declare const k_hang_stats_Rendition: rt.Kind;
export declare const k_hang_stats_Snapshot: rt.Kind;
export declare const k_hang_stats_Snapshot_string: rt.Kind;
export declare const k_hang_stats_Transport: rt.Kind;
export declare const k_meta_Consumer: rt.Kind;
export declare const k_meta_Group: rt.Kind;
export declare const k_meta_Subscriber: rt.Kind;
export declare const k_moq_json_Timed_Catalog: rt.Kind;
export declare const k_moq_json_Timed_Catalog_Ext: rt.Kind;
export declare const k_moq_json_Timed_Catalog_Extra: rt.Kind;
export declare const k_moq_json_Timed_Json: rt.Kind;
export declare const k_mux_Binding: rt.Kind;
export declare const k_mux_Clock: rt.Kind;
export declare const k_mux_Error: rt.Kind;
export declare const k_mux_Ingest: rt.Kind;
export declare const k_mux_Linger_unit: rt.Kind;
export declare const k_mux_Pacer: rt.Kind;
export declare const k_mux_Source: rt.Kind;
export declare const k_mux_catalog_Config: rt.Kind;
export declare const k_mux_catalog_Config_Ext: rt.Kind;
export declare const k_mux_catalog_Config_Extra: rt.Kind;
export declare const k_mux_catalog_Consumer: rt.Kind;
export declare const k_mux_catalog_Consumer_Ext: rt.Kind;
export declare const k_mux_catalog_Consumer_Extra: rt.Kind;
export declare const k_mux_catalog_Estimate: rt.Kind;
export declare const k_mux_catalog_Guard: rt.Kind;
export declare const k_mux_catalog_Guard_Ext: rt.Kind;
export declare const k_mux_catalog_Guard_Extra: rt.Kind;
export declare const k_mux_catalog_Producer: rt.Kind;
export declare const k_mux_catalog_Producer_Ext: rt.Kind;
export declare const k_mux_catalog_Producer_Extra: rt.Kind;
export declare const k_mux_catalog_Reserved: rt.Kind;
export declare const k_mux_catalog_Reserved_Ext: rt.Kind;
export declare const k_mux_catalog_Reserved_Extra: rt.Kind;
export declare const k_mux_catalog_Timebase: rt.Kind;
export declare const k_mux_catalog_Timebase_Ext: rt.Kind;
export declare const k_mux_catalog_Timebase_Extra: rt.Kind;
export declare const k_mux_catalog_VideoHint: rt.Kind;
export declare const k_mux_catalog_hang_Consumer: rt.Kind;
export declare const k_mux_catalog_hang_Consumer_Ext: rt.Kind;
export declare const k_mux_catalog_hang_Consumer_Extra: rt.Kind;
export declare const k_mux_catalog_hang_Wire: rt.Kind;
export declare const k_mux_catalog_msf_Consumer: rt.Kind;
export declare const k_mux_catalog_msf_Consumer_Ext: rt.Kind;
export declare const k_mux_catalog_msf_Consumer_Extra: rt.Kind;
export declare const k_mux_codec_aac_Config: rt.Kind;
export declare const k_mux_codec_aac_Error: rt.Kind;
export declare const k_mux_codec_aac_Import: rt.Kind;
export declare const k_mux_codec_aac_adts_Header: rt.Kind;
export declare const k_mux_codec_annexb_Error: rt.Kind;
export declare const k_mux_codec_av1_Import: rt.Kind;
export declare const k_mux_codec_av1_Split: rt.Kind;
export declare const k_mux_codec_flac_Import: rt.Kind;
export declare const k_mux_codec_h264_Avc1: rt.Kind;
export declare const k_mux_codec_h264_Avcc: rt.Kind;
export declare const k_mux_codec_h264_Error: rt.Kind;
export declare const k_mux_codec_h264_Import: rt.Kind;
export declare const k_mux_codec_h264_Split: rt.Kind;
export declare const k_mux_codec_h265_Error: rt.Kind;
export declare const k_mux_codec_h265_Hvc1: rt.Kind;
export declare const k_mux_codec_h265_Hvcc: rt.Kind;
export declare const k_mux_codec_h265_Import: rt.Kind;
export declare const k_mux_codec_h265_Split: rt.Kind;
export declare const k_mux_codec_mp3_Import: rt.Kind;
export declare const k_mux_codec_opus_Config: rt.Kind;
export declare const k_mux_codec_opus_Import: rt.Kind;
export declare const k_mux_codec_vp8_Import: rt.Kind;
export declare const k_mux_codec_vp9_Import: rt.Kind;
export declare const k_mux_container_Consumer_cts_Wire: rt.Kind;
export declare const k_mux_container_Consumer_fmp4_Wire: rt.Kind;
export declare const k_mux_container_Consumer_hang_Wire: rt.Kind;
export declare const k_mux_container_Consumer_legacy_Wire: rt.Kind;
export declare const k_mux_container_Consumer_loc_Wire: rt.Kind;
export declare const k_mux_container_Consumer_raw_Wire: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_cts_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_fmp4_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_hang_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_legacy_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_loc_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Finished_raw_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_GroupConsumer_cts_Wire: rt.Kind;
export declare const k_mux_container_GroupConsumer_fmp4_Wire: rt.Kind;
export declare const k_mux_container_GroupConsumer_hang_Wire: rt.Kind;
export declare const k_mux_container_GroupConsumer_legacy_Wire: rt.Kind;
export declare const k_mux_container_GroupConsumer_loc_Wire: rt.Kind;
export declare const k_mux_container_GroupConsumer_raw_Wire: rt.Kind;
export declare const k_mux_container_Guard_AudioConfig: rt.Kind;
export declare const k_mux_container_Guard_BinaryConfig: rt.Kind;
export declare const k_mux_container_Guard_JsonConfig: rt.Kind;
export declare const k_mux_container_Guard_TextConfig: rt.Kind;
export declare const k_mux_container_Guard_VideoConfig: rt.Kind;
export declare const k_mux_container_Guard_unit: rt.Kind;
export declare const k_mux_container_Join: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_cts_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_fmp4_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_hang_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_legacy_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_loc_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire_AudioConfig: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire_BinaryConfig: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire_JsonConfig: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire_TextConfig: rt.Kind;
export declare const k_mux_container_Producer_raw_Wire_VideoConfig: rt.Kind;
export declare const k_mux_container_Read: rt.Kind;
export declare const k_mux_container_flv_Finished: rt.Kind;
export declare const k_mux_container_flv_Finished_Ext: rt.Kind;
export declare const k_mux_container_flv_Finished_Extra: rt.Kind;
export declare const k_mux_container_flv_Import: rt.Kind;
export declare const k_mux_container_flv_Import_Ext: rt.Kind;
export declare const k_mux_container_flv_Import_Extra: rt.Kind;
export declare const k_mux_container_fmp4_Error: rt.Kind;
export declare const k_mux_container_fmp4_Finished: rt.Kind;
export declare const k_mux_container_fmp4_Finished_Ext: rt.Kind;
export declare const k_mux_container_fmp4_Finished_Extra: rt.Kind;
export declare const k_mux_container_fmp4_Import: rt.Kind;
export declare const k_mux_container_fmp4_Import_Ext: rt.Kind;
export declare const k_mux_container_fmp4_Import_Extra: rt.Kind;
export declare const k_mux_container_fmp4_Muxer: rt.Kind;
export declare const k_mux_container_fmp4_Wire: rt.Kind;
export declare const k_mux_container_mkv_Finished: rt.Kind;
export declare const k_mux_container_mkv_Finished_Ext: rt.Kind;
export declare const k_mux_container_mkv_Finished_Extra: rt.Kind;
export declare const k_mux_container_mkv_Import: rt.Kind;
export declare const k_mux_container_mkv_Import_Ext: rt.Kind;
export declare const k_mux_container_mkv_Import_Extra: rt.Kind;
export declare const k_mux_container_mp4_Finish: rt.Kind;
export declare const k_mux_container_ts_Error: rt.Kind;
export declare const k_mux_container_ts_Export_Consumer: rt.Kind;
export declare const k_mux_container_ts_Ext: rt.Kind;
export declare const k_mux_container_ts_Finished: rt.Kind;
export declare const k_mux_container_ts_Finished_Ext: rt.Kind;
export declare const k_mux_container_ts_Finished_Extra: rt.Kind;
export declare const k_mux_container_ts_Follower: rt.Kind;
export declare const k_mux_container_ts_Follower_Release: rt.Kind;
export declare const k_mux_container_ts_Import: rt.Kind;
export declare const k_mux_container_ts_Import_Ext: rt.Kind;
export declare const k_mux_container_ts_Import_Extra: rt.Kind;
export declare const k_mux_container_ts_Mpegts: rt.Kind;
export declare const k_mux_container_ts_Passthrough: rt.Kind;
export declare const k_mux_container_ts_PassthroughTrack: rt.Kind;
export declare const k_mux_container_ts_Passthrough_Extra: rt.Kind;
export declare const k_mux_container_ts_Passthrough_unit: rt.Kind;
export declare const k_mux_container_ts_PesPacket: rt.Kind;
export declare const k_mux_container_ts_Program: rt.Kind;
export declare const k_mux_container_ts_Programs: rt.Kind;
export declare const k_mux_container_ts_Release: rt.Kind;
export declare const k_mux_container_ts_Republish: rt.Kind;
export declare const k_mux_container_ts_Republished: rt.Kind;
export declare const k_mux_container_ts_SiEntry: rt.Kind;
export declare const k_mux_container_ts_Track: rt.Kind;
export declare const k_mux_container_ts_Verbatim: rt.Kind;
export declare const k_mux_container_ts_passthrough_Finished: rt.Kind;
export declare const k_mux_container_ts_passthrough_Finished_Extra: rt.Kind;
export declare const k_mux_container_ts_passthrough_Finished_unit: rt.Kind;
export declare const k_mux_container_ts_programs_Finished: rt.Kind;
export declare const k_mux_container_ts_republish_Finished: rt.Kind;
export declare const k_mux_container_ts_stats_Export: rt.Kind;
export declare const k_mux_container_ts_stats_Log: rt.Kind;
export declare const k_mux_container_ts_stats_Release: rt.Kind;
export declare const k_mux_container_ts_stats_Report: rt.Kind;
export declare const k_mux_container_ts_stats_Snapshot: rt.Kind;
export declare const k_mux_container_ts_stats_Stream: rt.Kind;
export declare const k_mux_follow_Identities: rt.Kind;
export declare const k_mux_import_AudioInit: rt.Kind;
export declare const k_mux_import_ContainerInit: rt.Kind;
export declare const k_mux_import_ContainerInit_Ext: rt.Kind;
export declare const k_mux_import_ContainerInit_Extra: rt.Kind;
export declare const k_mux_import_Demuxer: rt.Kind;
export declare const k_mux_import_Demuxer_Ext: rt.Kind;
export declare const k_mux_import_Demuxer_Extra: rt.Kind;
export declare const k_mux_import_Track: rt.Kind;
export declare const k_mux_import_TrackStream: rt.Kind;
export declare const k_mux_import_VideoInit: rt.Kind;
export declare const k_mux_import_container_Finished: rt.Kind;
export declare const k_mux_import_container_Finished_Ext: rt.Kind;
export declare const k_mux_import_container_Finished_Extra: rt.Kind;
export declare const k_mux_import_track_Finished: rt.Kind;
export declare const k_mux_json_Config: rt.Kind;
export declare const k_mux_json_Consumer_Json: rt.Kind;
export declare const k_mux_json_Options: rt.Kind;
export declare const k_mux_json_Snapshot_Json: rt.Kind;
export declare const k_mux_json_Stream_Json: rt.Kind;
export declare const k_mux_rate_Control: rt.Kind;
export declare const k_mux_rate_Grant: rt.Kind;
export declare const k_mux_rate_Policy: rt.Kind;
export declare const k_mux_select_Audio: rt.Kind;
export declare const k_mux_select_Broadcast: rt.Kind;
export declare const k_mux_select_Video: rt.Kind;
export declare const k_mux_sync_Consumer: rt.Kind;
export declare const k_mux_sync_Producer: rt.Kind;
export declare const k_mux_sync_Schedule: rt.Kind;
export declare const k_mux_sync_Track: rt.Kind;
export declare const k_origin_Claim: rt.Kind;
export declare const k_origin_Config: rt.Kind;
export declare const k_origin_Consumer: rt.Kind;
export declare const k_origin_Driver: rt.Kind;
export declare const k_origin_Following: rt.Kind;
export declare const k_origin_Producer: rt.Kind;
export declare const k_origin_Request: rt.Kind;
export declare const k_origin_Route: rt.Kind;
export declare const k_origin_RouteEvent: rt.Kind;
export declare const k_origin_RouteInfo: rt.Kind;
export declare const k_origin_RouteOptions: rt.Kind;
export declare const k_origin_Routes: rt.Kind;
export declare const k_path_Relative: rt.Kind;
export declare const k_reconnect_Backoff: rt.Kind;
export declare const k_reconnect_Config: rt.Kind;
export declare const k_reconnect_Handover: rt.Kind;
export declare const k_server_Handshake: rt.Kind;
export declare const k_session_Limits: rt.Kind;
export declare const k_session_Stats: rt.Kind;
export declare const k_stats_Announced: rt.Kind;
export declare const k_stats_Bill: rt.Kind;
export declare const k_stats_Config: rt.Kind;
export declare const k_stats_Handle: rt.Kind;
export declare const k_stats_Refusal: rt.Kind;
export declare const k_stats_Registry: rt.Kind;
export declare const k_stats_Report: rt.Kind;
export declare const k_stats_Session: rt.Kind;
export declare const k_stats_SessionEntry: rt.Kind;
export declare const k_stats_SessionInfo: rt.Kind;
export declare const k_stats_Snapshot: rt.Kind;
export declare const k_stats_Tier: rt.Kind;
export declare const k_stats_TrafficEntry: rt.Kind;
export declare const k_stats_Wire: rt.Kind;
export declare const k_track_AbortHandle: rt.Kind;
export declare const k_track_Consumer: rt.Kind;
export declare const k_track_Control: rt.Kind;
export declare const k_track_Demand: rt.Kind;
export declare const k_track_FillGroups: rt.Kind;
export declare const k_track_Finished: rt.Kind;
export declare const k_track_Info: rt.Kind;
export declare const k_track_Item: rt.Kind;
export declare const k_track_Ordered: rt.Kind;
export declare const k_track_Producer: rt.Kind;
export declare const k_track_Refresh: rt.Kind;
export declare const k_track_Request: rt.Kind;
export declare const k_track_Requests: rt.Kind;
export declare const k_track_Subscriber: rt.Kind;
export declare const k_track_Subscription: rt.Kind;
export declare const k_transport_Probe: rt.Kind;
export declare const k_transport_Wire: rt.Kind;
export declare const k_transport_memory_Closer: rt.Kind;
export declare const k_transport_memory_Config: rt.Kind;
export declare const k_transport_memory_Session: rt.Kind;
export declare function p_Waiter_poll_future(f: number, w$: number): [boolean, void];
export declare function p_clock_Deadline_poll_ref(f: number, w$: number): [boolean, void];
export declare function p_clock_Interval_tick_ref(f: number, w$: number): [boolean, ClockInstant];
export declare function p_clock_drive(f: number, w$: number): [boolean, std.Str];
export declare function p_clock_sleep(f: number, w$: number): [boolean, void];
export declare function p_clock_sleep_until(f: number, w$: number): [boolean, void];
export declare function p_clock_timeout(f: number, w$: number): [boolean, std.Result<unknown, ClockElapsed>];
export declare function p_clock_timeout_at(f: number, w$: number): [boolean, std.Result<unknown, ClockElapsed>];
export declare function p_coop_Budget_poll_yield_ref(f: number, w$: number): [boolean, void];
export declare function p_hang_catalog_Consumer_poll_info_ref(f: number, w$: number): [boolean, std.Result<TrackInfo, HangError>];
export declare function p_hang_catalog_Consumer_poll_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalog | undefined, HangError>];
export declare function p_mux_Binding_broadcast_ref(f: number, w$: number): [boolean, std.Result<BroadcastConsumer, MuxError>];
export declare function p_mux_Linger_unit_wait(f: number, w$: number): [boolean, void];
export declare function p_mux_Source_catalog_Ext_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumerExt, MuxError>];
export declare function p_mux_Source_catalog_Extra_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumerExtra, MuxError>];
export declare function p_mux_Source_catalog_unit_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumer, MuxError>];
export declare function p_mux_Source_resolve_ref(f: number, w$: number): [boolean, std.Result<BroadcastConsumer, MuxError>];
export declare function p_mux_Source_subscribe_track_ref(f: number, w$: number): [boolean, std.Result<TrackSubscriber, MuxError>];
export declare function p_mux_catalog_Consumer_Ext_new_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumerExt, MuxError>];
export declare function p_mux_catalog_Consumer_Extra_new_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumerExtra, MuxError>];
export declare function p_mux_catalog_Consumer_new_ref(f: number, w$: number): [boolean, std.Result<MuxCatalogConsumer, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Ext_info_ref(f: number, w$: number): [boolean, std.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Ext_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalogExt | undefined, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Extra_info_ref(f: number, w$: number): [boolean, std.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Extra_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>];
export declare function p_mux_catalog_hang_Consumer_info_ref(f: number, w$: number): [boolean, std.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalog | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_Ext_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalogExt | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_Extra_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedCatalog | undefined, MuxError>];
export declare function p_mux_container_Consumer_cts_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_fmp4_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxContainerFmp4Error>];
export declare function p_mux_container_Consumer_hang_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_legacy_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_loc_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_raw_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_cts_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_fmp4_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxContainerFmp4Error>];
export declare function p_mux_container_GroupConsumer_hang_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_legacy_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_loc_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_raw_Wire_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_Producer_cts_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_AudioConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_BinaryConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_JsonConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_TextConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_VideoConfig_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_mux_container_fmp4_Muxer_read_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame[], MuxError>];
export declare function p_mux_container_ts_Export_Consumer_next_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Follower_Release_next_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Follower_next_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Release_new(f: number, w$: number): [boolean, std.Result<MuxContainerTsRelease, MuxError>];
export declare function p_mux_container_ts_Release_next_ref(f: number, w$: number): [boolean, std.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_follow_Identities_next_ref(f: number, w$: number): [boolean, std.Result<BroadcastConsumer | undefined, MuxError>];
export declare function p_mux_json_Consumer_Json_from_track_ref(f: number, w$: number): [boolean, std.Result<MuxJsonConsumerJson, MuxError>];
export declare function p_mux_json_Consumer_Json_latest_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedJson | undefined, MuxError>];
export declare function p_mux_json_Consumer_Json_next_ref(f: number, w$: number): [boolean, std.Result<MoqJsonTimedJson | undefined, MuxError>];
export declare function p_mux_json_Snapshot_Json_refresh_ref(f: number, w$: number): [boolean, std.Result<undefined, MuxError>];
export declare function p_mux_rate_Grant_next_ref(f: number, w$: number): [boolean, std.Result<MuxRateTarget, Error_>];
export declare function p_mux_sync_Consumer_changed_ref(f: number, w$: number): [boolean, MuxSyncSchedule];
export declare function p_mux_sync_Track_delay_changed_ref(f: number, w$: number): [boolean, std.Duration];
export declare function p_net_Client_connect_Session_ref(f: number, w$: number): [boolean, std.Result<[Session, Driver], Error_>];
export declare function p_net_Server_accept_Session_ref(f: number, w$: number): [boolean, std.Result<[Session, Driver], Error_>];
export declare function p_net_Server_handshake_Session_ref(f: number, w$: number): [boolean, std.Result<ServerHandshake, Error_>];
export declare function p_net_Session_close(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_Session_closed_ref(f: number, w$: number): [boolean, Error_];
export declare function p_net_Session_idle_ref(f: number, w$: number): [boolean, void];
export declare function p_net_Session_liveness_changed_ref(f: number, w$: number): [boolean, TransportLiveness | undefined];
export declare function p_net_Session_peer_implementation_ref(f: number, w$: number): [boolean, std.Str | undefined];
export declare function p_net_announce_Consumer_next_ref(f: number, w$: number): [boolean, AnnounceEvent | undefined];
export declare function p_net_announce_Consumer_poll_synced_ref(f: number, w$: number): [boolean, void];
export declare function p_net_auth_Credential_answered_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_auth_Credential_closed_ref(f: number, w$: number): [boolean, Error_];
export declare function p_net_auth_Issued_closed_ref(f: number, w$: number): [boolean, Error_];
export declare function p_net_auth_Request_closed_ref(f: number, w$: number): [boolean, Error_];
export declare function p_net_auth_Requests_next_ref(f: number, w$: number): [boolean, AuthRequest | undefined];
export declare function p_net_auth_Watch_changed_ref(f: number, w$: number): [boolean, std.Result<AuthGrant | undefined, Error_>];
export declare function p_net_bandwidth_Consumer_changed_ref(f: number, w$: number): [boolean, std.Result<BandwidthRate | undefined, Error_>];
export declare function p_net_bandwidth_Demand_wanted_changed_ref(f: number, w$: number): [boolean, std.Result<boolean, Error_>];
export declare function p_net_bandwidth_Limit_changed_ref(f: number, w$: number): [boolean, BandwidthCap | undefined];
export declare function p_net_broadcast_Consumer_closed_ref(f: number, w$: number): [boolean, void];
export declare function p_net_broadcast_DatagramRequests_requested_ref(f: number, w$: number): [boolean, std.Result<DatagramRequest, Error_>];
export declare function p_net_broadcast_Demand_wanted_changed_ref(f: number, w$: number): [boolean, std.Result<boolean, Error_>];
export declare function p_net_broadcast_Lister_poll_unwanted_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_broadcast_Lister_poll_wanted_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_broadcast_Requests_closed_ref(f: number, w$: number): [boolean, void];
export declare function p_net_broadcast_Requests_requested_track_ref(f: number, w$: number): [boolean, std.Result<TrackRequest, Error_>];
export declare function p_net_broadcast_Tracks_next_ref(f: number, w$: number): [boolean, std.Result<BroadcastTracksEvent | undefined, Error_>];
export declare function p_net_datagram_Consumer_info_ref(f: number, w$: number): [boolean, std.Result<DatagramInfo, Error_>];
export declare function p_net_datagram_Consumer_recv_ref(f: number, w$: number): [boolean, std.Result<DatagramDatagram | undefined, Error_>];
export declare function p_net_datagram_Producer_priority_changed_ref(f: number, w$: number): [boolean, number | undefined];
export declare function p_net_frame_Consumer_read_all_ref(f: number, w$: number): [boolean, std.Result<std.Bytes, Error_>];
export declare function p_net_frame_Consumer_read_chunk_ref(f: number, w$: number): [boolean, std.Result<std.Bytes | undefined, Error_>];
export declare function p_net_goaway_Consumer_poll_ref(f: number, w$: number): [boolean, std.Result<GoawayGoaway, Error_>];
export declare function p_net_group_Consumer_finished_ref(f: number, w$: number): [boolean, std.Result<std.u64, Error_>];
export declare function p_net_group_Consumer_next_frame_ref(f: number, w$: number): [boolean, std.Result<FrameConsumer | undefined, Error_>];
export declare function p_net_group_Consumer_read_frame_ref(f: number, w$: number): [boolean, std.Result<FrameFrame | undefined, Error_>];
export declare function p_net_group_Demand_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_group_Demand_wanted_changed_ref(f: number, w$: number): [boolean, std.Result<boolean, Error_>];
export declare function p_net_group_Producer_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_group_Producer_ready_ref(f: number, w$: number): [boolean, void];
export declare function p_net_meta_Consumer_subscribe_ref(f: number, w$: number): [boolean, std.Result<MetaSubscriber, Error_>];
export declare function p_net_meta_Group_next_header_ref(f: number, w$: number): [boolean, std.Result<FrameInfo | undefined, Error_>];
export declare function p_net_meta_Subscriber_finished_ref(f: number, w$: number): [boolean, std.Result<TrackPosition, Error_>];
export declare function p_net_meta_Subscriber_recv_group_ref(f: number, w$: number): [boolean, std.Result<MetaGroup | undefined, Error_>];
export declare function p_net_origin_Claim_requested_ref(f: number, w$: number): [boolean, OriginRequest | undefined];
export declare function p_net_origin_Consumer_request_ref(f: number, w$: number): [boolean, std.Result<BroadcastConsumer, Error_>];
export declare function p_net_origin_Following_available_ref(f: number, w$: number): [boolean, std.Result<BroadcastConsumer | undefined, Error_>];
export declare function p_net_origin_Request_unwanted_ref(f: number, w$: number): [boolean, void];
export declare function p_net_origin_Routes_next_ref(f: number, w$: number): [boolean, OriginRouteEvent | undefined];
export declare function p_net_origin_Routes_poll_synced_ref(f: number, w$: number): [boolean, void];
export declare function p_net_server_Handshake_expired_ref(f: number, w$: number): [boolean, void];
export declare function p_net_server_Handshake_ok(f: number, w$: number): [boolean, std.Result<[Session, Driver], Error_>];
export declare function p_net_track_Consumer_fetch_group_ref(f: number, w$: number): [boolean, std.Result<GroupConsumer, Error_>];
export declare function p_net_track_Consumer_info_ref(f: number, w$: number): [boolean, std.Result<TrackInfo, Error_>];
export declare function p_net_track_Consumer_largest_ref(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_net_track_Consumer_subscribe_ref(f: number, w$: number): [boolean, std.Result<TrackSubscriber, Error_>];
export declare function p_net_track_Control_refresh_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Demand_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Demand_refresh_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Demand_wanted_changed_ref(f: number, w$: number): [boolean, std.Result<boolean, Error_>];
export declare function p_net_track_FillGroups_unwanted_ref(f: number, w$: number): [boolean, void];
export declare function p_net_track_FillGroups_wanted_changed_ref(f: number, w$: number): [boolean, std.u64 | undefined];
export declare function p_net_track_Finished_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Ordered_finished_ref(f: number, w$: number): [boolean, std.Result<TrackPosition, Error_>];
export declare function p_net_track_Ordered_largest_ref(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_net_track_Ordered_next_group_ref(f: number, w$: number): [boolean, std.Result<GroupConsumer | undefined, Error_>];
export declare function p_net_track_Ordered_next_item_ref(f: number, w$: number): [boolean, std.Result<TrackItem | undefined, Error_>];
export declare function p_net_track_Ordered_refresh_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Producer_closed_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function p_net_track_Producer_subscription_changed_ref(f: number, w$: number): [boolean, std.Result<TrackSubscription | undefined, Error_>];
export declare function p_net_track_Request_subscription_changed_ref(f: number, w$: number): [boolean, TrackSubscription | undefined];
export declare function p_net_track_Requests_requested_fill_ref(f: number, w$: number): [boolean, std.Result<TrackFillGroups, Error_>];
export declare function p_net_track_Subscriber_finished_ref(f: number, w$: number): [boolean, std.Result<TrackPosition, Error_>];
export declare function p_net_track_Subscriber_largest_ref(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_net_track_Subscriber_newest_group_ref(f: number, w$: number): [boolean, std.Result<GroupConsumer | undefined, Error_>];
export declare function p_net_track_Subscriber_recv_group_ref(f: number, w$: number): [boolean, std.Result<GroupConsumer | undefined, Error_>];
export declare function p_net_track_Subscriber_refresh_ref(f: number, w$: number): [boolean, std.Result<undefined, Error_>];
export declare function r_InvalidPrefix(p: number, o: boolean): InvalidPrefix;
export declare function r_SessionError(p: number, o: boolean): SessionError;
export declare function r_StreamError(p: number, o: boolean): StreamError;
export declare function r_TimeOverflow(p: number, o: boolean): TimeOverflow;
export declare function r_Timescale(p: number, o: boolean): Timescale;
export declare function r_Timestamp(p: number, o: boolean): Timestamp;
export declare function r_bandwidth_Rate(p: number, o: boolean): BandwidthRate;
export declare function r_clock_Elapsed(p: number, o: boolean): ClockElapsed;
export declare function r_clock_Instant(p: number, o: boolean): ClockInstant;
export declare function r_clock_Wall(p: number, o: boolean): ClockWall;
export declare function r_datagram_Datagram(p: number, o: boolean): DatagramDatagram;
export declare function r_frame_Frame(p: number, o: boolean): FrameFrame;
export declare function r_frame_Info(p: number, o: boolean): FrameInfo;
export declare function r_hang_catalog_AAC(p: number, o: boolean): HangCatalogAac;
export declare function r_hang_catalog_AV1(p: number, o: boolean): HangCatalogAv1;
export declare function r_hang_catalog_AudioCodec(p: number, o: boolean): HangCatalogAudioCodec;
export declare function r_hang_catalog_AudioLayout(p: number, o: boolean): HangCatalogAudioLayout;
export declare function r_hang_catalog_Chromaticity(p: number, o: boolean): HangCatalogChromaticity;
export declare function r_hang_catalog_Clock(p: number, o: boolean): HangCatalogClock;
export declare function r_hang_catalog_ContentLight(p: number, o: boolean): HangCatalogContentLight;
export declare function r_hang_catalog_Display(p: number, o: boolean): HangCatalogDisplay;
export declare function r_hang_catalog_H264(p: number, o: boolean): HangCatalogH264;
export declare function r_hang_catalog_H265(p: number, o: boolean): HangCatalogH265;
export declare function r_hang_catalog_Mastering(p: number, o: boolean): HangCatalogMastering;
export declare function r_hang_catalog_Mode(p: number, o: boolean): HangCatalogMode;
export declare function r_hang_catalog_Priorities(p: number, o: boolean): HangCatalogPriorities;
export declare function r_hang_catalog_Stereo(p: number, o: boolean): HangCatalogStereo;
export declare function r_hang_catalog_TextFormat(p: number, o: boolean): HangCatalogTextFormat;
export declare function r_hang_catalog_TextRole(p: number, o: boolean): HangCatalogTextRole;
export declare function r_hang_catalog_VP9(p: number, o: boolean): HangCatalogVp9;
export declare function r_hang_catalog_VideoCodec(p: number, o: boolean): HangCatalogVideoCodec;
export declare function r_hang_container_Frame(p: number, o: boolean): HangContainerFrame;
export declare function r_hang_health_Limits_duration(p: number, o: boolean): HangHealthLimitsDuration;
export declare function r_hang_health_Limits_f64(p: number, o: boolean): HangHealthLimitsF64;
export declare function r_mux_codec_aac_adts_Error(p: number, o: boolean): MuxCodecAacAdtsError;
export declare function r_mux_codec_flac_Config(p: number, o: boolean): MuxCodecFlacConfig;
export declare function r_mux_codec_h264_Sps(p: number, o: boolean): MuxCodecH264Sps;
export declare function r_mux_codec_mp3_Config(p: number, o: boolean): MuxCodecMp3Config;
export declare function r_mux_codec_opus_Error(p: number, o: boolean): MuxCodecOpusError;
export declare function r_mux_codec_opus_Mapping(p: number, o: boolean): MuxCodecOpusMapping;
export declare function r_mux_container_Delay(p: number, o: boolean): MuxContainerDelay;
export declare function r_mux_container_Frame(p: number, o: boolean): MuxContainerFrame;
export declare function r_mux_container_Playout(p: number, o: boolean): MuxContainerPlayout;
export declare function r_mux_container_fmp4_Chunk(p: number, o: boolean): MuxContainerFmp4Chunk;
export declare function r_mux_container_fmp4_Fragment(p: number, o: boolean): MuxContainerFmp4Fragment;
export declare function r_mux_container_mp4_Chapter(p: number, o: boolean): MuxContainerMp4Chapter;
export declare function r_mux_container_ts_Descriptor(p: number, o: boolean): MuxContainerTsDescriptor;
export declare function r_mux_container_ts_Step(p: number, o: boolean): MuxContainerTsStep;
export declare function r_mux_rate_Target(p: number, o: boolean): MuxRateTarget;
export declare function r_option_Timescale(p: number, o: boolean): Timescale | undefined;
export declare function r_option_Timestamp(p: number, o: boolean): Timestamp | undefined;
export declare function r_option_bandwidth_Rate(p: number, o: boolean): BandwidthRate | undefined;
export declare function r_option_bool(p: number, o: boolean): boolean | undefined;
export declare function r_option_clock_Instant(p: number, o: boolean): ClockInstant | undefined;
export declare function r_option_clock_Wall(p: number, o: boolean): ClockWall | undefined;
export declare function r_option_datagram_Datagram(p: number, o: boolean): DatagramDatagram | undefined;
export declare function r_option_duration(p: number, o: boolean): std.Duration | undefined;
export declare function r_option_f64(p: number, o: boolean): std.f64 | undefined;
export declare function r_option_frame_Frame(p: number, o: boolean): FrameFrame | undefined;
export declare function r_option_frame_Info(p: number, o: boolean): FrameInfo | undefined;
export declare function r_option_hang_catalog_AudioLayout(p: number, o: boolean): HangCatalogAudioLayout | undefined;
export declare function r_option_hang_catalog_Clock(p: number, o: boolean): HangCatalogClock | undefined;
export declare function r_option_hang_catalog_ColorRange(p: number, o: boolean): HangCatalogColorRange | undefined;
export declare function r_option_hang_catalog_ContentLight(p: number, o: boolean): HangCatalogContentLight | undefined;
export declare function r_option_hang_catalog_Display(p: number, o: boolean): HangCatalogDisplay | undefined;
export declare function r_option_hang_catalog_Mastering(p: number, o: boolean): HangCatalogMastering | undefined;
export declare function r_option_hang_catalog_Orientation(p: number, o: boolean): HangCatalogOrientation | undefined;
export declare function r_option_hang_catalog_Stereo(p: number, o: boolean): HangCatalogStereo | undefined;
export declare function r_option_hang_catalog_VideoCodec(p: number, o: boolean): HangCatalogVideoCodec | undefined;
export declare function r_option_i64(p: number, o: boolean): std.i64 | undefined;
export declare function r_option_i8(p: number, o: boolean): number | undefined;
export declare function r_option_mux_catalog_CatalogFormat(p: number, o: boolean): MuxCatalogCatalogFormat | undefined;
export declare function r_option_mux_codec_opus_Mapping(p: number, o: boolean): MuxCodecOpusMapping | undefined;
export declare function r_option_mux_container_Frame(p: number, o: boolean): MuxContainerFrame | undefined;
export declare function r_option_mux_container_fmp4_Fragment(p: number, o: boolean): MuxContainerFmp4Fragment | undefined;
export declare function r_option_mux_rate_Target(p: number, o: boolean): MuxRateTarget | undefined;
export declare function r_option_non_zero_u64(p: number, o: boolean): std.NonZero<std.u64> | undefined;
export declare function r_option_setup_Role(p: number, o: boolean): SetupRole | undefined;
export declare function r_option_track_Position(p: number, o: boolean): TrackPosition | undefined;
export declare function r_option_transport_Liveness(p: number, o: boolean): TransportLiveness | undefined;
export declare function r_option_tuple_u32_u32(p: number, o: boolean): [number, number] | undefined;
export declare function r_option_tuple_usize_usize(p: number, o: boolean): [number, number] | undefined;
export declare function r_option_u16(p: number, o: boolean): number | undefined;
export declare function r_option_u32(p: number, o: boolean): number | undefined;
export declare function r_option_u64(p: number, o: boolean): std.u64 | undefined;
export declare function r_option_u8(p: number, o: boolean): number | undefined;
export declare function r_option_usize(p: number, o: boolean): number | undefined;
export declare function r_origin_Cost(p: number, o: boolean): OriginCost;
export declare function r_origin_Priority(p: number, o: boolean): OriginPriority;
export declare function r_setup_Token(p: number, o: boolean): SetupToken;
export declare function r_stats_Activity(p: number, o: boolean): StatsActivity;
export declare function r_stats_Content(p: number, o: boolean): StatsContent;
export declare function r_stats_Failures(p: number, o: boolean): StatsFailures;
export declare function r_stats_Presence(p: number, o: boolean): StatsPresence;
export declare function r_stats_Refusals(p: number, o: boolean): StatsRefusals;
export declare function r_stats_RouteCloses(p: number, o: boolean): StatsRouteCloses;
export declare function r_stats_RouteRefusals(p: number, o: boolean): StatsRouteRefusals;
export declare function r_stats_Routes(p: number, o: boolean): StatsRoutes;
export declare function r_stats_Totals(p: number, o: boolean): StatsTotals;
export declare function r_stats_Traffic(p: number, o: boolean): StatsTraffic;
export declare function r_stats_Withdrawals(p: number, o: boolean): StatsWithdrawals;
export declare function r_track_Position(p: number, o: boolean): TrackPosition;
export declare function r_track_Range(p: number, o: boolean): TrackRange;
export declare function r_track_Start(p: number, o: boolean): TrackStart;
export declare function r_transport_Limits(p: number, o: boolean): TransportLimits;
export declare function r_transport_ReceiveWindow(p: number, o: boolean): TransportReceiveWindow;
export declare function r_tuple_stats_Tier_stats_Activity(p: number, o: boolean): [StatsTier, StatsActivity];
export declare function r_tuple_stats_Tier_stats_Message_stats_Totals(p: number, o: boolean): [StatsTier, StatsMessage, StatsTotals];
export declare function r_tuple_stats_Tier_stats_Presence(p: number, o: boolean): [StatsTier, StatsPresence];
export declare function r_tuple_stats_Tier_stats_Role_stats_Traffic(p: number, o: boolean): [StatsTier, StatsRole, StatsTraffic];
export declare function r_tuple_string_Json(p: number, o: boolean): [std.Str, Json];
export declare function r_tuple_string_Json_2(p: number, o: boolean): [std.Str, Json];
export declare function r_tuple_string_hang_catalog_AudioConfig(p: number, o: boolean): [std.Str, HangCatalogAudioConfig];
export declare function r_tuple_string_hang_catalog_AudioConfig_2(p: number, o: boolean): [std.Str, HangCatalogAudioConfig];
export declare function r_tuple_string_hang_catalog_BinaryConfig(p: number, o: boolean): [std.Str, HangCatalogBinaryConfig];
export declare function r_tuple_string_hang_catalog_Include(p: number, o: boolean): [std.Str, HangCatalogInclude];
export declare function r_tuple_string_hang_catalog_JsonConfig(p: number, o: boolean): [std.Str, HangCatalogJsonConfig];
export declare function r_tuple_string_hang_catalog_TextConfig(p: number, o: boolean): [std.Str, HangCatalogTextConfig];
export declare function r_tuple_string_hang_catalog_VideoConfig(p: number, o: boolean): [std.Str, HangCatalogVideoConfig];
export declare function r_tuple_string_hang_catalog_VideoConfig_2(p: number, o: boolean): [std.Str, HangCatalogVideoConfig];
export declare function r_tuple_string_hang_echo_Rendition(p: number, o: boolean): [std.Str, HangEchoRendition];
export declare function r_tuple_string_hang_stats_Rendition(p: number, o: boolean): [std.Str, HangStatsRendition];
export declare function r_tuple_string_mux_container_ts_Track(p: number, o: boolean): [std.Str, MuxContainerTsTrack];
export declare function r_tuple_string_u64(p: number, o: boolean): [std.Str, std.u64];
export declare function r_tuple_u16_mux_container_ts_stats_Stream(p: number, o: boolean): [number, MuxContainerTsStatsStream];
export declare function r_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): [number, ([number, MuxContainerTsSiEntry])[]];
export declare function r_tuple_u32_u32(p: number, o: boolean): [number, number];
export declare function r_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): [number, MuxContainerTsSiEntry];
export declare function r_tuple_usize_usize(p: number, o: boolean): [number, number];
export declare function r_vec_Prefix(p: number, o: boolean): Prefix[];
export declare function r_vec_Version(p: number, o: boolean): Version[];
export declare function r_vec_Version_2(p: number, o: boolean): Version[];
export declare function r_vec_broadcast_Producer(p: number, o: boolean): BroadcastProducer[];
export declare function r_vec_bytes(p: number, o: boolean): std.Bytes[];
export declare function r_vec_bytes_2(p: number, o: boolean): std.Bytes[];
export declare function r_vec_hang_health_Evidence(p: number, o: boolean): HangHealthEvidence[];
export declare function r_vec_mux_container_Frame(p: number, o: boolean): MuxContainerFrame[];
export declare function r_vec_mux_container_Frame_2(p: number, o: boolean): MuxContainerFrame[];
export declare function r_vec_mux_container_mp4_Chapter(p: number, o: boolean): MuxContainerMp4Chapter[];
export declare function r_vec_mux_container_ts_Descriptor(p: number, o: boolean): MuxContainerTsDescriptor[];
export declare function r_vec_stats_Failure(p: number, o: boolean): StatsFailure[];
export declare function r_vec_stats_RefusalKind(p: number, o: boolean): StatsRefusalKind[];
export declare function r_vec_stats_RouteClose(p: number, o: boolean): StatsRouteClose[];
export declare function r_vec_stats_RouteRefusal(p: number, o: boolean): StatsRouteRefusal[];
export declare function r_vec_stats_SessionEntry(p: number, o: boolean): StatsSessionEntry[];
export declare function r_vec_stats_TrafficEntry(p: number, o: boolean): StatsTrafficEntry[];
export declare function r_vec_stats_Withdrawal(p: number, o: boolean): StatsWithdrawal[];
export declare function r_vec_string(p: number, o: boolean): std.Str[];
export declare function r_vec_string_2(p: number, o: boolean): std.Str[];
export declare function r_vec_track_Range(p: number, o: boolean): TrackRange[];
export declare function r_vec_tuple_stats_Tier_stats_Activity(p: number, o: boolean): ([StatsTier, StatsActivity])[];
export declare function r_vec_tuple_stats_Tier_stats_Message_stats_Totals(p: number, o: boolean): ([StatsTier, StatsMessage, StatsTotals])[];
export declare function r_vec_tuple_stats_Tier_stats_Presence(p: number, o: boolean): ([StatsTier, StatsPresence])[];
export declare function r_vec_tuple_stats_Tier_stats_Role_stats_Traffic(p: number, o: boolean): ([StatsTier, StatsRole, StatsTraffic])[];
export declare function r_vec_tuple_string_Json(p: number, o: boolean): ([std.Str, Json])[];
export declare function r_vec_tuple_string_Json_2(p: number, o: boolean): ([std.Str, Json])[];
export declare function r_vec_tuple_string_hang_catalog_AudioConfig(p: number, o: boolean): ([std.Str, HangCatalogAudioConfig])[];
export declare function r_vec_tuple_string_hang_catalog_AudioConfig_2(p: number, o: boolean): ([std.Str, HangCatalogAudioConfig])[];
export declare function r_vec_tuple_string_hang_catalog_BinaryConfig(p: number, o: boolean): ([std.Str, HangCatalogBinaryConfig])[];
export declare function r_vec_tuple_string_hang_catalog_Include(p: number, o: boolean): ([std.Str, HangCatalogInclude])[];
export declare function r_vec_tuple_string_hang_catalog_JsonConfig(p: number, o: boolean): ([std.Str, HangCatalogJsonConfig])[];
export declare function r_vec_tuple_string_hang_catalog_TextConfig(p: number, o: boolean): ([std.Str, HangCatalogTextConfig])[];
export declare function r_vec_tuple_string_hang_catalog_VideoConfig(p: number, o: boolean): ([std.Str, HangCatalogVideoConfig])[];
export declare function r_vec_tuple_string_hang_catalog_VideoConfig_2(p: number, o: boolean): ([std.Str, HangCatalogVideoConfig])[];
export declare function r_vec_tuple_string_hang_echo_Rendition(p: number, o: boolean): ([std.Str, HangEchoRendition])[];
export declare function r_vec_tuple_string_hang_stats_Rendition(p: number, o: boolean): ([std.Str, HangStatsRendition])[];
export declare function r_vec_tuple_string_mux_container_ts_Track(p: number, o: boolean): ([std.Str, MuxContainerTsTrack])[];
export declare function r_vec_tuple_string_u64(p: number, o: boolean): ([std.Str, std.u64])[];
export declare function r_vec_tuple_u16_mux_container_ts_stats_Stream(p: number, o: boolean): ([number, MuxContainerTsStatsStream])[];
export declare function r_vec_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): ([number, ([number, MuxContainerTsSiEntry])[]])[];
export declare function r_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): ([number, MuxContainerTsSiEntry])[];
export declare function t0(f: () => std.Str, r$: number): void;
export declare function t1(f: (a0: std.RefMut<HangCatalog>) => void, p0: number): void;
export declare function t2(f: (a0: std.RefMut<HangCatalog_Extra>) => void, p0: number): void;
export declare function t3(f: (a0: std.RefMut<HangCatalogExt>) => void, p0: number): void;
export declare function t4(f: (a0: ClockInstant, a1: std.Ref<Waiter>) => std.Result<ClockInstant | undefined, std.Str>, p0: bigint, p1: number, p2: number, p3: number): number;
export declare function t_clock_Instant(p: number, v: ClockInstant): void;
export declare function t_option_clock_Instant(p: number, v: ClockInstant | undefined): void;
export declare function w_InvalidPrefix(p: number, v: InvalidPrefix): void;
export declare function w_SessionError(p: number, v: SessionError): void;
export declare function w_StreamError(p: number, v: StreamError): void;
export declare function w_TimeOverflow(p: number, v: TimeOverflow): void;
export declare function w_Timescale(p: number, v: Timescale): void;
export declare function w_Timestamp(p: number, v: Timestamp): void;
export declare function w_bandwidth_Rate(p: number, v: BandwidthRate): void;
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
export declare function w_clock_Elapsed(p: number, v: ClockElapsed): void;
export declare function w_clock_Instant(p: number, v: ClockInstant): void;
export declare function w_clock_Wall(p: number, v: ClockWall): void;
export declare function w_datagram_Datagram(p: number, v: DatagramDatagram, share?: boolean): void;
export declare function w_frame_Frame(p: number, v: FrameFrame, share?: boolean): void;
export declare function w_frame_Info(p: number, v: FrameInfo): void;
export declare function w_group_Info(p: number, v: GroupInfo): void;
export declare function w_hang_catalog_AAC(p: number, v: HangCatalogAac): void;
export declare function w_hang_catalog_AV1(p: number, v: HangCatalogAv1): void;
export declare function w_hang_catalog_AudioCodec(p: number, v: HangCatalogAudioCodec): void;
export declare function w_hang_catalog_AudioLayout(p: number, v: HangCatalogAudioLayout): void;
export declare function w_hang_catalog_Chromaticity(p: number, v: HangCatalogChromaticity): void;
export declare function w_hang_catalog_Clock(p: number, v: HangCatalogClock): void;
export declare function w_hang_catalog_ContentLight(p: number, v: HangCatalogContentLight): void;
export declare function w_hang_catalog_Display(p: number, v: HangCatalogDisplay): void;
export declare function w_hang_catalog_H264(p: number, v: HangCatalogH264): void;
export declare function w_hang_catalog_H265(p: number, v: HangCatalogH265): void;
export declare function w_hang_catalog_Mastering(p: number, v: HangCatalogMastering): void;
export declare function w_hang_catalog_Mode(p: number, v: HangCatalogMode): void;
export declare function w_hang_catalog_Priorities(p: number, v: HangCatalogPriorities): void;
export declare function w_hang_catalog_Stereo(p: number, v: HangCatalogStereo): void;
export declare function w_hang_catalog_TextFormat(p: number, v: HangCatalogTextFormat): void;
export declare function w_hang_catalog_TextRole(p: number, v: HangCatalogTextRole): void;
export declare function w_hang_catalog_VP9(p: number, v: HangCatalogVp9): void;
export declare function w_hang_catalog_VideoCodec(p: number, v: HangCatalogVideoCodec): void;
export declare function w_hang_container_Frame(p: number, v: HangContainerFrame, share?: boolean): void;
export declare function w_hang_health_Limits_duration(p: number, v: HangHealthLimitsDuration): void;
export declare function w_hang_health_Limits_f64(p: number, v: HangHealthLimitsF64): void;
export declare function w_mux_catalog_msf_Error(p: number, v: MuxCatalogMsfError): void;
export declare function w_mux_codec_aac_adts_Error(p: number, v: MuxCodecAacAdtsError): void;
export declare function w_mux_codec_flac_Config(p: number, v: MuxCodecFlacConfig): void;
export declare function w_mux_codec_h264_Sps(p: number, v: MuxCodecH264Sps): void;
export declare function w_mux_codec_legacy_Error(p: number, v: MuxCodecLegacyError): void;
export declare function w_mux_codec_opus_Error(p: number, v: MuxCodecOpusError): void;
export declare function w_mux_codec_opus_Mapping(p: number, v: MuxCodecOpusMapping): void;
export declare function w_mux_container_Delay(p: number, v: MuxContainerDelay): void;
export declare function w_mux_container_Frame(p: number, v: MuxContainerFrame, share?: boolean): void;
export declare function w_mux_container_Playout(p: number, v: MuxContainerPlayout): void;
export declare function w_mux_container_ReorderError(p: number, v: MuxContainerReorderError): void;
export declare function w_mux_container_TimestampRewind(p: number, v: MuxContainerTimestampRewind): void;
export declare function w_mux_container_cts_Wire(p: number, v: MuxContainerCtsWire): void;
export declare function w_mux_container_fmp4_Chunk(p: number, v: MuxContainerFmp4Chunk, share?: boolean): void;
export declare function w_mux_container_fmp4_Fragment(p: number, v: MuxContainerFmp4Fragment, share?: boolean): void;
export declare function w_mux_container_legacy_Wire(p: number, v: MuxContainerLegacyWire): void;
export declare function w_mux_container_loc_Wire(p: number, v: MuxContainerLocWire): void;
export declare function w_mux_container_mp4_Chapter(p: number, v: MuxContainerMp4Chapter): void;
export declare function w_mux_container_raw_Wire(p: number, v: MuxContainerRawWire): void;
export declare function w_mux_container_ts_Descriptor(p: number, v: MuxContainerTsDescriptor, share?: boolean): void;
export declare function w_mux_container_ts_Step(p: number, v: MuxContainerTsStep): void;
export declare function w_mux_import_Format(p: number, v: MuxImportFormat): void;
export declare function w_mux_rate_Target(p: number, v: MuxRateTarget): void;
export declare function w_option_Timescale(p: number, v: Timescale | undefined): void;
export declare function w_option_Timestamp(p: number, v: Timestamp | undefined): void;
export declare function w_option_bandwidth_Rate(p: number, v: BandwidthRate | undefined): void;
export declare function w_option_bool(p: number, v: boolean | undefined): void;
export declare function w_option_clock_Instant(p: number, v: ClockInstant | undefined): void;
export declare function w_option_clock_Wall(p: number, v: ClockWall | undefined): void;
export declare function w_option_duration(p: number, v: std.Duration | undefined): void;
export declare function w_option_f64(p: number, v: std.f64 | undefined): void;
export declare function w_option_hang_catalog_AudioLayout(p: number, v: HangCatalogAudioLayout | undefined): void;
export declare function w_option_hang_catalog_Clock(p: number, v: HangCatalogClock | undefined): void;
export declare function w_option_hang_catalog_ColorRange(p: number, v: HangCatalogColorRange | undefined): void;
export declare function w_option_hang_catalog_ContentLight(p: number, v: HangCatalogContentLight | undefined): void;
export declare function w_option_hang_catalog_Display(p: number, v: HangCatalogDisplay | undefined): void;
export declare function w_option_hang_catalog_Mastering(p: number, v: HangCatalogMastering | undefined): void;
export declare function w_option_hang_catalog_Stereo(p: number, v: HangCatalogStereo | undefined): void;
export declare function w_option_hang_catalog_VideoCodec(p: number, v: HangCatalogVideoCodec | undefined): void;
export declare function w_option_i64(p: number, v: std.i64 | undefined): void;
export declare function w_option_mux_codec_opus_Mapping(p: number, v: MuxCodecOpusMapping | undefined): void;
export declare function w_option_non_zero_u64(p: number, v: std.NonZero<std.u64> | undefined): void;
export declare function w_option_u16(p: number, v: number | undefined): void;
export declare function w_option_u32(p: number, v: number | undefined): void;
export declare function w_option_u64(p: number, v: std.u64 | undefined): void;
export declare function w_option_u8(p: number, v: number | undefined): void;
export declare function w_option_usize(p: number, v: number | undefined): void;
export declare function w_origin_Cost(p: number, v: OriginCost): void;
export declare function w_origin_Priority(p: number, v: OriginPriority): void;
export declare function w_range_u64(p: number, v: {
    start: std.u64;
    end: std.u64;
}): void;
export declare function w_setup_Token(p: number, v: SetupToken): void;
export declare function w_stats_Activity(p: number, v: StatsActivity): void;
export declare function w_stats_Content(p: number, v: StatsContent): void;
export declare function w_stats_Failures(p: number, v: StatsFailures): void;
export declare function w_stats_Presence(p: number, v: StatsPresence): void;
export declare function w_stats_Refusals(p: number, v: StatsRefusals): void;
export declare function w_stats_RouteCloses(p: number, v: StatsRouteCloses): void;
export declare function w_stats_RouteRefusals(p: number, v: StatsRouteRefusals): void;
export declare function w_stats_Routes(p: number, v: StatsRoutes): void;
export declare function w_stats_Totals(p: number, v: StatsTotals): void;
export declare function w_stats_Traffic(p: number, v: StatsTraffic): void;
export declare function w_stats_Withdrawals(p: number, v: StatsWithdrawals): void;
export declare function w_track_Position(p: number, v: TrackPosition): void;
export declare function w_track_Range(p: number, v: TrackRange): void;
export declare function w_track_Start(p: number, v: TrackStart): void;
export declare function w_transport_Limits(p: number, v: TransportLimits): void;
export declare function w_transport_LimitsError(p: number, v: TransportLimitsError): void;
export declare function w_transport_ReceiveWindow(p: number, v: TransportReceiveWindow): void;
export declare function w_transport_memory_Error(p: number, v: TransportMemoryError): void;
export declare function w_tuple_string_Json(p: number, v: [std.Str, Json]): void;
export declare function w_tuple_string_hang_catalog_AudioConfig(p: number, v: [std.Str, HangCatalogAudioConfig]): void;
export declare function w_tuple_string_hang_catalog_BinaryConfig(p: number, v: [std.Str, HangCatalogBinaryConfig]): void;
export declare function w_tuple_string_hang_catalog_Include(p: number, v: [std.Str, HangCatalogInclude]): void;
export declare function w_tuple_string_hang_catalog_JsonConfig(p: number, v: [std.Str, HangCatalogJsonConfig]): void;
export declare function w_tuple_string_hang_catalog_TextConfig(p: number, v: [std.Str, HangCatalogTextConfig]): void;
export declare function w_tuple_string_hang_catalog_VideoConfig(p: number, v: [std.Str, HangCatalogVideoConfig]): void;
export declare function w_tuple_string_hang_echo_Rendition(p: number, v: [std.Str, HangEchoRendition]): void;
export declare function w_tuple_string_hang_stats_Rendition(p: number, v: [std.Str, HangStatsRendition]): void;
export declare function w_tuple_string_mux_container_ts_Track(p: number, v: [std.Str, MuxContainerTsTrack]): void;
export declare function w_tuple_string_u64(p: number, v: [std.Str, std.u64]): void;
export declare function w_tuple_u16_mux_container_ts_stats_Stream(p: number, v: [number, MuxContainerTsStatsStream]): void;
export declare function w_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: [number, ([number, MuxContainerTsSiEntry])[]]): void;
export declare function w_tuple_u8_mux_container_ts_SiEntry(p: number, v: [number, MuxContainerTsSiEntry]): void;
export declare function w_vec_Timestamp(p: number, v: Timestamp[]): void;
export declare function w_vec_broadcast_Producer(p: number, v: BroadcastProducer[]): void;
export declare function w_vec_bytes(p: number, v: std.Bytes[]): void;
export declare function w_vec_bytes_2(p: number, v: std.Bytes[]): void;
export declare function w_vec_hang_health_Evidence(p: number, v: HangHealthEvidence[]): void;
export declare function w_vec_mux_container_Frame(p: number, v: MuxContainerFrame[]): void;
export declare function w_vec_mux_container_Frame_2(p: number, v: MuxContainerFrame[]): void;
export declare function w_vec_mux_container_mp4_Chapter(p: number, v: MuxContainerMp4Chapter[]): void;
export declare function w_vec_mux_container_ts_Descriptor(p: number, v: MuxContainerTsDescriptor[]): void;
export declare function w_vec_stats_SessionEntry(p: number, v: StatsSessionEntry[]): void;
export declare function w_vec_stats_TrafficEntry(p: number, v: StatsTrafficEntry[]): void;
export declare function w_vec_track_Range(p: number, v: TrackRange[]): void;
export declare function w_vec_tuple_string_Json(p: number, v: ([std.Str, Json])[]): void;
export declare function w_vec_tuple_string_hang_catalog_AudioConfig(p: number, v: ([std.Str, HangCatalogAudioConfig])[]): void;
export declare function w_vec_tuple_string_hang_catalog_BinaryConfig(p: number, v: ([std.Str, HangCatalogBinaryConfig])[]): void;
export declare function w_vec_tuple_string_hang_catalog_Include(p: number, v: ([std.Str, HangCatalogInclude])[]): void;
export declare function w_vec_tuple_string_hang_catalog_JsonConfig(p: number, v: ([std.Str, HangCatalogJsonConfig])[]): void;
export declare function w_vec_tuple_string_hang_catalog_TextConfig(p: number, v: ([std.Str, HangCatalogTextConfig])[]): void;
export declare function w_vec_tuple_string_hang_catalog_VideoConfig(p: number, v: ([std.Str, HangCatalogVideoConfig])[]): void;
export declare function w_vec_tuple_string_hang_echo_Rendition(p: number, v: ([std.Str, HangEchoRendition])[]): void;
export declare function w_vec_tuple_string_hang_stats_Rendition(p: number, v: ([std.Str, HangStatsRendition])[]): void;
export declare function w_vec_tuple_string_mux_container_ts_Track(p: number, v: ([std.Str, MuxContainerTsTrack])[]): void;
export declare function w_vec_tuple_string_u64(p: number, v: ([std.Str, std.u64])[]): void;
export declare function w_vec_tuple_u16_mux_container_ts_stats_Stream(p: number, v: ([number, MuxContainerTsStatsStream])[]): void;
export declare function w_vec_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: ([number, ([number, MuxContainerTsSiEntry])[]])[]): void;
export declare function w_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: ([number, MuxContainerTsSiEntry])[]): void;
export declare const imports: {
    moq_web_i_fn_0: (r$: number, data: number) => void;
    moq_web_i_fn_1: (data: number, p0: number) => void;
    moq_web_i_fn_2: (data: number, p0: number) => void;
    moq_web_i_fn_3: (data: number, p0: number) => void;
    moq_web_i_fn_4: (data: number, p0: bigint, p1: number, p2: number, p3: number) => number;
};

// host.ts
export declare const imports: Record<string, Record<string, (...args: never[]) => unknown>>;

// index.ts
import * as rt from "./rt.ts";
import * as std from "@rust2/std";
import type { BandwidthLimit } from "./BandwidthLimit.ts";
import type { ClockElapsed } from "./ClockElapsed.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockInterval } from "./ClockInterval.ts";
import type { ClockRng } from "./ClockRng.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { DecodeError } from "./DecodeError.ts";
import type { EncodeError } from "./EncodeError.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
import type { HangCatalogEcho } from "./HangCatalogEcho.ts";
import type { HangCatalogInclude } from "./HangCatalogInclude.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogPriorities } from "./HangCatalogPriorities.ts";
import type { HangCatalogProjection } from "./HangCatalogProjection.ts";
import type { HangCatalogStats } from "./HangCatalogStats.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangEchoArrival } from "./HangEchoArrival.ts";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { Identity } from "./Identity.ts";
import type { Json } from "./Json.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxCodecAnnexbError } from "./MuxCodecAnnexbError.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerMp4Chapter } from "./MuxContainerMp4Chapter.ts";
import type { MuxContainerMp4Finish } from "./MuxContainerMp4Finish.ts";
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsPassthroughTrack } from "./MuxContainerTsPassthroughTrack.ts";
import type { MuxContainerTsPesPacket } from "./MuxContainerTsPesPacket.ts";
import type { MuxContainerTsProgram } from "./MuxContainerTsProgram.ts";
import type { MuxContainerTsSiEntry } from "./MuxContainerTsSiEntry.ts";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
import type { MuxContainerTsTrack } from "./MuxContainerTsTrack.ts";
import type { MuxContainerTsVerbatim } from "./MuxContainerTsVerbatim.ts";
import type { MuxError } from "./MuxError.ts";
import type { Path } from "./Path.ts";
import type { PathRelative } from "./PathRelative.ts";
import type { StatsSessionEntry } from "./StatsSessionEntry.ts";
import type { StatsTrafficEntry } from "./StatsTrafficEntry.ts";
import type { Timescale } from "./Timescale.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackRange } from "./TrackRange.ts";
import type { TransportMemoryConfig } from "./TransportMemoryConfig.ts";
import type { TransportMemorySession } from "./TransportMemorySession.ts";
import type { Waiter } from "./Waiter.ts";
export declare function load(source?: rt.Source): Promise<void>;
export declare function unload(): void;
export declare const PATH_MAX_PARTS: number;
export declare const PATH_MAX_BYTES: number;
export declare const SETUP_TOKEN_OUT_OF_BAND: std.u64;
export declare const TRANSPORT_MIN_RECEIVE_WINDOW: std.u64;
export declare const TRANSPORT_SETUP_RECEIVE_WINDOW: std.u64;
export declare const HANG_CATALOG_MAX_SAFE_INTEGER: std.u64;
export declare function IMPLEMENTATION(): std.Str;
export declare function ALPNS(): std.Str[];
export declare function clockNow(): ClockInstant;
export declare function clockWall(): ClockWall;
export declare function clockOrigin(): [ClockInstant, ClockWall];
export declare function clockRng(): ClockRng;
export declare function clockSeed(): std.u64;
export declare function clockHostTime(): void;
export declare function clockDrive(poll: (a0: ClockInstant, a1: std.Ref<Waiter>) => std.Result<ClockInstant | undefined, std.Str>): std.Call<std.Str>;
export declare function clockInterval(period: std.Duration): ClockInterval;
export declare function clockIntervalAt(start: ClockInstant, period: std.Duration): ClockInterval;
export declare function clockSleep(duration: std.Duration): std.Call<void>;
export declare function clockSleepUntil(at: ClockInstant): std.Call<void>;
export declare function clockTimeout<T>(duration: std.Duration, future: Promise<T>): std.Call<std.Result<T, ClockElapsed>>;
export declare function clockTimeoutAt<T>(deadline: ClockInstant, future: Promise<T>): std.Call<std.Result<T, ClockElapsed>>;
export declare function pathEscape(content: std.StrRef): std.Str;
export declare function pathUnescape(segment: std.StrRef): std.Str;
export declare function SERVER_DEFAULT_TIMEOUT(): std.Duration;
export declare function varintDecodeQuic(r: std.Place<std.Bytes>): std.Result<std.u64, DecodeError>;
export declare function varintEncodeQuic(value: std.u64, w: std.Place<Uint8Array>): std.Result<undefined, EncodeError>;
export declare function CACHE_DEFAULT_EXPIRY(): std.Duration;
export declare function HANG_ECHO_SUFFIX(): std.Str;
export declare function HANG_ECHO_TRACK(): std.Str;
export declare function hangEchoIsEcho(path: std.Ref<Path>): boolean;
export declare function HANG_CATALOG_PRIORITY(): HangCatalogPriorities;
export declare function HANG_CONTAINER_MAX_AGE(): std.Duration;
export declare function HANG_CONTAINER_TIMESCALE(): Timescale;
export declare function hangContainerTrackInfo(priority: number): TrackInfo;
export declare function MUX_CONTAINER_DELAY_MAX(): std.Duration;
export declare function MUX_RATE_RETRY(): std.Duration;
export declare function transportMemoryPair(config: TransportMemoryConfig): [TransportMemorySession, TransportMemorySession];
export declare function muxCodecAacConfig(init: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogAudioConfig, MuxError>;
export declare function MUX_CODEC_ANNEXB_START_CODE(): std.Bytes;
export declare function muxCodecAnnexbFromLengthPrefixed(payload: Uint8Array | std.Bytes | std.ReadonlyBytes, lengthSize: number, prefix: Uint8Array | std.Bytes | undefined): std.Result<std.Bytes, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbBuildPrefix(nals: readonly std.Bytes[] | std.Slice<std.Tagged<std.Bytes, "Bytes">>): std.Bytes;
export declare function muxCodecAnnexbLengthPrefixedToAnnexb(data: Uint8Array | std.Bytes | std.ReadonlyBytes, lengthSize: number, out: std.Place<Uint8Array>): std.Result<undefined, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbAfterStartCode(b: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<number | undefined, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbFindStartCode(b: Uint8Array | std.Bytes | std.ReadonlyBytes): [number, number] | undefined;
export declare function muxCodecFlacConfig(init: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogAudioConfig, MuxError>;
export declare function muxCodecH264Config(buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogVideoConfig, MuxError>;
export declare function muxCodecH265Config(buf: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogVideoConfig, MuxError>;
export declare function muxCodecMp3Config(init: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogAudioConfig, MuxError>;
export declare function MUX_CODEC_OPUS_WARMUP(): std.Duration;
export declare function muxCodecOpusPacketSamples(packet: Uint8Array | std.Bytes | std.ReadonlyBytes): number | undefined;
export declare function muxCodecOpusConfig(init: Uint8Array | std.Bytes | std.ReadonlyBytes): std.Result<HangCatalogAudioConfig, MuxError>;
export declare function muxContainerMp4Repair(file: std.Reader, chapters: readonly std.DeepReadonly<MuxContainerMp4Chapter>[] | std.Slice<std.Tagged<std.DeepReadonly<MuxContainerMp4Chapter>, "moq_mux_container_mp4_Chapter">>): std.Result<MuxContainerMp4Finish | undefined, MuxError>;
export declare function jsonMapTupleStringJsonIntoRef(value: ([std.Str, Json])[]): std.OwnedRef<std.Tagged<([std.Str, Json])[], "moq_json_map_tuple_string_Json">>;
export declare function jsonMapTupleStringJsonCloneRef(self: std.Ref<std.Tagged<([std.Str, Json])[], "moq_json_map_tuple_string_Json">>): ([std.Str, Json])[];
export declare function mapTupleStringHangCatalogAudioConfigIntoRef(value: ([std.Str, HangCatalogAudioConfig])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogAudioConfig])[], "moq_map_tuple_string_hang_catalog_AudioConfig">>;
export declare function mapTupleStringHangCatalogAudioConfigCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogAudioConfig])[], "moq_map_tuple_string_hang_catalog_AudioConfig">>): ([std.Str, HangCatalogAudioConfig])[];
export declare function mapTupleStringHangCatalogBinaryConfigIntoRef(value: ([std.Str, HangCatalogBinaryConfig])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogBinaryConfig])[], "moq_map_tuple_string_hang_catalog_BinaryConfig">>;
export declare function mapTupleStringHangCatalogBinaryConfigCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogBinaryConfig])[], "moq_map_tuple_string_hang_catalog_BinaryConfig">>): ([std.Str, HangCatalogBinaryConfig])[];
export declare function mapTupleStringHangCatalogIncludeIntoRef(value: ([std.Str, HangCatalogInclude])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogInclude])[], "moq_map_tuple_string_hang_catalog_Include">>;
export declare function mapTupleStringHangCatalogIncludeCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogInclude])[], "moq_map_tuple_string_hang_catalog_Include">>): ([std.Str, HangCatalogInclude])[];
export declare function mapTupleStringHangCatalogJsonConfigIntoRef(value: ([std.Str, HangCatalogJsonConfig])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogJsonConfig])[], "moq_map_tuple_string_hang_catalog_JsonConfig">>;
export declare function mapTupleStringHangCatalogJsonConfigCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogJsonConfig])[], "moq_map_tuple_string_hang_catalog_JsonConfig">>): ([std.Str, HangCatalogJsonConfig])[];
export declare function mapTupleStringHangCatalogTextConfigIntoRef(value: ([std.Str, HangCatalogTextConfig])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogTextConfig])[], "moq_map_tuple_string_hang_catalog_TextConfig">>;
export declare function mapTupleStringHangCatalogTextConfigCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogTextConfig])[], "moq_map_tuple_string_hang_catalog_TextConfig">>): ([std.Str, HangCatalogTextConfig])[];
export declare function mapTupleStringHangCatalogVideoConfigIntoRef(value: ([std.Str, HangCatalogVideoConfig])[]): std.OwnedRef<std.Tagged<([std.Str, HangCatalogVideoConfig])[], "moq_map_tuple_string_hang_catalog_VideoConfig">>;
export declare function mapTupleStringHangCatalogVideoConfigCloneRef(self: std.Ref<std.Tagged<([std.Str, HangCatalogVideoConfig])[], "moq_map_tuple_string_hang_catalog_VideoConfig">>): ([std.Str, HangCatalogVideoConfig])[];
export declare function mapTupleStringHangEchoRenditionIntoRef(value: ([std.Str, HangEchoRendition])[]): std.OwnedRef<std.Tagged<([std.Str, HangEchoRendition])[], "moq_map_tuple_string_hang_echo_Rendition">>;
export declare function mapTupleStringHangEchoRenditionCloneRef(self: std.Ref<std.Tagged<([std.Str, HangEchoRendition])[], "moq_map_tuple_string_hang_echo_Rendition">>): ([std.Str, HangEchoRendition])[];
export declare function mapTupleStringHangStatsRenditionIntoRef(value: ([std.Str, HangStatsRendition])[]): std.OwnedRef<std.Tagged<([std.Str, HangStatsRendition])[], "moq_map_tuple_string_hang_stats_Rendition">>;
export declare function mapTupleStringHangStatsRenditionCloneRef(self: std.Ref<std.Tagged<([std.Str, HangStatsRendition])[], "moq_map_tuple_string_hang_stats_Rendition">>): ([std.Str, HangStatsRendition])[];
export declare function mapTupleStringMuxContainerTsTrackIntoRef(value: ([std.Str, MuxContainerTsTrack])[]): std.OwnedRef<std.Tagged<([std.Str, MuxContainerTsTrack])[], "moq_map_tuple_string_mux_container_ts_Track">>;
export declare function mapTupleStringMuxContainerTsTrackCloneRef(self: std.Ref<std.Tagged<([std.Str, MuxContainerTsTrack])[], "moq_map_tuple_string_mux_container_ts_Track">>): ([std.Str, MuxContainerTsTrack])[];
export declare function mapTupleStringU64AsRef(value: ([std.Str, std.u64])[]): std.OwnedRef<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>;
export declare function mapTupleStringU64CloneRef(self: std.Ref<std.Tagged<([std.Str, std.u64])[], "moq_map_tuple_string_u64">>): ([std.Str, std.u64])[];
export declare function mapTupleU16MapTupleU8MuxContainerTsSiEntryIntoRef(value: ([number, ([number, MuxContainerTsSiEntry])[]])[]): std.OwnedRef<std.Tagged<([number, ([number, MuxContainerTsSiEntry])[]])[], "moq_map_tuple_u16_map_tuple_u8_mux_container_ts_SiEntry">>;
export declare function mapTupleU16MapTupleU8MuxContainerTsSiEntryCloneRef(self: std.Ref<std.Tagged<([number, ([number, MuxContainerTsSiEntry])[]])[], "moq_map_tuple_u16_map_tuple_u8_mux_container_ts_SiEntry">>): ([number, ([number, MuxContainerTsSiEntry])[]])[];
export declare function mapTupleU16MuxContainerTsStatsStreamIntoRef(value: ([number, MuxContainerTsStatsStream])[]): std.OwnedRef<std.Tagged<([number, MuxContainerTsStatsStream])[], "moq_map_tuple_u16_mux_container_ts_stats_Stream">>;
export declare function mapTupleU16MuxContainerTsStatsStreamCloneRef(self: std.Ref<std.Tagged<([number, MuxContainerTsStatsStream])[], "moq_map_tuple_u16_mux_container_ts_stats_Stream">>): ([number, MuxContainerTsStatsStream])[];
export declare function optionIdentityIntoRef(value: Identity | undefined): std.OwnedRef<std.Tagged<Identity | undefined, "moq_option_Identity">>;
export declare function optionIdentityIntoMut(value: Identity | undefined): std.OwnedRefMut<std.Tagged<Identity | undefined, "moq_option_Identity">>;
export declare function optionIdentityCloneRef(self: std.Ref<std.Tagged<Identity | undefined, "moq_option_Identity">>): Identity | undefined;
export declare function optionBandwidthLimitIntoRef(value: BandwidthLimit | undefined): std.OwnedRef<std.Tagged<BandwidthLimit | undefined, "moq_option_bandwidth_Limit">>;
export declare function optionBandwidthLimitIntoMut(value: BandwidthLimit | undefined): std.OwnedRefMut<std.Tagged<BandwidthLimit | undefined, "moq_option_bandwidth_Limit">>;
export declare function optionBandwidthLimitCloneRef(self: std.Ref<std.Tagged<BandwidthLimit | undefined, "moq_option_bandwidth_Limit">>): BandwidthLimit | undefined;
export declare function optionBytesAsRef(value: Uint8Array | std.Bytes | undefined): std.OwnedRef<std.Tagged<std.Bytes | undefined, "moq_option_bytes">>;
export declare function optionBytesAsMut(value: Uint8Array | std.Bytes | undefined): std.OwnedRefMut<std.Tagged<std.Bytes | undefined, "moq_option_bytes">>;
export declare function optionBytesCloneRef(self: std.Ref<std.Tagged<std.Bytes | undefined, "moq_option_bytes">>): std.Bytes | undefined;
export declare function optionHangCatalogAudioLayoutAsRef(value: HangCatalogAudioLayout | undefined): std.OwnedRef<std.Tagged<HangCatalogAudioLayout | undefined, "moq_option_hang_catalog_AudioLayout">>;
export declare function optionHangCatalogAudioLayoutAsMut(value: HangCatalogAudioLayout | undefined): std.OwnedRefMut<std.Tagged<HangCatalogAudioLayout | undefined, "moq_option_hang_catalog_AudioLayout">>;
export declare function optionHangCatalogAudioLayoutCloneRef(self: std.Ref<std.Tagged<HangCatalogAudioLayout | undefined, "moq_option_hang_catalog_AudioLayout">>): HangCatalogAudioLayout | undefined;
export declare function optionHangCatalogColorIntoRef(value: HangCatalogColor | undefined): std.OwnedRef<std.Tagged<HangCatalogColor | undefined, "moq_option_hang_catalog_Color">>;
export declare function optionHangCatalogColorIntoMut(value: HangCatalogColor | undefined): std.OwnedRefMut<std.Tagged<HangCatalogColor | undefined, "moq_option_hang_catalog_Color">>;
export declare function optionHangCatalogColorCloneRef(self: std.Ref<std.Tagged<HangCatalogColor | undefined, "moq_option_hang_catalog_Color">>): HangCatalogColor | undefined;
export declare function optionHangCatalogDisplayAsRef(value: HangCatalogDisplay | undefined): std.OwnedRef<std.Tagged<HangCatalogDisplay | undefined, "moq_option_hang_catalog_Display">>;
export declare function optionHangCatalogDisplayAsMut(value: HangCatalogDisplay | undefined): std.OwnedRefMut<std.Tagged<HangCatalogDisplay | undefined, "moq_option_hang_catalog_Display">>;
export declare function optionHangCatalogDisplayCloneRef(self: std.Ref<std.Tagged<HangCatalogDisplay | undefined, "moq_option_hang_catalog_Display">>): HangCatalogDisplay | undefined;
export declare function optionHangCatalogEchoIntoRef(value: HangCatalogEcho | undefined): std.OwnedRef<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>;
export declare function optionHangCatalogEchoIntoMut(value: HangCatalogEcho | undefined): std.OwnedRefMut<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>;
export declare function optionHangCatalogEchoCloneRef(self: std.Ref<std.Tagged<HangCatalogEcho | undefined, "moq_option_hang_catalog_Echo">>): HangCatalogEcho | undefined;
export declare function optionHangCatalogProjectionIntoRef(value: HangCatalogProjection | undefined): std.OwnedRef<std.Tagged<HangCatalogProjection | undefined, "moq_option_hang_catalog_Projection">>;
export declare function optionHangCatalogProjectionIntoMut(value: HangCatalogProjection | undefined): std.OwnedRefMut<std.Tagged<HangCatalogProjection | undefined, "moq_option_hang_catalog_Projection">>;
export declare function optionHangCatalogProjectionCloneRef(self: std.Ref<std.Tagged<HangCatalogProjection | undefined, "moq_option_hang_catalog_Projection">>): HangCatalogProjection | undefined;
export declare function optionHangCatalogStatsIntoRef(value: HangCatalogStats | undefined): std.OwnedRef<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>;
export declare function optionHangCatalogStatsIntoMut(value: HangCatalogStats | undefined): std.OwnedRefMut<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>;
export declare function optionHangCatalogStatsCloneRef(self: std.Ref<std.Tagged<HangCatalogStats | undefined, "moq_option_hang_catalog_Stats">>): HangCatalogStats | undefined;
export declare function optionHangCatalogStereoAsRef(value: HangCatalogStereo | undefined): std.OwnedRef<std.Tagged<HangCatalogStereo | undefined, "moq_option_hang_catalog_Stereo">>;
export declare function optionHangCatalogStereoAsMut(value: HangCatalogStereo | undefined): std.OwnedRefMut<std.Tagged<HangCatalogStereo | undefined, "moq_option_hang_catalog_Stereo">>;
export declare function optionHangCatalogStereoCloneRef(self: std.Ref<std.Tagged<HangCatalogStereo | undefined, "moq_option_hang_catalog_Stereo">>): HangCatalogStereo | undefined;
export declare function optionHangCatalogVideoCodecAsRef(value: HangCatalogVideoCodec | undefined): std.OwnedRef<std.Tagged<HangCatalogVideoCodec | undefined, "moq_option_hang_catalog_VideoCodec">>;
export declare function optionHangCatalogVideoCodecAsMut(value: HangCatalogVideoCodec | undefined): std.OwnedRefMut<std.Tagged<HangCatalogVideoCodec | undefined, "moq_option_hang_catalog_VideoCodec">>;
export declare function optionHangCatalogVideoCodecCloneRef(self: std.Ref<std.Tagged<HangCatalogVideoCodec | undefined, "moq_option_hang_catalog_VideoCodec">>): HangCatalogVideoCodec | undefined;
export declare function optionHangEchoArrivalIntoRef(value: HangEchoArrival | undefined): std.OwnedRef<std.Tagged<HangEchoArrival | undefined, "moq_option_hang_echo_Arrival">>;
export declare function optionHangEchoArrivalIntoMut(value: HangEchoArrival | undefined): std.OwnedRefMut<std.Tagged<HangEchoArrival | undefined, "moq_option_hang_echo_Arrival">>;
export declare function optionHangEchoArrivalCloneRef(self: std.Ref<std.Tagged<HangEchoArrival | undefined, "moq_option_hang_echo_Arrival">>): HangEchoArrival | undefined;
export declare function optionMuxCatalogTimebaseIntoRef(value: MuxCatalogTimebase | undefined): std.OwnedRef<std.Tagged<MuxCatalogTimebase | undefined, "moq_option_mux_catalog_Timebase">>;
export declare function optionMuxCatalogTimebaseIntoMut(value: MuxCatalogTimebase | undefined): std.OwnedRefMut<std.Tagged<MuxCatalogTimebase | undefined, "moq_option_mux_catalog_Timebase">>;
export declare function optionMuxCatalogTimebaseCloneRef(self: std.Ref<std.Tagged<MuxCatalogTimebase | undefined, "moq_option_mux_catalog_Timebase">>): MuxCatalogTimebase | undefined;
export declare function optionMuxCatalogTimebaseExtIntoRef(value: MuxCatalogTimebaseExt | undefined): std.OwnedRef<std.Tagged<MuxCatalogTimebaseExt | undefined, "moq_option_mux_catalog_Timebase_Ext">>;
export declare function optionMuxCatalogTimebaseExtIntoMut(value: MuxCatalogTimebaseExt | undefined): std.OwnedRefMut<std.Tagged<MuxCatalogTimebaseExt | undefined, "moq_option_mux_catalog_Timebase_Ext">>;
export declare function optionMuxCatalogTimebaseExtCloneRef(self: std.Ref<std.Tagged<MuxCatalogTimebaseExt | undefined, "moq_option_mux_catalog_Timebase_Ext">>): MuxCatalogTimebaseExt | undefined;
export declare function optionMuxCatalogTimebaseExtraIntoRef(value: MuxCatalogTimebaseExtra | undefined): std.OwnedRef<std.Tagged<MuxCatalogTimebaseExtra | undefined, "moq_option_mux_catalog_Timebase_Extra">>;
export declare function optionMuxCatalogTimebaseExtraIntoMut(value: MuxCatalogTimebaseExtra | undefined): std.OwnedRefMut<std.Tagged<MuxCatalogTimebaseExtra | undefined, "moq_option_mux_catalog_Timebase_Extra">>;
export declare function optionMuxCatalogTimebaseExtraCloneRef(self: std.Ref<std.Tagged<MuxCatalogTimebaseExtra | undefined, "moq_option_mux_catalog_Timebase_Extra">>): MuxCatalogTimebaseExtra | undefined;
export declare function optionMuxContainerTsPassthroughTrackIntoRef(value: MuxContainerTsPassthroughTrack | undefined): std.OwnedRef<std.Tagged<MuxContainerTsPassthroughTrack | undefined, "moq_option_mux_container_ts_PassthroughTrack">>;
export declare function optionMuxContainerTsPassthroughTrackIntoMut(value: MuxContainerTsPassthroughTrack | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsPassthroughTrack | undefined, "moq_option_mux_container_ts_PassthroughTrack">>;
export declare function optionMuxContainerTsPassthroughTrackCloneRef(self: std.Ref<std.Tagged<MuxContainerTsPassthroughTrack | undefined, "moq_option_mux_container_ts_PassthroughTrack">>): MuxContainerTsPassthroughTrack | undefined;
export declare function optionMuxContainerTsPesPacketIntoRef(value: MuxContainerTsPesPacket | undefined): std.OwnedRef<std.Tagged<MuxContainerTsPesPacket | undefined, "moq_option_mux_container_ts_PesPacket">>;
export declare function optionMuxContainerTsPesPacketIntoMut(value: MuxContainerTsPesPacket | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsPesPacket | undefined, "moq_option_mux_container_ts_PesPacket">>;
export declare function optionMuxContainerTsPesPacketCloneRef(self: std.Ref<std.Tagged<MuxContainerTsPesPacket | undefined, "moq_option_mux_container_ts_PesPacket">>): MuxContainerTsPesPacket | undefined;
export declare function optionMuxContainerTsProgramIntoRef(value: MuxContainerTsProgram | undefined): std.OwnedRef<std.Tagged<MuxContainerTsProgram | undefined, "moq_option_mux_container_ts_Program">>;
export declare function optionMuxContainerTsProgramIntoMut(value: MuxContainerTsProgram | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsProgram | undefined, "moq_option_mux_container_ts_Program">>;
export declare function optionMuxContainerTsProgramCloneRef(self: std.Ref<std.Tagged<MuxContainerTsProgram | undefined, "moq_option_mux_container_ts_Program">>): MuxContainerTsProgram | undefined;
export declare function optionMuxContainerTsVerbatimIntoRef(value: MuxContainerTsVerbatim | undefined): std.OwnedRef<std.Tagged<MuxContainerTsVerbatim | undefined, "moq_option_mux_container_ts_Verbatim">>;
export declare function optionMuxContainerTsVerbatimIntoMut(value: MuxContainerTsVerbatim | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsVerbatim | undefined, "moq_option_mux_container_ts_Verbatim">>;
export declare function optionMuxContainerTsVerbatimCloneRef(self: std.Ref<std.Tagged<MuxContainerTsVerbatim | undefined, "moq_option_mux_container_ts_Verbatim">>): MuxContainerTsVerbatim | undefined;
export declare function optionMuxContainerTsStatsReleaseIntoRef(value: MuxContainerTsStatsRelease | undefined): std.OwnedRef<std.Tagged<MuxContainerTsStatsRelease | undefined, "moq_option_mux_container_ts_stats_Release">>;
export declare function optionMuxContainerTsStatsReleaseIntoMut(value: MuxContainerTsStatsRelease | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsStatsRelease | undefined, "moq_option_mux_container_ts_stats_Release">>;
export declare function optionMuxContainerTsStatsReleaseCloneRef(self: std.Ref<std.Tagged<MuxContainerTsStatsRelease | undefined, "moq_option_mux_container_ts_stats_Release">>): MuxContainerTsStatsRelease | undefined;
export declare function optionMuxContainerTsStatsSnapshotIntoRef(value: MuxContainerTsStatsSnapshot | undefined): std.OwnedRef<std.Tagged<MuxContainerTsStatsSnapshot | undefined, "moq_option_mux_container_ts_stats_Snapshot">>;
export declare function optionMuxContainerTsStatsSnapshotIntoMut(value: MuxContainerTsStatsSnapshot | undefined): std.OwnedRefMut<std.Tagged<MuxContainerTsStatsSnapshot | undefined, "moq_option_mux_container_ts_stats_Snapshot">>;
export declare function optionMuxContainerTsStatsSnapshotCloneRef(self: std.Ref<std.Tagged<MuxContainerTsStatsSnapshot | undefined, "moq_option_mux_container_ts_stats_Snapshot">>): MuxContainerTsStatsSnapshot | undefined;
export declare function optionPathRelativeIntoRef(value: PathRelative | undefined): std.OwnedRef<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function optionPathRelativeIntoMut(value: PathRelative | undefined): std.OwnedRefMut<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>;
export declare function optionPathRelativeCloneRef(self: std.Ref<std.Tagged<PathRelative | undefined, "moq_option_path_Relative">>): PathRelative | undefined;
export declare function optionStringAsRef(value: std.Str | undefined): std.OwnedRef<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function optionStringAsMut(value: std.Str | undefined): std.OwnedRefMut<std.Tagged<std.Str | undefined, "moq_option_string">>;
export declare function optionStringCloneRef(self: std.Ref<std.Tagged<std.Str | undefined, "moq_option_string">>): std.Str | undefined;
export declare function sliceBytesAsRef(value: std.Bytes[]): std.OwnedSlice<std.Tagged<std.Bytes, "Bytes">>;
export declare function sliceBytesCloneRef(self: std.Slice<std.Tagged<std.Bytes, "Bytes">>): std.Bytes[];
export declare function sliceMuxContainerFrameAsRef(value: MuxContainerFrame[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>;
export declare function sliceMuxContainerFrameCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<MuxContainerFrame>, "moq_mux_container_Frame">>): MuxContainerFrame[];
export declare function sliceMuxContainerMp4ChapterAsRef(value: MuxContainerMp4Chapter[]): std.OwnedSlice<std.Tagged<std.DeepReadonly<MuxContainerMp4Chapter>, "moq_mux_container_mp4_Chapter">>;
export declare function sliceMuxContainerMp4ChapterCloneRef(self: std.Slice<std.Tagged<std.DeepReadonly<MuxContainerMp4Chapter>, "moq_mux_container_mp4_Chapter">>): MuxContainerMp4Chapter[];
export declare function stringAsRef(value: std.Str): std.OwnedRef<std.Tagged<std.Str, "String">>;
export declare function stringCloneRef(self: std.Ref<std.Tagged<std.Str, "String">>): std.Str;
export declare function vecBytesAsRef(value: std.Bytes[]): std.OwnedRef<std.Tagged<std.Bytes[], "moq_vec_bytes">>;
export declare function vecBytesCloneRef(self: std.Ref<std.Tagged<std.Bytes[], "moq_vec_bytes">>): std.Bytes[];
export declare function vecHangHealthEvidenceIntoRef(value: HangHealthEvidence[]): std.OwnedRef<std.Tagged<HangHealthEvidence[], "moq_vec_hang_health_Evidence">>;
export declare function vecHangHealthEvidenceCloneRef(self: std.Ref<std.Tagged<HangHealthEvidence[], "moq_vec_hang_health_Evidence">>): HangHealthEvidence[];
export declare function vecMuxContainerTsDescriptorAsRef(value: MuxContainerTsDescriptor[]): std.OwnedRef<std.Tagged<MuxContainerTsDescriptor[], "moq_vec_mux_container_ts_Descriptor">>;
export declare function vecMuxContainerTsDescriptorCloneRef(self: std.Ref<std.Tagged<MuxContainerTsDescriptor[], "moq_vec_mux_container_ts_Descriptor">>): MuxContainerTsDescriptor[];
export declare function vecStatsSessionEntryIntoRef(value: StatsSessionEntry[]): std.OwnedRef<std.Tagged<StatsSessionEntry[], "moq_vec_stats_SessionEntry">>;
export declare function vecStatsSessionEntryCloneRef(self: std.Ref<std.Tagged<StatsSessionEntry[], "moq_vec_stats_SessionEntry">>): StatsSessionEntry[];
export declare function vecStatsTrafficEntryIntoRef(value: StatsTrafficEntry[]): std.OwnedRef<std.Tagged<StatsTrafficEntry[], "moq_vec_stats_TrafficEntry">>;
export declare function vecStatsTrafficEntryCloneRef(self: std.Ref<std.Tagged<StatsTrafficEntry[], "moq_vec_stats_TrafficEntry">>): StatsTrafficEntry[];
export declare function vecTrackRangeAsRef(value: TrackRange[]): std.OwnedRef<std.Tagged<TrackRange[], "moq_vec_track_Range">>;
export declare function vecTrackRangeCloneRef(self: std.Ref<std.Tagged<TrackRange[], "moq_vec_track_Range">>): TrackRange[];
export declare function strAsRef(text: std.Str): std.OwnedStrRef;
export declare function bufAsRef(data: Uint8Array | std.Bytes): std.OwnedReadonlyBytes;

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
