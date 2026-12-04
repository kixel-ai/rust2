// AnnounceAnnounce.ts
import * as rt from "./rt.ts";
import type { OriginRouteInfo } from "./OriginRouteInfo.ts";
import type { Path } from "./Path.ts";
export type AnnounceAnnounce = rt.Handle<"AnnounceAnnounce">;
export declare function debug(self: AnnounceAnnounce): string;
export declare function clone(self: AnnounceAnnounce): AnnounceAnnounce;
export declare function prefixGet(self: AnnounceAnnounce): Path;
export declare function prefixSet(self: AnnounceAnnounce, value: Path): void;
export declare function routeGet(self: AnnounceAnnounce): OriginRouteInfo;
export declare function routeSet(self: AnnounceAnnounce, value: OriginRouteInfo): void;

// AnnounceConsumer.ts
import * as rt from "./rt.ts";
import type { AnnounceEvent } from "./AnnounceEvent.ts";
import type { Error_ } from "./Error_.ts";
import type { Path } from "./Path.ts";
export type AnnounceConsumer = rt.Handle<"AnnounceConsumer">;
export declare function next(self: AnnounceConsumer): rt.Call<AnnounceEvent | undefined>;
export declare function tryNext(self: AnnounceConsumer): AnnounceEvent | undefined;
export declare function isClosed(self: AnnounceConsumer): boolean;
export declare function pollSynced(self: AnnounceConsumer): rt.Call<void>;
export declare function root(self: AnnounceConsumer): Path;
export declare function absolute(self: AnnounceConsumer, prefix: string): rt.Result<Path, Error_>;
export declare function values(self: AnnounceConsumer): rt.Stream<AnnounceEvent>;

// AnnounceEvent.ts
import * as rt from "./rt.ts";
export type AnnounceEvent = rt.Handle<"AnnounceEvent">;
export declare function debug(self: AnnounceEvent): string;
export declare function clone(self: AnnounceEvent): AnnounceEvent;

// AuthCredential.ts
import * as rt from "./rt.ts";
import type { AuthWatch } from "./AuthWatch.ts";
import type { Error_ } from "./Error_.ts";
export type AuthCredential = rt.Handle<"AuthCredential">;
export declare function debug(self: AuthCredential): string;
export declare function clone(self: AuthCredential): AuthCredential;
export declare function eq(a: AuthCredential, b: AuthCredential): boolean;
export declare function grant(self: AuthCredential): AuthWatch;
export declare function closed(self: AuthCredential): rt.Call<Error_>;
export declare function answered(self: AuthCredential): rt.Call<rt.Result<undefined, Error_>>;

// AuthGrant.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { Prefixes } from "./Prefixes.ts";
export type AuthGrant = rt.Handle<"AuthGrant">;
export declare function debug(self: AuthGrant): string;
export declare function clone(self: AuthGrant): AuthGrant;
export declare function eq(a: AuthGrant, b: AuthGrant): boolean;
export declare function default$(): AuthGrant;
export declare function publishGet(self: AuthGrant): Prefixes;
export declare function publishSet(self: AuthGrant, value: Prefixes): void;
export declare function subscribeGet(self: AuthGrant): Prefixes;
export declare function subscribeSet(self: AuthGrant, value: Prefixes): void;
export declare function expiresGet(self: AuthGrant): ClockWall | undefined;
export declare function expiresSet(self: AuthGrant, value: ClockWall | undefined): void;
export declare function all(): AuthGrant;
export { default$ as default };

// AuthHandle.ts
import * as rt from "./rt.ts";
import type { AuthCredential } from "./AuthCredential.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthWatch } from "./AuthWatch.ts";
import type { Error_ } from "./Error_.ts";
export type AuthHandle = rt.Handle<"AuthHandle">;
export declare function clone(self: AuthHandle): AuthHandle;
export declare function default$(): AuthHandle;
export declare function new$(): AuthHandle;
export declare function grant(self: AuthHandle): AuthWatch;
export declare function add(self: AuthHandle, token: Uint8Array | rt.Bytes): rt.Result<AuthCredential, Error_>;
export declare function authorize(self: AuthHandle, grant: AuthGrant): void;
export declare function abort(self: AuthHandle, err: Error_): void;
export { default$ as default, new$ as new };

// AuthIssued.ts
import * as rt from "./rt.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { Error_ } from "./Error_.ts";
import type { SessionError } from "./SessionError.ts";
export type AuthIssued = rt.Handle<"AuthIssued">;
export declare function update(self: AuthIssued, grant: AuthGrant): void;
export declare function revoke(self: AuthIssued, code: SessionError, reason: string): void;
export declare function closed(self: AuthIssued): rt.Call<Error_>;

// AuthRequest.ts
import * as rt from "./rt.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthIssued } from "./AuthIssued.ts";
import type { Error_ } from "./Error_.ts";
import type { SessionError } from "./SessionError.ts";
export type AuthRequest = rt.Handle<"AuthRequest">;
export declare function token(self: AuthRequest): rt.Bytes;
export declare function closed(self: AuthRequest): rt.Call<Error_>;
export declare function accept(self: AuthRequest, grant: AuthGrant): AuthIssued;
export declare function reject(self: AuthRequest, code: SessionError, reason: string): void;

// AuthRequests.ts
import * as rt from "./rt.ts";
import type { AuthRequest } from "./AuthRequest.ts";
export type AuthRequests = rt.Handle<"AuthRequests">;
export declare function next(self: AuthRequests): rt.Call<AuthRequest | undefined>;
export declare function values(self: AuthRequests): rt.Stream<AuthRequest>;

// AuthToken.ts
import * as rt from "./rt.ts";
export type AuthToken = rt.Handle<"AuthToken">;
export declare function debug(self: AuthToken): string;
export declare function clone(self: AuthToken): AuthToken;
export declare function eq(a: AuthToken, b: AuthToken): boolean;
export declare function asStr(self: AuthToken): string;

// AuthTokens.ts
import * as rt from "./rt.ts";
import type { AuthHandle } from "./AuthHandle.ts";
import type { AuthToken } from "./AuthToken.ts";
import type { Error_ } from "./Error_.ts";
export type AuthTokens = rt.Handle<"AuthTokens">;
export declare function clone(self: AuthTokens): AuthTokens;
export declare function new$(tokens: AuthToken[]): AuthTokens;
export declare function handle(self: AuthTokens): AuthHandle;
export declare function set(self: AuthTokens, tokens: AuthToken[]): void;
export declare function answered(self: AuthTokens): rt.Call<rt.Result<undefined, Error_>>;
export { new$ as new };

// AuthWatch.ts
import * as rt from "./rt.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { Error_ } from "./Error_.ts";
export type AuthWatch = rt.Handle<"AuthWatch">;
export declare function peek(self: AuthWatch): AuthGrant | undefined;
export declare function changed(self: AuthWatch): rt.Call<rt.Result<AuthGrant | undefined, Error_>>;

// BandwidthAllocator.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthReservation } from "./BandwidthReservation.ts";
import type { TrackDemand } from "./TrackDemand.ts";
export type BandwidthAllocator = rt.Handle<"BandwidthAllocator">;
export declare function debug(self: BandwidthAllocator): string;
export declare function clone(self: BandwidthAllocator): BandwidthAllocator;
export declare function default$(): BandwidthAllocator;
export declare function new$(estimate: BandwidthConsumer): BandwidthAllocator;
export declare function setTarget(self: BandwidthAllocator, target: BandwidthRate | undefined): void;
export declare function unlimited(): BandwidthAllocator;
export declare function reserve(self: BandwidthAllocator, track: TrackDemand, max: BandwidthRate): BandwidthReservation;
export { default$ as default, new$ as new };

// BandwidthCap.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type BandwidthCap = rt.Handle<"BandwidthCap">;
export declare function debug(self: BandwidthCap): string;
export declare function clone(self: BandwidthCap): BandwidthCap;
export declare function eq(a: BandwidthCap, b: BandwidthCap): boolean;
export declare function rateGet(self: BandwidthCap): BandwidthRate;
export declare function rateSet(self: BandwidthCap, value: BandwidthRate): void;
export declare function burstGet(self: BandwidthCap): rt.Duration;
export declare function burstSet(self: BandwidthCap, value: rt.Duration): void;
export declare function DEFAULT_BURST(): rt.Duration;
export declare function new$(rate: BandwidthRate): BandwidthCap;
export declare function withBurst(self: BandwidthCap, burst: rt.Duration): BandwidthCap;
export { new$ as new };

// BandwidthConsumer.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthConsumer = rt.Handle<"BandwidthConsumer">;
export declare function clone(self: BandwidthConsumer): BandwidthConsumer;
export declare function peek(self: BandwidthConsumer): BandwidthRate | undefined;
export declare function probed(self: BandwidthConsumer): boolean;
export declare function changed(self: BandwidthConsumer): rt.Call<rt.Result<BandwidthRate | undefined, Error_>>;

// BandwidthDemand.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthDemand = rt.Handle<"BandwidthDemand">;
export declare function clone(self: BandwidthDemand): BandwidthDemand;
export declare function wanted(self: BandwidthDemand): boolean;
export declare function wantedChanged(self: BandwidthDemand): rt.Call<rt.Result<boolean, Error_>>;

// BandwidthLimit.ts
import * as rt from "./rt.ts";
import type { BandwidthCap } from "./BandwidthCap.ts";
export type BandwidthLimit = rt.Handle<"BandwidthLimit">;
export declare function debug(self: BandwidthLimit): string;
export declare function clone(self: BandwidthLimit): BandwidthLimit;
export declare function default$(): BandwidthLimit;
export declare function new$(cap: BandwidthCap | undefined): BandwidthLimit;
export declare function set(self: BandwidthLimit, cap: BandwidthCap | undefined): void;
export declare function get(self: BandwidthLimit): BandwidthCap | undefined;
export declare function changed(self: BandwidthLimit): rt.Call<BandwidthCap | undefined>;
export { default$ as default, new$ as new };

// BandwidthProducer.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthDemand } from "./BandwidthDemand.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthWeak } from "./BandwidthWeak.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthProducer = rt.Handle<"BandwidthProducer">;
export declare function clone(self: BandwidthProducer): BandwidthProducer;
export declare function default$(): BandwidthProducer;
export declare function new$(): BandwidthProducer;
export declare function set(self: BandwidthProducer, bitrate: BandwidthRate | undefined): rt.Result<undefined, Error_>;
export declare function consume(self: BandwidthProducer): BandwidthConsumer;
export declare function weak(self: BandwidthProducer): BandwidthWeak;
export declare function demand(self: BandwidthProducer): BandwidthDemand;
export { default$ as default, new$ as new };

// BandwidthRate.ts
import * as rt from "./rt.ts";
export type BandwidthRate = rt.Opaque<"BandwidthRate">;
export declare function debug(self: BandwidthRate): string;
export declare function eq(a: BandwidthRate, b: BandwidthRate): boolean;
export declare function hash(self: BandwidthRate): rt.u64;
export declare function partialCmp(a: BandwidthRate, b: BandwidthRate): number | undefined;
export declare function cmp(a: BandwidthRate, b: BandwidthRate): number;
export declare function default$(): BandwidthRate;
export declare function ZERO(): BandwidthRate;
export declare function fromBps(bps: rt.u64): BandwidthRate;
export declare function fromKbps(kbps: rt.u64): BandwidthRate;
export declare function fromMbps(mbps: rt.u64): BandwidthRate;
export declare function asBps(self: BandwidthRate): rt.u64;
export declare function scaled(self: BandwidthRate, factor: rt.f64): BandwidthRate;
export declare function absDiff(self: BandwidthRate, other: BandwidthRate): BandwidthRate;
export { default$ as default };

// BandwidthReservation.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type BandwidthReservation = rt.Handle<"BandwidthReservation">;
export declare function rate(self: BandwidthReservation): BandwidthRate | undefined;
export declare function consume(self: BandwidthReservation): BandwidthConsumer;
export declare function update(self: BandwidthReservation, max: BandwidthRate): void;

// BandwidthViewer.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthViewer = rt.Handle<"BandwidthViewer">;
export declare function rate(self: BandwidthViewer): BandwidthRate | undefined;
export declare function consume(self: BandwidthViewer): BandwidthConsumer;
export declare function update(self: BandwidthViewer, max: BandwidthRate): rt.Result<undefined, Error_>;

// BandwidthViewers.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { BandwidthViewer } from "./BandwidthViewer.ts";
import type { BandwidthWeak } from "./BandwidthWeak.ts";
import type { Error_ } from "./Error_.ts";
export type BandwidthViewers = rt.Handle<"BandwidthViewers">;
export declare function debug(self: BandwidthViewers): string;
export declare function clone(self: BandwidthViewers): BandwidthViewers;
export declare function default$(): BandwidthViewers;
export declare function MAX_TARGET(): BandwidthRate;
export declare function new$(estimate: BandwidthWeak): BandwidthViewers;
export declare function watch(self: BandwidthViewers, max: BandwidthRate): rt.Result<BandwidthViewer, Error_>;
export declare function setTarget(self: BandwidthViewers, target: BandwidthRate | undefined): rt.Result<undefined, Error_>;
export { default$ as default, new$ as new };

// BandwidthWeak.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
export type BandwidthWeak = rt.Handle<"BandwidthWeak">;
export declare function clone(self: BandwidthWeak): BandwidthWeak;
export declare function consume(self: BandwidthWeak): BandwidthConsumer;

// BroadcastConsumer.ts
import * as rt from "./rt.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { BroadcastTracks } from "./BroadcastTracks.ts";
import type { DatagramConsumer } from "./DatagramConsumer.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaConsumer } from "./MetaConsumer.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
export type BroadcastConsumer = rt.Handle<"BroadcastConsumer">;
export declare function clone(self: BroadcastConsumer): BroadcastConsumer;
export declare function tracks(self: BroadcastConsumer): rt.Result<BroadcastTracks, Error_>;
export declare function info(self: BroadcastConsumer): BroadcastInfo;
export declare function track(self: BroadcastConsumer, name: string): rt.Result<TrackConsumer, Error_>;
export declare function meta(self: BroadcastConsumer, name: string): rt.Result<MetaConsumer, Error_>;
export declare function datagrams(self: BroadcastConsumer, name: string): rt.Result<DatagramConsumer, Error_>;
export declare function isClosed(self: BroadcastConsumer): boolean;
export declare function closed(self: BroadcastConsumer): rt.Call<void>;
export declare function isClone(self: BroadcastConsumer, other: BroadcastConsumer): boolean;

// BroadcastDatagramRequests.ts
import * as rt from "./rt.ts";
import type { DatagramRequest } from "./DatagramRequest.ts";
import type { Error_ } from "./Error_.ts";
export type BroadcastDatagramRequests = rt.Handle<"BroadcastDatagramRequests">;
export declare function clone(self: BroadcastDatagramRequests): BroadcastDatagramRequests;
export declare function requested(self: BroadcastDatagramRequests): rt.Call<rt.Result<DatagramRequest, Error_>>;

// BroadcastDemand.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type BroadcastDemand = rt.Handle<"BroadcastDemand">;
export declare function clone(self: BroadcastDemand): BroadcastDemand;
export declare function wanted(self: BroadcastDemand): boolean;
export declare function wantedChanged(self: BroadcastDemand): rt.Call<rt.Result<boolean, Error_>>;

// BroadcastInfo.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { CachePool } from "./CachePool.ts";
import type { Identity } from "./Identity.ts";
import type { Path } from "./Path.ts";
export type BroadcastInfo = rt.Handle<"BroadcastInfo">;
export declare function debug(self: BroadcastInfo): string;
export declare function clone(self: BroadcastInfo): BroadcastInfo;
export declare function default$(): BroadcastInfo;
export declare function poolGet(self: BroadcastInfo): CachePool;
export declare function poolSet(self: BroadcastInfo, value: CachePool): void;
export declare function cacheDurationGet(self: BroadcastInfo): rt.Duration | undefined;
export declare function cacheDurationSet(self: BroadcastInfo, value: rt.Duration | undefined): void;
export declare function pathGet(self: BroadcastInfo): Path;
export declare function pathSet(self: BroadcastInfo, value: Path): void;
export declare function identityGet(self: BroadcastInfo): Identity | undefined;
export declare function identitySet(self: BroadcastInfo, value: Identity | undefined): void;
export declare function new$(): BroadcastInfo;
export declare function produce(self: BroadcastInfo): BroadcastProducer;
export { default$ as default, new$ as new };

// BroadcastKind.ts
export type BroadcastKind = "Track" | "Datagrams";
export declare function debug(self: BroadcastKind): string;

// BroadcastLister.ts
import * as rt from "./rt.ts";
import type { BroadcastKind } from "./BroadcastKind.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type BroadcastLister = rt.Handle<"BroadcastLister">;
export declare function pollWanted(self: BroadcastLister): rt.Call<rt.Result<undefined, Error_>>;
export declare function pollUnwanted(self: BroadcastLister): rt.Call<rt.Result<undefined, Error_>>;
export declare function add(self: BroadcastLister, name: string, info: TrackInfo): rt.Result<undefined, Error_>;
export declare function remove(self: BroadcastLister, kind: BroadcastKind, name: string): rt.Result<undefined, Error_>;
export declare function finish(self: BroadcastLister, kind: BroadcastKind, name: string): rt.Result<undefined, Error_>;
export declare function synced(self: BroadcastLister): void;
export declare function clear(self: BroadcastLister): void;
export declare function end(self: BroadcastLister): void;
export declare function abort(self: BroadcastLister, err: Error_): void;

// BroadcastProducer.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: BroadcastProducer): BroadcastProducer;
export declare function new$(info: BroadcastInfo): BroadcastProducer;
export declare function info(self: BroadcastProducer): BroadcastInfo;
export declare function demand(self: BroadcastProducer): BroadcastDemand;
export declare function createTrack(self: BroadcastProducer, name: string, info: TrackInfo | undefined): TrackProducer | undefined;
export declare function createDatagrams(self: BroadcastProducer, name: string, info: DatagramInfo): DatagramProducer | undefined;
export declare function reserveTrack(self: BroadcastProducer, name: string): TrackRequest | undefined;
export declare function reserveUnlistedTrack(self: BroadcastProducer, name: string): TrackRequest | undefined;
export declare function uniqueTrack(self: BroadcastProducer, suffix: string, info: TrackInfo | undefined): TrackProducer;
export declare function uniqueName(self: BroadcastProducer, suffix: string): string;
export declare function requests(self: BroadcastProducer): BroadcastRequests;
export declare function consume(self: BroadcastProducer): BroadcastConsumer;
export declare function close(self: BroadcastProducer): void;
export declare function isClone(self: BroadcastProducer, other: BroadcastProducer): boolean;
export { new$ as new };

// BroadcastRequests.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastDatagramRequests } from "./BroadcastDatagramRequests.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { BroadcastLister } from "./BroadcastLister.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackRequest } from "./TrackRequest.ts";
export type BroadcastRequests = rt.Handle<"BroadcastRequests">;
export declare function clone(self: BroadcastRequests): BroadcastRequests;
export declare function info(self: BroadcastRequests): BroadcastInfo;
export declare function requestedTrack(self: BroadcastRequests): rt.Call<rt.Result<TrackRequest, Error_>>;
export declare function consume(self: BroadcastRequests): BroadcastConsumer;
export declare function datagrams(self: BroadcastRequests): BroadcastDatagramRequests;
export declare function lister(self: BroadcastRequests): rt.Result<BroadcastLister, Error_>;
export declare function closed(self: BroadcastRequests): rt.Call<void>;
export declare function isClone(self: BroadcastRequests, other: BroadcastRequests): boolean;

// BroadcastTracks.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastTracksEvent } from "./BroadcastTracksEvent.ts";
import type { Error_ } from "./Error_.ts";
export type BroadcastTracks = rt.Handle<"BroadcastTracks">;
export declare function next(self: BroadcastTracks): rt.Call<rt.Result<BroadcastTracksEvent | undefined, Error_>>;
export declare function broadcast(self: BroadcastTracks): BroadcastConsumer;
export declare function values(self: BroadcastTracks): rt.Stream<rt.Result<BroadcastTracksEvent, Error_>>;

// BroadcastTracksEvent.ts
import * as rt from "./rt.ts";
export type BroadcastTracksEvent = rt.Handle<"BroadcastTracksEvent">;
export declare function debug(self: BroadcastTracksEvent): string;
export declare function clone(self: BroadcastTracksEvent): BroadcastTracksEvent;

// CacheConfig.ts
import * as rt from "./rt.ts";
export type CacheConfig = rt.Handle<"CacheConfig">;
export declare function debug(self: CacheConfig): string;
export declare function clone(self: CacheConfig): CacheConfig;
export declare function default$(): CacheConfig;
export declare function withCapacity(self: CacheConfig, capacity: rt.u64 | undefined): CacheConfig;
export declare function withExpiry(self: CacheConfig, expiry: rt.Duration | undefined): CacheConfig;
export { default$ as default };

// CachePool.ts
import * as rt from "./rt.ts";
import type { CacheConfig } from "./CacheConfig.ts";
import type { CachePoolWeak } from "./CachePoolWeak.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Waiter } from "./Waiter.ts";
export type CachePool = rt.Handle<"CachePool">;
export declare function debug(self: CachePool): string;
export declare function clone(self: CachePool): CachePool;
export declare function default$(): CachePool;
export declare function new$(config: CacheConfig): CachePool;
export declare function unbounded(): CachePool;
export declare function capacity(self: CachePool): rt.u64 | undefined;
export declare function used(self: CachePool): rt.u64;
export declare function pinned(self: CachePool): rt.u64;
export declare function resize(self: CachePool, capacity: rt.u64 | undefined): void;
export declare function expiry(self: CachePool): rt.Duration | undefined;
export declare function poll(self: CachePool, now: ClockInstant, waiter: Waiter): ClockInstant | undefined;
export declare function downgrade(self: CachePool): CachePoolWeak;
export { default$ as default, new$ as new };

// CachePoolWeak.ts
import * as rt from "./rt.ts";
import type { CachePool } from "./CachePool.ts";
export type CachePoolWeak = rt.Handle<"CachePoolWeak">;
export declare function debug(self: CachePoolWeak): string;
export declare function clone(self: CachePoolWeak): CachePoolWeak;
export declare function upgrade(self: CachePoolWeak): CachePool | undefined;

// Client.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: Client): Client;
export declare function default$(): Client;
export declare function new$(): Client;
export declare function withPublisherProducer(self: Client, publish: OriginProducer): Client;
export declare function withPublisherConsumer(self: Client, publish: OriginConsumer): Client;
export declare function withSubscriber(self: Client, subscribe: OriginProducer): Client;
export declare function withStats(self: Client, stats: StatsSession): Client;
export declare function withLimits(self: Client, limits: SessionLimits): Client;
export declare function withAllocator(self: Client, allocator: BandwidthAllocator): Client;
export declare function withViewers(self: Client, viewers: BandwidthViewers): Client;
export declare function withVersions(self: Client, versions: Versions): Client;
export declare function withUrl(self: Client, url: Url): Client;
export declare function url(self: Client): Url | undefined;
export declare function withToken(self: Client, token: SetupToken): Client;
export declare function withAuth(self: Client, auth: AuthHandle): Client;
export declare function withImplementation(self: Client, implementation: string): Client;
export declare function withCost(self: Client, cost: OriginCost): Client;
export declare function withPeerNode(self: Client, node: rt.u64): Client;
export declare function connectSession(self: Client, now: ClockInstant, session: TransportMemorySession): rt.Call<rt.Result<[Session, Driver], Error_>>;
export { default$ as default, new$ as new };

// ClockClock.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockClock = rt.Handle<"ClockClock">;
export declare function debug(self: ClockClock): string;
export declare function clone(self: ClockClock): ClockClock;
export declare function eq(a: ClockClock, b: ClockClock): boolean;
export declare function current(): ClockClock;
export declare function now(self: ClockClock): ClockInstant;
export declare function wall(self: ClockClock): ClockWall;
export declare function suspended(self: ClockClock): rt.Duration;

// ClockDeadline.ts
import * as rt from "./rt.ts";
import type { ClockDeadlines } from "./ClockDeadlines.ts";
import type { ClockInstant } from "./ClockInstant.ts";
export type ClockDeadline = rt.Handle<"ClockDeadline">;
export declare function debug(self: ClockDeadline): string;
export declare function new$(deadlines: ClockDeadlines): ClockDeadline;
export declare function after(deadlines: ClockDeadlines, duration: rt.Duration): ClockDeadline;
export declare function set(self: ClockDeadline, at: ClockInstant | undefined): void;
export declare function deadline(self: ClockDeadline): ClockInstant | undefined;
export declare function poll(self: ClockDeadline): rt.Call<void>;
export { new$ as new };

// ClockDeadlines.ts
import * as rt from "./rt.ts";
import type { ClockEntered } from "./ClockEntered.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Waiter } from "./Waiter.ts";
export type ClockDeadlines = rt.Handle<"ClockDeadlines">;
export declare function clone(self: ClockDeadlines): ClockDeadlines;
export declare function new$(now: ClockInstant): ClockDeadlines;
export declare function advance(self: ClockDeadlines, now: ClockInstant): void;
export declare function park(self: ClockDeadlines, waiter: Waiter): ClockInstant | undefined;
export declare function next(self: ClockDeadlines): ClockInstant | undefined;
export declare function now(self: ClockDeadlines): ClockInstant;
export declare function enter(self: ClockDeadlines): ClockEntered;
export { new$ as new };

// ClockElapsed.ts
import * as rt from "./rt.ts";
export type ClockElapsed = rt.Opaque<"ClockElapsed">;
export declare function toString(self: ClockElapsed): string;
export declare function debug(self: ClockElapsed): string;
export declare function eq(a: ClockElapsed, b: ClockElapsed): boolean;

// ClockEntered.ts
import * as rt from "./rt.ts";
export type ClockEntered = rt.Handle<"ClockEntered">;
export declare function debug(self: ClockEntered): string;

// ClockInstant.ts
import * as rt from "./rt.ts";
import type { Instant } from "./Instant.ts";
export type ClockInstant = rt.Opaque<"ClockInstant">;
export declare function debug(self: ClockInstant): string;
export declare function eq(a: ClockInstant, b: ClockInstant): boolean;
export declare function hash(self: ClockInstant): rt.u64;
export declare function partialCmp(a: ClockInstant, b: ClockInstant): number | undefined;
export declare function cmp(a: ClockInstant, b: ClockInstant): number;
export declare function ZERO(): ClockInstant;
export declare function now(): ClockInstant;
export declare function elapsed(self: ClockInstant): rt.Duration;
export declare function durationSince(self: ClockInstant, earlier: ClockInstant): rt.Duration;
export declare function checkedDurationSince(self: ClockInstant, earlier: ClockInstant): rt.Duration | undefined;
export declare function saturatingDurationSince(self: ClockInstant, earlier: ClockInstant): rt.Duration;
export declare function checkedAdd(self: ClockInstant, duration: rt.Duration): ClockInstant | undefined;
export declare function checkedSub(self: ClockInstant, duration: rt.Duration): ClockInstant | undefined;
export declare function saturatingAdd(self: ClockInstant, duration: rt.Duration): ClockInstant;
export declare function saturatingSub(self: ClockInstant, duration: rt.Duration): ClockInstant;
export declare function intoStd(self: ClockInstant): Instant;
export declare function fromStd(at: Instant): ClockInstant;

// ClockInterval.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockMissedTickBehavior } from "./ClockMissedTickBehavior.ts";
export type ClockInterval = rt.Handle<"ClockInterval">;
export declare function tick(self: ClockInterval): rt.Call<ClockInstant>;
export declare function setMissedTickBehavior(self: ClockInterval, missed: ClockMissedTickBehavior): void;
export declare function period(self: ClockInterval): rt.Duration;

// ClockManual.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockManual = rt.Handle<"ClockManual">;
export declare function debug(self: ClockManual): string;
export declare function clone(self: ClockManual): ClockManual;
export declare function default$(): ClockManual;
export declare function WALL_START(): ClockWall;
export declare function new$(): ClockManual;
export declare function now(self: ClockManual): ClockInstant;
export declare function wall(self: ClockManual): ClockWall;
export declare function suspended(self: ClockManual): rt.Duration;
export declare function advance(self: ClockManual, duration: rt.Duration): void;
export declare function stepWall(self: ClockManual, wall: ClockWall): void;
export declare function setDrift(self: ClockManual, ppm: number): void;
export declare function suspend(self: ClockManual, duration: rt.Duration): void;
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
export type ClockWall = rt.Opaque<"ClockWall">;
export declare function debug(self: ClockWall): string;
export declare function eq(a: ClockWall, b: ClockWall): boolean;
export declare function hash(self: ClockWall): rt.u64;
export declare function partialCmp(a: ClockWall, b: ClockWall): number | undefined;
export declare function cmp(a: ClockWall, b: ClockWall): number;
export declare function UNIX_EPOCH(): ClockWall;
export declare function fromUnixSecs(secs: rt.u64): ClockWall;
export declare function now(): ClockWall;
export declare function checkedDurationSince(self: ClockWall, earlier: ClockWall): rt.Duration | undefined;
export declare function saturatingDurationSince(self: ClockWall, earlier: ClockWall): rt.Duration;
export declare function checkedAdd(self: ClockWall, duration: rt.Duration): ClockWall | undefined;
export declare function saturatingAdd(self: ClockWall, duration: rt.Duration): ClockWall;
export declare function checkedSub(self: ClockWall, duration: rt.Duration): ClockWall | undefined;

// ClockWallMap.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
export type ClockWallMap = rt.Handle<"ClockWallMap">;
export declare function debug(self: ClockWallMap): string;
export declare function clone(self: ClockWallMap): ClockWallMap;
export declare function default$(): ClockWallMap;
export declare function TOLERANCE(): rt.Duration;
export declare function sample(self: ClockWallMap, now: ClockInstant, wall: ClockWall): void;
export declare function map(self: ClockWallMap, at: ClockWall): ClockInstant | undefined;
export { default$ as default };

// CoopBudget.ts
import * as rt from "./rt.ts";
export type CoopBudget = rt.Handle<"CoopBudget">;
export declare function debug(self: CoopBudget): string;
export declare function clone(self: CoopBudget): CoopBudget;
export declare function new$(passes: number): CoopBudget;
export declare function pollYield(self: CoopBudget): rt.Call<void>;
export { new$ as new };

// DatagramConsumer.ts
import * as rt from "./rt.ts";
import type { DatagramDatagram } from "./DatagramDatagram.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramConsumer = rt.Handle<"DatagramConsumer">;
export declare function clone(self: DatagramConsumer): DatagramConsumer;
export declare function name(self: DatagramConsumer): string;
export declare function info(self: DatagramConsumer): rt.Call<rt.Result<DatagramInfo, Error_>>;
export declare function recv(self: DatagramConsumer): rt.Call<rt.Result<DatagramDatagram | undefined, Error_>>;
export declare function priority(self: DatagramConsumer): number;
export declare function setPriority(self: DatagramConsumer, priority: number): void;

// DatagramDatagram.ts
import * as rt from "./rt.ts";
import type { Timestamp } from "./Timestamp.ts";
export type DatagramDatagram = {
    timestamp: Timestamp;
    payload: Uint8Array;
};
export declare function debug(self: DatagramDatagram): string;
export declare function eq(a: DatagramDatagram, b: DatagramDatagram): boolean;
export declare function new$(timestamp: Timestamp, payload: Uint8Array | rt.Bytes): DatagramDatagram;
export { new$ as new };

// DatagramInfo.ts
import * as rt from "./rt.ts";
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
export declare function rescale(self: DatagramInfo, timestamp: Timestamp): rt.Result<Timestamp, Error_>;
export { default$ as default };

// DatagramProducer.ts
import * as rt from "./rt.ts";
import type { DatagramConsumer } from "./DatagramConsumer.ts";
import type { DatagramDatagram } from "./DatagramDatagram.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramProducer = rt.Handle<"DatagramProducer">;
export declare function clone(self: DatagramProducer): DatagramProducer;
export declare function name(self: DatagramProducer): string;
export declare function info(self: DatagramProducer): DatagramInfo;
export declare function write(self: DatagramProducer, datagram: DatagramDatagram): rt.Result<undefined, Error_>;
export declare function consume(self: DatagramProducer): DatagramConsumer;
export declare function finish(self: DatagramProducer): void;
export declare function abort(self: DatagramProducer, err: Error_): void;
export declare function priority(self: DatagramProducer): number | undefined;
export declare function priorityChanged(self: DatagramProducer): rt.Call<number | undefined>;

// DatagramRequest.ts
import * as rt from "./rt.ts";
import type { DatagramInfo } from "./DatagramInfo.ts";
import type { DatagramProducer } from "./DatagramProducer.ts";
import type { Error_ } from "./Error_.ts";
export type DatagramRequest = rt.Handle<"DatagramRequest">;
export declare function name(self: DatagramRequest): string;
export declare function priority(self: DatagramRequest): number | undefined;
export declare function accept(self: DatagramRequest, info: DatagramInfo): DatagramProducer;
export declare function reject(self: DatagramRequest, err: Error_): void;

// DecodeError.ts
import * as rt from "./rt.ts";
export type DecodeError = rt.Handle<"DecodeError">;
export declare function toString(self: DecodeError): string;
export declare function debug(self: DecodeError): string;
export declare function clone(self: DecodeError): DecodeError;

// Driver.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { Waiter } from "./Waiter.ts";
export type Driver = rt.Handle<"Driver">;
export declare function debug(self: Driver): string;
export declare function poll(self: Driver, now: ClockInstant, waiter: Waiter): rt.Result<ClockInstant | undefined, Error_>;

// EncodeError.ts
export type EncodeError = "BoundsExceeded" | "TooLarge" | "Short" | "InvalidState" | "TooMany" | "Version" | "Unsupported";
export declare function toString(self: EncodeError): string;
export declare function debug(self: EncodeError): string;

// Error_.ts
import * as rt from "./rt.ts";
import type { Retry } from "./Retry.ts";
import type { SessionError } from "./SessionError.ts";
import type { StreamError } from "./StreamError.ts";
import type { TransportMemoryError } from "./TransportMemoryError.ts";
export type Error_ = rt.Handle<"Error_">;
export declare function toString(self: Error_): string;
export declare function debug(self: Error_): string;
export declare function clone(self: Error_): Error_;
export declare function session(self: Error_): SessionError | undefined;
export declare function stream(self: Error_): StreamError | undefined;
export declare function fromTransportError(err: Error_): Error_;
export declare function fromTransportMemoryError(err: TransportMemoryError): Error_;
export declare function retry(self: Error_): Retry;

// FrameConsumer.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameConsumer = rt.Handle<"FrameConsumer">;
export declare function clone(self: FrameConsumer): FrameConsumer;
export declare function readChunk(self: FrameConsumer): rt.Call<rt.Result<rt.Bytes | undefined, Error_>>;
export declare function readAll(self: FrameConsumer): rt.Call<rt.Result<rt.Bytes, Error_>>;
export declare function sizeGet(self: FrameConsumer): rt.u64;
export declare function timestampGet(self: FrameConsumer): Timestamp;

// FrameFrame.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameFrame = {
    timestamp: Timestamp;
    payload: Uint8Array;
    created: ClockInstant;
};
export declare function debug(self: FrameFrame): string;
export declare function new$(timestamp: Timestamp, payload: Uint8Array | rt.Bytes): FrameFrame;
export { new$ as new };

// FrameInfo.ts
import * as rt from "./rt.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameInfo = {
    size: rt.u64;
    timestamp: Timestamp;
};
export declare function debug(self: FrameInfo): string;

// FrameProducer.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { Timestamp } from "./Timestamp.ts";
export type FrameProducer = rt.Handle<"FrameProducer">;
export declare function group(self: FrameProducer): GroupProducer;
export declare function remaining(self: FrameProducer): rt.u64;
export declare function write(self: FrameProducer, chunk: Uint8Array | rt.Bytes): rt.Result<undefined, Error_>;
export declare function finish(self: FrameProducer): rt.Result<GroupProducer, Error_>;
export declare function abort(self: FrameProducer): void;
export declare function sizeGet(self: FrameProducer): rt.u64;
export declare function timestampGet(self: FrameProducer): Timestamp;

// GoawayConsumer.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { GoawayGoaway } from "./GoawayGoaway.ts";
export type GoawayConsumer = rt.Handle<"GoawayConsumer">;
export declare function clone(self: GoawayConsumer): GoawayConsumer;
export declare function poll(self: GoawayConsumer): rt.Call<rt.Result<GoawayGoaway, Error_>>;

// GoawayGoaway.ts
import * as rt from "./rt.ts";
export type GoawayGoaway = rt.Handle<"GoawayGoaway">;
export declare function debug(self: GoawayGoaway): string;
export declare function clone(self: GoawayGoaway): GoawayGoaway;
export declare function eq(a: GoawayGoaway, b: GoawayGoaway): boolean;
export declare function default$(): GoawayGoaway;
export declare function new$(): GoawayGoaway;
export declare function redirect(uri: string): GoawayGoaway;
export declare function withTimeout(self: GoawayGoaway, timeout: rt.Duration | undefined): GoawayGoaway;
export declare function uri(self: GoawayGoaway): string;
export declare function timeout(self: GoawayGoaway): rt.Duration | undefined;
export { default$ as default, new$ as new };

// GroupConsumer.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameConsumer } from "./FrameConsumer.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { Timescale } from "./Timescale.ts";
export type GroupConsumer = rt.Handle<"GroupConsumer">;
export declare function clone(self: GroupConsumer): GroupConsumer;
export declare function timescale(self: GroupConsumer): Timescale | undefined;
export declare function created(self: GroupConsumer): ClockInstant;
export declare function index(self: GroupConsumer): rt.u64;
export declare function withRange(self: GroupConsumer, frames: {
    start: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
}): GroupConsumer;
export declare function skipTo(self: GroupConsumer, index: rt.u64): void;
export declare function frameCount(self: GroupConsumer): rt.u64;
export declare function end(self: GroupConsumer): rt.u64 | undefined;
export declare function nextFrame(self: GroupConsumer): rt.Call<rt.Result<FrameConsumer | undefined, Error_>>;
export declare function readFrame(self: GroupConsumer): rt.Call<rt.Result<FrameFrame | undefined, Error_>>;
export declare function finished(self: GroupConsumer): rt.Call<rt.Result<rt.u64, Error_>>;
export declare function startGet(self: GroupConsumer): rt.u64;

// GroupDemand.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type GroupDemand = rt.Handle<"GroupDemand">;
export declare function clone(self: GroupDemand): GroupDemand;
export declare function start(self: GroupDemand): rt.u64;
export declare function wanted(self: GroupDemand): boolean;
export declare function wantedChanged(self: GroupDemand): rt.Call<rt.Result<boolean, Error_>>;
export declare function closed(self: GroupDemand): rt.Call<rt.Result<undefined, Error_>>;

// GroupFetch.ts
import * as rt from "./rt.ts";
export type GroupFetch = rt.Handle<"GroupFetch">;
export declare function debug(self: GroupFetch): string;
export declare function clone(self: GroupFetch): GroupFetch;
export declare function default$(): GroupFetch;
export declare function priorityGet(self: GroupFetch): number;
export declare function prioritySet(self: GroupFetch, value: number): void;
export declare function withPriority(self: GroupFetch, priority: number): GroupFetch;
export { default$ as default };

// GroupFinished.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
export type GroupFinished = rt.Handle<"GroupFinished">;
export declare function frameCount(self: GroupFinished): rt.u64;
export declare function consume(self: GroupFinished): GroupConsumer;
export declare function startGet(self: GroupFinished): rt.u64;

// GroupInfo.ts
import * as rt from "./rt.ts";
export type GroupInfo = {
    start: rt.u64;
};
export declare function debug(self: GroupInfo): string;
export declare function eq(a: GroupInfo, b: GroupInfo): boolean;
export declare function hash(self: GroupInfo): rt.u64;
export declare function partialCmp(a: GroupInfo, b: GroupInfo): number | undefined;
export declare function cmp(a: GroupInfo, b: GroupInfo): number;

// GroupProducer.ts
import * as rt from "./rt.ts";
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
export declare function timescale(self: GroupProducer): Timescale | undefined;
export declare function writeFrame(self: GroupProducer, frame: FrameFrame): rt.Result<undefined, Error_>;
export declare function createFrame(self: GroupProducer, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finishAt(self: GroupProducer, end: rt.u64): rt.Result<GroupFinished, Error_>;
export declare function finish(self: GroupProducer): rt.Result<GroupFinished, Error_>;
export declare function abort(self: GroupProducer): void;
export declare function skip(self: GroupProducer): void;
export declare function ready(self: GroupProducer, frame: FrameInfo): rt.Call<void>;
export declare function frameCount(self: GroupProducer): rt.u64;
export declare function latest(self: GroupProducer): Timestamp | undefined;
export declare function consume(self: GroupProducer): GroupConsumer;
export declare function closed(self: GroupProducer): rt.Call<rt.Result<undefined, Error_>>;
export declare function demand(self: GroupProducer): GroupDemand;
export declare function startGet(self: GroupProducer): rt.u64;

// HangCatalog.ts
import * as rt from "./rt.ts";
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
export declare function debug(self: HangCatalog): string;
export declare function clone(self: HangCatalog): HangCatalog;
export declare function eq(a: HangCatalog, b: HangCatalog): boolean;
export declare function default$(): HangCatalog;
export declare function videoGet(self: HangCatalog): HangCatalogVideo;
export declare function videoSet(self: HangCatalog, value: HangCatalogVideo): void;
export declare function audioGet(self: HangCatalog): HangCatalogAudio;
export declare function audioSet(self: HangCatalog, value: HangCatalogAudio): void;
export declare function syncGet(self: HangCatalog): HangCatalogTimeline;
export declare function syncSet(self: HangCatalog, value: HangCatalogTimeline): void;
export declare function textGet(self: HangCatalog): HangCatalogText;
export declare function textSet(self: HangCatalog, value: HangCatalogText): void;
export declare function jsonGet(self: HangCatalog): HangCatalogJson;
export declare function jsonSet(self: HangCatalog, value: HangCatalogJson): void;
export declare function binaryGet(self: HangCatalog): HangCatalogBinary;
export declare function binarySet(self: HangCatalog, value: HangCatalogBinary): void;
export declare function statsGet(self: HangCatalog): HangCatalogStats | undefined;
export declare function statsSet(self: HangCatalog, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: HangCatalog): HangCatalogEcho | undefined;
export declare function echoSet(self: HangCatalog, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: HangCatalog): ([string, HangCatalogInclude])[];
export declare function includeSet(self: HangCatalog, value: ([string, HangCatalogInclude])[]): void;
export declare function skippedGet(self: HangCatalog): HangCatalogSkipped;
export declare function skippedSet(self: HangCatalog, value: HangCatalogSkipped): void;
export declare function DEFAULT_NAME(): string;
export declare function defaultTrackInfo(): TrackInfo;
export declare function defaultSubscription(): TrackSubscription;
export declare function checkRenditions(self: HangCatalog): rt.Result<undefined, HangError>;
export declare function withoutExt(self: HangCatalog): HangCatalog;
export declare function fromSlice(v: Uint8Array | rt.Bytes): rt.Result<HangCatalog, HangError>;
export declare function fromReader(reader: Uint8Array | rt.Bytes): rt.Result<HangCatalog, HangError>;
export declare function toJson(self: HangCatalog): rt.Result<string, HangError>;
export declare function toVec(self: HangCatalog): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: HangCatalog, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;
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
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogAudio = rt.Handle<"HangCatalogAudio">;
export declare function debug(self: HangCatalogAudio): string;
export declare function clone(self: HangCatalogAudio): HangCatalogAudio;
export declare function eq(a: HangCatalogAudio, b: HangCatalogAudio): boolean;
export declare function default$(): HangCatalogAudio;
export declare function renditionsGet(self: HangCatalogAudio): ([string, HangCatalogAudioConfig])[];
export declare function renditionsSet(self: HangCatalogAudio, value: ([string, HangCatalogAudioConfig])[]): void;
export declare function insert(self: HangCatalogAudio, name: string, config: HangCatalogAudioConfig): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalogAudio, name: string): HangCatalogAudioConfig | undefined;
export declare function isEmpty(self: HangCatalogAudio): boolean;
export declare function enabled(self: HangCatalogAudio): ([string, HangCatalogAudioConfig])[];
export declare function ranked(self: HangCatalogAudio): ([string, HangCatalogAudioConfig])[];
export { default$ as default };

// HangCatalogAudioCodec.ts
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
    _0: string;
};
export declare function toString(self: HangCatalogAudioCodec): string;
export declare function debug(self: HangCatalogAudioCodec): string;
export declare function eq(a: HangCatalogAudioCodec, b: HangCatalogAudioCodec): boolean;
export declare function kind(self: HangCatalogAudioCodec): HangCatalogAudioCodecKind;

// HangCatalogAudioCodecKind.ts
export type HangCatalogAudioCodecKind = "AAC" | "Opus" | "Unknown" | "Flac" | "Mp3" | "Pcm" | "Ac3" | "Ec3";
export declare function debug(self: HangCatalogAudioCodecKind): string;

// HangCatalogAudioConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogAudioCodec } from "./HangCatalogAudioCodec.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogAudioConfig = rt.Handle<"HangCatalogAudioConfig">;
export declare function debug(self: HangCatalogAudioConfig): string;
export declare function clone(self: HangCatalogAudioConfig): HangCatalogAudioConfig;
export declare function eq(a: HangCatalogAudioConfig, b: HangCatalogAudioConfig): boolean;
export declare function broadcastGet(self: HangCatalogAudioConfig): PathRelative | undefined;
export declare function broadcastSet(self: HangCatalogAudioConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: HangCatalogAudioConfig): string | undefined;
export declare function trackSet(self: HangCatalogAudioConfig, value: string | undefined): void;
export declare function labelGet(self: HangCatalogAudioConfig): string | undefined;
export declare function labelSet(self: HangCatalogAudioConfig, value: string | undefined): void;
export declare function codecGet(self: HangCatalogAudioConfig): HangCatalogAudioCodec;
export declare function codecSet(self: HangCatalogAudioConfig, value: HangCatalogAudioCodec): void;
export declare function sampleRateGet(self: HangCatalogAudioConfig): number;
export declare function sampleRateSet(self: HangCatalogAudioConfig, value: number): void;
export declare function channelCountGet(self: HangCatalogAudioConfig): number;
export declare function channelCountSet(self: HangCatalogAudioConfig, value: number): void;
export declare function layoutGet(self: HangCatalogAudioConfig): HangCatalogAudioLayout | undefined;
export declare function layoutSet(self: HangCatalogAudioConfig, value: HangCatalogAudioLayout | undefined): void;
export declare function bitrateGet(self: HangCatalogAudioConfig): rt.u64 | undefined;
export declare function bitrateSet(self: HangCatalogAudioConfig, value: rt.u64 | undefined): void;
export declare function enabledGet(self: HangCatalogAudioConfig): boolean;
export declare function enabledSet(self: HangCatalogAudioConfig, value: boolean): void;
export declare function descriptionGet(self: HangCatalogAudioConfig): rt.Bytes | undefined;
export declare function descriptionSet(self: HangCatalogAudioConfig, value: Uint8Array | rt.Bytes | undefined): void;
export declare function containerGet(self: HangCatalogAudioConfig): HangCatalogContainer;
export declare function containerSet(self: HangCatalogAudioConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: HangCatalogAudioConfig): rt.Duration | undefined;
export declare function jitterSet(self: HangCatalogAudioConfig, value: rt.Duration | undefined): void;
export declare function warmupGet(self: HangCatalogAudioConfig): rt.Duration | undefined;
export declare function warmupSet(self: HangCatalogAudioConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: HangCatalogAudioConfig): rt.Duration | undefined;
export declare function delaySet(self: HangCatalogAudioConfig, value: rt.Duration | undefined): void;
export declare function new$(codec: HangCatalogAudioCodec, sampleRate: number, channelCount: number): HangCatalogAudioConfig;
export declare function sameIdentity(self: HangCatalogAudioConfig, other: HangCatalogAudioConfig): boolean;
export { new$ as new };

// HangCatalogAudioLayout.ts
export type HangCatalogAudioLayout = {
    tag: "Ambisonic";
} | {
    tag: "Unknown";
    _0: string;
};
export declare function toString(self: HangCatalogAudioLayout): string;
export declare function debug(self: HangCatalogAudioLayout): string;
export declare function eq(a: HangCatalogAudioLayout, b: HangCatalogAudioLayout): boolean;

// HangCatalogAv1.ts
export type HangCatalogAv1 = {
    profile: number;
    level: number;
    tier: number;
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
export declare function PREFIX(): string;
export { default$ as default };

// HangCatalogBinary.ts
import * as rt from "./rt.ts";
import type { HangCatalogBinaryConfig } from "./HangCatalogBinaryConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogBinary = rt.Handle<"HangCatalogBinary">;
export declare function debug(self: HangCatalogBinary): string;
export declare function clone(self: HangCatalogBinary): HangCatalogBinary;
export declare function eq(a: HangCatalogBinary, b: HangCatalogBinary): boolean;
export declare function default$(): HangCatalogBinary;
export declare function tracksGet(self: HangCatalogBinary): ([string, HangCatalogBinaryConfig])[];
export declare function tracksSet(self: HangCatalogBinary, value: ([string, HangCatalogBinaryConfig])[]): void;
export declare function insert(self: HangCatalogBinary, name: string, config: HangCatalogBinaryConfig): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalogBinary, name: string): HangCatalogBinaryConfig | undefined;
export declare function isEmpty(self: HangCatalogBinary): boolean;
export { default$ as default };

// HangCatalogBinaryConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogBinaryConfig = rt.Handle<"HangCatalogBinaryConfig">;
export declare function debug(self: HangCatalogBinaryConfig): string;
export declare function clone(self: HangCatalogBinaryConfig): HangCatalogBinaryConfig;
export declare function eq(a: HangCatalogBinaryConfig, b: HangCatalogBinaryConfig): boolean;
export declare function broadcastGet(self: HangCatalogBinaryConfig): PathRelative | undefined;
export declare function broadcastSet(self: HangCatalogBinaryConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: HangCatalogBinaryConfig): string | undefined;
export declare function trackSet(self: HangCatalogBinaryConfig, value: string | undefined): void;
export declare function modeGet(self: HangCatalogBinaryConfig): HangCatalogMode;
export declare function modeSet(self: HangCatalogBinaryConfig, value: HangCatalogMode): void;
export declare function mimeGet(self: HangCatalogBinaryConfig): string | undefined;
export declare function mimeSet(self: HangCatalogBinaryConfig, value: string | undefined): void;
export declare function bitrateGet(self: HangCatalogBinaryConfig): rt.u64 | undefined;
export declare function bitrateSet(self: HangCatalogBinaryConfig, value: rt.u64 | undefined): void;
export declare function jitterGet(self: HangCatalogBinaryConfig): rt.Duration | undefined;
export declare function jitterSet(self: HangCatalogBinaryConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: HangCatalogBinaryConfig): rt.Duration | undefined;
export declare function delaySet(self: HangCatalogBinaryConfig, value: rt.Duration | undefined): void;
export declare function extraGet(self: HangCatalogBinaryConfig): ([string, Json])[];
export declare function extraSet(self: HangCatalogBinaryConfig, value: ([string, Json])[]): void;
export declare function new$(mode: HangCatalogMode): HangCatalogBinaryConfig;
export { new$ as new };

// HangCatalogChromaticity.ts
import * as rt from "./rt.ts";
export type HangCatalogChromaticity = {
    x: rt.f64;
    y: rt.f64;
};
export declare function debug(self: HangCatalogChromaticity): string;
export declare function eq(a: HangCatalogChromaticity, b: HangCatalogChromaticity): boolean;

// HangCatalogClock.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { HangError } from "./HangError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangCatalogClock = rt.Opaque<"HangCatalogClock">;
export declare function debug(self: HangCatalogClock): string;
export declare function eq(a: HangCatalogClock, b: HangCatalogClock): boolean;
export declare function new$(wall: Timestamp): rt.Result<HangCatalogClock, HangError>;
export declare function wall(self: HangCatalogClock): Timestamp;
export declare function wallClock(self: HangCatalogClock, pts: Timestamp): rt.Result<ClockWall, HangError>;
export { new$ as new };

// HangCatalogColor.ts
import * as rt from "./rt.ts";
import type { HangCatalogColorRange } from "./HangCatalogColorRange.ts";
import type { HangCatalogContentLight } from "./HangCatalogContentLight.ts";
import type { HangCatalogMastering } from "./HangCatalogMastering.ts";
export type HangCatalogColor = rt.Handle<"HangCatalogColor">;
export declare function debug(self: HangCatalogColor): string;
export declare function clone(self: HangCatalogColor): HangCatalogColor;
export declare function eq(a: HangCatalogColor, b: HangCatalogColor): boolean;
export declare function default$(): HangCatalogColor;
export declare function primariesGet(self: HangCatalogColor): number | undefined;
export declare function primariesSet(self: HangCatalogColor, value: number | undefined): void;
export declare function transferGet(self: HangCatalogColor): number | undefined;
export declare function transferSet(self: HangCatalogColor, value: number | undefined): void;
export declare function matrixGet(self: HangCatalogColor): number | undefined;
export declare function matrixSet(self: HangCatalogColor, value: number | undefined): void;
export declare function rangeGet(self: HangCatalogColor): HangCatalogColorRange | undefined;
export declare function rangeSet(self: HangCatalogColor, value: HangCatalogColorRange | undefined): void;
export declare function masteringGet(self: HangCatalogColor): HangCatalogMastering | undefined;
export declare function masteringSet(self: HangCatalogColor, value: HangCatalogMastering | undefined): void;
export declare function contentLightGet(self: HangCatalogColor): HangCatalogContentLight | undefined;
export declare function contentLightSet(self: HangCatalogColor, value: HangCatalogContentLight | undefined): void;
export { default$ as default };

// HangCatalogColorRange.ts
export type HangCatalogColorRange = "Limited" | "Full";
export declare function debug(self: HangCatalogColorRange): string;

// HangCatalogConsumer.ts
import * as rt from "./rt.ts";
import type { HangError } from "./HangError.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type HangCatalogConsumer = rt.Handle<"HangCatalogConsumer">;
export declare function new$(track: TrackConsumer, delay: rt.Duration): HangCatalogConsumer;
export declare function pollInfo(self: HangCatalogConsumer): rt.Call<rt.Result<TrackInfo, HangError>>;
export declare function pollNext(self: HangCatalogConsumer): rt.Call<rt.Result<MoqJsonTimedCatalog | undefined, HangError>>;
export { new$ as new };

// HangCatalogContainer.ts
import * as rt from "./rt.ts";
export type HangCatalogContainer = rt.Handle<"HangCatalogContainer">;
export declare function debug(self: HangCatalogContainer): string;
export declare function clone(self: HangCatalogContainer): HangCatalogContainer;
export declare function eq(a: HangCatalogContainer, b: HangCatalogContainer): boolean;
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
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogEcho = rt.Handle<"HangCatalogEcho">;
export declare function debug(self: HangCatalogEcho): string;
export declare function clone(self: HangCatalogEcho): HangCatalogEcho;
export declare function eq(a: HangCatalogEcho, b: HangCatalogEcho): boolean;
export declare function pathGet(self: HangCatalogEcho): PathRelative;
export declare function pathSet(self: HangCatalogEcho, value: PathRelative): void;
export declare function new$(path: PathRelative): HangCatalogEcho;
export { new$ as new };

// HangCatalogExt.ts
import * as rt from "./rt.ts";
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
export declare function debug(self: HangCatalogExt): string;
export declare function clone(self: HangCatalogExt): HangCatalogExt;
export declare function eq(a: HangCatalogExt, b: HangCatalogExt): boolean;
export declare function default$(): HangCatalogExt;
export declare function videoGet(self: HangCatalogExt): HangCatalogVideo;
export declare function videoSet(self: HangCatalogExt, value: HangCatalogVideo): void;
export declare function audioGet(self: HangCatalogExt): HangCatalogAudio;
export declare function audioSet(self: HangCatalogExt, value: HangCatalogAudio): void;
export declare function syncGet(self: HangCatalogExt): HangCatalogTimeline;
export declare function syncSet(self: HangCatalogExt, value: HangCatalogTimeline): void;
export declare function textGet(self: HangCatalogExt): HangCatalogText;
export declare function textSet(self: HangCatalogExt, value: HangCatalogText): void;
export declare function jsonGet(self: HangCatalogExt): HangCatalogJson;
export declare function jsonSet(self: HangCatalogExt, value: HangCatalogJson): void;
export declare function binaryGet(self: HangCatalogExt): HangCatalogBinary;
export declare function binarySet(self: HangCatalogExt, value: HangCatalogBinary): void;
export declare function statsGet(self: HangCatalogExt): HangCatalogStats | undefined;
export declare function statsSet(self: HangCatalogExt, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: HangCatalogExt): HangCatalogEcho | undefined;
export declare function echoSet(self: HangCatalogExt, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: HangCatalogExt): ([string, HangCatalogInclude])[];
export declare function includeSet(self: HangCatalogExt, value: ([string, HangCatalogInclude])[]): void;
export declare function extGet(self: HangCatalogExt): MuxContainerTsExt;
export declare function extSet(self: HangCatalogExt, value: MuxContainerTsExt): void;
export declare function skippedGet(self: HangCatalogExt): HangCatalogSkipped;
export declare function skippedSet(self: HangCatalogExt, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: HangCatalogExt): rt.Result<undefined, HangError>;
export declare function withoutExt(self: HangCatalogExt): HangCatalog;
export declare function fromSlice(v: Uint8Array | rt.Bytes): rt.Result<HangCatalogExt, HangError>;
export declare function fromReader(reader: Uint8Array | rt.Bytes): rt.Result<HangCatalogExt, HangError>;
export declare function toJson(self: HangCatalogExt): rt.Result<string, HangError>;
export declare function toVec(self: HangCatalogExt): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: HangCatalogExt, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;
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
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogInclude = rt.Handle<"HangCatalogInclude">;
export declare function debug(self: HangCatalogInclude): string;
export declare function clone(self: HangCatalogInclude): HangCatalogInclude;
export declare function eq(a: HangCatalogInclude, b: HangCatalogInclude): boolean;
export declare function broadcastGet(self: HangCatalogInclude): PathRelative;
export declare function broadcastSet(self: HangCatalogInclude, value: PathRelative): void;
export declare function new$(broadcast: PathRelative): HangCatalogInclude;
export { new$ as new };

// HangCatalogJson.ts
import * as rt from "./rt.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogJson = rt.Handle<"HangCatalogJson">;
export declare function debug(self: HangCatalogJson): string;
export declare function clone(self: HangCatalogJson): HangCatalogJson;
export declare function eq(a: HangCatalogJson, b: HangCatalogJson): boolean;
export declare function default$(): HangCatalogJson;
export declare function tracksGet(self: HangCatalogJson): ([string, HangCatalogJsonConfig])[];
export declare function tracksSet(self: HangCatalogJson, value: ([string, HangCatalogJsonConfig])[]): void;
export declare function insert(self: HangCatalogJson, name: string, config: HangCatalogJsonConfig): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalogJson, name: string): HangCatalogJsonConfig | undefined;
export declare function isEmpty(self: HangCatalogJson): boolean;
export { default$ as default };

// HangCatalogJsonConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogJsonConfig = rt.Handle<"HangCatalogJsonConfig">;
export declare function debug(self: HangCatalogJsonConfig): string;
export declare function clone(self: HangCatalogJsonConfig): HangCatalogJsonConfig;
export declare function eq(a: HangCatalogJsonConfig, b: HangCatalogJsonConfig): boolean;
export declare function broadcastGet(self: HangCatalogJsonConfig): PathRelative | undefined;
export declare function broadcastSet(self: HangCatalogJsonConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: HangCatalogJsonConfig): string | undefined;
export declare function trackSet(self: HangCatalogJsonConfig, value: string | undefined): void;
export declare function modeGet(self: HangCatalogJsonConfig): HangCatalogMode;
export declare function modeSet(self: HangCatalogJsonConfig, value: HangCatalogMode): void;
export declare function schemaGet(self: HangCatalogJsonConfig): string | undefined;
export declare function schemaSet(self: HangCatalogJsonConfig, value: string | undefined): void;
export declare function bitrateGet(self: HangCatalogJsonConfig): rt.u64 | undefined;
export declare function bitrateSet(self: HangCatalogJsonConfig, value: rt.u64 | undefined): void;
export declare function jitterGet(self: HangCatalogJsonConfig): rt.Duration | undefined;
export declare function jitterSet(self: HangCatalogJsonConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: HangCatalogJsonConfig): rt.Duration | undefined;
export declare function delaySet(self: HangCatalogJsonConfig, value: rt.Duration | undefined): void;
export declare function extraGet(self: HangCatalogJsonConfig): ([string, Json])[];
export declare function extraSet(self: HangCatalogJsonConfig, value: ([string, Json])[]): void;
export declare function new$(mode: HangCatalogMode): HangCatalogJsonConfig;
export { new$ as new };

// HangCatalogMastering.ts
import * as rt from "./rt.ts";
import type { HangCatalogChromaticity } from "./HangCatalogChromaticity.ts";
export type HangCatalogMastering = {
    red: HangCatalogChromaticity;
    green: HangCatalogChromaticity;
    blue: HangCatalogChromaticity;
    white: HangCatalogChromaticity;
    maxLuminance: rt.f64;
    minLuminance: rt.f64;
};
export declare function debug(self: HangCatalogMastering): string;
export declare function eq(a: HangCatalogMastering, b: HangCatalogMastering): boolean;

// HangCatalogMode.ts
export type HangCatalogMode = {
    tag: "Snapshot";
} | {
    tag: "Stream";
} | {
    tag: "Unknown";
    _0: string;
};
export declare function toString(self: HangCatalogMode): string;
export declare function debug(self: HangCatalogMode): string;
export declare function eq(a: HangCatalogMode, b: HangCatalogMode): boolean;

// HangCatalogOrientation.ts
export type HangCatalogOrientation = "Landscape" | "Portrait";
export declare function debug(self: HangCatalogOrientation): string;
export declare function of(width: number, height: number): HangCatalogOrientation | undefined;

// HangCatalogPriorities.ts
import * as rt from "./rt.ts";
export type HangCatalogPriorities = rt.Opaque<"HangCatalogPriorities">;
export declare function debug(self: HangCatalogPriorities): string;
export declare function eq(a: HangCatalogPriorities, b: HangCatalogPriorities): boolean;
export declare function catalogGet(self: HangCatalogPriorities): number;
export declare function catalogSet(self: HangCatalogPriorities, value: number): HangCatalogPriorities;
export declare function textGet(self: HangCatalogPriorities): number;
export declare function textSet(self: HangCatalogPriorities, value: number): HangCatalogPriorities;
export declare function audioGet(self: HangCatalogPriorities): number;
export declare function audioSet(self: HangCatalogPriorities, value: number): HangCatalogPriorities;
export declare function videoGet(self: HangCatalogPriorities): number;
export declare function videoSet(self: HangCatalogPriorities, value: number): HangCatalogPriorities;

// HangCatalogProjection.ts
import * as rt from "./rt.ts";
export type HangCatalogProjection = rt.Handle<"HangCatalogProjection">;
export declare function debug(self: HangCatalogProjection): string;
export declare function clone(self: HangCatalogProjection): HangCatalogProjection;
export declare function eq(a: HangCatalogProjection, b: HangCatalogProjection): boolean;
export declare function default$(): HangCatalogProjection;
export { default$ as default };

// HangCatalogSkipped.ts
import * as rt from "./rt.ts";
export type HangCatalogSkipped = rt.Handle<"HangCatalogSkipped">;
export declare function debug(self: HangCatalogSkipped): string;
export declare function clone(self: HangCatalogSkipped): HangCatalogSkipped;
export declare function eq(a: HangCatalogSkipped, b: HangCatalogSkipped): boolean;
export declare function default$(): HangCatalogSkipped;
export declare function videoGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function videoSet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function audioGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function audioSet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function textGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function textSet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function jsonGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function jsonSet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function binaryGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function binarySet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function includeGet(self: HangCatalogSkipped): ([string, rt.u64])[];
export declare function includeSet(self: HangCatalogSkipped, value: ([string, rt.u64])[]): void;
export declare function isEmpty(self: HangCatalogSkipped): boolean;
export declare function version(self: HangCatalogSkipped): rt.u64 | undefined;
export { default$ as default };

// HangCatalogStats.ts
import * as rt from "./rt.ts";
export type HangCatalogStats = rt.Handle<"HangCatalogStats">;
export declare function debug(self: HangCatalogStats): string;
export declare function clone(self: HangCatalogStats): HangCatalogStats;
export declare function eq(a: HangCatalogStats, b: HangCatalogStats): boolean;
export declare function trackGet(self: HangCatalogStats): string;
export declare function trackSet(self: HangCatalogStats, value: string): void;
export declare function new$(track: string): HangCatalogStats;
export { new$ as new };

// HangCatalogStereo.ts
export type HangCatalogStereo = {
    tag: "Mono";
} | {
    tag: "LeftRight";
} | {
    tag: "TopBottom";
} | {
    tag: "Unknown";
    _0: string;
};
export declare function toString(self: HangCatalogStereo): string;
export declare function debug(self: HangCatalogStereo): string;
export declare function eq(a: HangCatalogStereo, b: HangCatalogStereo): boolean;

// HangCatalogText.ts
import * as rt from "./rt.ts";
import type { HangCatalogTextConfig } from "./HangCatalogTextConfig.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogText = rt.Handle<"HangCatalogText">;
export declare function debug(self: HangCatalogText): string;
export declare function clone(self: HangCatalogText): HangCatalogText;
export declare function eq(a: HangCatalogText, b: HangCatalogText): boolean;
export declare function default$(): HangCatalogText;
export declare function renditionsGet(self: HangCatalogText): ([string, HangCatalogTextConfig])[];
export declare function renditionsSet(self: HangCatalogText, value: ([string, HangCatalogTextConfig])[]): void;
export declare function insert(self: HangCatalogText, name: string, config: HangCatalogTextConfig): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalogText, name: string): HangCatalogTextConfig | undefined;
export declare function isEmpty(self: HangCatalogText): boolean;
export { default$ as default };

// HangCatalogTextConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogTextFormat } from "./HangCatalogTextFormat.ts";
import type { HangCatalogTextRole } from "./HangCatalogTextRole.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogTextConfig = rt.Handle<"HangCatalogTextConfig">;
export declare function debug(self: HangCatalogTextConfig): string;
export declare function clone(self: HangCatalogTextConfig): HangCatalogTextConfig;
export declare function eq(a: HangCatalogTextConfig, b: HangCatalogTextConfig): boolean;
export declare function broadcastGet(self: HangCatalogTextConfig): PathRelative | undefined;
export declare function broadcastSet(self: HangCatalogTextConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: HangCatalogTextConfig): string | undefined;
export declare function trackSet(self: HangCatalogTextConfig, value: string | undefined): void;
export declare function formatGet(self: HangCatalogTextConfig): HangCatalogTextFormat;
export declare function formatSet(self: HangCatalogTextConfig, value: HangCatalogTextFormat): void;
export declare function roleGet(self: HangCatalogTextConfig): HangCatalogTextRole;
export declare function roleSet(self: HangCatalogTextConfig, value: HangCatalogTextRole): void;
export declare function langGet(self: HangCatalogTextConfig): string | undefined;
export declare function langSet(self: HangCatalogTextConfig, value: string | undefined): void;
export declare function labelGet(self: HangCatalogTextConfig): string | undefined;
export declare function labelSet(self: HangCatalogTextConfig, value: string | undefined): void;
export declare function containerGet(self: HangCatalogTextConfig): HangCatalogContainer;
export declare function containerSet(self: HangCatalogTextConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: HangCatalogTextConfig): rt.Duration | undefined;
export declare function jitterSet(self: HangCatalogTextConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: HangCatalogTextConfig): rt.Duration | undefined;
export declare function delaySet(self: HangCatalogTextConfig, value: rt.Duration | undefined): void;
export declare function new$(format: HangCatalogTextFormat): HangCatalogTextConfig;
export { new$ as new };

// HangCatalogTextFormat.ts
export type HangCatalogTextFormat = {
    tag: "Vtt";
} | {
    tag: "Ttml";
} | {
    tag: "Utf8";
} | {
    tag: "Unknown";
    _0: string;
};
export declare function toString(self: HangCatalogTextFormat): string;
export declare function debug(self: HangCatalogTextFormat): string;
export declare function eq(a: HangCatalogTextFormat, b: HangCatalogTextFormat): boolean;
export declare function default$(): HangCatalogTextFormat;
export { default$ as default };

// HangCatalogTextRole.ts
export type HangCatalogTextRole = {
    tag: "Subtitle";
} | {
    tag: "Caption";
} | {
    tag: "Unknown";
    _0: string;
};
export declare function toString(self: HangCatalogTextRole): string;
export declare function debug(self: HangCatalogTextRole): string;
export declare function eq(a: HangCatalogTextRole, b: HangCatalogTextRole): boolean;
export declare function default$(): HangCatalogTextRole;
export { default$ as default };

// HangCatalogTimeline.ts
import * as rt from "./rt.ts";
import type { HangCatalogClock } from "./HangCatalogClock.ts";
export type HangCatalogTimeline = rt.Handle<"HangCatalogTimeline">;
export declare function debug(self: HangCatalogTimeline): string;
export declare function clone(self: HangCatalogTimeline): HangCatalogTimeline;
export declare function eq(a: HangCatalogTimeline, b: HangCatalogTimeline): boolean;
export declare function default$(): HangCatalogTimeline;
export declare function clockGet(self: HangCatalogTimeline): HangCatalogClock | undefined;
export declare function clockSet(self: HangCatalogTimeline, value: HangCatalogClock | undefined): void;
export declare function intervalGet(self: HangCatalogTimeline): rt.Duration | undefined;
export declare function intervalSet(self: HangCatalogTimeline, value: rt.Duration | undefined): void;
export declare function isEmpty(self: HangCatalogTimeline): boolean;
export { default$ as default };

// HangCatalogVideo.ts
import * as rt from "./rt.ts";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
import type { HangCatalogOrientation } from "./HangCatalogOrientation.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { HangCatalogVideoProperties } from "./HangCatalogVideoProperties.ts";
import type { HangError } from "./HangError.ts";
export type HangCatalogVideo = rt.Handle<"HangCatalogVideo">;
export declare function debug(self: HangCatalogVideo): string;
export declare function clone(self: HangCatalogVideo): HangCatalogVideo;
export declare function eq(a: HangCatalogVideo, b: HangCatalogVideo): boolean;
export declare function default$(): HangCatalogVideo;
export declare function renditionsGet(self: HangCatalogVideo): ([string, HangCatalogVideoConfig])[];
export declare function renditionsSet(self: HangCatalogVideo, value: ([string, HangCatalogVideoConfig])[]): void;
export declare function displayGet(self: HangCatalogVideo): HangCatalogDisplay | undefined;
export declare function displaySet(self: HangCatalogVideo, value: HangCatalogDisplay | undefined): void;
export declare function rotationGet(self: HangCatalogVideo): rt.f64 | undefined;
export declare function rotationSet(self: HangCatalogVideo, value: rt.f64 | undefined): void;
export declare function flipGet(self: HangCatalogVideo): boolean | undefined;
export declare function flipSet(self: HangCatalogVideo, value: boolean | undefined): void;
export declare function insert(self: HangCatalogVideo, name: string, config: HangCatalogVideoConfig): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalogVideo, name: string): HangCatalogVideoConfig | undefined;
export declare function isEmpty(self: HangCatalogVideo): boolean;
export declare function enabled(self: HangCatalogVideo): ([string, HangCatalogVideoConfig])[];
export declare function ranked(self: HangCatalogVideo): ([string, HangCatalogVideoConfig])[];
export declare function orientation(self: HangCatalogVideo, config: HangCatalogVideoConfig): HangCatalogOrientation | undefined;
export declare function setProperties(self: HangCatalogVideo, properties: HangCatalogVideoProperties): rt.Result<undefined, HangError>;
export { default$ as default };

// HangCatalogVideoCodec.ts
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
    _0: string;
};
export declare function toString(self: HangCatalogVideoCodec): string;
export declare function debug(self: HangCatalogVideoCodec): string;
export declare function eq(a: HangCatalogVideoCodec, b: HangCatalogVideoCodec): boolean;
export declare function kind(self: HangCatalogVideoCodec): HangCatalogVideoCodecKind;

// HangCatalogVideoCodecKind.ts
export type HangCatalogVideoCodecKind = "H264" | "H265" | "VP8" | "VP9" | "AV1" | "Unknown";
export declare function debug(self: HangCatalogVideoCodecKind): string;

// HangCatalogVideoConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogProjection } from "./HangCatalogProjection.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { PathRelative } from "./PathRelative.ts";
export type HangCatalogVideoConfig = rt.Handle<"HangCatalogVideoConfig">;
export declare function debug(self: HangCatalogVideoConfig): string;
export declare function clone(self: HangCatalogVideoConfig): HangCatalogVideoConfig;
export declare function eq(a: HangCatalogVideoConfig, b: HangCatalogVideoConfig): boolean;
export declare function broadcastGet(self: HangCatalogVideoConfig): PathRelative | undefined;
export declare function broadcastSet(self: HangCatalogVideoConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: HangCatalogVideoConfig): string | undefined;
export declare function trackSet(self: HangCatalogVideoConfig, value: string | undefined): void;
export declare function labelGet(self: HangCatalogVideoConfig): string | undefined;
export declare function labelSet(self: HangCatalogVideoConfig, value: string | undefined): void;
export declare function codecGet(self: HangCatalogVideoConfig): HangCatalogVideoCodec;
export declare function codecSet(self: HangCatalogVideoConfig, value: HangCatalogVideoCodec): void;
export declare function descriptionGet(self: HangCatalogVideoConfig): rt.Bytes | undefined;
export declare function descriptionSet(self: HangCatalogVideoConfig, value: Uint8Array | rt.Bytes | undefined): void;
export declare function codedWidthGet(self: HangCatalogVideoConfig): number | undefined;
export declare function codedWidthSet(self: HangCatalogVideoConfig, value: number | undefined): void;
export declare function codedHeightGet(self: HangCatalogVideoConfig): number | undefined;
export declare function codedHeightSet(self: HangCatalogVideoConfig, value: number | undefined): void;
export declare function displayAspectWidthGet(self: HangCatalogVideoConfig): number | undefined;
export declare function displayAspectWidthSet(self: HangCatalogVideoConfig, value: number | undefined): void;
export declare function displayAspectHeightGet(self: HangCatalogVideoConfig): number | undefined;
export declare function displayAspectHeightSet(self: HangCatalogVideoConfig, value: number | undefined): void;
export declare function colorGet(self: HangCatalogVideoConfig): HangCatalogColor | undefined;
export declare function colorSet(self: HangCatalogVideoConfig, value: HangCatalogColor | undefined): void;
export declare function projectionGet(self: HangCatalogVideoConfig): HangCatalogProjection | undefined;
export declare function projectionSet(self: HangCatalogVideoConfig, value: HangCatalogProjection | undefined): void;
export declare function stereoGet(self: HangCatalogVideoConfig): HangCatalogStereo | undefined;
export declare function stereoSet(self: HangCatalogVideoConfig, value: HangCatalogStereo | undefined): void;
export declare function interlacedGet(self: HangCatalogVideoConfig): boolean;
export declare function interlacedSet(self: HangCatalogVideoConfig, value: boolean): void;
export declare function bitrateGet(self: HangCatalogVideoConfig): rt.u64 | undefined;
export declare function bitrateSet(self: HangCatalogVideoConfig, value: rt.u64 | undefined): void;
export declare function enabledGet(self: HangCatalogVideoConfig): boolean;
export declare function enabledSet(self: HangCatalogVideoConfig, value: boolean): void;
export declare function preferenceGet(self: HangCatalogVideoConfig): number;
export declare function preferenceSet(self: HangCatalogVideoConfig, value: number): void;
export declare function framerateGet(self: HangCatalogVideoConfig): rt.f64 | undefined;
export declare function framerateSet(self: HangCatalogVideoConfig, value: rt.f64 | undefined): void;
export declare function reorderGet(self: HangCatalogVideoConfig): number | undefined;
export declare function reorderSet(self: HangCatalogVideoConfig, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: HangCatalogVideoConfig): boolean | undefined;
export declare function optimizeForLatencySet(self: HangCatalogVideoConfig, value: boolean | undefined): void;
export declare function containerGet(self: HangCatalogVideoConfig): HangCatalogContainer;
export declare function containerSet(self: HangCatalogVideoConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: HangCatalogVideoConfig): rt.Duration | undefined;
export declare function jitterSet(self: HangCatalogVideoConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: HangCatalogVideoConfig): rt.Duration | undefined;
export declare function delaySet(self: HangCatalogVideoConfig, value: rt.Duration | undefined): void;
export declare function new$(codec: HangCatalogVideoCodec): HangCatalogVideoConfig;
export declare function sameIdentity(self: HangCatalogVideoConfig, other: HangCatalogVideoConfig): boolean;
export { new$ as new };

// HangCatalogVideoProperties.ts
import * as rt from "./rt.ts";
import type { HangCatalogDisplay } from "./HangCatalogDisplay.ts";
export type HangCatalogVideoProperties = rt.Handle<"HangCatalogVideoProperties">;
export declare function debug(self: HangCatalogVideoProperties): string;
export declare function clone(self: HangCatalogVideoProperties): HangCatalogVideoProperties;
export declare function eq(a: HangCatalogVideoProperties, b: HangCatalogVideoProperties): boolean;
export declare function default$(): HangCatalogVideoProperties;
export declare function displayGet(self: HangCatalogVideoProperties): HangCatalogDisplay | undefined;
export declare function displaySet(self: HangCatalogVideoProperties, value: HangCatalogDisplay | undefined): void;
export declare function rotationGet(self: HangCatalogVideoProperties): rt.f64 | undefined;
export declare function rotationSet(self: HangCatalogVideoProperties, value: rt.f64 | undefined): void;
export declare function flipGet(self: HangCatalogVideoProperties): boolean | undefined;
export declare function flipSet(self: HangCatalogVideoProperties, value: boolean | undefined): void;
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
export declare function debug(self: HangCatalog_Extra): string;
export declare function clone(self: HangCatalog_Extra): HangCatalog_Extra;
export declare function eq(a: HangCatalog_Extra, b: HangCatalog_Extra): boolean;
export declare function default$(): HangCatalog_Extra;
export declare function videoGet(self: HangCatalog_Extra): HangCatalogVideo;
export declare function videoSet(self: HangCatalog_Extra, value: HangCatalogVideo): void;
export declare function audioGet(self: HangCatalog_Extra): HangCatalogAudio;
export declare function audioSet(self: HangCatalog_Extra, value: HangCatalogAudio): void;
export declare function syncGet(self: HangCatalog_Extra): HangCatalogTimeline;
export declare function syncSet(self: HangCatalog_Extra, value: HangCatalogTimeline): void;
export declare function textGet(self: HangCatalog_Extra): HangCatalogText;
export declare function textSet(self: HangCatalog_Extra, value: HangCatalogText): void;
export declare function jsonGet(self: HangCatalog_Extra): HangCatalogJson;
export declare function jsonSet(self: HangCatalog_Extra, value: HangCatalogJson): void;
export declare function binaryGet(self: HangCatalog_Extra): HangCatalogBinary;
export declare function binarySet(self: HangCatalog_Extra, value: HangCatalogBinary): void;
export declare function statsGet(self: HangCatalog_Extra): HangCatalogStats | undefined;
export declare function statsSet(self: HangCatalog_Extra, value: HangCatalogStats | undefined): void;
export declare function echoGet(self: HangCatalog_Extra): HangCatalogEcho | undefined;
export declare function echoSet(self: HangCatalog_Extra, value: HangCatalogEcho | undefined): void;
export declare function includeGet(self: HangCatalog_Extra): ([string, HangCatalogInclude])[];
export declare function includeSet(self: HangCatalog_Extra, value: ([string, HangCatalogInclude])[]): void;
export declare function extGet(self: HangCatalog_Extra): HangCatalog_Extra_;
export declare function extSet(self: HangCatalog_Extra, value: HangCatalog_Extra_): void;
export declare function skippedGet(self: HangCatalog_Extra): HangCatalogSkipped;
export declare function skippedSet(self: HangCatalog_Extra, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: HangCatalog_Extra): rt.Result<undefined, HangError>;
export declare function withoutExt(self: HangCatalog_Extra): HangCatalog;
export declare function fromSlice(v: Uint8Array | rt.Bytes): rt.Result<HangCatalog_Extra, HangError>;
export declare function fromReader(reader: Uint8Array | rt.Bytes): rt.Result<HangCatalog_Extra, HangError>;
export declare function toJson(self: HangCatalog_Extra): rt.Result<string, HangError>;
export declare function toVec(self: HangCatalog_Extra): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: HangCatalog_Extra, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;
export { default$ as default };

// HangCatalog_Extra_.ts
import * as rt from "./rt.ts";
import type { HangError } from "./HangError.ts";
import type { Json } from "./Json.ts";
export type HangCatalog_Extra_ = rt.Handle<"HangCatalog_Extra_">;
export declare function debug(self: HangCatalog_Extra_): string;
export declare function clone(self: HangCatalog_Extra_): HangCatalog_Extra_;
export declare function eq(a: HangCatalog_Extra_, b: HangCatalog_Extra_): boolean;
export declare function default$(): HangCatalog_Extra_;
export declare function get(self: HangCatalog_Extra_, name: string): Json | undefined;
export declare function iter(self: HangCatalog_Extra_): ([string, Json])[];
export declare function len(self: HangCatalog_Extra_): rt.u64;
export declare function isEmpty(self: HangCatalog_Extra_): boolean;
export declare function set(self: HangCatalog_Extra_, name: string, value: Json): rt.Result<undefined, HangError>;
export declare function remove(self: HangCatalog_Extra_, name: string): Json | undefined;
export { default$ as default };

// HangContainerFrame.ts
import * as rt from "./rt.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { HangError } from "./HangError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangContainerFrame = {
    timestamp: Timestamp;
    payload: Uint8Array;
};
export declare function debug(self: HangContainerFrame): string;
export declare function encode(self: HangContainerFrame, buf: rt.Place<Uint8Array>): rt.Result<undefined, HangError>;
export declare function decode(buf: Uint8Array | rt.Bytes): rt.Result<HangContainerFrame, HangError>;
export declare function writeTo(self: HangContainerFrame, group: GroupProducer): rt.Result<undefined, HangError>;

// HangEchoArrival.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { Timestamp } from "./Timestamp.ts";
export type HangEchoArrival = rt.Handle<"HangEchoArrival">;
export declare function debug(self: HangEchoArrival): string;
export declare function clone(self: HangEchoArrival): HangEchoArrival;
export declare function eq(a: HangEchoArrival, b: HangEchoArrival): boolean;
export declare function timestampGet(self: HangEchoArrival): Timestamp;
export declare function timestampSet(self: HangEchoArrival, value: Timestamp): void;
export declare function wallGet(self: HangEchoArrival): ClockWall;
export declare function wallSet(self: HangEchoArrival, value: ClockWall): void;
export declare function new$(timestamp: Timestamp, wall: ClockWall): HangEchoArrival;
export { new$ as new };

// HangEchoRendition.ts
import * as rt from "./rt.ts";
import type { HangEchoArrival } from "./HangEchoArrival.ts";
export type HangEchoRendition = rt.Handle<"HangEchoRendition">;
export declare function debug(self: HangEchoRendition): string;
export declare function clone(self: HangEchoRendition): HangEchoRendition;
export declare function eq(a: HangEchoRendition, b: HangEchoRendition): boolean;
export declare function default$(): HangEchoRendition;
export declare function framesGet(self: HangEchoRendition): rt.u64;
export declare function framesSet(self: HangEchoRendition, value: rt.u64): void;
export declare function bytesGet(self: HangEchoRendition): rt.u64;
export declare function bytesSet(self: HangEchoRendition, value: rt.u64): void;
export declare function decodedGet(self: HangEchoRendition): rt.u64;
export declare function decodedSet(self: HangEchoRendition, value: rt.u64): void;
export declare function lateGet(self: HangEchoRendition): rt.u64;
export declare function lateSet(self: HangEchoRendition, value: rt.u64): void;
export declare function errorsGet(self: HangEchoRendition): rt.u64;
export declare function errorsSet(self: HangEchoRendition, value: rt.u64): void;
export declare function stallsGet(self: HangEchoRendition): rt.u64;
export declare function stallsSet(self: HangEchoRendition, value: rt.u64): void;
export declare function underrunsGet(self: HangEchoRendition): rt.u64;
export declare function underrunsSet(self: HangEchoRendition, value: rt.u64): void;
export declare function stalledGet(self: HangEchoRendition): rt.Duration;
export declare function stalledSet(self: HangEchoRendition, value: rt.Duration): void;
export declare function arrivalGet(self: HangEchoRendition): HangEchoArrival | undefined;
export declare function arrivalSet(self: HangEchoRendition, value: HangEchoArrival | undefined): void;
export { default$ as default };

// HangEchoSnapshot.ts
import * as rt from "./rt.ts";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangEchoSnapshot = rt.Handle<"HangEchoSnapshot">;
export declare function debug(self: HangEchoSnapshot): string;
export declare function clone(self: HangEchoSnapshot): HangEchoSnapshot;
export declare function eq(a: HangEchoSnapshot, b: HangEchoSnapshot): boolean;
export declare function default$(): HangEchoSnapshot;
export declare function transportGet(self: HangEchoSnapshot): HangStatsTransport;
export declare function transportSet(self: HangEchoSnapshot, value: HangStatsTransport): void;
export declare function renditionsGet(self: HangEchoSnapshot): ([string, HangEchoRendition])[];
export declare function renditionsSet(self: HangEchoSnapshot, value: ([string, HangEchoRendition])[]): void;
export { default$ as default };

// HangEchoSnapshotString.ts
import * as rt from "./rt.ts";
import type { HangEchoRendition } from "./HangEchoRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangEchoSnapshotString = rt.Handle<"HangEchoSnapshotString">;
export declare function debug(self: HangEchoSnapshotString): string;
export declare function clone(self: HangEchoSnapshotString): HangEchoSnapshotString;
export declare function eq(a: HangEchoSnapshotString, b: HangEchoSnapshotString): boolean;
export declare function default$(): HangEchoSnapshotString;
export declare function transportGet(self: HangEchoSnapshotString): HangStatsTransport;
export declare function transportSet(self: HangEchoSnapshotString, value: HangStatsTransport): void;
export declare function renditionsGet(self: HangEchoSnapshotString): ([string, HangEchoRendition])[];
export declare function renditionsSet(self: HangEchoSnapshotString, value: ([string, HangEchoRendition])[]): void;
export declare function extGet(self: HangEchoSnapshotString): string;
export declare function extSet(self: HangEchoSnapshotString, value: string): void;
export { default$ as default };

// HangError.ts
import * as rt from "./rt.ts";
export type HangError = rt.Handle<"HangError">;
export declare function toString(self: HangError): string;
export declare function debug(self: HangError): string;
export declare function clone(self: HangError): HangError;

// HangHealthConnection.ts
import * as rt from "./rt.ts";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthConnection = rt.Handle<"HangHealthConnection">;
export declare function debug(self: HangHealthConnection): string;
export declare function clone(self: HangHealthConnection): HangHealthConnection;
export declare function eq(a: HangHealthConnection, b: HangHealthConnection): boolean;
export declare function default$(): HangHealthConnection;
export declare function verdictGet(self: HangHealthConnection): HangHealthVerdict;
export declare function verdictSet(self: HangHealthConnection, value: HangHealthVerdict): void;
export declare function evidenceGet(self: HangHealthConnection): HangHealthEvidence[];
export declare function evidenceSet(self: HangHealthConnection, value: HangHealthEvidence[]): void;
export declare function staleGet(self: HangHealthConnection): boolean;
export declare function staleSet(self: HangHealthConnection, value: boolean): void;
export declare function lostBytesGet(self: HangHealthConnection): rt.u64 | undefined;
export declare function lostBytesSet(self: HangHealthConnection, value: rt.u64 | undefined): void;
export declare function lostPacketsGet(self: HangHealthConnection): rt.u64 | undefined;
export declare function lostPacketsSet(self: HangHealthConnection, value: rt.u64 | undefined): void;
export { default$ as default };

// HangHealthEvidence.ts
import * as rt from "./rt.ts";
import type { HangHealthInput } from "./HangHealthInput.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthEvidence = rt.Handle<"HangHealthEvidence">;
export declare function debug(self: HangHealthEvidence): string;
export declare function clone(self: HangHealthEvidence): HangHealthEvidence;
export declare function eq(a: HangHealthEvidence, b: HangHealthEvidence): boolean;
export declare function inputGet(self: HangHealthEvidence): HangHealthInput;
export declare function inputSet(self: HangHealthEvidence, value: HangHealthInput): void;
export declare function valueGet(self: HangHealthEvidence): rt.f64 | undefined;
export declare function valueSet(self: HangHealthEvidence, value: rt.f64 | undefined): void;
export declare function verdictGet(self: HangHealthEvidence): HangHealthVerdict;
export declare function verdictSet(self: HangHealthEvidence, value: HangHealthVerdict): void;

// HangHealthInput.ts
export type HangHealthInput = "Rtt" | "Loss" | "Headroom" | "Skipped" | "Late" | "Errors" | "Stalled";
export declare function debug(self: HangHealthInput): string;

// HangHealthLimitsDuration.ts
import * as rt from "./rt.ts";
export type HangHealthLimitsDuration = {
    degraded: rt.Duration;
    unhealthy: rt.Duration;
};
export declare function debug(self: HangHealthLimitsDuration): string;
export declare function eq(a: HangHealthLimitsDuration, b: HangHealthLimitsDuration): boolean;

// HangHealthLimitsF64.ts
import * as rt from "./rt.ts";
export type HangHealthLimitsF64 = {
    degraded: rt.f64;
    unhealthy: rt.f64;
};
export declare function debug(self: HangHealthLimitsF64): string;
export declare function eq(a: HangHealthLimitsF64, b: HangHealthLimitsF64): boolean;

// HangHealthObserver.ts
import * as rt from "./rt.ts";
import type { Identity } from "./Identity.ts";
import type { Path } from "./Path.ts";
export type HangHealthObserver = rt.Handle<"HangHealthObserver">;
export declare function debug(self: HangHealthObserver): string;
export declare function clone(self: HangHealthObserver): HangHealthObserver;
export declare function eq(a: HangHealthObserver, b: HangHealthObserver): boolean;
export declare function pathGet(self: HangHealthObserver): Path;
export declare function pathSet(self: HangHealthObserver, value: Path): void;
export declare function identityGet(self: HangHealthObserver): Identity | undefined;
export declare function identitySet(self: HangHealthObserver, value: Identity | undefined): void;
export declare function new$(path: Path, identity: Identity | undefined): HangHealthObserver;
export { new$ as new };

// HangHealthPublisherThresholds.ts
import * as rt from "./rt.ts";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthPublisherThresholds = rt.Handle<"HangHealthPublisherThresholds">;
export declare function debug(self: HangHealthPublisherThresholds): string;
export declare function clone(self: HangHealthPublisherThresholds): HangHealthPublisherThresholds;
export declare function eq(a: HangHealthPublisherThresholds, b: HangHealthPublisherThresholds): boolean;
export declare function skippedGet(self: HangHealthPublisherThresholds): HangHealthLimitsF64;
export declare function skippedSet(self: HangHealthPublisherThresholds, value: HangHealthLimitsF64): void;

// HangHealthRendition.ts
import * as rt from "./rt.ts";
import type { HangHealthEvidence } from "./HangHealthEvidence.ts";
import type { HangHealthVerdict } from "./HangHealthVerdict.ts";
export type HangHealthRendition = rt.Handle<"HangHealthRendition">;
export declare function debug(self: HangHealthRendition): string;
export declare function clone(self: HangHealthRendition): HangHealthRendition;
export declare function eq(a: HangHealthRendition, b: HangHealthRendition): boolean;
export declare function default$(): HangHealthRendition;
export declare function verdictGet(self: HangHealthRendition): HangHealthVerdict;
export declare function verdictSet(self: HangHealthRendition, value: HangHealthVerdict): void;
export declare function evidenceGet(self: HangHealthRendition): HangHealthEvidence[];
export declare function evidenceSet(self: HangHealthRendition, value: HangHealthEvidence[]): void;
export declare function framesGet(self: HangHealthRendition): rt.u64 | undefined;
export declare function framesSet(self: HangHealthRendition, value: rt.u64 | undefined): void;
export declare function bytesGet(self: HangHealthRendition): rt.u64 | undefined;
export declare function bytesSet(self: HangHealthRendition, value: rt.u64 | undefined): void;
export declare function bitrateGet(self: HangHealthRendition): rt.u64 | undefined;
export declare function bitrateSet(self: HangHealthRendition, value: rt.u64 | undefined): void;
export { default$ as default };

// HangHealthReportEchoSnapshotString.ts
import * as rt from "./rt.ts";
import type { HangEchoSnapshotString } from "./HangEchoSnapshotString.ts";
import type { HangHealthObserver } from "./HangHealthObserver.ts";
export type HangHealthReportEchoSnapshotString = rt.Handle<"HangHealthReportEchoSnapshotString">;
export declare function debug(self: HangHealthReportEchoSnapshotString): string;
export declare function clone(self: HangHealthReportEchoSnapshotString): HangHealthReportEchoSnapshotString;
export declare function eq(a: HangHealthReportEchoSnapshotString, b: HangHealthReportEchoSnapshotString): boolean;
export declare function observerGet(self: HangHealthReportEchoSnapshotString): HangHealthObserver;
export declare function observerSet(self: HangHealthReportEchoSnapshotString, value: HangHealthObserver): void;
export declare function snapshotGet(self: HangHealthReportEchoSnapshotString): HangEchoSnapshotString;
export declare function snapshotSet(self: HangHealthReportEchoSnapshotString, value: HangEchoSnapshotString): void;
export declare function new$(observer: HangHealthObserver, snapshot: HangEchoSnapshotString): HangHealthReportEchoSnapshotString;
export { new$ as new };

// HangHealthReportStatsSnapshotString.ts
import * as rt from "./rt.ts";
import type { HangHealthObserver } from "./HangHealthObserver.ts";
import type { HangStatsSnapshotString } from "./HangStatsSnapshotString.ts";
export type HangHealthReportStatsSnapshotString = rt.Handle<"HangHealthReportStatsSnapshotString">;
export declare function debug(self: HangHealthReportStatsSnapshotString): string;
export declare function clone(self: HangHealthReportStatsSnapshotString): HangHealthReportStatsSnapshotString;
export declare function eq(a: HangHealthReportStatsSnapshotString, b: HangHealthReportStatsSnapshotString): boolean;
export declare function observerGet(self: HangHealthReportStatsSnapshotString): HangHealthObserver;
export declare function observerSet(self: HangHealthReportStatsSnapshotString, value: HangHealthObserver): void;
export declare function snapshotGet(self: HangHealthReportStatsSnapshotString): HangStatsSnapshotString;
export declare function snapshotSet(self: HangHealthReportStatsSnapshotString, value: HangStatsSnapshotString): void;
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
import type { HangHealthPublisherThresholds } from "./HangHealthPublisherThresholds.ts";
import type { HangHealthTransportThresholds } from "./HangHealthTransportThresholds.ts";
import type { HangHealthViewerThresholds } from "./HangHealthViewerThresholds.ts";
export type HangHealthThresholds = rt.Handle<"HangHealthThresholds">;
export declare function debug(self: HangHealthThresholds): string;
export declare function clone(self: HangHealthThresholds): HangHealthThresholds;
export declare function eq(a: HangHealthThresholds, b: HangHealthThresholds): boolean;
export declare function default$(): HangHealthThresholds;
export declare function staleGet(self: HangHealthThresholds): rt.Duration;
export declare function staleSet(self: HangHealthThresholds, value: rt.Duration): void;
export declare function transportGet(self: HangHealthThresholds): HangHealthTransportThresholds;
export declare function transportSet(self: HangHealthThresholds, value: HangHealthTransportThresholds): void;
export declare function publisherGet(self: HangHealthThresholds): HangHealthPublisherThresholds;
export declare function publisherSet(self: HangHealthThresholds, value: HangHealthPublisherThresholds): void;
export declare function viewerGet(self: HangHealthThresholds): HangHealthViewerThresholds;
export declare function viewerSet(self: HangHealthThresholds, value: HangHealthViewerThresholds): void;
export { default$ as default };

// HangHealthTransportThresholds.ts
import * as rt from "./rt.ts";
import type { HangHealthLimitsDuration } from "./HangHealthLimitsDuration.ts";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthTransportThresholds = rt.Handle<"HangHealthTransportThresholds">;
export declare function debug(self: HangHealthTransportThresholds): string;
export declare function clone(self: HangHealthTransportThresholds): HangHealthTransportThresholds;
export declare function eq(a: HangHealthTransportThresholds, b: HangHealthTransportThresholds): boolean;
export declare function rttGet(self: HangHealthTransportThresholds): HangHealthLimitsDuration;
export declare function rttSet(self: HangHealthTransportThresholds, value: HangHealthLimitsDuration): void;
export declare function lossGet(self: HangHealthTransportThresholds): HangHealthLimitsF64;
export declare function lossSet(self: HangHealthTransportThresholds, value: HangHealthLimitsF64): void;
export declare function headroomGet(self: HangHealthTransportThresholds): HangHealthLimitsF64;
export declare function headroomSet(self: HangHealthTransportThresholds, value: HangHealthLimitsF64): void;

// HangHealthVerdict.ts
export type HangHealthVerdict = "Unknown" | "Healthy" | "Degraded" | "Unhealthy";
export declare function debug(self: HangHealthVerdict): string;
export declare function partialCmp(a: HangHealthVerdict, b: HangHealthVerdict): number | undefined;
export declare function cmp(a: HangHealthVerdict, b: HangHealthVerdict): number;
export declare function default$(): HangHealthVerdict;
export { default$ as default };

// HangHealthViewerThresholds.ts
import * as rt from "./rt.ts";
import type { HangHealthLimitsF64 } from "./HangHealthLimitsF64.ts";
export type HangHealthViewerThresholds = rt.Handle<"HangHealthViewerThresholds">;
export declare function debug(self: HangHealthViewerThresholds): string;
export declare function clone(self: HangHealthViewerThresholds): HangHealthViewerThresholds;
export declare function eq(a: HangHealthViewerThresholds, b: HangHealthViewerThresholds): boolean;
export declare function lateGet(self: HangHealthViewerThresholds): HangHealthLimitsF64;
export declare function lateSet(self: HangHealthViewerThresholds, value: HangHealthLimitsF64): void;
export declare function errorsGet(self: HangHealthViewerThresholds): HangHealthLimitsF64;
export declare function errorsSet(self: HangHealthViewerThresholds, value: HangHealthLimitsF64): void;
export declare function stalledGet(self: HangHealthViewerThresholds): HangHealthLimitsF64;
export declare function stalledSet(self: HangHealthViewerThresholds, value: HangHealthLimitsF64): void;

// HangStatsRendition.ts
import * as rt from "./rt.ts";
export type HangStatsRendition = rt.Handle<"HangStatsRendition">;
export declare function debug(self: HangStatsRendition): string;
export declare function clone(self: HangStatsRendition): HangStatsRendition;
export declare function eq(a: HangStatsRendition, b: HangStatsRendition): boolean;
export declare function default$(): HangStatsRendition;
export declare function framesGet(self: HangStatsRendition): rt.u64;
export declare function framesSet(self: HangStatsRendition, value: rt.u64): void;
export declare function bytesGet(self: HangStatsRendition): rt.u64;
export declare function bytesSet(self: HangStatsRendition, value: rt.u64): void;
export declare function keyframesGet(self: HangStatsRendition): rt.u64;
export declare function keyframesSet(self: HangStatsRendition, value: rt.u64): void;
export declare function skippedGet(self: HangStatsRendition): rt.u64;
export declare function skippedSet(self: HangStatsRendition, value: rt.u64): void;
export declare function bitrateGet(self: HangStatsRendition): rt.u64 | undefined;
export declare function bitrateSet(self: HangStatsRendition, value: rt.u64 | undefined): void;
export { default$ as default };

// HangStatsSnapshot.ts
import * as rt from "./rt.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangStatsSnapshot = rt.Handle<"HangStatsSnapshot">;
export declare function debug(self: HangStatsSnapshot): string;
export declare function clone(self: HangStatsSnapshot): HangStatsSnapshot;
export declare function eq(a: HangStatsSnapshot, b: HangStatsSnapshot): boolean;
export declare function default$(): HangStatsSnapshot;
export declare function transportGet(self: HangStatsSnapshot): HangStatsTransport;
export declare function transportSet(self: HangStatsSnapshot, value: HangStatsTransport): void;
export declare function renditionsGet(self: HangStatsSnapshot): ([string, HangStatsRendition])[];
export declare function renditionsSet(self: HangStatsSnapshot, value: ([string, HangStatsRendition])[]): void;
export { default$ as default };

// HangStatsSnapshotString.ts
import * as rt from "./rt.ts";
import type { HangStatsRendition } from "./HangStatsRendition.ts";
import type { HangStatsTransport } from "./HangStatsTransport.ts";
export type HangStatsSnapshotString = rt.Handle<"HangStatsSnapshotString">;
export declare function debug(self: HangStatsSnapshotString): string;
export declare function clone(self: HangStatsSnapshotString): HangStatsSnapshotString;
export declare function eq(a: HangStatsSnapshotString, b: HangStatsSnapshotString): boolean;
export declare function default$(): HangStatsSnapshotString;
export declare function transportGet(self: HangStatsSnapshotString): HangStatsTransport;
export declare function transportSet(self: HangStatsSnapshotString, value: HangStatsTransport): void;
export declare function renditionsGet(self: HangStatsSnapshotString): ([string, HangStatsRendition])[];
export declare function renditionsSet(self: HangStatsSnapshotString, value: ([string, HangStatsRendition])[]): void;
export declare function extGet(self: HangStatsSnapshotString): string;
export declare function extSet(self: HangStatsSnapshotString, value: string): void;
export { default$ as default };

// HangStatsTransport.ts
import * as rt from "./rt.ts";
export type HangStatsTransport = rt.Handle<"HangStatsTransport">;
export declare function debug(self: HangStatsTransport): string;
export declare function clone(self: HangStatsTransport): HangStatsTransport;
export declare function eq(a: HangStatsTransport, b: HangStatsTransport): boolean;
export declare function default$(): HangStatsTransport;
export declare function rttGet(self: HangStatsTransport): rt.Duration | undefined;
export declare function rttSet(self: HangStatsTransport, value: rt.Duration | undefined): void;
export declare function rateGet(self: HangStatsTransport): rt.u64 | undefined;
export declare function rateSet(self: HangStatsTransport, value: rt.u64 | undefined): void;
export declare function lostBytesGet(self: HangStatsTransport): rt.u64 | undefined;
export declare function lostBytesSet(self: HangStatsTransport, value: rt.u64 | undefined): void;
export declare function lostPacketsGet(self: HangStatsTransport): rt.u64 | undefined;
export declare function lostPacketsSet(self: HangStatsTransport, value: rt.u64 | undefined): void;
export declare function sentBytesGet(self: HangStatsTransport): rt.u64 | undefined;
export declare function sentBytesSet(self: HangStatsTransport, value: rt.u64 | undefined): void;
export declare function uptimeGet(self: HangStatsTransport): rt.Duration | undefined;
export declare function uptimeSet(self: HangStatsTransport, value: rt.Duration | undefined): void;
export declare function ageGet(self: HangStatsTransport): rt.Duration | undefined;
export declare function ageSet(self: HangStatsTransport, value: rt.Duration | undefined): void;
export { default$ as default };

// Identity.ts
import * as rt from "./rt.ts";
export type Identity = rt.Handle<"Identity">;
export declare function toString(self: Identity): string;
export declare function debug(self: Identity): string;
export declare function clone(self: Identity): Identity;
export declare function eq(a: Identity, b: Identity): boolean;
export declare function hash(self: Identity): rt.u64;
export declare function partialCmp(a: Identity, b: Identity): number | undefined;
export declare function cmp(a: Identity, b: Identity): number;
export declare function random(): Identity;
export declare function asStr(self: Identity): string;
export declare function isMinted(self: Identity): boolean;

// Instant.ts
import * as rt from "./rt.ts";
export type Instant = rt.Handle<"Instant">;
export declare function debug(self: Instant): string;
export declare function clone(self: Instant): Instant;
export declare function eq(a: Instant, b: Instant): boolean;
export declare function hash(self: Instant): rt.u64;
export declare function partialCmp(a: Instant, b: Instant): number | undefined;
export declare function cmp(a: Instant, b: Instant): number;

// InvalidPrefix.ts
export type InvalidPrefix = {
    tag: "Wildcard";
    _0: string;
} | {
    tag: "EmptySegment";
} | {
    tag: "InvalidSegment";
    _0: string;
} | {
    tag: "TooManySegments";
};
export declare function toString(self: InvalidPrefix): string;
export declare function debug(self: InvalidPrefix): string;
export declare function eq(a: InvalidPrefix, b: InvalidPrefix): boolean;

// IoError.ts
import * as rt from "./rt.ts";
import type { IoErrorKind } from "./IoErrorKind.ts";
export type IoError = rt.Handle<"IoError">;
export declare function toString(self: IoError): string;
export declare function debug(self: IoError): string;
export declare function kind(self: IoError): IoErrorKind;
export declare function rawOsError(self: IoError): number | undefined;

// IoErrorKind.ts
import * as rt from "./rt.ts";
export type IoErrorKind = rt.Opaque<"IoErrorKind">;
export declare function toString(self: IoErrorKind): string;
export declare function debug(self: IoErrorKind): string;
export declare function eq(a: IoErrorKind, b: IoErrorKind): boolean;
export declare function hash(self: IoErrorKind): rt.u64;
export declare function partialCmp(a: IoErrorKind, b: IoErrorKind): number | undefined;
export declare function cmp(a: IoErrorKind, b: IoErrorKind): number;

// Json.ts
import * as rt from "./rt.ts";
export type Json = rt.Handle<"Json">;
export declare function parse(input: string): rt.Result<Json, string>;
export declare function toText(self: Json): string;

// KuicLimits.ts
import * as rt from "./rt.ts";
import type { KuicRate } from "./KuicRate.ts";
export type KuicLimits = rt.Handle<"KuicLimits">;
export declare function debug(self: KuicLimits): string;
export declare function clone(self: KuicLimits): KuicLimits;
export declare function eq(a: KuicLimits, b: KuicLimits): boolean;
export declare function default$(): KuicLimits;
export declare function maxStreamsGet(self: KuicLimits): rt.u64 | undefined;
export declare function maxStreamsSet(self: KuicLimits, value: rt.u64 | undefined): void;
export declare function receiveWindowGet(self: KuicLimits): rt.u64 | undefined;
export declare function receiveWindowSet(self: KuicLimits, value: rt.u64 | undefined): void;
export declare function streamReceiveWindowGet(self: KuicLimits): rt.u64 | undefined;
export declare function streamReceiveWindowSet(self: KuicLimits, value: rt.u64 | undefined): void;
export declare function sendWindowGet(self: KuicLimits): rt.u64 | undefined;
export declare function sendWindowSet(self: KuicLimits, value: rt.u64 | undefined): void;
export declare function receiveRateGet(self: KuicLimits): KuicRate | undefined;
export declare function receiveRateSet(self: KuicLimits, value: KuicRate | undefined): void;
export declare function sendRateGet(self: KuicLimits): KuicRate | undefined;
export declare function sendRateSet(self: KuicLimits, value: KuicRate | undefined): void;
export declare function pingIntervalGet(self: KuicLimits): rt.Duration | undefined;
export declare function pingIntervalSet(self: KuicLimits, value: rt.Duration | undefined): void;
export declare function validate(self: KuicLimits): rt.Result<undefined, string>;
export { default$ as default };

// KuicRate.ts
import * as rt from "./rt.ts";
export type KuicRate = {
    tag: "Unlimited";
} | {
    tag: "BytesPerSecond";
    _0: rt.u64;
};
export declare function debug(self: KuicRate): string;
export declare function eq(a: KuicRate, b: KuicRate): boolean;

// KuicSockAdmissionAdmission.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { KuicSockAdmissionAdmitted } from "./KuicSockAdmissionAdmitted.ts";
export type KuicSockAdmissionAdmission = rt.Handle<"KuicSockAdmissionAdmission">;
export declare function debug(self: KuicSockAdmissionAdmission): string;
export declare function clone(self: KuicSockAdmissionAdmission): KuicSockAdmissionAdmission;
export declare function default$(): KuicSockAdmissionAdmission;
export declare function enter(self: KuicSockAdmissionAdmission): KuicSockAdmissionAdmitted | undefined;
export declare function drain(self: KuicSockAdmissionAdmission): void;
export declare function close(self: KuicSockAdmissionAdmission): rt.Call<ClockInstant>;
export { default$ as default };

// KuicSockAdmissionAdmitted.ts
import * as rt from "./rt.ts";
export type KuicSockAdmissionAdmitted = rt.Handle<"KuicSockAdmissionAdmitted">;
export declare function debug(self: KuicSockAdmissionAdmitted): string;

// KuicSockDemuxCounters.ts
import * as rt from "./rt.ts";
import type { KuicSockDemuxDiscard } from "./KuicSockDemuxDiscard.ts";
export type KuicSockDemuxCounters = rt.Handle<"KuicSockDemuxCounters">;
export declare function debug(self: KuicSockDemuxCounters): string;
export declare function clone(self: KuicSockDemuxCounters): KuicSockDemuxCounters;
export declare function default$(): KuicSockDemuxCounters;
export declare function discard(self: KuicSockDemuxCounters, reason: KuicSockDemuxDiscard): void;
export declare function get(self: KuicSockDemuxCounters, reason: KuicSockDemuxDiscard): rt.u64;
export { default$ as default };

// KuicSockDemuxDiscard.ts
export type KuicSockDemuxDiscard = "Stun" | "Unknown" | "Unclaimed" | "Overflow";
export declare function debug(self: KuicSockDemuxDiscard): string;
export declare function ALL(): KuicSockDemuxDiscard[];
export declare function asStr(self: KuicSockDemuxDiscard): string;

// KuicSockDemuxPin.ts
import * as rt from "./rt.ts";
export type KuicSockDemuxPin = rt.Handle<"KuicSockDemuxPin">;
export declare function debug(self: KuicSockDemuxPin): string;

// KuicSockUdpEcnCodepoint.ts
export type KuicSockUdpEcnCodepoint = "Ect0" | "Ect1" | "Ce";
export declare function debug(self: KuicSockUdpEcnCodepoint): string;
export declare function fromBits(x: number): KuicSockUdpEcnCodepoint | undefined;

// Level.ts
export type Level = "Error" | "Warn" | "Info" | "Debug" | "Trace";
export declare function toString(self: Level): string;
export declare function partialCmp(a: Level, b: Level): number | undefined;
export declare function cmp(a: Level, b: Level): number;

// MetaConsumer.ts
import * as rt from "./rt.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaSubscriber } from "./MetaSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MetaConsumer = rt.Handle<"MetaConsumer">;
export declare function clone(self: MetaConsumer): MetaConsumer;
export declare function name(self: MetaConsumer): string;
export declare function broadcast(self: MetaConsumer): BroadcastInfo;
export declare function subscribe(self: MetaConsumer, subscription: TrackSubscription | undefined): rt.Call<rt.Result<MetaSubscriber, Error_>>;

// MetaGroup.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameInfo } from "./FrameInfo.ts";
export type MetaGroup = rt.Handle<"MetaGroup">;
export declare function debug(self: MetaGroup): string;
export declare function index(self: MetaGroup): rt.u64;
export declare function nextHeader(self: MetaGroup): rt.Call<rt.Result<FrameInfo | undefined, Error_>>;
export declare function startGet(self: MetaGroup): rt.u64;

// MetaSubscriber.ts
import * as rt from "./rt.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { MetaGroup } from "./MetaGroup.ts";
import type { TrackControl } from "./TrackControl.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MetaSubscriber = rt.Handle<"MetaSubscriber">;
export declare function info(self: MetaSubscriber): TrackInfo;
export declare function name(self: MetaSubscriber): string;
export declare function broadcast(self: MetaSubscriber): BroadcastInfo;
export declare function control(self: MetaSubscriber): TrackControl;
export declare function recvGroup(self: MetaSubscriber): rt.Call<rt.Result<MetaGroup | undefined, Error_>>;
export declare function finished(self: MetaSubscriber): rt.Call<rt.Result<TrackPosition, Error_>>;
export declare function update(self: MetaSubscriber, subscription: TrackSubscription): rt.Result<undefined, Error_>;

// MoqJsonTimedCatalog.ts
import * as rt from "./rt.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalog = rt.Handle<"MoqJsonTimedCatalog">;
export declare function debug(self: MoqJsonTimedCatalog): string;
export declare function clone(self: MoqJsonTimedCatalog): MoqJsonTimedCatalog;
export declare function eq(a: MoqJsonTimedCatalog, b: MoqJsonTimedCatalog): boolean;
export declare function valueGet(self: MoqJsonTimedCatalog): HangCatalog;
export declare function valueSet(self: MoqJsonTimedCatalog, value: HangCatalog): void;
export declare function atGet(self: MoqJsonTimedCatalog): Timestamp;
export declare function atSet(self: MoqJsonTimedCatalog, value: Timestamp): void;
export declare function new$(value: HangCatalog, at: Timestamp): MoqJsonTimedCatalog;
export { new$ as new };

// MoqJsonTimedCatalogExt.ts
import * as rt from "./rt.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalogExt = rt.Handle<"MoqJsonTimedCatalogExt">;
export declare function debug(self: MoqJsonTimedCatalogExt): string;
export declare function clone(self: MoqJsonTimedCatalogExt): MoqJsonTimedCatalogExt;
export declare function eq(a: MoqJsonTimedCatalogExt, b: MoqJsonTimedCatalogExt): boolean;
export declare function valueGet(self: MoqJsonTimedCatalogExt): HangCatalogExt;
export declare function valueSet(self: MoqJsonTimedCatalogExt, value: HangCatalogExt): void;
export declare function atGet(self: MoqJsonTimedCatalogExt): Timestamp;
export declare function atSet(self: MoqJsonTimedCatalogExt, value: Timestamp): void;
export declare function new$(value: HangCatalogExt, at: Timestamp): MoqJsonTimedCatalogExt;
export { new$ as new };

// MoqJsonTimedCatalogExtra.ts
import * as rt from "./rt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedCatalogExtra = rt.Handle<"MoqJsonTimedCatalogExtra">;
export declare function debug(self: MoqJsonTimedCatalogExtra): string;
export declare function clone(self: MoqJsonTimedCatalogExtra): MoqJsonTimedCatalogExtra;
export declare function eq(a: MoqJsonTimedCatalogExtra, b: MoqJsonTimedCatalogExtra): boolean;
export declare function valueGet(self: MoqJsonTimedCatalogExtra): HangCatalog_Extra;
export declare function valueSet(self: MoqJsonTimedCatalogExtra, value: HangCatalog_Extra): void;
export declare function atGet(self: MoqJsonTimedCatalogExtra): Timestamp;
export declare function atSet(self: MoqJsonTimedCatalogExtra, value: Timestamp): void;
export declare function new$(value: HangCatalog_Extra, at: Timestamp): MoqJsonTimedCatalogExtra;
export { new$ as new };

// MoqJsonTimedJson.ts
import * as rt from "./rt.ts";
import type { Json } from "./Json.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MoqJsonTimedJson = rt.Handle<"MoqJsonTimedJson">;
export declare function debug(self: MoqJsonTimedJson): string;
export declare function clone(self: MoqJsonTimedJson): MoqJsonTimedJson;
export declare function eq(a: MoqJsonTimedJson, b: MoqJsonTimedJson): boolean;
export declare function valueGet(self: MoqJsonTimedJson): Json;
export declare function valueSet(self: MoqJsonTimedJson, value: Json): void;
export declare function atGet(self: MoqJsonTimedJson): Timestamp;
export declare function atSet(self: MoqJsonTimedJson, value: Timestamp): void;
export declare function new$(value: Json, at: Timestamp): MoqJsonTimedJson;
export { new$ as new };

// MoqTokioAcceptFailure.ts
import type { IoError } from "./IoError.ts";
export type MoqTokioAcceptFailure = "Connection" | "Exhausted" | "Unknown";
export declare function toString(self: MoqTokioAcceptFailure): string;
export declare function debug(self: MoqTokioAcceptFailure): string;
export declare function ALL(): MoqTokioAcceptFailure[];
export declare function classify(err: IoError): MoqTokioAcceptFailure;
export declare function asStr(self: MoqTokioAcceptFailure): string;

// MoqTokioAcceptHealth.ts
import * as rt from "./rt.ts";
import type { IoError } from "./IoError.ts";
import type { MoqTokioAcceptFailure } from "./MoqTokioAcceptFailure.ts";
export type MoqTokioAcceptHealth = rt.Handle<"MoqTokioAcceptHealth">;
export declare function debug(self: MoqTokioAcceptHealth): string;
export declare function clone(self: MoqTokioAcceptHealth): MoqTokioAcceptHealth;
export declare function new$(listener: string): MoqTokioAcceptHealth;
export declare function listener(self: MoqTokioAcceptHealth): string;
export declare function accepted(self: MoqTokioAcceptHealth): void;
export declare function failed(self: MoqTokioAcceptHealth, err: IoError): rt.Duration | undefined;
export declare function failures(self: MoqTokioAcceptHealth, failure: MoqTokioAcceptFailure): rt.u64;
export declare function stalled(self: MoqTokioAcceptHealth): rt.Duration | undefined;
export { new$ as new };

// MoqTokioAddrs.ts
import * as rt from "./rt.ts";
import type { MoqTokioConnectAddr } from "./MoqTokioConnectAddr.ts";
export type MoqTokioAddrs = rt.Handle<"MoqTokioAddrs">;
export declare function debug(self: MoqTokioAddrs): string;
export declare function clone(self: MoqTokioAddrs): MoqTokioAddrs;
export declare function eq(a: MoqTokioAddrs, b: MoqTokioAddrs): boolean;
export declare function new$(addr: MoqTokioConnectAddr): MoqTokioAddrs;
export declare function or(self: MoqTokioAddrs, addr: MoqTokioConnectAddr): MoqTokioAddrs;
export declare function collect(urls: MoqTokioConnectAddr[]): MoqTokioAddrs | undefined;
export declare function asSlice(self: MoqTokioAddrs): MoqTokioConnectAddr[];
export { new$ as new };

// MoqTokioCliBound.ts
import * as rt from "./rt.ts";
export type MoqTokioCliBound = rt.Handle<"MoqTokioCliBound">;
export declare function toString(self: MoqTokioCliBound): string;
export declare function debug(self: MoqTokioCliBound): string;
export declare function clone(self: MoqTokioCliBound): MoqTokioCliBound;
export declare function eq(a: MoqTokioCliBound, b: MoqTokioCliBound): boolean;
export declare function hash(self: MoqTokioCliBound): rt.u64;
export declare function NONE(): MoqTokioCliBound;

// MoqTokioCliDeprecated.ts
import * as rt from "./rt.ts";
export type MoqTokioCliDeprecated = rt.Handle<"MoqTokioCliDeprecated">;
export declare function toString(self: MoqTokioCliDeprecated): string;
export declare function debug(self: MoqTokioCliDeprecated): string;
export declare function clone(self: MoqTokioCliDeprecated): MoqTokioCliDeprecated;
export declare function default$(): MoqTokioCliDeprecated;
export declare function isEmpty(self: MoqTokioCliDeprecated): boolean;
export declare function extend(self: MoqTokioCliDeprecated, other: MoqTokioCliDeprecated): void;
export declare function flag(self: MoqTokioCliDeprecated, old: string, env: string | undefined, new_: string): void;
export declare function changed(self: MoqTokioCliDeprecated, old: string, env: string | undefined, new_: string, note: string): void;
export declare function removed(self: MoqTokioCliDeprecated, old: string, env: string | undefined, note: string): void;
export declare function toml(self: MoqTokioCliDeprecated, old: string, new_: string, note: string | undefined): void;
export { default$ as default };

// MoqTokioConnectAddr.ts
import * as rt from "./rt.ts";
import type { MoqTokioConnectError } from "./MoqTokioConnectError.ts";
import type { Url } from "./Url.ts";
export type MoqTokioConnectAddr = rt.Handle<"MoqTokioConnectAddr">;
export declare function debug(self: MoqTokioConnectAddr): string;
export declare function clone(self: MoqTokioConnectAddr): MoqTokioConnectAddr;
export declare function eq(a: MoqTokioConnectAddr, b: MoqTokioConnectAddr): boolean;
export declare function new$(url: Url): MoqTokioConnectAddr;
export declare function pinned(url: Url, addrs: rt.SocketAddr[]): rt.Result<MoqTokioConnectAddr, MoqTokioConnectError>;
export declare function url(self: MoqTokioConnectAddr): Url;
export declare function addresses(self: MoqTokioConnectAddr): rt.SocketAddr[] | undefined;
export { new$ as new };

// MoqTokioConnectError.ts
export type MoqTokioConnectError = {
    tag: "EmptyAddresses";
} | {
    tag: "UnsupportedScheme";
    _0: string;
} | {
    tag: "MissingHost";
};
export declare function toString(self: MoqTokioConnectError): string;
export declare function debug(self: MoqTokioConnectError): string;
export declare function eq(a: MoqTokioConnectError, b: MoqTokioConnectError): boolean;

// MoqTokioConnectResolved.ts
import * as rt from "./rt.ts";
export type MoqTokioConnectResolved = rt.Handle<"MoqTokioConnectResolved">;
export declare function debug(self: MoqTokioConnectResolved): string;
export declare function clone(self: MoqTokioConnectResolved): MoqTokioConnectResolved;
export declare function bindGet(self: MoqTokioConnectResolved): rt.SocketAddr;
export declare function bindSet(self: MoqTokioConnectResolved, value: rt.SocketAddr): void;
export declare function raceGet(self: MoqTokioConnectResolved): rt.Duration;
export declare function raceSet(self: MoqTokioConnectResolved, value: rt.Duration): void;
export declare function resolutionDelayGet(self: MoqTokioConnectResolved): rt.Duration;
export declare function resolutionDelaySet(self: MoqTokioConnectResolved, value: rt.Duration): void;
export declare function timeoutGet(self: MoqTokioConnectResolved): rt.Duration | undefined;
export declare function timeoutSet(self: MoqTokioConnectResolved, value: rt.Duration | undefined): void;

// MoqTokioConnectionHandover.ts
import * as rt from "./rt.ts";
import type { MoqTokioRedirect } from "./MoqTokioRedirect.ts";
import type { TokioDuration } from "./TokioDuration.ts";
export type MoqTokioConnectionHandover = rt.Handle<"MoqTokioConnectionHandover">;
export declare function debug(self: MoqTokioConnectionHandover): string;
export declare function clone(self: MoqTokioConnectionHandover): MoqTokioConnectionHandover;
export declare function default$(): MoqTokioConnectionHandover;
export declare function redirectGet(self: MoqTokioConnectionHandover): MoqTokioRedirect;
export declare function redirectSet(self: MoqTokioConnectionHandover, value: MoqTokioRedirect): void;
export declare function handoverGet(self: MoqTokioConnectionHandover): TokioDuration | undefined;
export declare function handoverSet(self: MoqTokioConnectionHandover, value: TokioDuration | undefined): void;
export { default$ as default };

// MoqTokioConnectionObservation.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MoqTokioConnectionPhase } from "./MoqTokioConnectionPhase.ts";
export type MoqTokioConnectionObservation = rt.Handle<"MoqTokioConnectionObservation">;
export declare function debug(self: MoqTokioConnectionObservation): string;
export declare function clone(self: MoqTokioConnectionObservation): MoqTokioConnectionObservation;
export declare function revisionGet(self: MoqTokioConnectionObservation): rt.u64;
export declare function revisionSet(self: MoqTokioConnectionObservation, value: rt.u64): void;
export declare function connectsGet(self: MoqTokioConnectionObservation): rt.u64;
export declare function connectsSet(self: MoqTokioConnectionObservation, value: rt.u64): void;
export declare function lastConnectedGet(self: MoqTokioConnectionObservation): ClockInstant | undefined;
export declare function lastConnectedSet(self: MoqTokioConnectionObservation, value: ClockInstant | undefined): void;
export declare function phaseGet(self: MoqTokioConnectionObservation): MoqTokioConnectionPhase;
export declare function phaseSet(self: MoqTokioConnectionObservation, value: MoqTokioConnectionPhase): void;

// MoqTokioConnectionPhase.ts
import * as rt from "./rt.ts";
export type MoqTokioConnectionPhase = rt.Handle<"MoqTokioConnectionPhase">;
export declare function debug(self: MoqTokioConnectionPhase): string;
export declare function clone(self: MoqTokioConnectionPhase): MoqTokioConnectionPhase;

// MoqTokioConnectionSnapshot.ts
import * as rt from "./rt.ts";
import type { SessionStats } from "./SessionStats.ts";
import type { Version } from "./Version.ts";
export type MoqTokioConnectionSnapshot = rt.Handle<"MoqTokioConnectionSnapshot">;
export declare function statsGet(self: MoqTokioConnectionSnapshot): SessionStats;
export declare function statsSet(self: MoqTokioConnectionSnapshot, value: SessionStats): void;
export declare function versionGet(self: MoqTokioConnectionSnapshot): Version;
export declare function versionSet(self: MoqTokioConnectionSnapshot, value: Version): void;

// MoqTokioHold.ts
import * as rt from "./rt.ts";
export type MoqTokioHold = rt.Handle<"MoqTokioHold">;

// MoqTokioListenForward.ts
import * as rt from "./rt.ts";
export type MoqTokioListenForward = rt.Handle<"MoqTokioListenForward">;
export declare function debug(self: MoqTokioListenForward): string;
export declare function clone(self: MoqTokioListenForward): MoqTokioListenForward;
export declare function default$(): MoqTokioListenForward;
export declare function bindGet(self: MoqTokioListenForward): rt.SocketAddr | undefined;
export declare function bindSet(self: MoqTokioListenForward, value: rt.SocketAddr | undefined): void;
export declare function keyGet(self: MoqTokioListenForward): rt.PathBuf | undefined;
export declare function keySet(self: MoqTokioListenForward, value: rt.PathBuf | undefined): void;
export declare function peersGet(self: MoqTokioListenForward): rt.PathBuf | undefined;
export declare function peersSet(self: MoqTokioListenForward, value: rt.PathBuf | undefined): void;
export { default$ as default };

// MoqTokioListenLoadBalancer.ts
import * as rt from "./rt.ts";
import type { MoqTokioListenForward } from "./MoqTokioListenForward.ts";
import type { MoqTokioQuicServerId } from "./MoqTokioQuicServerId.ts";
export type MoqTokioListenLoadBalancer = rt.Handle<"MoqTokioListenLoadBalancer">;
export declare function debug(self: MoqTokioListenLoadBalancer): string;
export declare function clone(self: MoqTokioListenLoadBalancer): MoqTokioListenLoadBalancer;
export declare function default$(): MoqTokioListenLoadBalancer;
export declare function idGet(self: MoqTokioListenLoadBalancer): MoqTokioQuicServerId | undefined;
export declare function idSet(self: MoqTokioListenLoadBalancer, value: MoqTokioQuicServerId | undefined): void;
export declare function nonceGet(self: MoqTokioListenLoadBalancer): rt.u64 | undefined;
export declare function nonceSet(self: MoqTokioListenLoadBalancer, value: rt.u64 | undefined): void;
export declare function forwardGet(self: MoqTokioListenLoadBalancer): MoqTokioListenForward;
export declare function forwardSet(self: MoqTokioListenLoadBalancer, value: MoqTokioListenForward): void;
export { default$ as default };

// MoqTokioListenReset.ts
import * as rt from "./rt.ts";
export type MoqTokioListenReset = rt.Handle<"MoqTokioListenReset">;
export declare function debug(self: MoqTokioListenReset): string;
export declare function clone(self: MoqTokioListenReset): MoqTokioListenReset;
export declare function default$(): MoqTokioListenReset;
export declare function secretGet(self: MoqTokioListenReset): rt.PathBuf | undefined;
export declare function secretSet(self: MoqTokioListenReset, value: rt.PathBuf | undefined): void;
export { default$ as default };

// MoqTokioListenResolved.ts
import * as rt from "./rt.ts";
import type { MoqTokioListenLoadBalancer } from "./MoqTokioListenLoadBalancer.ts";
import type { TokioListenBind } from "./TokioListenBind.ts";
import type { TokioTlsListen } from "./TokioTlsListen.ts";
import type { Versions } from "./Versions.ts";
export type MoqTokioListenResolved = rt.Handle<"MoqTokioListenResolved">;
export declare function debug(self: MoqTokioListenResolved): string;
export declare function clone(self: MoqTokioListenResolved): MoqTokioListenResolved;
export declare function bindGet(self: MoqTokioListenResolved): TokioListenBind | undefined;
export declare function bindSet(self: MoqTokioListenResolved, value: TokioListenBind | undefined): void;
export declare function versionsGet(self: MoqTokioListenResolved): Versions;
export declare function versionsSet(self: MoqTokioListenResolved, value: Versions): void;
export declare function implementationGet(self: MoqTokioListenResolved): string | undefined;
export declare function implementationSet(self: MoqTokioListenResolved, value: string | undefined): void;
export declare function timeoutGet(self: MoqTokioListenResolved): rt.Duration | undefined;
export declare function timeoutSet(self: MoqTokioListenResolved, value: rt.Duration | undefined): void;
export declare function tlsGet(self: MoqTokioListenResolved): TokioTlsListen;
export declare function tlsSet(self: MoqTokioListenResolved, value: TokioTlsListen): void;
export declare function preferredV4Get(self: MoqTokioListenResolved): rt.SocketAddrV4 | undefined;
export declare function preferredV4Set(self: MoqTokioListenResolved, value: rt.SocketAddrV4 | undefined): void;
export declare function preferredV6Get(self: MoqTokioListenResolved): rt.SocketAddrV6 | undefined;
export declare function preferredV6Set(self: MoqTokioListenResolved, value: rt.SocketAddrV6 | undefined): void;
export declare function lbGet(self: MoqTokioListenResolved): MoqTokioListenLoadBalancer;
export declare function lbSet(self: MoqTokioListenResolved, value: MoqTokioListenLoadBalancer): void;
export declare function resetSecretGet(self: MoqTokioListenResolved): rt.PathBuf | undefined;
export declare function resetSecretSet(self: MoqTokioListenResolved, value: rt.PathBuf | undefined): void;

// MoqTokioQuicCongestionControl.ts
export type MoqTokioQuicCongestionControl = "Bbr" | "Cubic" | "Unlimited";
export declare function debug(self: MoqTokioQuicCongestionControl): string;
export declare function default$(): MoqTokioQuicCongestionControl;
export { default$ as default };

// MoqTokioQuicDemuxDatagram.ts
import * as rt from "./rt.ts";
export type MoqTokioQuicDemuxDatagram = rt.Handle<"MoqTokioQuicDemuxDatagram">;
export declare function debug(self: MoqTokioQuicDemuxDatagram): string;
export declare function clone(self: MoqTokioQuicDemuxDatagram): MoqTokioQuicDemuxDatagram;
export declare function remoteGet(self: MoqTokioQuicDemuxDatagram): rt.SocketAddr;
export declare function remoteSet(self: MoqTokioQuicDemuxDatagram, value: rt.SocketAddr): void;
export declare function localGet(self: MoqTokioQuicDemuxDatagram): rt.IpAddr | undefined;
export declare function localSet(self: MoqTokioQuicDemuxDatagram, value: rt.IpAddr | undefined): void;
export declare function dataGet(self: MoqTokioQuicDemuxDatagram): rt.Bytes;
export declare function dataSet(self: MoqTokioQuicDemuxDatagram, value: Uint8Array | rt.Bytes): void;

// MoqTokioQuicDemuxDemux.ts
import * as rt from "./rt.ts";
import type { KuicSockDemuxCounters } from "./KuicSockDemuxCounters.ts";
import type { MoqTokioQuicDemuxWebRtc } from "./MoqTokioQuicDemuxWebRtc.ts";
export type MoqTokioQuicDemuxDemux = rt.Handle<"MoqTokioQuicDemuxDemux">;
export declare function debug(self: MoqTokioQuicDemuxDemux): string;
export declare function clone(self: MoqTokioQuicDemuxDemux): MoqTokioQuicDemuxDemux;
export declare function default$(): MoqTokioQuicDemuxDemux;
export declare function counters(self: MoqTokioQuicDemuxDemux): KuicSockDemuxCounters;
export declare function webrtc(self: MoqTokioQuicDemuxDemux): MoqTokioQuicDemuxWebRtc;
export { default$ as default };

// MoqTokioQuicDemuxWebRtc.ts
import * as rt from "./rt.ts";
import type { KuicSockDemuxPin } from "./KuicSockDemuxPin.ts";
import type { MoqTokioQuicDemuxDatagram } from "./MoqTokioQuicDemuxDatagram.ts";
export type MoqTokioQuicDemuxWebRtc = rt.Handle<"MoqTokioQuicDemuxWebRtc">;
export declare function debug(self: MoqTokioQuicDemuxWebRtc): string;
export declare function recv(self: MoqTokioQuicDemuxWebRtc): rt.Call<MoqTokioQuicDemuxDatagram | undefined>;
export declare function pin(self: MoqTokioQuicDemuxWebRtc, remote: rt.SocketAddr): KuicSockDemuxPin;

// MoqTokioQuicResolved.ts
import * as rt from "./rt.ts";
import type { KuicLimits } from "./KuicLimits.ts";
import type { MoqTokioQuicCongestionControl } from "./MoqTokioQuicCongestionControl.ts";
export type MoqTokioQuicResolved = rt.Handle<"MoqTokioQuicResolved">;
export declare function debug(self: MoqTokioQuicResolved): string;
export declare function clone(self: MoqTokioQuicResolved): MoqTokioQuicResolved;
export declare function default$(): MoqTokioQuicResolved;
export declare function maxStreamsGet(self: MoqTokioQuicResolved): rt.u64;
export declare function maxStreamsSet(self: MoqTokioQuicResolved, value: rt.u64): void;
export declare function gsoGet(self: MoqTokioQuicResolved): boolean | undefined;
export declare function gsoSet(self: MoqTokioQuicResolved, value: boolean | undefined): void;
export declare function idleTimeoutGet(self: MoqTokioQuicResolved): rt.Duration | undefined;
export declare function idleTimeoutSet(self: MoqTokioQuicResolved, value: rt.Duration | undefined): void;
export declare function pingIntervalGet(self: MoqTokioQuicResolved): rt.Duration | undefined;
export declare function pingIntervalSet(self: MoqTokioQuicResolved, value: rt.Duration | undefined): void;
export declare function mtuDiscoveryGet(self: MoqTokioQuicResolved): boolean;
export declare function mtuDiscoverySet(self: MoqTokioQuicResolved, value: boolean): void;
export declare function congestionControlGet(self: MoqTokioQuicResolved): MoqTokioQuicCongestionControl;
export declare function congestionControlSet(self: MoqTokioQuicResolved, value: MoqTokioQuicCongestionControl): void;
export declare function receiveWindowGet(self: MoqTokioQuicResolved): rt.u64;
export declare function receiveWindowSet(self: MoqTokioQuicResolved, value: rt.u64): void;
export declare function streamReceiveWindowGet(self: MoqTokioQuicResolved): rt.u64;
export declare function streamReceiveWindowSet(self: MoqTokioQuicResolved, value: rt.u64): void;
export declare function sendWindowGet(self: MoqTokioQuicResolved): rt.u64;
export declare function sendWindowSet(self: MoqTokioQuicResolved, value: rt.u64): void;
export declare function qlogGet(self: MoqTokioQuicResolved): rt.PathBuf | undefined;
export declare function qlogSet(self: MoqTokioQuicResolved, value: rt.PathBuf | undefined): void;
export declare function keylogGet(self: MoqTokioQuicResolved): rt.PathBuf | undefined;
export declare function keylogSet(self: MoqTokioQuicResolved, value: rt.PathBuf | undefined): void;
export declare function limits(self: MoqTokioQuicResolved): KuicLimits;
export { default$ as default };

// MoqTokioQuicServerId.ts
import * as rt from "./rt.ts";
export type MoqTokioQuicServerId = rt.Handle<"MoqTokioQuicServerId">;
export declare function debug(self: MoqTokioQuicServerId): string;
export declare function clone(self: MoqTokioQuicServerId): MoqTokioQuicServerId;
export declare function eq(a: MoqTokioQuicServerId, b: MoqTokioQuicServerId): boolean;
export declare function hash(self: MoqTokioQuicServerId): rt.u64;

// MoqTokioRedirect.ts
export type MoqTokioRedirect = "Follow" | "SameHost" | "Ignore";
export declare function debug(self: MoqTokioRedirect): string;
export declare function default$(): MoqTokioRedirect;
export { default$ as default };

// MoqTokioServerQuicLimits.ts
import * as rt from "./rt.ts";
import type { KuicLimits } from "./KuicLimits.ts";
export type MoqTokioServerQuicLimits = rt.Handle<"MoqTokioServerQuicLimits">;
export declare function debug(self: MoqTokioServerQuicLimits): string;
export declare function clone(self: MoqTokioServerQuicLimits): MoqTokioServerQuicLimits;
export declare function set(self: MoqTokioServerQuicLimits, limits: KuicLimits): rt.Result<undefined, string>;

// MoqTokioServerStreams.ts
import * as rt from "./rt.ts";
export type MoqTokioServerStreams = rt.Handle<"MoqTokioServerStreams">;
export declare function debug(self: MoqTokioServerStreams): string;
export declare function default$(): MoqTokioServerStreams;
export { default$ as default };

// MoqTokioTcpConfig.ts
import * as rt from "./rt.ts";
export type MoqTokioTcpConfig = rt.Handle<"MoqTokioTcpConfig">;
export declare function debug(self: MoqTokioTcpConfig): string;
export declare function clone(self: MoqTokioTcpConfig): MoqTokioTcpConfig;
export declare function default$(): MoqTokioTcpConfig;
export declare function bindGet(self: MoqTokioTcpConfig): rt.SocketAddr | undefined;
export declare function bindSet(self: MoqTokioTcpConfig, value: rt.SocketAddr | undefined): void;
export declare function tlsGet(self: MoqTokioTcpConfig): boolean | undefined;
export declare function tlsSet(self: MoqTokioTcpConfig, value: boolean | undefined): void;
export { default$ as default };

// MoqTokioTcpTlsAcceptor.ts
import * as rt from "./rt.ts";
import type { RustlsServerConfig } from "./RustlsServerConfig.ts";
export type MoqTokioTcpTlsAcceptor = rt.Handle<"MoqTokioTcpTlsAcceptor">;
export declare function clone(self: MoqTokioTcpTlsAcceptor): MoqTokioTcpTlsAcceptor;
export declare function config(self: MoqTokioTcpTlsAcceptor): RustlsServerConfig;
export declare function offered(self: MoqTokioTcpTlsAcceptor, alpns: Uint8Array[]): boolean;

// MoqTokioUnixAllow.ts
import * as rt from "./rt.ts";
export type MoqTokioUnixAllow = rt.Handle<"MoqTokioUnixAllow">;
export declare function debug(self: MoqTokioUnixAllow): string;
export declare function clone(self: MoqTokioUnixAllow): MoqTokioUnixAllow;
export declare function default$(): MoqTokioUnixAllow;
export declare function uidGet(self: MoqTokioUnixAllow): Uint32Array;
export declare function uidSet(self: MoqTokioUnixAllow, value: Uint32Array): void;
export declare function gidGet(self: MoqTokioUnixAllow): Uint32Array;
export declare function gidSet(self: MoqTokioUnixAllow, value: Uint32Array): void;
export declare function pidGet(self: MoqTokioUnixAllow): Int32Array;
export declare function pidSet(self: MoqTokioUnixAllow, value: Int32Array): void;
export { default$ as default };

// MoqTokioUnixConfig.ts
import * as rt from "./rt.ts";
import type { MoqTokioUnixAllow } from "./MoqTokioUnixAllow.ts";
export type MoqTokioUnixConfig = rt.Handle<"MoqTokioUnixConfig">;
export declare function debug(self: MoqTokioUnixConfig): string;
export declare function clone(self: MoqTokioUnixConfig): MoqTokioUnixConfig;
export declare function default$(): MoqTokioUnixConfig;
export declare function bindGet(self: MoqTokioUnixConfig): rt.PathBuf | undefined;
export declare function bindSet(self: MoqTokioUnixConfig, value: rt.PathBuf | undefined): void;
export declare function allowGet(self: MoqTokioUnixConfig): MoqTokioUnixAllow;
export declare function allowSet(self: MoqTokioUnixConfig, value: MoqTokioUnixAllow): void;
export { default$ as default };

// MoqTokioWebsocketConfig.ts
import * as rt from "./rt.ts";
import type { MoqTokioWebsocketResolved } from "./MoqTokioWebsocketResolved.ts";
import type { TokioDuration } from "./TokioDuration.ts";
export type MoqTokioWebsocketConfig = rt.Handle<"MoqTokioWebsocketConfig">;
export declare function debug(self: MoqTokioWebsocketConfig): string;
export declare function clone(self: MoqTokioWebsocketConfig): MoqTokioWebsocketConfig;
export declare function default$(): MoqTokioWebsocketConfig;
export declare function enabledGet(self: MoqTokioWebsocketConfig): boolean | undefined;
export declare function enabledSet(self: MoqTokioWebsocketConfig, value: boolean | undefined): void;
export declare function delayGet(self: MoqTokioWebsocketConfig): TokioDuration | undefined;
export declare function delaySet(self: MoqTokioWebsocketConfig, value: TokioDuration | undefined): void;
export declare function resolve(self: MoqTokioWebsocketConfig): MoqTokioWebsocketResolved;
export { default$ as default };

// MoqTokioWebsocketError.ts
import * as rt from "./rt.ts";
export type MoqTokioWebsocketError = rt.Handle<"MoqTokioWebsocketError">;
export declare function toString(self: MoqTokioWebsocketError): string;
export declare function debug(self: MoqTokioWebsocketError): string;

// MoqTokioWebsocketListener.ts
import * as rt from "./rt.ts";
import type { MoqTokioAcceptHealth } from "./MoqTokioAcceptHealth.ts";
import type { MoqTokioQuicResolved } from "./MoqTokioQuicResolved.ts";
import type { MoqTokioWebsocketError } from "./MoqTokioWebsocketError.ts";
export type MoqTokioWebsocketListener = rt.Handle<"MoqTokioWebsocketListener">;
export declare function bind(addr: rt.SocketAddr): rt.Call<rt.Result<MoqTokioWebsocketListener, MoqTokioWebsocketError>>;
export declare function withProtocols(self: MoqTokioWebsocketListener, protocols: string[]): rt.Result<MoqTokioWebsocketListener, MoqTokioWebsocketError>;
export declare function withQuic(self: MoqTokioWebsocketListener, quic: MoqTokioQuicResolved): MoqTokioWebsocketListener;
export declare function localAddr(self: MoqTokioWebsocketListener): rt.Result<rt.SocketAddr, MoqTokioWebsocketError>;
export declare function acceptHealth(self: MoqTokioWebsocketListener): MoqTokioAcceptHealth;

// MoqTokioWebsocketResolved.ts
import * as rt from "./rt.ts";
export type MoqTokioWebsocketResolved = rt.Handle<"MoqTokioWebsocketResolved">;
export declare function debug(self: MoqTokioWebsocketResolved): string;
export declare function clone(self: MoqTokioWebsocketResolved): MoqTokioWebsocketResolved;
export declare function enabledGet(self: MoqTokioWebsocketResolved): boolean;
export declare function enabledSet(self: MoqTokioWebsocketResolved, value: boolean): void;
export declare function delayGet(self: MoqTokioWebsocketResolved): rt.Duration;
export declare function delaySet(self: MoqTokioWebsocketResolved, value: rt.Duration): void;

// MuxBinding.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxBinding = rt.Handle<"MuxBinding">;
export declare function new$(broadcast: BroadcastConsumer): MuxBinding;
export declare function broadcast(self: MuxBinding): rt.Call<rt.Result<BroadcastConsumer, MuxError>>;
export { new$ as new };

// MuxCatalogCatalogFormat.ts
export type MuxCatalogCatalogFormat = "Hang" | "Msf";
export declare function debug(self: MuxCatalogCatalogFormat): string;
export declare function default$(): MuxCatalogCatalogFormat;
export declare function DEFAULT(): MuxCatalogCatalogFormat;
export declare function extension(self: MuxCatalogCatalogFormat): string;
export declare function detect(name: string): MuxCatalogCatalogFormat | undefined;
export { default$ as default };

// MuxCatalogConfig.ts
import * as rt from "./rt.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfigExt } from "./MuxCatalogConfigExt.ts";
import type { MuxCatalogConfigExtra } from "./MuxCatalogConfigExtra.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfig = rt.Handle<"MuxCatalogConfig">;
export declare function clone(self: MuxCatalogConfig): MuxCatalogConfig;
export declare function default$(): MuxCatalogConfig;
export declare function withCatalogExtra(self: MuxCatalogConfig, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfig, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfig, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfig, clock: MuxClock): MuxCatalogConfig;
export declare function withMaxAge(self: MuxCatalogConfig, maxAge: rt.Duration | undefined): MuxCatalogConfig;
export declare function withBandwidth(self: MuxCatalogConfig, bandwidth: BandwidthAllocator): MuxCatalogConfig;
export { default$ as default };

// MuxCatalogConfigExt.ts
import * as rt from "./rt.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogConfigExtra } from "./MuxCatalogConfigExtra.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfigExt = rt.Handle<"MuxCatalogConfigExt">;
export declare function clone(self: MuxCatalogConfigExt): MuxCatalogConfigExt;
export declare function withCatalogExtra(self: MuxCatalogConfigExt, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfigExt, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfigExt, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfigExt, clock: MuxClock): MuxCatalogConfigExt;
export declare function withMaxAge(self: MuxCatalogConfigExt, maxAge: rt.Duration | undefined): MuxCatalogConfigExt;
export declare function withBandwidth(self: MuxCatalogConfigExt, bandwidth: BandwidthAllocator): MuxCatalogConfigExt;

// MuxCatalogConfigExtra.ts
import * as rt from "./rt.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxCatalogConfigExt } from "./MuxCatalogConfigExt.ts";
import type { MuxClock } from "./MuxClock.ts";
export type MuxCatalogConfigExtra = rt.Handle<"MuxCatalogConfigExtra">;
export declare function clone(self: MuxCatalogConfigExtra): MuxCatalogConfigExtra;
export declare function withCatalogExtra(self: MuxCatalogConfigExtra, catalog: HangCatalog_Extra): MuxCatalogConfigExtra;
export declare function withCatalogExt(self: MuxCatalogConfigExtra, catalog: HangCatalogExt): MuxCatalogConfigExt;
export declare function withCatalogUnit(self: MuxCatalogConfigExtra, catalog: HangCatalog): MuxCatalogConfig;
export declare function withClock(self: MuxCatalogConfigExtra, clock: MuxClock): MuxCatalogConfigExtra;
export declare function withMaxAge(self: MuxCatalogConfigExtra, maxAge: rt.Duration | undefined): MuxCatalogConfigExtra;
export declare function withBandwidth(self: MuxCatalogConfigExtra, bandwidth: BandwidthAllocator): MuxCatalogConfigExtra;

// MuxCatalogConsumer.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumer = rt.Handle<"MuxCatalogConsumer">;
export declare function new$(broadcast: BroadcastConsumer, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumer, MuxError>>;
export { new$ as new };

// MuxCatalogConsumerExt.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumerExt = rt.Handle<"MuxCatalogConsumerExt">;
export declare function new$(broadcast: BroadcastConsumer, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumerExt, MuxError>>;
export { new$ as new };

// MuxCatalogConsumerExtra.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxCatalogConsumerExtra = rt.Handle<"MuxCatalogConsumerExtra">;
export declare function new$(broadcast: BroadcastConsumer, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumerExtra, MuxError>>;
export { new$ as new };

// MuxCatalogEstimate.ts
import * as rt from "./rt.ts";
export type MuxCatalogEstimate = rt.Handle<"MuxCatalogEstimate">;
export declare function debug(self: MuxCatalogEstimate): string;
export declare function clone(self: MuxCatalogEstimate): MuxCatalogEstimate;
export declare function eq(a: MuxCatalogEstimate, b: MuxCatalogEstimate): boolean;
export declare function default$(): MuxCatalogEstimate;
export declare function jitterGet(self: MuxCatalogEstimate): rt.Duration | undefined;
export declare function jitterSet(self: MuxCatalogEstimate, value: rt.Duration | undefined): void;
export declare function bitrateGet(self: MuxCatalogEstimate): rt.u64 | undefined;
export declare function bitrateSet(self: MuxCatalogEstimate, value: rt.u64 | undefined): void;
export declare function delayGet(self: MuxCatalogEstimate): rt.Duration | undefined;
export declare function delaySet(self: MuxCatalogEstimate, value: rt.Duration | undefined): void;
export declare function framerateGet(self: MuxCatalogEstimate): rt.f64 | undefined;
export declare function framerateSet(self: MuxCatalogEstimate, value: rt.f64 | undefined): void;
export declare function withJitter(self: MuxCatalogEstimate, jitter: rt.Duration | undefined): MuxCatalogEstimate;
export declare function withBitrate(self: MuxCatalogEstimate, bitrate: rt.u64 | undefined): MuxCatalogEstimate;
export declare function withDelay(self: MuxCatalogEstimate, delay: rt.Duration | undefined): MuxCatalogEstimate;
export declare function withFramerate(self: MuxCatalogEstimate, framerate: rt.f64 | undefined): MuxCatalogEstimate;
export { default$ as default };

// MuxCatalogGuard.ts
import * as rt from "./rt.ts";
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
export declare function commit(self: MuxCatalogGuard): rt.Result<undefined, MuxError>;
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
export declare function includeGet(self: MuxCatalogGuard): ([string, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuard, value: ([string, HangCatalogInclude])[]): void;
export declare function skippedGet(self: MuxCatalogGuard): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuard, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuard): rt.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuard): HangCatalog;
export declare function toJson(self: MuxCatalogGuard): rt.Result<string, HangError>;
export declare function toVec(self: MuxCatalogGuard): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuard, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;

// MuxCatalogGuardExt.ts
import * as rt from "./rt.ts";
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
export declare function commit(self: MuxCatalogGuardExt): rt.Result<undefined, MuxError>;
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
export declare function includeGet(self: MuxCatalogGuardExt): ([string, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuardExt, value: ([string, HangCatalogInclude])[]): void;
export declare function extGet(self: MuxCatalogGuardExt): MuxContainerTsExt;
export declare function extSet(self: MuxCatalogGuardExt, value: MuxContainerTsExt): void;
export declare function skippedGet(self: MuxCatalogGuardExt): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuardExt, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuardExt): rt.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuardExt): HangCatalog;
export declare function toJson(self: MuxCatalogGuardExt): rt.Result<string, HangError>;
export declare function toVec(self: MuxCatalogGuardExt): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuardExt, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;

// MuxCatalogGuardExtra.ts
import * as rt from "./rt.ts";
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
export declare function commit(self: MuxCatalogGuardExtra): rt.Result<undefined, MuxError>;
export declare function setSection(self: MuxCatalogGuardExtra, name: string, value: Json): rt.Result<undefined, MuxError>;
export declare function removeSection(self: MuxCatalogGuardExtra, name: string): Json | undefined;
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
export declare function includeGet(self: MuxCatalogGuardExtra): ([string, HangCatalogInclude])[];
export declare function includeSet(self: MuxCatalogGuardExtra, value: ([string, HangCatalogInclude])[]): void;
export declare function extGet(self: MuxCatalogGuardExtra): HangCatalog_Extra_;
export declare function extSet(self: MuxCatalogGuardExtra, value: HangCatalog_Extra_): void;
export declare function skippedGet(self: MuxCatalogGuardExtra): HangCatalogSkipped;
export declare function skippedSet(self: MuxCatalogGuardExtra, value: HangCatalogSkipped): void;
export declare function checkRenditions(self: MuxCatalogGuardExtra): rt.Result<undefined, HangError>;
export declare function withoutExt(self: MuxCatalogGuardExtra): HangCatalog;
export declare function toJson(self: MuxCatalogGuardExtra): rt.Result<string, HangError>;
export declare function toVec(self: MuxCatalogGuardExtra): rt.Result<rt.Bytes, HangError>;
export declare function toWriter(self: MuxCatalogGuardExtra, writer: Uint8Array | rt.Bytes): rt.Result<undefined, HangError>;

// MuxCatalogHangConsumer.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumer = rt.Handle<"MuxCatalogHangConsumer">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumer;
export declare function info(self: MuxCatalogHangConsumer): rt.Call<rt.Result<TrackInfo, MuxError>>;
export declare function next(self: MuxCatalogHangConsumer): rt.Call<rt.Result<MoqJsonTimedCatalog | undefined, MuxError>>;
export declare function values(self: MuxCatalogHangConsumer): rt.Stream<rt.Result<MoqJsonTimedCatalog, MuxError>>;
export { new$ as new };

// MuxCatalogHangConsumerExt.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumerExt = rt.Handle<"MuxCatalogHangConsumerExt">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumerExt;
export declare function info(self: MuxCatalogHangConsumerExt): rt.Call<rt.Result<TrackInfo, MuxError>>;
export declare function next(self: MuxCatalogHangConsumerExt): rt.Call<rt.Result<MoqJsonTimedCatalogExt | undefined, MuxError>>;
export declare function values(self: MuxCatalogHangConsumerExt): rt.Stream<rt.Result<MoqJsonTimedCatalogExt, MuxError>>;
export { new$ as new };

// MuxCatalogHangConsumerExtra.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
export type MuxCatalogHangConsumerExtra = rt.Handle<"MuxCatalogHangConsumerExtra">;
export declare function new$(track: TrackConsumer): MuxCatalogHangConsumerExtra;
export declare function info(self: MuxCatalogHangConsumerExtra): rt.Call<rt.Result<TrackInfo, MuxError>>;
export declare function next(self: MuxCatalogHangConsumerExtra): rt.Call<rt.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>>;
export declare function values(self: MuxCatalogHangConsumerExtra): rt.Stream<rt.Result<MoqJsonTimedCatalogExtra, MuxError>>;
export { new$ as new };

// MuxCatalogHangWire.ts
import * as rt from "./rt.ts";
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
export declare function new$(container: HangCatalogContainer, kind: MuxContainerKind): rt.Result<MuxCatalogHangWire, MuxError>;
export { new$ as new };

// MuxCatalogMsfConsumer.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumer = rt.Handle<"MuxCatalogMsfConsumer">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumer;
export declare function next(self: MuxCatalogMsfConsumer): rt.Call<rt.Result<MoqJsonTimedCatalog | undefined, MuxError>>;
export declare function values(self: MuxCatalogMsfConsumer): rt.Stream<rt.Result<MoqJsonTimedCatalog, MuxError>>;
export { new$ as new };

// MuxCatalogMsfConsumerExt.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumerExt = rt.Handle<"MuxCatalogMsfConsumerExt">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumerExt;
export declare function next(self: MuxCatalogMsfConsumerExt): rt.Call<rt.Result<MoqJsonTimedCatalogExt | undefined, MuxError>>;
export declare function values(self: MuxCatalogMsfConsumerExt): rt.Stream<rt.Result<MoqJsonTimedCatalogExt, MuxError>>;
export { new$ as new };

// MuxCatalogMsfConsumerExtra.ts
import * as rt from "./rt.ts";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxCatalogMsfConsumerExtra = rt.Handle<"MuxCatalogMsfConsumerExtra">;
export declare function new$(track: TrackSubscriber): MuxCatalogMsfConsumerExtra;
export declare function next(self: MuxCatalogMsfConsumerExtra): rt.Call<rt.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>>;
export declare function values(self: MuxCatalogMsfConsumerExtra): rt.Stream<rt.Result<MoqJsonTimedCatalogExtra, MuxError>>;
export { new$ as new };

// MuxCatalogMsfError.ts
export type MuxCatalogMsfError = {
    tag: "UnresolvableNamespace";
    name: string;
    namespace: string;
} | {
    tag: "InvalidUtf8";
} | {
    tag: "ParseFrame";
} | {
    tag: "MissingCmafInit";
    _0: string;
} | {
    tag: "MalformedInitData";
    _0: string;
} | {
    tag: "MissingVideoCodec";
    _0: string;
} | {
    tag: "MissingAudioCodec";
    _0: string;
} | {
    tag: "UnsupportedPackaging";
    name: string;
    packaging: string;
} | {
    tag: "MissingTextCodec";
    _0: string;
} | {
    tag: "InvalidVideoCodec";
    name: string;
    codec: string;
} | {
    tag: "InvalidAudioCodec";
    name: string;
    codec: string;
} | {
    tag: "MissingAudioParams";
    _0: string;
} | {
    tag: "UnsupportedDerivationPackaging";
    name: string;
    packaging: string;
} | {
    tag: "MalformedAac";
    _0: string;
} | {
    tag: "MalformedOpus";
    _0: string;
} | {
    tag: "MalformedFlac";
    _0: string;
} | {
    tag: "OpusTrailingBytes";
    _0: string;
} | {
    tag: "UnsupportedDerivationCodec";
    _0: string;
} | {
    tag: "MalformedInitSegment";
    _0: string;
} | {
    tag: "MissingInitMoov";
    _0: string;
} | {
    tag: "MissingAudioSampleEntry";
    _0: string;
};
export declare function toString(self: MuxCatalogMsfError): string;
export declare function debug(self: MuxCatalogMsfError): string;

// MuxCatalogProducer.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogProducer): MuxCatalogProducer;
export declare function new$(broadcast: BroadcastProducer, config: MuxCatalogConfig): rt.Result<MuxCatalogProducer, MuxError>;
export declare function trackInfo(self: MuxCatalogProducer, priority: number): TrackInfo;
export declare function timestamp(self: MuxCatalogProducer, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function mutate(self: MuxCatalogProducer, f: (a0: HangCatalog) => void, timestamp: Timestamp): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducer, timestamp: Timestamp): rt.Result<MuxCatalogGuard, MuxError>;
export declare function nextTimestamp(self: MuxCatalogProducer): Timestamp;
export declare function snapshot(self: MuxCatalogProducer): HangCatalog;
export declare function clock(self: MuxCatalogProducer): MuxClock;
export declare function timebase(self: MuxCatalogProducer): MuxCatalogTimebase;
export declare function reserve(self: MuxCatalogProducer): MuxCatalogReserved;
export declare function videoHangWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogProducer, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: MuxCatalogProducer, name: string): boolean;
export declare function isClaimedBinaryConfig(self: MuxCatalogProducer, name: string): boolean;
export declare function isClaimedVideoConfig(self: MuxCatalogProducer, name: string): boolean;
export declare function isClaimedAudioConfig(self: MuxCatalogProducer, name: string): boolean;
export declare function isClaimedTextConfig(self: MuxCatalogProducer, name: string): boolean;
export declare function stats(self: MuxCatalogProducer): ([string, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: MuxCatalogProducer, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: MuxCatalogProducer, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: MuxCatalogProducer, track: TrackProducer, config: MuxJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: MuxCatalogProducer, track: TrackProducer, config: HangCatalogJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: MuxCatalogProducer): rt.Result<MuxCatalogHangConsumer, Error_>;
export declare function abort(self: MuxCatalogProducer, err: Error_): void;
export declare function finish(self: MuxCatalogProducer): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogProducerExt.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogProducerExt): MuxCatalogProducerExt;
export declare function new$(broadcast: BroadcastProducer, config: MuxCatalogConfigExt): rt.Result<MuxCatalogProducerExt, MuxError>;
export declare function trackInfo(self: MuxCatalogProducerExt, priority: number): TrackInfo;
export declare function timestamp(self: MuxCatalogProducerExt, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function mutate(self: MuxCatalogProducerExt, f: (a0: HangCatalogExt) => void, timestamp: Timestamp): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducerExt, timestamp: Timestamp): rt.Result<MuxCatalogGuardExt, MuxError>;
export declare function nextTimestamp(self: MuxCatalogProducerExt): Timestamp;
export declare function snapshot(self: MuxCatalogProducerExt): HangCatalogExt;
export declare function clock(self: MuxCatalogProducerExt): MuxClock;
export declare function timebase(self: MuxCatalogProducerExt): MuxCatalogTimebaseExt;
export declare function reserve(self: MuxCatalogProducerExt): MuxCatalogReservedExt;
export declare function videoHangWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogProducerExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: MuxCatalogProducerExt, name: string): boolean;
export declare function isClaimedBinaryConfig(self: MuxCatalogProducerExt, name: string): boolean;
export declare function isClaimedVideoConfig(self: MuxCatalogProducerExt, name: string): boolean;
export declare function isClaimedAudioConfig(self: MuxCatalogProducerExt, name: string): boolean;
export declare function isClaimedTextConfig(self: MuxCatalogProducerExt, name: string): boolean;
export declare function stats(self: MuxCatalogProducerExt): ([string, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: MuxCatalogProducerExt, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: MuxCatalogProducerExt, track: TrackProducer, config: MuxJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: MuxCatalogProducerExt, track: TrackProducer, config: HangCatalogJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: MuxCatalogProducerExt): rt.Result<MuxCatalogHangConsumerExt, Error_>;
export declare function abort(self: MuxCatalogProducerExt, err: Error_): void;
export declare function finish(self: MuxCatalogProducerExt): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogProducerExtra.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogProducerExtra): MuxCatalogProducerExtra;
export declare function new$(broadcast: BroadcastProducer, config: MuxCatalogConfigExtra): rt.Result<MuxCatalogProducerExtra, MuxError>;
export declare function trackInfo(self: MuxCatalogProducerExtra, priority: number): TrackInfo;
export declare function timestamp(self: MuxCatalogProducerExtra, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function mutate(self: MuxCatalogProducerExtra, f: (a0: HangCatalog_Extra) => void, timestamp: Timestamp): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxCatalogProducerExtra, timestamp: Timestamp): rt.Result<MuxCatalogGuardExtra, MuxError>;
export declare function nextTimestamp(self: MuxCatalogProducerExtra): Timestamp;
export declare function snapshot(self: MuxCatalogProducerExtra): HangCatalog_Extra;
export declare function clock(self: MuxCatalogProducerExtra): MuxClock;
export declare function timebase(self: MuxCatalogProducerExtra): MuxCatalogTimebaseExtra;
export declare function reserve(self: MuxCatalogProducerExtra): MuxCatalogReservedExtra;
export declare function videoHangWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogProducerExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function isClaimedJsonConfig(self: MuxCatalogProducerExtra, name: string): boolean;
export declare function isClaimedBinaryConfig(self: MuxCatalogProducerExtra, name: string): boolean;
export declare function isClaimedVideoConfig(self: MuxCatalogProducerExtra, name: string): boolean;
export declare function isClaimedAudioConfig(self: MuxCatalogProducerExtra, name: string): boolean;
export declare function isClaimedTextConfig(self: MuxCatalogProducerExtra, name: string): boolean;
export declare function stats(self: MuxCatalogProducerExtra): ([string, HangStatsRendition])[];
export declare function jsonSnapshotConfig(self: MuxCatalogProducerExtra, track: TrackProducer, config: MuxJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonSnapshotJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, config: HangCatalogJsonConfig, options: MuxJsonOptions): rt.Result<MuxJsonSnapshotJson, MuxError>;
export declare function jsonStreamConfig(self: MuxCatalogProducerExtra, track: TrackProducer, config: MuxJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function jsonStreamJsonConfig(self: MuxCatalogProducerExtra, track: TrackProducer, config: HangCatalogJsonConfig): rt.Result<MuxJsonStreamJson, MuxError>;
export declare function consume(self: MuxCatalogProducerExtra): rt.Result<MuxCatalogHangConsumerExtra, Error_>;
export declare function abort(self: MuxCatalogProducerExtra, err: Error_): void;
export declare function finish(self: MuxCatalogProducerExtra): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxCatalogReserved.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogReserved): MuxCatalogReserved;
export declare function withInterval(self: MuxCatalogReserved, interval: rt.Duration | undefined): MuxCatalogReserved;
export declare function trackInfo(self: MuxCatalogReserved, priority: number): TrackInfo;
export declare function videoHangWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogReserved, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: MuxCatalogReserved, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;

// MuxCatalogReservedExt.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogReservedExt): MuxCatalogReservedExt;
export declare function withInterval(self: MuxCatalogReservedExt, interval: rt.Duration | undefined): MuxCatalogReservedExt;
export declare function trackInfo(self: MuxCatalogReservedExt, priority: number): TrackInfo;
export declare function videoHangWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogReservedExt, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: MuxCatalogReservedExt, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;

// MuxCatalogReservedExtra.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxCatalogReservedExtra): MuxCatalogReservedExtra;
export declare function withInterval(self: MuxCatalogReservedExtra, interval: rt.Duration | undefined): MuxCatalogReservedExtra;
export declare function trackInfo(self: MuxCatalogReservedExtra, priority: number): TrackInfo;
export declare function videoHangWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function videoCtsWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function videoFmp4Wire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function videoLegacyWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function videoLocWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function videoRawWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function audioHangWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function audioCtsWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function audioFmp4Wire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function audioLegacyWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function audioLocWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function audioRawWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function textHangWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function textCtsWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function textFmp4Wire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function textLegacyWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function textLocWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function textRawWire(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function trackHangWireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerHangWireJsonConfig, MuxError>;
export declare function trackHangWireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerHangWireBinaryConfig, MuxError>;
export declare function trackHangWireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerHangWireVideoConfig, MuxError>;
export declare function trackHangWireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerHangWireAudioConfig, MuxError>;
export declare function trackHangWireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxCatalogHangWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerHangWireTextConfig, MuxError>;
export declare function trackCtsWireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerCtsWireJsonConfig, MuxError>;
export declare function trackCtsWireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerCtsWireBinaryConfig, MuxError>;
export declare function trackCtsWireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerCtsWireVideoConfig, MuxError>;
export declare function trackCtsWireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerCtsWireAudioConfig, MuxError>;
export declare function trackCtsWireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerCtsWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerCtsWireTextConfig, MuxError>;
export declare function trackFmp4WireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerFmp4WireJsonConfig, MuxError>;
export declare function trackFmp4WireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerFmp4WireBinaryConfig, MuxError>;
export declare function trackFmp4WireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerFmp4WireVideoConfig, MuxError>;
export declare function trackFmp4WireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerFmp4WireAudioConfig, MuxError>;
export declare function trackFmp4WireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerFmp4Wire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerFmp4WireTextConfig, MuxError>;
export declare function trackLegacyWireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLegacyWireJsonConfig, MuxError>;
export declare function trackLegacyWireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLegacyWireBinaryConfig, MuxError>;
export declare function trackLegacyWireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLegacyWireVideoConfig, MuxError>;
export declare function trackLegacyWireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLegacyWireAudioConfig, MuxError>;
export declare function trackLegacyWireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLegacyWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLegacyWireTextConfig, MuxError>;
export declare function trackLocWireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerLocWireJsonConfig, MuxError>;
export declare function trackLocWireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerLocWireBinaryConfig, MuxError>;
export declare function trackLocWireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerLocWireVideoConfig, MuxError>;
export declare function trackLocWireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerLocWireAudioConfig, MuxError>;
export declare function trackLocWireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerLocWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerLocWireTextConfig, MuxError>;
export declare function trackRawWireJsonConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogJsonConfig | undefined): rt.Result<MuxContainerProducerRawWireJsonConfig, MuxError>;
export declare function trackRawWireBinaryConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogBinaryConfig | undefined): rt.Result<MuxContainerProducerRawWireBinaryConfig, MuxError>;
export declare function trackRawWireVideoConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogVideoConfig | undefined): rt.Result<MuxContainerProducerRawWireVideoConfig, MuxError>;
export declare function trackRawWireAudioConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogAudioConfig | undefined): rt.Result<MuxContainerProducerRawWireAudioConfig, MuxError>;
export declare function trackRawWireTextConfig(self: MuxCatalogReservedExtra, track: TrackProducer, container: MuxContainerRawWire, config: HangCatalogTextConfig | undefined): rt.Result<MuxContainerProducerRawWireTextConfig, MuxError>;
export declare function timestamp(self: MuxCatalogReservedExtra, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;

// MuxCatalogTimebase.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebase = rt.Handle<"MuxCatalogTimebase">;
export declare function clone(self: MuxCatalogTimebase): MuxCatalogTimebase;
export declare function place(self: MuxCatalogTimebase, pts: Timestamp, wall: ClockWall): rt.Result<undefined, MuxError>;
export declare function shift(self: MuxCatalogTimebase, pts: Timestamp): rt.Result<Timestamp, MuxError>;

// MuxCatalogTimebaseExt.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebaseExt = rt.Handle<"MuxCatalogTimebaseExt">;
export declare function clone(self: MuxCatalogTimebaseExt): MuxCatalogTimebaseExt;
export declare function place(self: MuxCatalogTimebaseExt, pts: Timestamp, wall: ClockWall): rt.Result<undefined, MuxError>;
export declare function shift(self: MuxCatalogTimebaseExt, pts: Timestamp): rt.Result<Timestamp, MuxError>;

// MuxCatalogTimebaseExtra.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCatalogTimebaseExtra = rt.Handle<"MuxCatalogTimebaseExtra">;
export declare function clone(self: MuxCatalogTimebaseExtra): MuxCatalogTimebaseExtra;
export declare function place(self: MuxCatalogTimebaseExtra, pts: Timestamp, wall: ClockWall): rt.Result<undefined, MuxError>;
export declare function shift(self: MuxCatalogTimebaseExtra, pts: Timestamp): rt.Result<Timestamp, MuxError>;

// MuxCatalogVideoHint.ts
import * as rt from "./rt.ts";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
export type MuxCatalogVideoHint = rt.Handle<"MuxCatalogVideoHint">;
export declare function debug(self: MuxCatalogVideoHint): string;
export declare function clone(self: MuxCatalogVideoHint): MuxCatalogVideoHint;
export declare function eq(a: MuxCatalogVideoHint, b: MuxCatalogVideoHint): boolean;
export declare function default$(): MuxCatalogVideoHint;
export declare function codecGet(self: MuxCatalogVideoHint): HangCatalogVideoCodec | undefined;
export declare function codecSet(self: MuxCatalogVideoHint, value: HangCatalogVideoCodec | undefined): void;
export declare function codedWidthGet(self: MuxCatalogVideoHint): number | undefined;
export declare function codedWidthSet(self: MuxCatalogVideoHint, value: number | undefined): void;
export declare function codedHeightGet(self: MuxCatalogVideoHint): number | undefined;
export declare function codedHeightSet(self: MuxCatalogVideoHint, value: number | undefined): void;
export declare function displayAspectWidthGet(self: MuxCatalogVideoHint): number | undefined;
export declare function displayAspectWidthSet(self: MuxCatalogVideoHint, value: number | undefined): void;
export declare function displayAspectHeightGet(self: MuxCatalogVideoHint): number | undefined;
export declare function displayAspectHeightSet(self: MuxCatalogVideoHint, value: number | undefined): void;
export declare function colorGet(self: MuxCatalogVideoHint): HangCatalogColor | undefined;
export declare function colorSet(self: MuxCatalogVideoHint, value: HangCatalogColor | undefined): void;
export declare function bitrateGet(self: MuxCatalogVideoHint): rt.u64 | undefined;
export declare function bitrateSet(self: MuxCatalogVideoHint, value: rt.u64 | undefined): void;
export declare function framerateGet(self: MuxCatalogVideoHint): rt.f64 | undefined;
export declare function framerateSet(self: MuxCatalogVideoHint, value: rt.f64 | undefined): void;
export declare function reorderGet(self: MuxCatalogVideoHint): number | undefined;
export declare function reorderSet(self: MuxCatalogVideoHint, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: MuxCatalogVideoHint): boolean | undefined;
export declare function optimizeForLatencySet(self: MuxCatalogVideoHint, value: boolean | undefined): void;
export declare function jitterGet(self: MuxCatalogVideoHint): rt.Duration | undefined;
export declare function jitterSet(self: MuxCatalogVideoHint, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxCatalogVideoHint): rt.Duration | undefined;
export declare function delaySet(self: MuxCatalogVideoHint, value: rt.Duration | undefined): void;
export declare function containerGet(self: MuxCatalogVideoHint): HangCatalogContainer;
export declare function containerSet(self: MuxCatalogVideoHint, value: HangCatalogContainer): void;
export declare function preferenceGet(self: MuxCatalogVideoHint): number;
export declare function preferenceSet(self: MuxCatalogVideoHint, value: number): void;
export declare function apply(self: MuxCatalogVideoHint, config: HangCatalogVideoConfig): void;
export { default$ as default };

// MuxClock.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { HangCatalogClock } from "./HangCatalogClock.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxClock = rt.Handle<"MuxClock">;
export declare function debug(self: MuxClock): string;
export declare function clone(self: MuxClock): MuxClock;
export declare function eq(a: MuxClock, b: MuxClock): boolean;
export declare function default$(): MuxClock;
export declare function TIMESCALE(): Timescale;
export declare function new$(): MuxClock;
export declare function at(epoch: ClockInstant, wall: ClockWall): rt.Result<MuxClock, MuxError>;
export declare function now(self: MuxClock): Timestamp;
export declare function capture(self: MuxClock, at: ClockInstant): rt.Result<Timestamp, MuxError>;
export declare function timescale(self: MuxClock): Timescale;
export declare function wall(self: MuxClock): HangCatalogClock | undefined;
export declare function wallClock(self: MuxClock, pts: Timestamp): rt.Result<ClockWall, MuxError>;
export { default$ as default, new$ as new };

// MuxCodecAacAdtsError.ts
import * as rt from "./rt.ts";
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
    _0: rt.u64;
};
export declare function toString(self: MuxCodecAacAdtsError): string;
export declare function debug(self: MuxCodecAacAdtsError): string;
export declare function eq(a: MuxCodecAacAdtsError, b: MuxCodecAacAdtsError): boolean;

// MuxCodecAacAdtsHeader.ts
import * as rt from "./rt.ts";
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
export declare function parse(data: Uint8Array | rt.Bytes): rt.Result<MuxCodecAacAdtsHeader, MuxCodecAacAdtsError>;
export declare function payload(self: MuxCodecAacAdtsHeader, packet: Uint8Array | rt.Bytes): rt.Result<rt.Bytes, MuxCodecAacAdtsError>;

// MuxCodecAacConfig.ts
import * as rt from "./rt.ts";
import type { MuxCodecAacError } from "./MuxCodecAacError.ts";
export type MuxCodecAacConfig = rt.Handle<"MuxCodecAacConfig">;
export declare function profileGet(self: MuxCodecAacConfig): number;
export declare function profileSet(self: MuxCodecAacConfig, value: number): void;
export declare function sampleRateGet(self: MuxCodecAacConfig): number;
export declare function sampleRateSet(self: MuxCodecAacConfig, value: number): void;
export declare function channelCountGet(self: MuxCodecAacConfig): number;
export declare function channelCountSet(self: MuxCodecAacConfig, value: number): void;
export declare function new$(profile: number, sampleRate: number, channelCount: number): MuxCodecAacConfig;
export declare function parse(buf: rt.Place<Uint8Array>): rt.Result<MuxCodecAacConfig, MuxCodecAacError>;
export declare function encode(self: MuxCodecAacConfig): rt.Result<rt.Bytes, MuxCodecAacError>;
export { new$ as new };

// MuxCodecAacError.ts
import * as rt from "./rt.ts";
export type MuxCodecAacError = rt.Handle<"MuxCodecAacError">;
export declare function toString(self: MuxCodecAacError): string;
export declare function debug(self: MuxCodecAacError): string;
export declare function clone(self: MuxCodecAacError): MuxCodecAacError;

// MuxCodecAacImport.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): rt.Result<MuxCodecAacImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): rt.Result<MuxCodecAacImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): rt.Result<MuxCodecAacImport, MuxError>;
export declare function name(self: MuxCodecAacImport): string;
export declare function demand(self: MuxCodecAacImport): TrackDemand;
export declare function finish(self: MuxCodecAacImport): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecAacImport, err: Error_): void;
export declare function cut(self: MuxCodecAacImport, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecAacImport): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecAacImport, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;

// MuxCodecAnnexbError.ts
import * as rt from "./rt.ts";
export type MuxCodecAnnexbError = rt.Handle<"MuxCodecAnnexbError">;
export declare function toString(self: MuxCodecAnnexbError): string;
export declare function debug(self: MuxCodecAnnexbError): string;
export declare function clone(self: MuxCodecAnnexbError): MuxCodecAnnexbError;

// MuxCodecAv1Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): rt.Result<MuxCodecAv1Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): rt.Result<MuxCodecAv1Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): rt.Result<MuxCodecAv1Import, MuxError>;
export declare function initialize(self: MuxCodecAv1Import, buf: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function demand(self: MuxCodecAv1Import): TrackDemand;
export declare function finish(self: MuxCodecAv1Import): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecAv1Import, err: Error_): void;
export declare function cut(self: MuxCodecAv1Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecAv1Import): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxCodecAv1Import, enabled: boolean): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecAv1Import, frames: MuxContainerFrame[]): rt.Result<undefined, MuxError>;

// MuxCodecAv1Split.ts
import * as rt from "./rt.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecAv1Split = rt.Handle<"MuxCodecAv1Split">;
export declare function default$(): MuxCodecAv1Split;
export declare function new$(): MuxCodecAv1Split;
export declare function decode(self: MuxCodecAv1Split, data: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: MuxCodecAv1Split, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: MuxCodecAv1Split): void;
export { default$ as default, new$ as new };

// MuxCodecFlacConfig.ts
import * as rt from "./rt.ts";
import type { MuxCodecFlacError } from "./MuxCodecFlacError.ts";
export type MuxCodecFlacConfig = {
    minBlockSize: number;
    maxBlockSize: number;
    minFrameSize: number;
    maxFrameSize: number;
    sampleRate: number;
    channelCount: number;
    bitsPerSample: number;
    totalSamples: rt.u64;
    md5: Uint8Array;
};
export declare function debug(self: MuxCodecFlacConfig): string;
export declare function eq(a: MuxCodecFlacConfig, b: MuxCodecFlacConfig): boolean;
export declare function parseStreamInfo(buf: rt.Place<Uint8Array>): rt.Result<MuxCodecFlacConfig, MuxCodecFlacError>;
export declare function parse(buf: rt.Place<Uint8Array>): rt.Result<MuxCodecFlacConfig, MuxCodecFlacError>;
export declare function encodeStreamInfo(self: MuxCodecFlacConfig): rt.Bytes;
export declare function description(self: MuxCodecFlacConfig): rt.Bytes;

// MuxCodecFlacError.ts
export type MuxCodecFlacError = "Short" | "InvalidMarker" | "MissingStreamInfo";
export declare function toString(self: MuxCodecFlacError): string;
export declare function debug(self: MuxCodecFlacError): string;

// MuxCodecFlacImport.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): rt.Result<MuxCodecFlacImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): rt.Result<MuxCodecFlacImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): rt.Result<MuxCodecFlacImport, MuxError>;
export declare function demand(self: MuxCodecFlacImport): TrackDemand;
export declare function finish(self: MuxCodecFlacImport): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecFlacImport, err: Error_): void;
export declare function cut(self: MuxCodecFlacImport, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecFlacImport): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecFlacImport, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;

// MuxCodecH264Avc1.ts
import * as rt from "./rt.ts";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Avc1 = rt.Handle<"MuxCodecH264Avc1">;
export declare function default$(): MuxCodecH264Avc1;
export declare function new$(): MuxCodecH264Avc1;
export declare function avcc(self: MuxCodecH264Avc1): rt.Bytes | undefined;
export declare function transform(self: MuxCodecH264Avc1, payload: Uint8Array | rt.Bytes): rt.Result<rt.Bytes | undefined, MuxCodecH264Error>;
export { default$ as default, new$ as new };

// MuxCodecH264Avcc.ts
import * as rt from "./rt.ts";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Avcc = rt.Handle<"MuxCodecH264Avcc">;
export declare function debug(self: MuxCodecH264Avcc): string;
export declare function clone(self: MuxCodecH264Avcc): MuxCodecH264Avcc;
export declare function profileGet(self: MuxCodecH264Avcc): number;
export declare function profileSet(self: MuxCodecH264Avcc, value: number): void;
export declare function constraintsGet(self: MuxCodecH264Avcc): number;
export declare function constraintsSet(self: MuxCodecH264Avcc, value: number): void;
export declare function levelGet(self: MuxCodecH264Avcc): number;
export declare function levelSet(self: MuxCodecH264Avcc, value: number): void;
export declare function lengthSizeGet(self: MuxCodecH264Avcc): rt.u64;
export declare function lengthSizeSet(self: MuxCodecH264Avcc, value: rt.u64): void;
export declare function spsGet(self: MuxCodecH264Avcc): Uint8Array[];
export declare function spsSet(self: MuxCodecH264Avcc, value: Uint8Array[]): void;
export declare function ppsGet(self: MuxCodecH264Avcc): Uint8Array[];
export declare function ppsSet(self: MuxCodecH264Avcc, value: Uint8Array[]): void;
export declare function codedWidthGet(self: MuxCodecH264Avcc): number | undefined;
export declare function codedWidthSet(self: MuxCodecH264Avcc, value: number | undefined): void;
export declare function codedHeightGet(self: MuxCodecH264Avcc): number | undefined;
export declare function codedHeightSet(self: MuxCodecH264Avcc, value: number | undefined): void;
export declare function parse(avcc: Uint8Array | rt.Bytes): rt.Result<MuxCodecH264Avcc, MuxCodecH264Error>;

// MuxCodecH264Error.ts
import * as rt from "./rt.ts";
export type MuxCodecH264Error = rt.Handle<"MuxCodecH264Error">;
export declare function toString(self: MuxCodecH264Error): string;
export declare function debug(self: MuxCodecH264Error): string;
export declare function clone(self: MuxCodecH264Error): MuxCodecH264Error;

// MuxCodecH264Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH264Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH264Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH264Import, MuxError>;
export declare function initialize(self: MuxCodecH264Import, buf: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function name(self: MuxCodecH264Import): string;
export declare function demand(self: MuxCodecH264Import): TrackDemand;
export declare function track(self: MuxCodecH264Import): TrackProducer;
export declare function finish(self: MuxCodecH264Import): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecH264Import, err: Error_): void;
export declare function cut(self: MuxCodecH264Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecH264Import): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxCodecH264Import, enabled: boolean): rt.Result<undefined, MuxError>;
export declare function reportSkipped(self: MuxCodecH264Import, frames: rt.u64): void;
export declare function reportBitrate(self: MuxCodecH264Import, bitrate: BandwidthRate): void;
export declare function observeReorder(self: MuxCodecH264Import, reorder: rt.Duration): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecH264Import, frames: MuxContainerFrame[]): rt.Result<undefined, MuxError>;

// MuxCodecH264Split.ts
import * as rt from "./rt.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecH264Split = rt.Handle<"MuxCodecH264Split">;
export declare function default$(): MuxCodecH264Split;
export declare function new$(): MuxCodecH264Split;
export declare function decode(self: MuxCodecH264Split, data: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: MuxCodecH264Split, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: MuxCodecH264Split): void;
export { default$ as default, new$ as new };

// MuxCodecH264Sps.ts
import * as rt from "./rt.ts";
import type { MuxCodecH264Error } from "./MuxCodecH264Error.ts";
export type MuxCodecH264Sps = {
    profile: number;
    constraints: number;
    level: number;
    codedWidth: number;
    codedHeight: number;
};
export declare function debug(self: MuxCodecH264Sps): string;
export declare function parse(nal: Uint8Array | rt.Bytes): rt.Result<MuxCodecH264Sps, MuxCodecH264Error>;

// MuxCodecH265Error.ts
import * as rt from "./rt.ts";
export type MuxCodecH265Error = rt.Handle<"MuxCodecH265Error">;
export declare function toString(self: MuxCodecH265Error): string;
export declare function debug(self: MuxCodecH265Error): string;
export declare function clone(self: MuxCodecH265Error): MuxCodecH265Error;

// MuxCodecH265Hvc1.ts
import * as rt from "./rt.ts";
import type { MuxCodecH265Error } from "./MuxCodecH265Error.ts";
export type MuxCodecH265Hvc1 = rt.Handle<"MuxCodecH265Hvc1">;
export declare function default$(): MuxCodecH265Hvc1;
export declare function new$(): MuxCodecH265Hvc1;
export declare function hvcc(self: MuxCodecH265Hvc1): rt.Bytes | undefined;
export declare function transform(self: MuxCodecH265Hvc1, payload: Uint8Array | rt.Bytes): rt.Result<rt.Bytes | undefined, MuxCodecH265Error>;
export { default$ as default, new$ as new };

// MuxCodecH265Hvcc.ts
import * as rt from "./rt.ts";
import type { MuxCodecH265Error } from "./MuxCodecH265Error.ts";
export type MuxCodecH265Hvcc = rt.Handle<"MuxCodecH265Hvcc">;
export declare function debug(self: MuxCodecH265Hvcc): string;
export declare function clone(self: MuxCodecH265Hvcc): MuxCodecH265Hvcc;
export declare function lengthSizeGet(self: MuxCodecH265Hvcc): rt.u64;
export declare function lengthSizeSet(self: MuxCodecH265Hvcc, value: rt.u64): void;
export declare function vpsGet(self: MuxCodecH265Hvcc): Uint8Array[];
export declare function vpsSet(self: MuxCodecH265Hvcc, value: Uint8Array[]): void;
export declare function spsGet(self: MuxCodecH265Hvcc): Uint8Array[];
export declare function spsSet(self: MuxCodecH265Hvcc, value: Uint8Array[]): void;
export declare function ppsGet(self: MuxCodecH265Hvcc): Uint8Array[];
export declare function ppsSet(self: MuxCodecH265Hvcc, value: Uint8Array[]): void;
export declare function parse(hvcc: Uint8Array | rt.Bytes): rt.Result<MuxCodecH265Hvcc, MuxCodecH265Error>;

// MuxCodecH265Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH265Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH265Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): rt.Result<MuxCodecH265Import, MuxError>;
export declare function initialize(self: MuxCodecH265Import, buf: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function name(self: MuxCodecH265Import): string;
export declare function demand(self: MuxCodecH265Import): TrackDemand;
export declare function track(self: MuxCodecH265Import): TrackProducer;
export declare function finish(self: MuxCodecH265Import): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecH265Import, err: Error_): void;
export declare function cut(self: MuxCodecH265Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecH265Import): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxCodecH265Import, enabled: boolean): rt.Result<undefined, MuxError>;
export declare function reportSkipped(self: MuxCodecH265Import, frames: rt.u64): void;
export declare function reportBitrate(self: MuxCodecH265Import, bitrate: BandwidthRate): void;
export declare function observeReorder(self: MuxCodecH265Import, reorder: rt.Duration): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecH265Import, frames: MuxContainerFrame[]): rt.Result<undefined, MuxError>;

// MuxCodecH265Split.ts
import * as rt from "./rt.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxCodecH265Split = rt.Handle<"MuxCodecH265Split">;
export declare function default$(): MuxCodecH265Split;
export declare function new$(): MuxCodecH265Split;
export declare function decode(self: MuxCodecH265Split, data: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function flush(self: MuxCodecH265Split, pts: Timestamp | undefined): rt.Result<MuxContainerFrame[], MuxError>;
export declare function reset(self: MuxCodecH265Split): void;
export { default$ as default, new$ as new };

// MuxCodecLegacyError.ts
import * as rt from "./rt.ts";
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
    _0: rt.u64;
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
import * as rt from "./rt.ts";
import type { MuxCodecMp3Error } from "./MuxCodecMp3Error.ts";
export type MuxCodecMp3Config = {
    sampleRate: number;
    channelCount: number;
};
export declare function parse(data: Uint8Array | rt.Bytes): rt.Result<MuxCodecMp3Config, MuxCodecMp3Error>;

// MuxCodecMp3Error.ts
export type MuxCodecMp3Error = "HeaderTooShort" | "MissingSync" | "ReservedVersion" | "NotLayer3" | "ReservedSampleRate";
export declare function toString(self: MuxCodecMp3Error): string;
export declare function debug(self: MuxCodecMp3Error): string;

// MuxCodecMp3Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): rt.Result<MuxCodecMp3Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): rt.Result<MuxCodecMp3Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): rt.Result<MuxCodecMp3Import, MuxError>;
export declare function demand(self: MuxCodecMp3Import): TrackDemand;
export declare function finish(self: MuxCodecMp3Import): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecMp3Import, err: Error_): void;
export declare function cut(self: MuxCodecMp3Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecMp3Import): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecMp3Import, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;

// MuxCodecOpusConfig.ts
import * as rt from "./rt.ts";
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
export declare function parse(buf: rt.Place<Uint8Array>): rt.Result<MuxCodecOpusConfig, MuxCodecOpusError>;
export declare function encode(self: MuxCodecOpusConfig): rt.Result<rt.Bytes, MuxCodecOpusError>;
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, config: HangCatalogAudioConfig): rt.Result<MuxCodecOpusImport, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, config: HangCatalogAudioConfig): rt.Result<MuxCodecOpusImport, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, config: HangCatalogAudioConfig): rt.Result<MuxCodecOpusImport, MuxError>;
export declare function name(self: MuxCodecOpusImport): string;
export declare function demand(self: MuxCodecOpusImport): TrackDemand;
export declare function finish(self: MuxCodecOpusImport): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxCodecOpusImport, err: Error_): void;
export declare function cut(self: MuxCodecOpusImport, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecOpusImport): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecOpusImport, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;

// MuxCodecOpusMapping.ts
import * as rt from "./rt.ts";
export type MuxCodecOpusMapping = rt.Opaque<"MuxCodecOpusMapping">;
export declare function debug(self: MuxCodecOpusMapping): string;
export declare function eq(a: MuxCodecOpusMapping, b: MuxCodecOpusMapping): boolean;
export declare function family(self: MuxCodecOpusMapping): number;
export declare function streams(self: MuxCodecOpusMapping): number;
export declare function coupled(self: MuxCodecOpusMapping): number;
export declare function table(self: MuxCodecOpusMapping): rt.Bytes;

// MuxCodecVp8Error.ts
export type MuxCodecVp8Error = "FrameTooShort" | "KeyframeHeaderTooShort" | "StartCodeMismatch" | "EmptyFrame";
export declare function toString(self: MuxCodecVp8Error): string;
export declare function debug(self: MuxCodecVp8Error): string;

// MuxCodecVp8Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp8Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp8Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp8Import, MuxError>;
export declare function initialize(self: MuxCodecVp8Import, buf: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecVp8Import, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function demand(self: MuxCodecVp8Import): TrackDemand;
export declare function finish(self: MuxCodecVp8Import): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecVp8Import, err: Error_): void;
export declare function cut(self: MuxCodecVp8Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecVp8Import): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxCodecVp8Import, enabled: boolean): rt.Result<undefined, MuxError>;

// MuxCodecVp9Error.ts
export type MuxCodecVp9Error = "InvalidFrameMarker" | "InvalidSyncCode" | "Truncated" | "EmptyFrame";
export declare function toString(self: MuxCodecVp9Error): string;
export declare function debug(self: MuxCodecVp9Error): string;

// MuxCodecVp9Import.ts
import * as rt from "./rt.ts";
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
export declare function newExtra(track: TrackProducer, reserved: MuxCatalogReservedExtra, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp9Import, MuxError>;
export declare function newExt(track: TrackProducer, reserved: MuxCatalogReservedExt, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp9Import, MuxError>;
export declare function newUnit(track: TrackProducer, reserved: MuxCatalogReserved, hint: MuxCatalogVideoHint): rt.Result<MuxCodecVp9Import, MuxError>;
export declare function initialize(self: MuxCodecVp9Import, buf: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxCodecVp9Import, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function demand(self: MuxCodecVp9Import): TrackDemand;
export declare function finish(self: MuxCodecVp9Import): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxCodecVp9Import, err: Error_): void;
export declare function cut(self: MuxCodecVp9Import, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxCodecVp9Import): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxCodecVp9Import, enabled: boolean): rt.Result<undefined, MuxError>;

// MuxContainerConsumerCtsWire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerCtsWire = rt.Handle<"MuxContainerConsumerCtsWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerCtsWire): MuxContainerConsumerCtsWire;
export declare function arrival(self: MuxContainerConsumerCtsWire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerCtsWire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerCtsWire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: MuxContainerConsumerCtsWire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerCtsWire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerFmp4Wire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerFmp4Wire = rt.Handle<"MuxContainerConsumerFmp4Wire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerFmp4Wire): MuxContainerConsumerFmp4Wire;
export declare function arrival(self: MuxContainerConsumerFmp4Wire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerFmp4Wire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerFmp4Wire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxContainerFmp4Error>>;
export declare function isSkipped(self: MuxContainerConsumerFmp4Wire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerFmp4Wire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerHangWire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerHangWire = rt.Handle<"MuxContainerConsumerHangWire">;
export declare function new$(track: TrackSubscriber, format: MuxCatalogHangWire): MuxContainerConsumerHangWire;
export declare function arrival(self: MuxContainerConsumerHangWire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerHangWire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerHangWire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: MuxContainerConsumerHangWire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerHangWire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerLegacyWire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerLegacyWire = rt.Handle<"MuxContainerConsumerLegacyWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerLegacyWire): MuxContainerConsumerLegacyWire;
export declare function arrival(self: MuxContainerConsumerLegacyWire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerLegacyWire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerLegacyWire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: MuxContainerConsumerLegacyWire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerLegacyWire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerLocWire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerLocWire = rt.Handle<"MuxContainerConsumerLocWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerLocWire): MuxContainerConsumerLocWire;
export declare function arrival(self: MuxContainerConsumerLocWire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerLocWire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerLocWire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: MuxContainerConsumerLocWire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerLocWire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerConsumerRawWire.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerDelay } from "./MuxContainerDelay.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxContainerRead } from "./MuxContainerRead.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerConsumerRawWire = rt.Handle<"MuxContainerConsumerRawWire">;
export declare function new$(track: TrackSubscriber, format: MuxContainerRawWire): MuxContainerConsumerRawWire;
export declare function arrival(self: MuxContainerConsumerRawWire): ClockInstant | undefined;
export declare function backlog(self: MuxContainerConsumerRawWire): ClockInstant | undefined;
export declare function read(self: MuxContainerConsumerRawWire): rt.Call<rt.Result<MuxContainerRead | undefined, MuxError>>;
export declare function isSkipped(self: MuxContainerConsumerRawWire, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function setDelay(self: MuxContainerConsumerRawWire, delay: MuxContainerDelay): void;
export { new$ as new };

// MuxContainerCtsWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerCtsWire = {
    _0: MuxContainerKind;
};

// MuxContainerDelay.ts
import * as rt from "./rt.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type MuxContainerDelay = {
    min: rt.Duration | undefined;
    max: rt.Duration | undefined;
};
export declare function debug(self: MuxContainerDelay): string;
export declare function eq(a: MuxContainerDelay, b: MuxContainerDelay): boolean;
export declare function default$(): MuxContainerDelay;
export declare function withMin(self: MuxContainerDelay, min: rt.Duration | undefined): MuxContainerDelay;
export declare function withMax(self: MuxContainerDelay, max: rt.Duration | undefined): MuxContainerDelay;
export declare function subscription(self: MuxContainerDelay, subscription: TrackSubscription): TrackSubscription;
export declare function update(self: MuxContainerDelay, current: TrackSubscription, subscription: TrackSubscription): TrackSubscription;
export { default$ as default };

// MuxContainerFinishedCtsWire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWire = rt.Handle<"MuxContainerFinishedCtsWire">;
export declare function name(self: MuxContainerFinishedCtsWire): string;
export declare function demand(self: MuxContainerFinishedCtsWire): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWire): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWire, err: Error_): void;

// MuxContainerFinishedCtsWireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireAudioConfig = rt.Handle<"MuxContainerFinishedCtsWireAudioConfig">;
export declare function name(self: MuxContainerFinishedCtsWireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedCtsWireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireAudioConfig, err: Error_): void;

// MuxContainerFinishedCtsWireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireBinaryConfig = rt.Handle<"MuxContainerFinishedCtsWireBinaryConfig">;
export declare function name(self: MuxContainerFinishedCtsWireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedCtsWireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedCtsWireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireJsonConfig = rt.Handle<"MuxContainerFinishedCtsWireJsonConfig">;
export declare function name(self: MuxContainerFinishedCtsWireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedCtsWireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireJsonConfig, err: Error_): void;

// MuxContainerFinishedCtsWireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireTextConfig = rt.Handle<"MuxContainerFinishedCtsWireTextConfig">;
export declare function name(self: MuxContainerFinishedCtsWireTextConfig): string;
export declare function demand(self: MuxContainerFinishedCtsWireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireTextConfig, err: Error_): void;

// MuxContainerFinishedCtsWireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedCtsWireVideoConfig = rt.Handle<"MuxContainerFinishedCtsWireVideoConfig">;
export declare function name(self: MuxContainerFinishedCtsWireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedCtsWireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedCtsWireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedCtsWireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedCtsWireVideoConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedCtsWireVideoConfig, err: Error_): void;

// MuxContainerFinishedFmp4Wire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4Wire = rt.Handle<"MuxContainerFinishedFmp4Wire">;
export declare function name(self: MuxContainerFinishedFmp4Wire): string;
export declare function demand(self: MuxContainerFinishedFmp4Wire): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4Wire): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4Wire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4Wire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4Wire, err: Error_): void;

// MuxContainerFinishedFmp4WireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireAudioConfig = rt.Handle<"MuxContainerFinishedFmp4WireAudioConfig">;
export declare function name(self: MuxContainerFinishedFmp4WireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedFmp4WireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4WireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4WireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4WireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireAudioConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireBinaryConfig = rt.Handle<"MuxContainerFinishedFmp4WireBinaryConfig">;
export declare function name(self: MuxContainerFinishedFmp4WireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedFmp4WireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4WireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4WireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4WireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireBinaryConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireJsonConfig = rt.Handle<"MuxContainerFinishedFmp4WireJsonConfig">;
export declare function name(self: MuxContainerFinishedFmp4WireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedFmp4WireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4WireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4WireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4WireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireJsonConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireTextConfig = rt.Handle<"MuxContainerFinishedFmp4WireTextConfig">;
export declare function name(self: MuxContainerFinishedFmp4WireTextConfig): string;
export declare function demand(self: MuxContainerFinishedFmp4WireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4WireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4WireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4WireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireTextConfig, err: Error_): void;

// MuxContainerFinishedFmp4WireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedFmp4WireVideoConfig = rt.Handle<"MuxContainerFinishedFmp4WireVideoConfig">;
export declare function name(self: MuxContainerFinishedFmp4WireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedFmp4WireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedFmp4WireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedFmp4WireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedFmp4WireVideoConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedFmp4WireVideoConfig, err: Error_): void;

// MuxContainerFinishedHangWire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWire = rt.Handle<"MuxContainerFinishedHangWire">;
export declare function name(self: MuxContainerFinishedHangWire): string;
export declare function demand(self: MuxContainerFinishedHangWire): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWire): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWire, err: Error_): void;

// MuxContainerFinishedHangWireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireAudioConfig = rt.Handle<"MuxContainerFinishedHangWireAudioConfig">;
export declare function name(self: MuxContainerFinishedHangWireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedHangWireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireAudioConfig, err: Error_): void;

// MuxContainerFinishedHangWireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireBinaryConfig = rt.Handle<"MuxContainerFinishedHangWireBinaryConfig">;
export declare function name(self: MuxContainerFinishedHangWireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedHangWireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedHangWireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireJsonConfig = rt.Handle<"MuxContainerFinishedHangWireJsonConfig">;
export declare function name(self: MuxContainerFinishedHangWireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedHangWireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireJsonConfig, err: Error_): void;

// MuxContainerFinishedHangWireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireTextConfig = rt.Handle<"MuxContainerFinishedHangWireTextConfig">;
export declare function name(self: MuxContainerFinishedHangWireTextConfig): string;
export declare function demand(self: MuxContainerFinishedHangWireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireTextConfig, err: Error_): void;

// MuxContainerFinishedHangWireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedHangWireVideoConfig = rt.Handle<"MuxContainerFinishedHangWireVideoConfig">;
export declare function name(self: MuxContainerFinishedHangWireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedHangWireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedHangWireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedHangWireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedHangWireVideoConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedHangWireVideoConfig, err: Error_): void;

// MuxContainerFinishedLegacyWire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWire = rt.Handle<"MuxContainerFinishedLegacyWire">;
export declare function name(self: MuxContainerFinishedLegacyWire): string;
export declare function demand(self: MuxContainerFinishedLegacyWire): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWire): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWire, err: Error_): void;

// MuxContainerFinishedLegacyWireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireAudioConfig = rt.Handle<"MuxContainerFinishedLegacyWireAudioConfig">;
export declare function name(self: MuxContainerFinishedLegacyWireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedLegacyWireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireAudioConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireBinaryConfig = rt.Handle<"MuxContainerFinishedLegacyWireBinaryConfig">;
export declare function name(self: MuxContainerFinishedLegacyWireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedLegacyWireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireJsonConfig = rt.Handle<"MuxContainerFinishedLegacyWireJsonConfig">;
export declare function name(self: MuxContainerFinishedLegacyWireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedLegacyWireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireJsonConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireTextConfig = rt.Handle<"MuxContainerFinishedLegacyWireTextConfig">;
export declare function name(self: MuxContainerFinishedLegacyWireTextConfig): string;
export declare function demand(self: MuxContainerFinishedLegacyWireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireTextConfig, err: Error_): void;

// MuxContainerFinishedLegacyWireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLegacyWireVideoConfig = rt.Handle<"MuxContainerFinishedLegacyWireVideoConfig">;
export declare function name(self: MuxContainerFinishedLegacyWireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedLegacyWireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLegacyWireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLegacyWireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLegacyWireVideoConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLegacyWireVideoConfig, err: Error_): void;

// MuxContainerFinishedLocWire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWire = rt.Handle<"MuxContainerFinishedLocWire">;
export declare function name(self: MuxContainerFinishedLocWire): string;
export declare function demand(self: MuxContainerFinishedLocWire): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWire): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWire, err: Error_): void;

// MuxContainerFinishedLocWireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireAudioConfig = rt.Handle<"MuxContainerFinishedLocWireAudioConfig">;
export declare function name(self: MuxContainerFinishedLocWireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedLocWireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireAudioConfig, err: Error_): void;

// MuxContainerFinishedLocWireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireBinaryConfig = rt.Handle<"MuxContainerFinishedLocWireBinaryConfig">;
export declare function name(self: MuxContainerFinishedLocWireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedLocWireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedLocWireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireJsonConfig = rt.Handle<"MuxContainerFinishedLocWireJsonConfig">;
export declare function name(self: MuxContainerFinishedLocWireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedLocWireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireJsonConfig, err: Error_): void;

// MuxContainerFinishedLocWireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireTextConfig = rt.Handle<"MuxContainerFinishedLocWireTextConfig">;
export declare function name(self: MuxContainerFinishedLocWireTextConfig): string;
export declare function demand(self: MuxContainerFinishedLocWireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireTextConfig, err: Error_): void;

// MuxContainerFinishedLocWireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedLocWireVideoConfig = rt.Handle<"MuxContainerFinishedLocWireVideoConfig">;
export declare function name(self: MuxContainerFinishedLocWireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedLocWireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedLocWireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedLocWireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedLocWireVideoConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedLocWireVideoConfig, err: Error_): void;

// MuxContainerFinishedRawWire.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWire = rt.Handle<"MuxContainerFinishedRawWire">;
export declare function name(self: MuxContainerFinishedRawWire): string;
export declare function demand(self: MuxContainerFinishedRawWire): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWire): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWire): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWire): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWire, err: Error_): void;

// MuxContainerFinishedRawWireAudioConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireAudioConfig = rt.Handle<"MuxContainerFinishedRawWireAudioConfig">;
export declare function name(self: MuxContainerFinishedRawWireAudioConfig): string;
export declare function demand(self: MuxContainerFinishedRawWireAudioConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWireAudioConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWireAudioConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWireAudioConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireAudioConfig, err: Error_): void;

// MuxContainerFinishedRawWireBinaryConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireBinaryConfig = rt.Handle<"MuxContainerFinishedRawWireBinaryConfig">;
export declare function name(self: MuxContainerFinishedRawWireBinaryConfig): string;
export declare function demand(self: MuxContainerFinishedRawWireBinaryConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWireBinaryConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWireBinaryConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWireBinaryConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireBinaryConfig, err: Error_): void;

// MuxContainerFinishedRawWireJsonConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireJsonConfig = rt.Handle<"MuxContainerFinishedRawWireJsonConfig">;
export declare function name(self: MuxContainerFinishedRawWireJsonConfig): string;
export declare function demand(self: MuxContainerFinishedRawWireJsonConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWireJsonConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWireJsonConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWireJsonConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireJsonConfig, err: Error_): void;

// MuxContainerFinishedRawWireTextConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireTextConfig = rt.Handle<"MuxContainerFinishedRawWireTextConfig">;
export declare function name(self: MuxContainerFinishedRawWireTextConfig): string;
export declare function demand(self: MuxContainerFinishedRawWireTextConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWireTextConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWireTextConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWireTextConfig): MuxCatalogEstimate;
export declare function abort(self: MuxContainerFinishedRawWireTextConfig, err: Error_): void;

// MuxContainerFinishedRawWireVideoConfig.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogEstimate } from "./MuxCatalogEstimate.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxContainerFinishedRawWireVideoConfig = rt.Handle<"MuxContainerFinishedRawWireVideoConfig">;
export declare function name(self: MuxContainerFinishedRawWireVideoConfig): string;
export declare function demand(self: MuxContainerFinishedRawWireVideoConfig): TrackDemand;
export declare function info(self: MuxContainerFinishedRawWireVideoConfig): TrackInfo;
export declare function consume(self: MuxContainerFinishedRawWireVideoConfig): TrackSubscriber;
export declare function estimate(self: MuxContainerFinishedRawWireVideoConfig): MuxCatalogEstimate;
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
export declare function decode(self: MuxContainerFlvImport, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImport): rt.Result<MuxContainerFlvFinished, MuxError>;
export declare function abort(self: MuxContainerFlvImport, err: Error_): void;
export { new$ as new };

// MuxContainerFlvImportExt.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerFlvImportExt, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImportExt): rt.Result<MuxContainerFlvFinishedExt, MuxError>;
export declare function abort(self: MuxContainerFlvImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerFlvImportExtra.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerFlvImportExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFlvImportExtra): rt.Result<MuxContainerFlvFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerFlvImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerFmp4Chunk.ts
import * as rt from "./rt.ts";
import type { MuxContainerFmp4Fragment } from "./MuxContainerFmp4Fragment.ts";
export type MuxContainerFmp4Chunk = {
    tag: "Init";
    _0: Uint8Array;
} | {
    tag: "Fragment";
    _0: MuxContainerFmp4Fragment;
};
export declare function debug(self: MuxContainerFmp4Chunk): string;
export declare function data(self: MuxContainerFmp4Chunk): rt.Bytes;
export declare function intoData(self: MuxContainerFmp4Chunk): rt.Bytes;
export declare function init(self: MuxContainerFmp4Chunk): rt.Bytes | undefined;
export declare function fragment(self: MuxContainerFmp4Chunk): MuxContainerFmp4Fragment | undefined;

// MuxContainerFmp4Error.ts
import * as rt from "./rt.ts";
export type MuxContainerFmp4Error = rt.Handle<"MuxContainerFmp4Error">;
export declare function toString(self: MuxContainerFmp4Error): string;
export declare function debug(self: MuxContainerFmp4Error): string;
export declare function clone(self: MuxContainerFmp4Error): MuxContainerFmp4Error;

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
import * as rt from "./rt.ts";
export type MuxContainerFmp4Fragment = {
    data: Uint8Array;
    independent: boolean;
    duration: rt.Duration;
};
export declare function debug(self: MuxContainerFmp4Fragment): string;

// MuxContainerFmp4Import.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerFmp4Finished } from "./MuxContainerFmp4Finished.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4Import = rt.Handle<"MuxContainerFmp4Import">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): MuxContainerFmp4Import;
export declare function cut(self: MuxContainerFmp4Import): rt.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4Import, timebase: MuxCatalogTimebase): MuxContainerFmp4Import;
export declare function withSelect(self: MuxContainerFmp4Import, select: MuxSelectBroadcast): MuxContainerFmp4Import;
export declare function withCmaf(self: MuxContainerFmp4Import, cmaf: boolean): MuxContainerFmp4Import;
export declare function decode(self: MuxContainerFmp4Import, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4Import): rt.Result<MuxContainerFmp4Finished, MuxError>;
export declare function abort(self: MuxContainerFmp4Import, err: Error_): void;
export declare function rejoin(self: MuxContainerFmp4Import): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerFmp4Import): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4ImportExt.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerFmp4FinishedExt } from "./MuxContainerFmp4FinishedExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4ImportExt = rt.Handle<"MuxContainerFmp4ImportExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): MuxContainerFmp4ImportExt;
export declare function cut(self: MuxContainerFmp4ImportExt): rt.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4ImportExt, timebase: MuxCatalogTimebaseExt): MuxContainerFmp4ImportExt;
export declare function withSelect(self: MuxContainerFmp4ImportExt, select: MuxSelectBroadcast): MuxContainerFmp4ImportExt;
export declare function withCmaf(self: MuxContainerFmp4ImportExt, cmaf: boolean): MuxContainerFmp4ImportExt;
export declare function decode(self: MuxContainerFmp4ImportExt, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4ImportExt): rt.Result<MuxContainerFmp4FinishedExt, MuxError>;
export declare function abort(self: MuxContainerFmp4ImportExt, err: Error_): void;
export declare function rejoin(self: MuxContainerFmp4ImportExt): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerFmp4ImportExt): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4ImportExtra.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerFmp4FinishedExtra } from "./MuxContainerFmp4FinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSelectBroadcast } from "./MuxSelectBroadcast.ts";
export type MuxContainerFmp4ImportExtra = rt.Handle<"MuxContainerFmp4ImportExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): MuxContainerFmp4ImportExtra;
export declare function cut(self: MuxContainerFmp4ImportExtra): rt.Result<undefined, MuxError>;
export declare function withTimebase(self: MuxContainerFmp4ImportExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerFmp4ImportExtra;
export declare function withSelect(self: MuxContainerFmp4ImportExtra, select: MuxSelectBroadcast): MuxContainerFmp4ImportExtra;
export declare function withCmaf(self: MuxContainerFmp4ImportExtra, cmaf: boolean): MuxContainerFmp4ImportExtra;
export declare function decode(self: MuxContainerFmp4ImportExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerFmp4ImportExtra): rt.Result<MuxContainerFmp4FinishedExtra, MuxError>;
export declare function abort(self: MuxContainerFmp4ImportExtra, err: Error_): void;
export declare function rejoin(self: MuxContainerFmp4ImportExtra): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerFmp4ImportExtra): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxContainerFmp4Muxer.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerFmp4Muxer = rt.Handle<"MuxContainerFmp4Muxer">;
export declare function video(config: HangCatalogVideoConfig): rt.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function audio(config: HangCatalogAudioConfig): rt.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function timescale(self: MuxContainerFmp4Muxer): Timescale;
export declare function withTimescale(self: MuxContainerFmp4Muxer, timescale: Timescale): rt.Result<MuxContainerFmp4Muxer, MuxError>;
export declare function read(self: MuxContainerFmp4Muxer, group: GroupConsumer): rt.Call<rt.Result<MuxContainerFrame[], MuxError>>;
export declare function pictureSize(self: MuxContainerFmp4Muxer, keyframe: MuxContainerFrame): rt.Result<[number, number] | undefined, MuxError>;
export declare function init(self: MuxContainerFmp4Muxer): rt.Result<rt.Bytes | undefined, MuxError>;
export declare function fragment(self: MuxContainerFmp4Muxer, sequence: number, frames: MuxContainerFrame[], end: Timestamp | undefined): rt.Result<rt.Bytes, MuxError>;

// MuxContainerFmp4Wire.ts
import * as rt from "./rt.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
export type MuxContainerFmp4Wire = rt.Handle<"MuxContainerFmp4Wire">;
export declare function fromInit(initData: Uint8Array | rt.Bytes): rt.Result<MuxContainerFmp4Wire, MuxContainerFmp4Error>;

// MuxContainerFrame.ts
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerFrame = {
    timestamp: Timestamp;
    decode: Timestamp | undefined;
    duration: Timestamp | undefined;
    payload: Uint8Array;
    keyframe: boolean;
};
export declare function debug(self: MuxContainerFrame): string;

// MuxContainerGroupConsumerCtsWire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerCtsWire } from "./MuxContainerCtsWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerCtsWire = rt.Handle<"MuxContainerGroupConsumerCtsWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerCtsWire): MuxContainerGroupConsumerCtsWire;
export declare function start(self: MuxContainerGroupConsumerCtsWire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerCtsWire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerFmp4Wire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFmp4Error } from "./MuxContainerFmp4Error.ts";
import type { MuxContainerFmp4Wire } from "./MuxContainerFmp4Wire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
export type MuxContainerGroupConsumerFmp4Wire = rt.Handle<"MuxContainerGroupConsumerFmp4Wire">;
export declare function new$(group: GroupConsumer, format: MuxContainerFmp4Wire): MuxContainerGroupConsumerFmp4Wire;
export declare function start(self: MuxContainerGroupConsumerFmp4Wire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerFmp4Wire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxContainerFmp4Error>>;
export { new$ as new };

// MuxContainerGroupConsumerHangWire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxCatalogHangWire } from "./MuxCatalogHangWire.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerHangWire = rt.Handle<"MuxContainerGroupConsumerHangWire">;
export declare function new$(group: GroupConsumer, format: MuxCatalogHangWire): MuxContainerGroupConsumerHangWire;
export declare function start(self: MuxContainerGroupConsumerHangWire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerHangWire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerLegacyWire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerLegacyWire } from "./MuxContainerLegacyWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerLegacyWire = rt.Handle<"MuxContainerGroupConsumerLegacyWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerLegacyWire): MuxContainerGroupConsumerLegacyWire;
export declare function start(self: MuxContainerGroupConsumerLegacyWire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerLegacyWire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerLocWire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerLocWire } from "./MuxContainerLocWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerLocWire = rt.Handle<"MuxContainerGroupConsumerLocWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerLocWire): MuxContainerGroupConsumerLocWire;
export declare function start(self: MuxContainerGroupConsumerLocWire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerLocWire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGroupConsumerRawWire.ts
import * as rt from "./rt.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerRawWire } from "./MuxContainerRawWire.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGroupConsumerRawWire = rt.Handle<"MuxContainerGroupConsumerRawWire">;
export declare function new$(group: GroupConsumer, format: MuxContainerRawWire): MuxContainerGroupConsumerRawWire;
export declare function start(self: MuxContainerGroupConsumerRawWire): rt.u64;
export declare function read(self: MuxContainerGroupConsumerRawWire): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export { new$ as new };

// MuxContainerGuardAudioConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogAudioCodec } from "./HangCatalogAudioCodec.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogAudioLayout } from "./HangCatalogAudioLayout.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardAudioConfig = rt.Handle<"MuxContainerGuardAudioConfig">;
export declare function commit(self: MuxContainerGuardAudioConfig): rt.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardAudioConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardAudioConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardAudioConfig): string | undefined;
export declare function trackSet(self: MuxContainerGuardAudioConfig, value: string | undefined): void;
export declare function labelGet(self: MuxContainerGuardAudioConfig): string | undefined;
export declare function labelSet(self: MuxContainerGuardAudioConfig, value: string | undefined): void;
export declare function codecGet(self: MuxContainerGuardAudioConfig): HangCatalogAudioCodec;
export declare function codecSet(self: MuxContainerGuardAudioConfig, value: HangCatalogAudioCodec): void;
export declare function sampleRateGet(self: MuxContainerGuardAudioConfig): number;
export declare function sampleRateSet(self: MuxContainerGuardAudioConfig, value: number): void;
export declare function channelCountGet(self: MuxContainerGuardAudioConfig): number;
export declare function channelCountSet(self: MuxContainerGuardAudioConfig, value: number): void;
export declare function layoutGet(self: MuxContainerGuardAudioConfig): HangCatalogAudioLayout | undefined;
export declare function layoutSet(self: MuxContainerGuardAudioConfig, value: HangCatalogAudioLayout | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardAudioConfig): rt.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardAudioConfig, value: rt.u64 | undefined): void;
export declare function enabledGet(self: MuxContainerGuardAudioConfig): boolean;
export declare function enabledSet(self: MuxContainerGuardAudioConfig, value: boolean): void;
export declare function descriptionGet(self: MuxContainerGuardAudioConfig): rt.Bytes | undefined;
export declare function descriptionSet(self: MuxContainerGuardAudioConfig, value: Uint8Array | rt.Bytes | undefined): void;
export declare function containerGet(self: MuxContainerGuardAudioConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardAudioConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardAudioConfig): rt.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardAudioConfig, value: rt.Duration | undefined): void;
export declare function warmupGet(self: MuxContainerGuardAudioConfig): rt.Duration | undefined;
export declare function warmupSet(self: MuxContainerGuardAudioConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardAudioConfig): rt.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardAudioConfig, value: rt.Duration | undefined): void;
export declare function sameIdentity(self: MuxContainerGuardAudioConfig, other: HangCatalogAudioConfig): boolean;

// MuxContainerGuardBinaryConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardBinaryConfig = rt.Handle<"MuxContainerGuardBinaryConfig">;
export declare function commit(self: MuxContainerGuardBinaryConfig): rt.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardBinaryConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardBinaryConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardBinaryConfig): string | undefined;
export declare function trackSet(self: MuxContainerGuardBinaryConfig, value: string | undefined): void;
export declare function modeGet(self: MuxContainerGuardBinaryConfig): HangCatalogMode;
export declare function modeSet(self: MuxContainerGuardBinaryConfig, value: HangCatalogMode): void;
export declare function mimeGet(self: MuxContainerGuardBinaryConfig): string | undefined;
export declare function mimeSet(self: MuxContainerGuardBinaryConfig, value: string | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardBinaryConfig): rt.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardBinaryConfig, value: rt.u64 | undefined): void;
export declare function jitterGet(self: MuxContainerGuardBinaryConfig): rt.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardBinaryConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardBinaryConfig): rt.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardBinaryConfig, value: rt.Duration | undefined): void;
export declare function extraGet(self: MuxContainerGuardBinaryConfig): ([string, Json])[];
export declare function extraSet(self: MuxContainerGuardBinaryConfig, value: ([string, Json])[]): void;

// MuxContainerGuardJsonConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardJsonConfig = rt.Handle<"MuxContainerGuardJsonConfig">;
export declare function commit(self: MuxContainerGuardJsonConfig): rt.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardJsonConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardJsonConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardJsonConfig): string | undefined;
export declare function trackSet(self: MuxContainerGuardJsonConfig, value: string | undefined): void;
export declare function modeGet(self: MuxContainerGuardJsonConfig): HangCatalogMode;
export declare function modeSet(self: MuxContainerGuardJsonConfig, value: HangCatalogMode): void;
export declare function schemaGet(self: MuxContainerGuardJsonConfig): string | undefined;
export declare function schemaSet(self: MuxContainerGuardJsonConfig, value: string | undefined): void;
export declare function bitrateGet(self: MuxContainerGuardJsonConfig): rt.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardJsonConfig, value: rt.u64 | undefined): void;
export declare function jitterGet(self: MuxContainerGuardJsonConfig): rt.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardJsonConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardJsonConfig): rt.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardJsonConfig, value: rt.Duration | undefined): void;
export declare function extraGet(self: MuxContainerGuardJsonConfig): ([string, Json])[];
export declare function extraSet(self: MuxContainerGuardJsonConfig, value: ([string, Json])[]): void;

// MuxContainerGuardTextConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogTextFormat } from "./HangCatalogTextFormat.ts";
import type { HangCatalogTextRole } from "./HangCatalogTextRole.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardTextConfig = rt.Handle<"MuxContainerGuardTextConfig">;
export declare function commit(self: MuxContainerGuardTextConfig): rt.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardTextConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardTextConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardTextConfig): string | undefined;
export declare function trackSet(self: MuxContainerGuardTextConfig, value: string | undefined): void;
export declare function formatGet(self: MuxContainerGuardTextConfig): HangCatalogTextFormat;
export declare function formatSet(self: MuxContainerGuardTextConfig, value: HangCatalogTextFormat): void;
export declare function roleGet(self: MuxContainerGuardTextConfig): HangCatalogTextRole;
export declare function roleSet(self: MuxContainerGuardTextConfig, value: HangCatalogTextRole): void;
export declare function langGet(self: MuxContainerGuardTextConfig): string | undefined;
export declare function langSet(self: MuxContainerGuardTextConfig, value: string | undefined): void;
export declare function labelGet(self: MuxContainerGuardTextConfig): string | undefined;
export declare function labelSet(self: MuxContainerGuardTextConfig, value: string | undefined): void;
export declare function containerGet(self: MuxContainerGuardTextConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardTextConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardTextConfig): rt.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardTextConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardTextConfig): rt.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardTextConfig, value: rt.Duration | undefined): void;

// MuxContainerGuardUnit.ts
import * as rt from "./rt.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerGuardUnit = rt.Handle<"MuxContainerGuardUnit">;
export declare function commit(self: MuxContainerGuardUnit): rt.Result<undefined, MuxError>;

// MuxContainerGuardVideoConfig.ts
import * as rt from "./rt.ts";
import type { HangCatalogColor } from "./HangCatalogColor.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { HangCatalogProjection } from "./HangCatalogProjection.ts";
import type { HangCatalogStereo } from "./HangCatalogStereo.ts";
import type { HangCatalogVideoCodec } from "./HangCatalogVideoCodec.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxError } from "./MuxError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type MuxContainerGuardVideoConfig = rt.Handle<"MuxContainerGuardVideoConfig">;
export declare function commit(self: MuxContainerGuardVideoConfig): rt.Result<undefined, MuxError>;
export declare function broadcastGet(self: MuxContainerGuardVideoConfig): PathRelative | undefined;
export declare function broadcastSet(self: MuxContainerGuardVideoConfig, value: PathRelative | undefined): void;
export declare function trackGet(self: MuxContainerGuardVideoConfig): string | undefined;
export declare function trackSet(self: MuxContainerGuardVideoConfig, value: string | undefined): void;
export declare function labelGet(self: MuxContainerGuardVideoConfig): string | undefined;
export declare function labelSet(self: MuxContainerGuardVideoConfig, value: string | undefined): void;
export declare function codecGet(self: MuxContainerGuardVideoConfig): HangCatalogVideoCodec;
export declare function codecSet(self: MuxContainerGuardVideoConfig, value: HangCatalogVideoCodec): void;
export declare function descriptionGet(self: MuxContainerGuardVideoConfig): rt.Bytes | undefined;
export declare function descriptionSet(self: MuxContainerGuardVideoConfig, value: Uint8Array | rt.Bytes | undefined): void;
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
export declare function bitrateGet(self: MuxContainerGuardVideoConfig): rt.u64 | undefined;
export declare function bitrateSet(self: MuxContainerGuardVideoConfig, value: rt.u64 | undefined): void;
export declare function enabledGet(self: MuxContainerGuardVideoConfig): boolean;
export declare function enabledSet(self: MuxContainerGuardVideoConfig, value: boolean): void;
export declare function preferenceGet(self: MuxContainerGuardVideoConfig): number;
export declare function preferenceSet(self: MuxContainerGuardVideoConfig, value: number): void;
export declare function framerateGet(self: MuxContainerGuardVideoConfig): rt.f64 | undefined;
export declare function framerateSet(self: MuxContainerGuardVideoConfig, value: rt.f64 | undefined): void;
export declare function reorderGet(self: MuxContainerGuardVideoConfig): number | undefined;
export declare function reorderSet(self: MuxContainerGuardVideoConfig, value: number | undefined): void;
export declare function optimizeForLatencyGet(self: MuxContainerGuardVideoConfig): boolean | undefined;
export declare function optimizeForLatencySet(self: MuxContainerGuardVideoConfig, value: boolean | undefined): void;
export declare function containerGet(self: MuxContainerGuardVideoConfig): HangCatalogContainer;
export declare function containerSet(self: MuxContainerGuardVideoConfig, value: HangCatalogContainer): void;
export declare function jitterGet(self: MuxContainerGuardVideoConfig): rt.Duration | undefined;
export declare function jitterSet(self: MuxContainerGuardVideoConfig, value: rt.Duration | undefined): void;
export declare function delayGet(self: MuxContainerGuardVideoConfig): rt.Duration | undefined;
export declare function delaySet(self: MuxContainerGuardVideoConfig, value: rt.Duration | undefined): void;
export declare function sameIdentity(self: MuxContainerGuardVideoConfig, other: HangCatalogVideoConfig): boolean;

// MuxContainerJoin.ts
import * as rt from "./rt.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerJoin = rt.Handle<"MuxContainerJoin">;
export declare function debug(self: MuxContainerJoin): string;
export declare function clone(self: MuxContainerJoin): MuxContainerJoin;
export declare function default$(): MuxContainerJoin;
export declare function DEFAULT(): rt.Duration;
export declare function new$(span: rt.Duration): MuxContainerJoin;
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
export declare function decode(self: MuxContainerMkvImport, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImport): rt.Result<MuxContainerMkvFinished, MuxError>;
export declare function abort(self: MuxContainerMkvImport, err: Error_): void;
export { new$ as new };

// MuxContainerMkvImportExt.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerMkvImportExt, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImportExt): rt.Result<MuxContainerMkvFinishedExt, MuxError>;
export declare function abort(self: MuxContainerMkvImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerMkvImportExtra.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerMkvImportExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerMkvImportExtra): rt.Result<MuxContainerMkvFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerMkvImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerMp4Chapter.ts
import type { Timestamp } from "./Timestamp.ts";
export type MuxContainerMp4Chapter = {
    time: Timestamp;
    title: string;
};
export declare function debug(self: MuxContainerMp4Chapter): string;
export declare function eq(a: MuxContainerMp4Chapter, b: MuxContainerMp4Chapter): boolean;

// MuxContainerMp4Finish.ts
import * as rt from "./rt.ts";
export type MuxContainerMp4Finish = rt.Handle<"MuxContainerMp4Finish">;
export declare function debug(self: MuxContainerMp4Finish): string;
export declare function clone(self: MuxContainerMp4Finish): MuxContainerMp4Finish;

// MuxContainerPlayout.ts
import * as rt from "./rt.ts";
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
    warmup: rt.Duration;
};
export declare function debug(self: MuxContainerPlayout): string;
export declare function eq(a: MuxContainerPlayout, b: MuxContainerPlayout): boolean;
export declare function default$(): MuxContainerPlayout;
export declare function new$(delay: MuxContainerDelay, warmup: rt.Duration): MuxContainerPlayout;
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
export declare function set(self: MuxContainerProducerCtsWire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWire): string;
export declare function demand(self: MuxContainerProducerCtsWire): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWire): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWire, duration: rt.Duration): MuxContainerProducerCtsWire;
export declare function withBandwidth(self: MuxContainerProducerCtsWire, allocator: BandwidthAllocator): MuxContainerProducerCtsWire;
export declare function reportSkipped(self: MuxContainerProducerCtsWire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWire): rt.Result<MuxContainerFinishedCtsWire, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWire, err: Error_): rt.Result<MuxContainerFinishedCtsWire, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWire, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWire): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWire): boolean;
export declare function largest(self: MuxContainerProducerCtsWire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWire): TrackRequests;
export { new$ as new };

// MuxContainerProducerCtsWireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerCtsWireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWireAudioConfig): string;
export declare function demand(self: MuxContainerProducerCtsWireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireAudioConfig, duration: rt.Duration): MuxContainerProducerCtsWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerCtsWireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireAudioConfig): rt.Result<MuxContainerFinishedCtsWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedCtsWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerCtsWireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWireAudioConfig): TrackRequests;

// MuxContainerProducerCtsWireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerCtsWireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerCtsWireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireBinaryConfig, duration: rt.Duration): MuxContainerProducerCtsWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerCtsWireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireBinaryConfig): rt.Result<MuxContainerFinishedCtsWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedCtsWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerCtsWireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWireBinaryConfig): TrackRequests;

// MuxContainerProducerCtsWireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerCtsWireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWireJsonConfig): string;
export declare function demand(self: MuxContainerProducerCtsWireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireJsonConfig, duration: rt.Duration): MuxContainerProducerCtsWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerCtsWireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireJsonConfig): rt.Result<MuxContainerFinishedCtsWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedCtsWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerCtsWireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWireJsonConfig): TrackRequests;

// MuxContainerProducerCtsWireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerCtsWireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWireTextConfig): string;
export declare function demand(self: MuxContainerProducerCtsWireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireTextConfig, duration: rt.Duration): MuxContainerProducerCtsWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerCtsWireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireTextConfig): rt.Result<MuxContainerFinishedCtsWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireTextConfig, err: Error_): rt.Result<MuxContainerFinishedCtsWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerCtsWireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWireTextConfig): TrackRequests;

// MuxContainerProducerCtsWireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerCtsWireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerCtsWireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerCtsWireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerCtsWireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerCtsWireVideoConfig): string;
export declare function demand(self: MuxContainerProducerCtsWireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerCtsWireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerCtsWireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerCtsWireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerCtsWireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerCtsWireVideoConfig, duration: rt.Duration): MuxContainerProducerCtsWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerCtsWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerCtsWireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerCtsWireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerCtsWireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerCtsWireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerCtsWireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerCtsWireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerCtsWireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerCtsWireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerCtsWireVideoConfig): rt.Result<MuxContainerFinishedCtsWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerCtsWireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedCtsWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerCtsWireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerCtsWireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerCtsWireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerCtsWireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerCtsWireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerCtsWireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerCtsWireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerCtsWireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerCtsWireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerCtsWireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerCtsWireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerCtsWireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerCtsWireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerCtsWireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerCtsWireVideoConfig): TrackRequests;

// MuxContainerProducerFmp4Wire.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4Wire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4Wire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4Wire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4Wire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4Wire): string;
export declare function demand(self: MuxContainerProducerFmp4Wire): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4Wire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4Wire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4Wire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4Wire): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4Wire, duration: rt.Duration): MuxContainerProducerFmp4Wire;
export declare function withBandwidth(self: MuxContainerProducerFmp4Wire, allocator: BandwidthAllocator): MuxContainerProducerFmp4Wire;
export declare function reportSkipped(self: MuxContainerProducerFmp4Wire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4Wire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4Wire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4Wire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4Wire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4Wire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4Wire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4Wire): rt.Result<MuxContainerFinishedFmp4Wire, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4Wire, err: Error_): rt.Result<MuxContainerFinishedFmp4Wire, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4Wire, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4Wire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4Wire): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4Wire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4Wire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4Wire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4Wire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4Wire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4Wire): boolean;
export declare function largest(self: MuxContainerProducerFmp4Wire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4Wire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4Wire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4Wire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4Wire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4Wire): TrackRequests;
export { new$ as new };

// MuxContainerProducerFmp4WireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4WireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4WireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4WireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4WireAudioConfig): string;
export declare function demand(self: MuxContainerProducerFmp4WireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4WireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4WireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4WireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4WireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireAudioConfig, duration: rt.Duration): MuxContainerProducerFmp4WireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerFmp4WireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4WireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4WireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4WireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4WireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4WireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4WireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireAudioConfig): rt.Result<MuxContainerFinishedFmp4WireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedFmp4WireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4WireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4WireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4WireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4WireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4WireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4WireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4WireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4WireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerFmp4WireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4WireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4WireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4WireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4WireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4WireAudioConfig): TrackRequests;

// MuxContainerProducerFmp4WireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4WireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4WireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4WireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4WireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerFmp4WireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4WireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4WireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4WireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4WireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireBinaryConfig, duration: rt.Duration): MuxContainerProducerFmp4WireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerFmp4WireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4WireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4WireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4WireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4WireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4WireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4WireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireBinaryConfig): rt.Result<MuxContainerFinishedFmp4WireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedFmp4WireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4WireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4WireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4WireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4WireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4WireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4WireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4WireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4WireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerFmp4WireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4WireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4WireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4WireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4WireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4WireBinaryConfig): TrackRequests;

// MuxContainerProducerFmp4WireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4WireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4WireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4WireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4WireJsonConfig): string;
export declare function demand(self: MuxContainerProducerFmp4WireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4WireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4WireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4WireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4WireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireJsonConfig, duration: rt.Duration): MuxContainerProducerFmp4WireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerFmp4WireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4WireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4WireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4WireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4WireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4WireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4WireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireJsonConfig): rt.Result<MuxContainerFinishedFmp4WireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedFmp4WireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4WireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4WireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4WireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4WireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4WireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4WireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4WireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4WireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerFmp4WireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4WireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4WireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4WireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4WireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4WireJsonConfig): TrackRequests;

// MuxContainerProducerFmp4WireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4WireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4WireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4WireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4WireTextConfig): string;
export declare function demand(self: MuxContainerProducerFmp4WireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4WireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4WireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4WireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4WireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireTextConfig, duration: rt.Duration): MuxContainerProducerFmp4WireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerFmp4WireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4WireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4WireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4WireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4WireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4WireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4WireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireTextConfig): rt.Result<MuxContainerFinishedFmp4WireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireTextConfig, err: Error_): rt.Result<MuxContainerFinishedFmp4WireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4WireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4WireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4WireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4WireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4WireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4WireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4WireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4WireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerFmp4WireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4WireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4WireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4WireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4WireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4WireTextConfig): TrackRequests;

// MuxContainerProducerFmp4WireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerFmp4WireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerFmp4WireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerFmp4WireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerFmp4WireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerFmp4WireVideoConfig): string;
export declare function demand(self: MuxContainerProducerFmp4WireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerFmp4WireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerFmp4WireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerFmp4WireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerFmp4WireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerFmp4WireVideoConfig, duration: rt.Duration): MuxContainerProducerFmp4WireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerFmp4WireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerFmp4WireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerFmp4WireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerFmp4WireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerFmp4WireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerFmp4WireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerFmp4WireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerFmp4WireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerFmp4WireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerFmp4WireVideoConfig): rt.Result<MuxContainerFinishedFmp4WireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerFmp4WireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedFmp4WireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerFmp4WireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerFmp4WireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerFmp4WireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerFmp4WireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerFmp4WireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerFmp4WireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerFmp4WireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerFmp4WireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerFmp4WireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerFmp4WireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerFmp4WireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerFmp4WireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerFmp4WireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerFmp4WireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerFmp4WireVideoConfig): TrackRequests;

// MuxContainerProducerHangWire.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWire): string;
export declare function demand(self: MuxContainerProducerHangWire): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWire): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWire, duration: rt.Duration): MuxContainerProducerHangWire;
export declare function withBandwidth(self: MuxContainerProducerHangWire, allocator: BandwidthAllocator): MuxContainerProducerHangWire;
export declare function reportSkipped(self: MuxContainerProducerHangWire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWire): rt.Result<MuxContainerFinishedHangWire, MuxError>;
export declare function fail(self: MuxContainerProducerHangWire, err: Error_): rt.Result<MuxContainerFinishedHangWire, MuxError>;
export declare function abort(self: MuxContainerProducerHangWire, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWire): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWire): boolean;
export declare function largest(self: MuxContainerProducerHangWire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWire): TrackRequests;
export { new$ as new };

// MuxContainerProducerHangWireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWireAudioConfig): string;
export declare function demand(self: MuxContainerProducerHangWireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireAudioConfig, duration: rt.Duration): MuxContainerProducerHangWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerHangWireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireAudioConfig): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedHangWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerHangWireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWireAudioConfig): TrackRequests;

// MuxContainerProducerHangWireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerHangWireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireBinaryConfig, duration: rt.Duration): MuxContainerProducerHangWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerHangWireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireBinaryConfig): rt.Result<MuxContainerFinishedHangWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedHangWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerHangWireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWireBinaryConfig): TrackRequests;

// MuxContainerProducerHangWireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWireJsonConfig): string;
export declare function demand(self: MuxContainerProducerHangWireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireJsonConfig, duration: rt.Duration): MuxContainerProducerHangWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerHangWireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireJsonConfig): rt.Result<MuxContainerFinishedHangWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedHangWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerHangWireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWireJsonConfig): TrackRequests;

// MuxContainerProducerHangWireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWireTextConfig): string;
export declare function demand(self: MuxContainerProducerHangWireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireTextConfig, duration: rt.Duration): MuxContainerProducerHangWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerHangWireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireTextConfig): rt.Result<MuxContainerFinishedHangWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireTextConfig, err: Error_): rt.Result<MuxContainerFinishedHangWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerHangWireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWireTextConfig): TrackRequests;

// MuxContainerProducerHangWireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerHangWireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerHangWireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerHangWireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerHangWireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerHangWireVideoConfig): string;
export declare function demand(self: MuxContainerProducerHangWireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerHangWireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerHangWireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerHangWireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerHangWireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerHangWireVideoConfig, duration: rt.Duration): MuxContainerProducerHangWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerHangWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerHangWireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerHangWireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerHangWireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerHangWireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerHangWireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerHangWireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerHangWireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerHangWireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerHangWireVideoConfig): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerHangWireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedHangWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerHangWireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerHangWireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerHangWireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerHangWireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerHangWireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerHangWireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerHangWireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerHangWireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerHangWireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerHangWireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerHangWireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerHangWireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerHangWireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerHangWireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerHangWireVideoConfig): TrackRequests;

// MuxContainerProducerLegacyWire.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWire): string;
export declare function demand(self: MuxContainerProducerLegacyWire): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWire): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWire, duration: rt.Duration): MuxContainerProducerLegacyWire;
export declare function withBandwidth(self: MuxContainerProducerLegacyWire, allocator: BandwidthAllocator): MuxContainerProducerLegacyWire;
export declare function reportSkipped(self: MuxContainerProducerLegacyWire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWire): rt.Result<MuxContainerFinishedLegacyWire, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWire, err: Error_): rt.Result<MuxContainerFinishedLegacyWire, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWire, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWire): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWire): boolean;
export declare function largest(self: MuxContainerProducerLegacyWire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWire): TrackRequests;
export { new$ as new };

// MuxContainerProducerLegacyWireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWireAudioConfig): string;
export declare function demand(self: MuxContainerProducerLegacyWireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireAudioConfig, duration: rt.Duration): MuxContainerProducerLegacyWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerLegacyWireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireAudioConfig): rt.Result<MuxContainerFinishedLegacyWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedLegacyWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerLegacyWireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWireAudioConfig): TrackRequests;

// MuxContainerProducerLegacyWireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerLegacyWireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireBinaryConfig, duration: rt.Duration): MuxContainerProducerLegacyWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerLegacyWireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireBinaryConfig): rt.Result<MuxContainerFinishedLegacyWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedLegacyWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerLegacyWireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWireBinaryConfig): TrackRequests;

// MuxContainerProducerLegacyWireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWireJsonConfig): string;
export declare function demand(self: MuxContainerProducerLegacyWireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireJsonConfig, duration: rt.Duration): MuxContainerProducerLegacyWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerLegacyWireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireJsonConfig): rt.Result<MuxContainerFinishedLegacyWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedLegacyWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerLegacyWireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWireJsonConfig): TrackRequests;

// MuxContainerProducerLegacyWireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWireTextConfig): string;
export declare function demand(self: MuxContainerProducerLegacyWireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireTextConfig, duration: rt.Duration): MuxContainerProducerLegacyWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerLegacyWireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireTextConfig): rt.Result<MuxContainerFinishedLegacyWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireTextConfig, err: Error_): rt.Result<MuxContainerFinishedLegacyWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerLegacyWireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWireTextConfig): TrackRequests;

// MuxContainerProducerLegacyWireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLegacyWireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLegacyWireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLegacyWireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLegacyWireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLegacyWireVideoConfig): string;
export declare function demand(self: MuxContainerProducerLegacyWireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLegacyWireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLegacyWireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLegacyWireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLegacyWireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLegacyWireVideoConfig, duration: rt.Duration): MuxContainerProducerLegacyWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerLegacyWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerLegacyWireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerLegacyWireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLegacyWireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLegacyWireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLegacyWireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLegacyWireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLegacyWireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLegacyWireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLegacyWireVideoConfig): rt.Result<MuxContainerFinishedLegacyWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLegacyWireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedLegacyWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLegacyWireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLegacyWireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLegacyWireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLegacyWireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLegacyWireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLegacyWireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLegacyWireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLegacyWireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLegacyWireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerLegacyWireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLegacyWireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLegacyWireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLegacyWireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLegacyWireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLegacyWireVideoConfig): TrackRequests;

// MuxContainerProducerLocWire.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWire): string;
export declare function demand(self: MuxContainerProducerLocWire): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWire): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWire, duration: rt.Duration): MuxContainerProducerLocWire;
export declare function withBandwidth(self: MuxContainerProducerLocWire, allocator: BandwidthAllocator): MuxContainerProducerLocWire;
export declare function reportSkipped(self: MuxContainerProducerLocWire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWire): rt.Result<MuxContainerFinishedLocWire, MuxError>;
export declare function fail(self: MuxContainerProducerLocWire, err: Error_): rt.Result<MuxContainerFinishedLocWire, MuxError>;
export declare function abort(self: MuxContainerProducerLocWire, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWire): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWire): boolean;
export declare function largest(self: MuxContainerProducerLocWire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWire): TrackRequests;
export { new$ as new };

// MuxContainerProducerLocWireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWireAudioConfig): string;
export declare function demand(self: MuxContainerProducerLocWireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireAudioConfig, duration: rt.Duration): MuxContainerProducerLocWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerLocWireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireAudioConfig): rt.Result<MuxContainerFinishedLocWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedLocWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerLocWireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWireAudioConfig): TrackRequests;

// MuxContainerProducerLocWireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerLocWireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireBinaryConfig, duration: rt.Duration): MuxContainerProducerLocWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerLocWireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireBinaryConfig): rt.Result<MuxContainerFinishedLocWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedLocWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerLocWireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWireBinaryConfig): TrackRequests;

// MuxContainerProducerLocWireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWireJsonConfig): string;
export declare function demand(self: MuxContainerProducerLocWireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireJsonConfig, duration: rt.Duration): MuxContainerProducerLocWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerLocWireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireJsonConfig): rt.Result<MuxContainerFinishedLocWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedLocWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerLocWireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWireJsonConfig): TrackRequests;

// MuxContainerProducerLocWireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWireTextConfig): string;
export declare function demand(self: MuxContainerProducerLocWireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireTextConfig, duration: rt.Duration): MuxContainerProducerLocWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerLocWireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireTextConfig): rt.Result<MuxContainerFinishedLocWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireTextConfig, err: Error_): rt.Result<MuxContainerFinishedLocWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerLocWireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWireTextConfig): TrackRequests;

// MuxContainerProducerLocWireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerLocWireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerLocWireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerLocWireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerLocWireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerLocWireVideoConfig): string;
export declare function demand(self: MuxContainerProducerLocWireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerLocWireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerLocWireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerLocWireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerLocWireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerLocWireVideoConfig, duration: rt.Duration): MuxContainerProducerLocWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerLocWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerLocWireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerLocWireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerLocWireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerLocWireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerLocWireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerLocWireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerLocWireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerLocWireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerLocWireVideoConfig): rt.Result<MuxContainerFinishedLocWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerLocWireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedLocWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerLocWireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerLocWireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerLocWireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerLocWireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerLocWireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerLocWireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerLocWireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerLocWireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerLocWireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerLocWireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerLocWireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerLocWireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerLocWireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerLocWireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerLocWireVideoConfig): TrackRequests;

// MuxContainerProducerRawWire.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWire): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWire, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWire): rt.Result<MuxContainerGuardUnit, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWire, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWire): string;
export declare function demand(self: MuxContainerProducerRawWire): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWire): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWire, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWire, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWire): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWire, duration: rt.Duration): MuxContainerProducerRawWire;
export declare function withBandwidth(self: MuxContainerProducerRawWire, allocator: BandwidthAllocator): MuxContainerProducerRawWire;
export declare function reportSkipped(self: MuxContainerProducerRawWire, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWire, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWire): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWire): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWire, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWire, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWire): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWire): rt.Result<MuxContainerFinishedRawWire, MuxError>;
export declare function fail(self: MuxContainerProducerRawWire, err: Error_): rt.Result<MuxContainerFinishedRawWire, MuxError>;
export declare function abort(self: MuxContainerProducerRawWire, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWire): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWire): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWire): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWire, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWire, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWire): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWire): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWire): boolean;
export declare function largest(self: MuxContainerProducerRawWire): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWire, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWire): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWire, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWire): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWire): TrackRequests;
export { new$ as new };

// MuxContainerProducerRawWireAudioConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWireAudioConfig, config: HangCatalogAudioConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWireAudioConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireAudioConfig): rt.Result<MuxContainerGuardAudioConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWireAudioConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWireAudioConfig): string;
export declare function demand(self: MuxContainerProducerRawWireAudioConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWireAudioConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWireAudioConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWireAudioConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWireAudioConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireAudioConfig, duration: rt.Duration): MuxContainerProducerRawWireAudioConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireAudioConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireAudioConfig;
export declare function reportSkipped(self: MuxContainerProducerRawWireAudioConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWireAudioConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWireAudioConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWireAudioConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWireAudioConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWireAudioConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWireAudioConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireAudioConfig): rt.Result<MuxContainerFinishedRawWireAudioConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireAudioConfig, err: Error_): rt.Result<MuxContainerFinishedRawWireAudioConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireAudioConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWireAudioConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWireAudioConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWireAudioConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWireAudioConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWireAudioConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWireAudioConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWireAudioConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWireAudioConfig): boolean;
export declare function largest(self: MuxContainerProducerRawWireAudioConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWireAudioConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWireAudioConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWireAudioConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWireAudioConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWireAudioConfig): TrackRequests;

// MuxContainerProducerRawWireBinaryConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWireBinaryConfig, config: HangCatalogBinaryConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWireBinaryConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireBinaryConfig): rt.Result<MuxContainerGuardBinaryConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWireBinaryConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWireBinaryConfig): string;
export declare function demand(self: MuxContainerProducerRawWireBinaryConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWireBinaryConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWireBinaryConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWireBinaryConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWireBinaryConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireBinaryConfig, duration: rt.Duration): MuxContainerProducerRawWireBinaryConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireBinaryConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireBinaryConfig;
export declare function reportSkipped(self: MuxContainerProducerRawWireBinaryConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWireBinaryConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWireBinaryConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWireBinaryConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWireBinaryConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWireBinaryConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWireBinaryConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireBinaryConfig): rt.Result<MuxContainerFinishedRawWireBinaryConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireBinaryConfig, err: Error_): rt.Result<MuxContainerFinishedRawWireBinaryConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireBinaryConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWireBinaryConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWireBinaryConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWireBinaryConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWireBinaryConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWireBinaryConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWireBinaryConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWireBinaryConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWireBinaryConfig): boolean;
export declare function largest(self: MuxContainerProducerRawWireBinaryConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWireBinaryConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWireBinaryConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWireBinaryConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWireBinaryConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWireBinaryConfig): TrackRequests;

// MuxContainerProducerRawWireJsonConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWireJsonConfig, config: HangCatalogJsonConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWireJsonConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireJsonConfig): rt.Result<MuxContainerGuardJsonConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWireJsonConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWireJsonConfig): string;
export declare function demand(self: MuxContainerProducerRawWireJsonConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWireJsonConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWireJsonConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWireJsonConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWireJsonConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireJsonConfig, duration: rt.Duration): MuxContainerProducerRawWireJsonConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireJsonConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireJsonConfig;
export declare function reportSkipped(self: MuxContainerProducerRawWireJsonConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWireJsonConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWireJsonConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWireJsonConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWireJsonConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWireJsonConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWireJsonConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireJsonConfig): rt.Result<MuxContainerFinishedRawWireJsonConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireJsonConfig, err: Error_): rt.Result<MuxContainerFinishedRawWireJsonConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireJsonConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWireJsonConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWireJsonConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWireJsonConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWireJsonConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWireJsonConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWireJsonConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWireJsonConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWireJsonConfig): boolean;
export declare function largest(self: MuxContainerProducerRawWireJsonConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWireJsonConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWireJsonConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWireJsonConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWireJsonConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWireJsonConfig): TrackRequests;

// MuxContainerProducerRawWireTextConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWireTextConfig, config: HangCatalogTextConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWireTextConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireTextConfig): rt.Result<MuxContainerGuardTextConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWireTextConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWireTextConfig): string;
export declare function demand(self: MuxContainerProducerRawWireTextConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWireTextConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWireTextConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWireTextConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWireTextConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireTextConfig, duration: rt.Duration): MuxContainerProducerRawWireTextConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireTextConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireTextConfig;
export declare function reportSkipped(self: MuxContainerProducerRawWireTextConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWireTextConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWireTextConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWireTextConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWireTextConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWireTextConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWireTextConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireTextConfig): rt.Result<MuxContainerFinishedRawWireTextConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireTextConfig, err: Error_): rt.Result<MuxContainerFinishedRawWireTextConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireTextConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWireTextConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWireTextConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWireTextConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWireTextConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWireTextConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWireTextConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWireTextConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWireTextConfig): boolean;
export declare function largest(self: MuxContainerProducerRawWireTextConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWireTextConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWireTextConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWireTextConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWireTextConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWireTextConfig): TrackRequests;

// MuxContainerProducerRawWireVideoConfig.ts
import * as rt from "./rt.ts";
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
export declare function set(self: MuxContainerProducerRawWireVideoConfig, config: HangCatalogVideoConfig): rt.Result<undefined, MuxError>;
export declare function setBitrate(self: MuxContainerProducerRawWireVideoConfig, bitrate: rt.u64): rt.Result<undefined, MuxError>;
export declare function modify(self: MuxContainerProducerRawWireVideoConfig): rt.Result<MuxContainerGuardVideoConfig, MuxError>;
export declare function timestamp(self: MuxContainerProducerRawWireVideoConfig, hint: Timestamp | undefined): rt.Result<Timestamp, MuxError>;
export declare function name(self: MuxContainerProducerRawWireVideoConfig): string;
export declare function demand(self: MuxContainerProducerRawWireVideoConfig): TrackDemand;
export declare function estimate(self: MuxContainerProducerRawWireVideoConfig): MuxCatalogEstimate;
export declare function reorder(self: MuxContainerProducerRawWireVideoConfig, delay: rt.Duration): void;
export declare function history(self: MuxContainerProducerRawWireVideoConfig, until: Timestamp): void;
export declare function needsKeyframe(self: MuxContainerProducerRawWireVideoConfig): boolean;
export declare function withBuffer(self: MuxContainerProducerRawWireVideoConfig, duration: rt.Duration): MuxContainerProducerRawWireVideoConfig;
export declare function withBandwidth(self: MuxContainerProducerRawWireVideoConfig, allocator: BandwidthAllocator): MuxContainerProducerRawWireVideoConfig;
export declare function reportSkipped(self: MuxContainerProducerRawWireVideoConfig, frames: rt.u64): void;
export declare function reportBitrate(self: MuxContainerProducerRawWireVideoConfig, bitrate: BandwidthRate): void;
export declare function track(self: MuxContainerProducerRawWireVideoConfig): TrackProducer;
export declare function liveEdge(self: MuxContainerProducerRawWireVideoConfig): Timestamp | undefined;
export declare function write(self: MuxContainerProducerRawWireVideoConfig, frame: MuxContainerFrame): rt.Result<undefined, MuxError>;
export declare function cut(self: MuxContainerProducerRawWireVideoConfig, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxContainerProducerRawWireVideoConfig): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerProducerRawWireVideoConfig): rt.Result<MuxContainerFinishedRawWireVideoConfig, MuxError>;
export declare function fail(self: MuxContainerProducerRawWireVideoConfig, err: Error_): rt.Result<MuxContainerFinishedRawWireVideoConfig, MuxError>;
export declare function abort(self: MuxContainerProducerRawWireVideoConfig, err: Error_): void;
export declare function consume(self: MuxContainerProducerRawWireVideoConfig): TrackSubscriber;
export declare function broadcast(self: MuxContainerProducerRawWireVideoConfig): BroadcastInfo;
export declare function info(self: MuxContainerProducerRawWireVideoConfig): TrackInfo;
export declare function appendGroup(self: MuxContainerProducerRawWireVideoConfig, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: MuxContainerProducerRawWireVideoConfig, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function finished(self: MuxContainerProducerRawWireVideoConfig): TrackPosition | undefined;
export declare function closed(self: MuxContainerProducerRawWireVideoConfig): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: MuxContainerProducerRawWireVideoConfig): boolean;
export declare function largest(self: MuxContainerProducerRawWireVideoConfig): TrackPosition | undefined;
export declare function isClone(self: MuxContainerProducerRawWireVideoConfig, other: TrackProducer): boolean;
export declare function abortHandle(self: MuxContainerProducerRawWireVideoConfig): TrackAbortHandle;
export declare function subscribe(self: MuxContainerProducerRawWireVideoConfig, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: MuxContainerProducerRawWireVideoConfig): TrackSubscription | undefined;
export declare function requests(self: MuxContainerProducerRawWireVideoConfig): TrackRequests;

// MuxContainerRawWire.ts
import type { MuxContainerKind } from "./MuxContainerKind.ts";
export type MuxContainerRawWire = {
    _0: MuxContainerKind;
};

// MuxContainerRead.ts
import * as rt from "./rt.ts";
export type MuxContainerRead = rt.Handle<"MuxContainerRead">;
export declare function debug(self: MuxContainerRead): string;
export declare function clone(self: MuxContainerRead): MuxContainerRead;

// MuxContainerReorderError.ts
import * as rt from "./rt.ts";
export type MuxContainerReorderError = {
    tag: "Depth";
    reorder: number;
    max: number;
    codec: string;
} | {
    tag: "Deepened";
    declared: number;
    reorder: number;
} | {
    tag: "Reordered";
    _0: rt.u64;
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
export type MuxContainerTsDescriptor = {
    tag: number;
    data: Uint8Array;
};
export declare function debug(self: MuxContainerTsDescriptor): string;
export declare function eq(a: MuxContainerTsDescriptor, b: MuxContainerTsDescriptor): boolean;

// MuxContainerTsError.ts
import * as rt from "./rt.ts";
export type MuxContainerTsError = rt.Handle<"MuxContainerTsError">;
export declare function toString(self: MuxContainerTsError): string;
export declare function debug(self: MuxContainerTsError): string;
export declare function clone(self: MuxContainerTsError): MuxContainerTsError;

// MuxContainerTsExportConsumer.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxCatalogConsumer } from "./MuxCatalogConsumer.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsStatsExport } from "./MuxContainerTsStatsExport.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSource } from "./MuxSource.ts";
export type MuxContainerTsExportConsumer = rt.Handle<"MuxContainerTsExportConsumer">;
export declare function new$(source: MuxSource, catalog: MuxCatalogConsumer, delay: rt.Duration): MuxContainerTsExportConsumer;
export declare function withMuxRate(self: MuxContainerTsExportConsumer, muxRate: rt.u64): MuxContainerTsExportConsumer;
export declare function next(self: MuxContainerTsExportConsumer): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function stats(self: MuxContainerTsExportConsumer): MuxContainerTsStatsExport;
export declare function discontinuity(self: MuxContainerTsExportConsumer): rt.u64;
export declare function follow(self: MuxContainerTsExportConsumer, broadcast: BroadcastConsumer, catalog: MuxCatalogConsumer): rt.Result<MuxContainerTsExportConsumer, MuxError>;
export declare function values(self: MuxContainerTsExportConsumer): rt.Stream<rt.Result<MuxContainerFrame, MuxError>>;
export { new$ as new };

// MuxContainerTsExt.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsMpegts } from "./MuxContainerTsMpegts.ts";
export type MuxContainerTsExt = rt.Handle<"MuxContainerTsExt">;
export declare function debug(self: MuxContainerTsExt): string;
export declare function clone(self: MuxContainerTsExt): MuxContainerTsExt;
export declare function eq(a: MuxContainerTsExt, b: MuxContainerTsExt): boolean;
export declare function default$(): MuxContainerTsExt;
export declare function mpegtsGet(self: MuxContainerTsExt): MuxContainerTsMpegts;
export declare function mpegtsSet(self: MuxContainerTsExt, value: MuxContainerTsMpegts): void;
export { default$ as default };

// MuxContainerTsFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinished = rt.Handle<"MuxContainerTsFinished">;
export declare function stats(self: MuxContainerTsFinished): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinished, err: Error_): void;

// MuxContainerTsFinishedExt.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinishedExt = rt.Handle<"MuxContainerTsFinishedExt">;
export declare function stats(self: MuxContainerTsFinishedExt): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinishedExt, err: Error_): void;

// MuxContainerTsFinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsFinishedExtra = rt.Handle<"MuxContainerTsFinishedExtra">;
export declare function stats(self: MuxContainerTsFinishedExtra): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsFinishedExtra, err: Error_): void;

// MuxContainerTsFollower.ts
import * as rt from "./rt.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsExportConsumer } from "./MuxContainerTsExportConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsFollower = rt.Handle<"MuxContainerTsFollower">;
export declare function new$(export_: MuxContainerTsExportConsumer): rt.Result<MuxContainerTsFollower, MuxError>;
export declare function withFollow(self: MuxContainerTsFollower, follow: rt.Duration): MuxContainerTsFollower;
export declare function withStitch(self: MuxContainerTsFollower, stitch: boolean): MuxContainerTsFollower;
export declare function export$(self: MuxContainerTsFollower): MuxContainerTsExportConsumer;
export declare function next(self: MuxContainerTsFollower): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: MuxContainerTsFollower): rt.Stream<rt.Result<MuxContainerFrame, MuxError>>;
export { export$ as export, new$ as new };

// MuxContainerTsFollowerRelease.ts
import * as rt from "./rt.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsRelease } from "./MuxContainerTsRelease.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsFollowerRelease = rt.Handle<"MuxContainerTsFollowerRelease">;
export declare function new$(export_: MuxContainerTsRelease): rt.Result<MuxContainerTsFollowerRelease, MuxError>;
export declare function withFollow(self: MuxContainerTsFollowerRelease, follow: rt.Duration): MuxContainerTsFollowerRelease;
export declare function withStitch(self: MuxContainerTsFollowerRelease, stitch: boolean): MuxContainerTsFollowerRelease;
export declare function export$(self: MuxContainerTsFollowerRelease): MuxContainerTsRelease;
export declare function next(self: MuxContainerTsFollowerRelease): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: MuxContainerTsFollowerRelease): rt.Stream<rt.Result<MuxContainerFrame, MuxError>>;
export { export$ as export, new$ as new };

// MuxContainerTsFraming.ts
export type MuxContainerTsFraming = "Section";
export declare function debug(self: MuxContainerTsFraming): string;
export declare function default$(): MuxContainerTsFraming;
export { default$ as default };

// MuxContainerTsImport.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerTsImport, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImport): rt.Result<MuxContainerTsFinished, MuxContainerTsError>;
export declare function stats(self: MuxContainerTsImport): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImport, err: Error_): void;
export { new$ as new };

// MuxContainerTsImportExt.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerTsImportExt, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImportExt): rt.Result<MuxContainerTsFinishedExt, MuxContainerTsError>;
export declare function stats(self: MuxContainerTsImportExt): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImportExt, err: Error_): void;
export { new$ as new };

// MuxContainerTsImportExtra.ts
import * as rt from "./rt.ts";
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
export declare function decode(self: MuxContainerTsImportExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxContainerTsError>;
export declare function finish(self: MuxContainerTsImportExtra): rt.Result<MuxContainerTsFinishedExtra, MuxContainerTsError>;
export declare function stats(self: MuxContainerTsImportExtra): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsImportExtra, err: Error_): void;
export { new$ as new };

// MuxContainerTsMpegts.ts
import * as rt from "./rt.ts";
import type { Json } from "./Json.ts";
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsPassthroughTrack } from "./MuxContainerTsPassthroughTrack.ts";
import type { MuxContainerTsProgram } from "./MuxContainerTsProgram.ts";
import type { MuxContainerTsSiEntry } from "./MuxContainerTsSiEntry.ts";
import type { MuxContainerTsTrack } from "./MuxContainerTsTrack.ts";
export type MuxContainerTsMpegts = rt.Handle<"MuxContainerTsMpegts">;
export declare function debug(self: MuxContainerTsMpegts): string;
export declare function clone(self: MuxContainerTsMpegts): MuxContainerTsMpegts;
export declare function eq(a: MuxContainerTsMpegts, b: MuxContainerTsMpegts): boolean;
export declare function default$(): MuxContainerTsMpegts;
export declare function tracksGet(self: MuxContainerTsMpegts): ([string, MuxContainerTsTrack])[];
export declare function tracksSet(self: MuxContainerTsMpegts, value: ([string, MuxContainerTsTrack])[]): void;
export declare function programDescriptorsGet(self: MuxContainerTsMpegts): MuxContainerTsDescriptor[];
export declare function programDescriptorsSet(self: MuxContainerTsMpegts, value: MuxContainerTsDescriptor[]): void;
export declare function programGet(self: MuxContainerTsMpegts): MuxContainerTsProgram | undefined;
export declare function programSet(self: MuxContainerTsMpegts, value: MuxContainerTsProgram | undefined): void;
export declare function siGet(self: MuxContainerTsMpegts): ([number, ([number, MuxContainerTsSiEntry])[]])[];
export declare function siSet(self: MuxContainerTsMpegts, value: ([number, ([number, MuxContainerTsSiEntry])[]])[]): void;
export declare function muxRateGet(self: MuxContainerTsMpegts): rt.u64 | undefined;
export declare function muxRateSet(self: MuxContainerTsMpegts, value: rt.u64 | undefined): void;
export declare function passthroughGet(self: MuxContainerTsMpegts): MuxContainerTsPassthroughTrack | undefined;
export declare function passthroughSet(self: MuxContainerTsMpegts, value: MuxContainerTsPassthroughTrack | undefined): void;
export declare function deserialize(deserializer: Json): rt.Result<MuxContainerTsMpegts, string>;
export declare function isEmpty(self: MuxContainerTsMpegts): boolean;
export { default$ as default };

// MuxContainerTsPassthrough.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxContainerTsPassthroughFinished } from "./MuxContainerTsPassthroughFinished.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthrough = rt.Handle<"MuxContainerTsPassthrough">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt): rt.Result<MuxContainerTsPassthrough, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthrough, timebase: MuxCatalogTimebaseExt): MuxContainerTsPassthrough;
export declare function withPcrPid(self: MuxContainerTsPassthrough, pid: number): MuxContainerTsPassthrough;
export declare function track(self: MuxContainerTsPassthrough): string;
export declare function decode(self: MuxContainerTsPassthrough, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthrough): rt.Result<MuxContainerTsPassthroughFinished, MuxError>;
export declare function abort(self: MuxContainerTsPassthrough, err: Error_): void;
export { new$ as new };

// MuxContainerTsPassthroughExtra.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxContainerTsPassthroughFinishedExtra } from "./MuxContainerTsPassthroughFinishedExtra.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthroughExtra = rt.Handle<"MuxContainerTsPassthroughExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra): rt.Result<MuxContainerTsPassthroughExtra, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthroughExtra, timebase: MuxCatalogTimebaseExtra): MuxContainerTsPassthroughExtra;
export declare function withPcrPid(self: MuxContainerTsPassthroughExtra, pid: number): MuxContainerTsPassthroughExtra;
export declare function track(self: MuxContainerTsPassthroughExtra): string;
export declare function decode(self: MuxContainerTsPassthroughExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthroughExtra): rt.Result<MuxContainerTsPassthroughFinishedExtra, MuxError>;
export declare function abort(self: MuxContainerTsPassthroughExtra, err: Error_): void;
export { new$ as new };

// MuxContainerTsPassthroughFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinished = rt.Handle<"MuxContainerTsPassthroughFinished">;
export declare function track(self: MuxContainerTsPassthroughFinished): string;
export declare function abort(self: MuxContainerTsPassthroughFinished, err: Error_): void;

// MuxContainerTsPassthroughFinishedExtra.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinishedExtra = rt.Handle<"MuxContainerTsPassthroughFinishedExtra">;
export declare function track(self: MuxContainerTsPassthroughFinishedExtra): string;
export declare function abort(self: MuxContainerTsPassthroughFinishedExtra, err: Error_): void;

// MuxContainerTsPassthroughFinishedUnit.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxContainerTsPassthroughFinishedUnit = rt.Handle<"MuxContainerTsPassthroughFinishedUnit">;
export declare function track(self: MuxContainerTsPassthroughFinishedUnit): string;
export declare function abort(self: MuxContainerTsPassthroughFinishedUnit, err: Error_): void;

// MuxContainerTsPassthroughTrack.ts
import * as rt from "./rt.ts";
export type MuxContainerTsPassthroughTrack = rt.Handle<"MuxContainerTsPassthroughTrack">;
export declare function debug(self: MuxContainerTsPassthroughTrack): string;
export declare function clone(self: MuxContainerTsPassthroughTrack): MuxContainerTsPassthroughTrack;
export declare function eq(a: MuxContainerTsPassthroughTrack, b: MuxContainerTsPassthroughTrack): boolean;
export declare function trackGet(self: MuxContainerTsPassthroughTrack): string;
export declare function trackSet(self: MuxContainerTsPassthroughTrack, value: string): void;
export declare function pcrPidGet(self: MuxContainerTsPassthroughTrack): number | undefined;
export declare function pcrPidSet(self: MuxContainerTsPassthroughTrack, value: number | undefined): void;
export declare function randomAccessGet(self: MuxContainerTsPassthroughTrack): boolean;
export declare function randomAccessSet(self: MuxContainerTsPassthroughTrack, value: boolean): void;
export declare function new$(track: string): MuxContainerTsPassthroughTrack;
export { new$ as new };

// MuxContainerTsPassthroughUnit.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxContainerTsPassthroughFinishedUnit } from "./MuxContainerTsPassthroughFinishedUnit.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxContainerTsPassthroughUnit = rt.Handle<"MuxContainerTsPassthroughUnit">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved): rt.Result<MuxContainerTsPassthroughUnit, MuxError>;
export declare function withTimebase(self: MuxContainerTsPassthroughUnit, timebase: MuxCatalogTimebase): MuxContainerTsPassthroughUnit;
export declare function withPcrPid(self: MuxContainerTsPassthroughUnit, pid: number): MuxContainerTsPassthroughUnit;
export declare function track(self: MuxContainerTsPassthroughUnit): string;
export declare function decode(self: MuxContainerTsPassthroughUnit, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxContainerTsPassthroughUnit): rt.Result<MuxContainerTsPassthroughFinishedUnit, MuxError>;
export declare function abort(self: MuxContainerTsPassthroughUnit, err: Error_): void;
export { new$ as new };

// MuxContainerTsPesPacket.ts
import * as rt from "./rt.ts";
export type MuxContainerTsPesPacket = rt.Handle<"MuxContainerTsPesPacket">;
export declare function debug(self: MuxContainerTsPesPacket): string;
export declare function clone(self: MuxContainerTsPesPacket): MuxContainerTsPesPacket;
export declare function eq(a: MuxContainerTsPesPacket, b: MuxContainerTsPesPacket): boolean;
export declare function default$(): MuxContainerTsPesPacket;
export declare function streamTypeGet(self: MuxContainerTsPesPacket): number;
export declare function streamTypeSet(self: MuxContainerTsPesPacket, value: number): void;
export declare function new$(streamType: number): MuxContainerTsPesPacket;
export { default$ as default, new$ as new };

// MuxContainerTsProgram.ts
import * as rt from "./rt.ts";
export type MuxContainerTsProgram = rt.Handle<"MuxContainerTsProgram">;
export declare function debug(self: MuxContainerTsProgram): string;
export declare function clone(self: MuxContainerTsProgram): MuxContainerTsProgram;
export declare function eq(a: MuxContainerTsProgram, b: MuxContainerTsProgram): boolean;
export declare function default$(): MuxContainerTsProgram;
export declare function transportStreamIdGet(self: MuxContainerTsProgram): number;
export declare function transportStreamIdSet(self: MuxContainerTsProgram, value: number): void;
export declare function programNumberGet(self: MuxContainerTsProgram): number;
export declare function programNumberSet(self: MuxContainerTsProgram, value: number): void;
export declare function pmtPidGet(self: MuxContainerTsProgram): number;
export declare function pmtPidSet(self: MuxContainerTsProgram, value: number): void;
export { default$ as default };

// MuxContainerTsPrograms.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
import type { MuxContainerTsError } from "./MuxContainerTsError.ts";
import type { MuxContainerTsProgramsFinished } from "./MuxContainerTsProgramsFinished.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Path } from "./Path.ts";
export type MuxContainerTsPrograms = rt.Handle<"MuxContainerTsPrograms">;
export declare function new$(origin: OriginProducer, name: Path, config: MuxCatalogConfig): MuxContainerTsPrograms;
export declare function decode(self: MuxContainerTsPrograms, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxContainerTsError>;
export declare function stats(self: MuxContainerTsPrograms): MuxContainerTsStatsSnapshot;
export declare function finish(self: MuxContainerTsPrograms): rt.Result<MuxContainerTsProgramsFinished, MuxContainerTsError>;
export declare function abort(self: MuxContainerTsPrograms, err: Error_): void;
export { new$ as new };

// MuxContainerTsProgramsFinished.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsProgramsFinished = rt.Handle<"MuxContainerTsProgramsFinished">;
export declare function broadcasts(self: MuxContainerTsProgramsFinished): BroadcastProducer[];
export declare function stats(self: MuxContainerTsProgramsFinished): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsProgramsFinished, err: Error_): void;

// MuxContainerTsRelease.ts
import * as rt from "./rt.ts";
import type { MuxCatalogCatalogFormat } from "./MuxCatalogCatalogFormat.ts";
import type { MuxContainerFrame } from "./MuxContainerFrame.ts";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxSource } from "./MuxSource.ts";
export type MuxContainerTsRelease = rt.Handle<"MuxContainerTsRelease">;
export declare function new$(source: MuxSource, catalogFormat: MuxCatalogCatalogFormat, delay: rt.Duration): rt.Call<rt.Result<MuxContainerTsRelease, MuxError>>;
export declare function dropped(self: MuxContainerTsRelease): rt.u64;
export declare function drift(self: MuxContainerTsRelease): rt.f64 | undefined;
export declare function outOfTolerance(self: MuxContainerTsRelease): rt.u64;
export declare function stats(self: MuxContainerTsRelease): MuxContainerTsStatsRelease;
export declare function next(self: MuxContainerTsRelease): rt.Call<rt.Result<MuxContainerFrame | undefined, MuxError>>;
export declare function values(self: MuxContainerTsRelease): rt.Stream<rt.Result<MuxContainerFrame, MuxError>>;
export { new$ as new };

// MuxContainerTsRepublish.ts
import * as rt from "./rt.ts";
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
export declare function new$(origin: OriginProducer, name: Path, identity: Identity, config: MuxCatalogConfig): rt.Result<MuxContainerTsRepublish, MuxContainerTsError>;
export declare function withProgram(self: MuxContainerTsRepublish, program: number): MuxContainerTsRepublish;
export declare function broadcast(self: MuxContainerTsRepublish): BroadcastProducer;
export declare function catalog(self: MuxContainerTsRepublish): MuxCatalogProducerExt;
export declare function identity(self: MuxContainerTsRepublish): Identity;
export declare function decode(self: MuxContainerTsRepublish, data: Uint8Array | rt.Bytes): rt.Result<MuxContainerTsRepublished | undefined, MuxContainerTsError>;
export declare function stats(self: MuxContainerTsRepublish): MuxContainerTsStatsSnapshot;
export declare function finish(self: MuxContainerTsRepublish): rt.Result<MuxContainerTsRepublishFinished, MuxContainerTsError>;
export declare function abort(self: MuxContainerTsRepublish, err: Error_): void;
export { new$ as new };

// MuxContainerTsRepublishFinished.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsRepublishFinished = rt.Handle<"MuxContainerTsRepublishFinished">;
export declare function broadcast(self: MuxContainerTsRepublishFinished): BroadcastProducer;
export declare function stats(self: MuxContainerTsRepublishFinished): MuxContainerTsStatsSnapshot;
export declare function abort(self: MuxContainerTsRepublishFinished, err: Error_): void;

// MuxContainerTsRepublished.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
import type { MuxContainerTsStep } from "./MuxContainerTsStep.ts";
export type MuxContainerTsRepublished = rt.Handle<"MuxContainerTsRepublished">;
export declare function debug(self: MuxContainerTsRepublished): string;
export declare function clone(self: MuxContainerTsRepublished): MuxContainerTsRepublished;
export declare function stepGet(self: MuxContainerTsRepublished): MuxContainerTsStep;
export declare function stepSet(self: MuxContainerTsRepublished, value: MuxContainerTsStep): void;
export declare function statsGet(self: MuxContainerTsRepublished): MuxContainerTsStatsSnapshot;
export declare function statsSet(self: MuxContainerTsRepublished, value: MuxContainerTsStatsSnapshot): void;

// MuxContainerTsSiEntry.ts
import * as rt from "./rt.ts";
export type MuxContainerTsSiEntry = rt.Handle<"MuxContainerTsSiEntry">;
export declare function debug(self: MuxContainerTsSiEntry): string;
export declare function clone(self: MuxContainerTsSiEntry): MuxContainerTsSiEntry;
export declare function eq(a: MuxContainerTsSiEntry, b: MuxContainerTsSiEntry): boolean;
export declare function default$(): MuxContainerTsSiEntry;
export declare function trackGet(self: MuxContainerTsSiEntry): string;
export declare function trackSet(self: MuxContainerTsSiEntry, value: string): void;
export declare function intervalGet(self: MuxContainerTsSiEntry): rt.Duration | undefined;
export declare function intervalSet(self: MuxContainerTsSiEntry, value: rt.Duration | undefined): void;
export { default$ as default };

// MuxContainerTsStatsClass.ts
export type MuxContainerTsStatsClass = "Audio" | "Video" | "Data";
export declare function debug(self: MuxContainerTsStatsClass): string;
export declare function default$(): MuxContainerTsStatsClass;
export { default$ as default };

// MuxContainerTsStatsExport.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
export type MuxContainerTsStatsExport = rt.Handle<"MuxContainerTsStatsExport">;
export declare function debug(self: MuxContainerTsStatsExport): string;
export declare function clone(self: MuxContainerTsStatsExport): MuxContainerTsStatsExport;
export declare function eq(a: MuxContainerTsStatsExport, b: MuxContainerTsStatsExport): boolean;
export declare function default$(): MuxContainerTsStatsExport;
export declare function streamsGet(self: MuxContainerTsStatsExport): ([number, MuxContainerTsStatsStream])[];
export declare function streamsSet(self: MuxContainerTsStatsExport, value: ([number, MuxContainerTsStatsStream])[]): void;
export declare function releaseGet(self: MuxContainerTsStatsExport): MuxContainerTsStatsRelease;
export declare function releaseSet(self: MuxContainerTsStatsExport, value: MuxContainerTsStatsRelease): void;
export { default$ as default };

// MuxContainerTsStatsLog.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsStatsLog = rt.Handle<"MuxContainerTsStatsLog">;
export declare function default$(): MuxContainerTsStatsLog;
export declare function INTERVAL(): rt.Duration;
export declare function sample(self: MuxContainerTsStatsLog, latest: MuxContainerTsStatsSnapshot): void;
export declare function finish(self: MuxContainerTsStatsLog, latest: MuxContainerTsStatsSnapshot): void;
export { default$ as default };

// MuxContainerTsStatsRelease.ts
import * as rt from "./rt.ts";
export type MuxContainerTsStatsRelease = rt.Handle<"MuxContainerTsStatsRelease">;
export declare function debug(self: MuxContainerTsStatsRelease): string;
export declare function clone(self: MuxContainerTsStatsRelease): MuxContainerTsStatsRelease;
export declare function eq(a: MuxContainerTsStatsRelease, b: MuxContainerTsStatsRelease): boolean;
export declare function default$(): MuxContainerTsStatsRelease;
export declare function droppedGet(self: MuxContainerTsStatsRelease): rt.u64;
export declare function droppedSet(self: MuxContainerTsStatsRelease, value: rt.u64): void;
export declare function trimmedGet(self: MuxContainerTsStatsRelease): rt.u64;
export declare function trimmedSet(self: MuxContainerTsStatsRelease, value: rt.u64): void;
export declare function gapsGet(self: MuxContainerTsStatsRelease): rt.u64;
export declare function gapsSet(self: MuxContainerTsStatsRelease, value: rt.u64): void;
export declare function marginGet(self: MuxContainerTsStatsRelease): rt.i64 | undefined;
export declare function marginSet(self: MuxContainerTsStatsRelease, value: rt.i64 | undefined): void;
export declare function offsetGet(self: MuxContainerTsStatsRelease): rt.i64 | undefined;
export declare function offsetSet(self: MuxContainerTsStatsRelease, value: rt.i64 | undefined): void;
export declare function driftGet(self: MuxContainerTsStatsRelease): rt.f64 | undefined;
export declare function driftSet(self: MuxContainerTsStatsRelease, value: rt.f64 | undefined): void;
export declare function outOfToleranceGet(self: MuxContainerTsStatsRelease): rt.u64;
export declare function outOfToleranceSet(self: MuxContainerTsStatsRelease, value: rt.u64): void;
export { default$ as default };

// MuxContainerTsStatsReport.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsRelease } from "./MuxContainerTsStatsRelease.ts";
import type { MuxContainerTsStatsSnapshot } from "./MuxContainerTsStatsSnapshot.ts";
export type MuxContainerTsStatsReport = rt.Handle<"MuxContainerTsStatsReport">;
export declare function debug(self: MuxContainerTsStatsReport): string;
export declare function clone(self: MuxContainerTsStatsReport): MuxContainerTsStatsReport;
export declare function eq(a: MuxContainerTsStatsReport, b: MuxContainerTsStatsReport): boolean;
export declare function default$(): MuxContainerTsStatsReport;
export declare function mpegtsGet(self: MuxContainerTsStatsReport): MuxContainerTsStatsSnapshot | undefined;
export declare function mpegtsSet(self: MuxContainerTsStatsReport, value: MuxContainerTsStatsSnapshot | undefined): void;
export declare function releaseGet(self: MuxContainerTsStatsReport): MuxContainerTsStatsRelease | undefined;
export declare function releaseSet(self: MuxContainerTsStatsReport, value: MuxContainerTsStatsRelease | undefined): void;
export { default$ as default };

// MuxContainerTsStatsSnapshot.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsStream } from "./MuxContainerTsStatsStream.ts";
export type MuxContainerTsStatsSnapshot = rt.Handle<"MuxContainerTsStatsSnapshot">;
export declare function debug(self: MuxContainerTsStatsSnapshot): string;
export declare function clone(self: MuxContainerTsStatsSnapshot): MuxContainerTsStatsSnapshot;
export declare function eq(a: MuxContainerTsStatsSnapshot, b: MuxContainerTsStatsSnapshot): boolean;
export declare function default$(): MuxContainerTsStatsSnapshot;
export declare function streamsGet(self: MuxContainerTsStatsSnapshot): ([number, MuxContainerTsStatsStream])[];
export declare function streamsSet(self: MuxContainerTsStatsSnapshot, value: ([number, MuxContainerTsStatsStream])[]): void;
export declare function crcErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function crcErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function tsSyncLossGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function tsSyncLossSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function syncByteErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function syncByteErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function patErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function patErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function continuityCountErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function continuityCountErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function pmtErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function pmtErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function transportErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function transportErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function pcrRepetitionErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function pcrRepetitionErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function pcrDiscontinuityIndicatorErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function pcrDiscontinuityIndicatorErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function ptsErrorGet(self: MuxContainerTsStatsSnapshot): rt.u64;
export declare function ptsErrorSet(self: MuxContainerTsStatsSnapshot, value: rt.u64): void;
export declare function isEmpty(self: MuxContainerTsStatsSnapshot): boolean;
export { default$ as default };

// MuxContainerTsStatsStream.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsStatsClass } from "./MuxContainerTsStatsClass.ts";
export type MuxContainerTsStatsStream = rt.Handle<"MuxContainerTsStatsStream">;
export declare function debug(self: MuxContainerTsStatsStream): string;
export declare function clone(self: MuxContainerTsStatsStream): MuxContainerTsStatsStream;
export declare function eq(a: MuxContainerTsStatsStream, b: MuxContainerTsStatsStream): boolean;
export declare function default$(): MuxContainerTsStatsStream;
export declare function trackGet(self: MuxContainerTsStatsStream): string;
export declare function trackSet(self: MuxContainerTsStatsStream, value: string): void;
export declare function classGet(self: MuxContainerTsStatsStream): MuxContainerTsStatsClass;
export declare function classSet(self: MuxContainerTsStatsStream, value: MuxContainerTsStatsClass): void;
export declare function unitsGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function unitsSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function quietGet(self: MuxContainerTsStatsStream): rt.Duration | undefined;
export declare function quietSet(self: MuxContainerTsStatsStream, value: rt.Duration | undefined): void;
export declare function resyncsGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function resyncsSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function discardedGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function discardedSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function unconfirmedGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function unconfirmedSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function damagedGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function damagedSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function unplacedGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function unplacedSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function refusedGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function refusedSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function continuityCountErrorGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function continuityCountErrorSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function transportErrorGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function transportErrorSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export declare function ptsErrorGet(self: MuxContainerTsStatsStream): rt.u64;
export declare function ptsErrorSet(self: MuxContainerTsStatsStream, value: rt.u64): void;
export { default$ as default };

// MuxContainerTsStep.ts
import * as rt from "./rt.ts";
export type MuxContainerTsStep = {
    tag: "Rewind";
    by: rt.Duration;
    flagged: boolean;
} | {
    tag: "Leap";
    by: rt.Duration;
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
import type { MuxContainerTsDescriptor } from "./MuxContainerTsDescriptor.ts";
import type { MuxContainerTsPesPacket } from "./MuxContainerTsPesPacket.ts";
import type { MuxContainerTsVerbatim } from "./MuxContainerTsVerbatim.ts";
export type MuxContainerTsTrack = rt.Handle<"MuxContainerTsTrack">;
export declare function debug(self: MuxContainerTsTrack): string;
export declare function clone(self: MuxContainerTsTrack): MuxContainerTsTrack;
export declare function eq(a: MuxContainerTsTrack, b: MuxContainerTsTrack): boolean;
export declare function default$(): MuxContainerTsTrack;
export declare function pidGet(self: MuxContainerTsTrack): number;
export declare function pidSet(self: MuxContainerTsTrack, value: number): void;
export declare function descriptorsGet(self: MuxContainerTsTrack): MuxContainerTsDescriptor[];
export declare function descriptorsSet(self: MuxContainerTsTrack, value: MuxContainerTsDescriptor[]): void;
export declare function verbatimGet(self: MuxContainerTsTrack): MuxContainerTsVerbatim | undefined;
export declare function verbatimSet(self: MuxContainerTsTrack, value: MuxContainerTsVerbatim | undefined): void;
export declare function pesPacketGet(self: MuxContainerTsTrack): MuxContainerTsPesPacket | undefined;
export declare function pesPacketSet(self: MuxContainerTsTrack, value: MuxContainerTsPesPacket | undefined): void;
export declare function new$(pid: number): MuxContainerTsTrack;
export { default$ as default, new$ as new };

// MuxContainerTsVerbatim.ts
import * as rt from "./rt.ts";
import type { MuxContainerTsFraming } from "./MuxContainerTsFraming.ts";
export type MuxContainerTsVerbatim = rt.Handle<"MuxContainerTsVerbatim">;
export declare function debug(self: MuxContainerTsVerbatim): string;
export declare function clone(self: MuxContainerTsVerbatim): MuxContainerTsVerbatim;
export declare function eq(a: MuxContainerTsVerbatim, b: MuxContainerTsVerbatim): boolean;
export declare function default$(): MuxContainerTsVerbatim;
export declare function streamTypeGet(self: MuxContainerTsVerbatim): number;
export declare function streamTypeSet(self: MuxContainerTsVerbatim, value: number): void;
export declare function framingGet(self: MuxContainerTsVerbatim): MuxContainerTsFraming;
export declare function framingSet(self: MuxContainerTsVerbatim, value: MuxContainerTsFraming): void;
export declare function new$(streamType: number, framing: MuxContainerTsFraming): MuxContainerTsVerbatim;
export { default$ as default, new$ as new };

// MuxError.ts
import * as rt from "./rt.ts";
export type MuxError = rt.Handle<"MuxError">;
export declare function toString(self: MuxError): string;
export declare function debug(self: MuxError): string;
export declare function clone(self: MuxError): MuxError;

// MuxFollowIdentities.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { MuxError } from "./MuxError.ts";
export type MuxFollowIdentities = rt.Handle<"MuxFollowIdentities">;
export declare function next(self: MuxFollowIdentities): rt.Call<rt.Result<BroadcastConsumer | undefined, MuxError>>;
export declare function values(self: MuxFollowIdentities): rt.Stream<rt.Result<BroadcastConsumer, MuxError>>;

// MuxImportAudioFormat.ts
export type MuxImportAudioFormat = "Aac" | "Opus" | "Flac" | "Mp3";
export declare function toString(self: MuxImportAudioFormat): string;
export declare function debug(self: MuxImportAudioFormat): string;
export declare function trackSuffix(self: MuxImportAudioFormat): string;

// MuxImportAudioInit.ts
import * as rt from "./rt.ts";
import type { HangCatalogContainer } from "./HangCatalogContainer.ts";
import type { MuxImportAudioFormat } from "./MuxImportAudioFormat.ts";
export type MuxImportAudioInit = rt.Handle<"MuxImportAudioInit">;
export declare function debug(self: MuxImportAudioInit): string;
export declare function clone(self: MuxImportAudioInit): MuxImportAudioInit;
export declare function eq(a: MuxImportAudioInit, b: MuxImportAudioInit): boolean;
export declare function formatGet(self: MuxImportAudioInit): MuxImportAudioFormat;
export declare function formatSet(self: MuxImportAudioInit, value: MuxImportAudioFormat): void;
export declare function dataGet(self: MuxImportAudioInit): rt.Bytes;
export declare function dataSet(self: MuxImportAudioInit, value: Uint8Array | rt.Bytes): void;
export declare function labelGet(self: MuxImportAudioInit): string | undefined;
export declare function labelSet(self: MuxImportAudioInit, value: string | undefined): void;
export declare function containerGet(self: MuxImportAudioInit): HangCatalogContainer;
export declare function containerSet(self: MuxImportAudioInit, value: HangCatalogContainer): void;
export declare function bitrateGet(self: MuxImportAudioInit): rt.u64 | undefined;
export declare function bitrateSet(self: MuxImportAudioInit, value: rt.u64 | undefined): void;
export declare function new$(format: MuxImportAudioFormat, data: Uint8Array | rt.Bytes): MuxImportAudioInit;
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
import type { MuxCatalogTimebase } from "./MuxCatalogTimebase.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInit = rt.Handle<"MuxImportContainerInit">;
export declare function debug(self: MuxImportContainerInit): string;
export declare function clone(self: MuxImportContainerInit): MuxImportContainerInit;
export declare function formatGet(self: MuxImportContainerInit): MuxImportContainerFormat;
export declare function formatSet(self: MuxImportContainerInit, value: MuxImportContainerFormat): void;
export declare function dataGet(self: MuxImportContainerInit): rt.Bytes;
export declare function dataSet(self: MuxImportContainerInit, value: Uint8Array | rt.Bytes): void;
export declare function timebaseGet(self: MuxImportContainerInit): MuxCatalogTimebase | undefined;
export declare function timebaseSet(self: MuxImportContainerInit, value: MuxCatalogTimebase | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | rt.Bytes): MuxImportContainerInit;
export declare function withTimebase(self: MuxImportContainerInit, timebase: MuxCatalogTimebase | undefined): MuxImportContainerInit;
export { new$ as new };

// MuxImportContainerInitExt.ts
import * as rt from "./rt.ts";
import type { MuxCatalogTimebaseExt } from "./MuxCatalogTimebaseExt.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInitExt = rt.Handle<"MuxImportContainerInitExt">;
export declare function debug(self: MuxImportContainerInitExt): string;
export declare function clone(self: MuxImportContainerInitExt): MuxImportContainerInitExt;
export declare function formatGet(self: MuxImportContainerInitExt): MuxImportContainerFormat;
export declare function formatSet(self: MuxImportContainerInitExt, value: MuxImportContainerFormat): void;
export declare function dataGet(self: MuxImportContainerInitExt): rt.Bytes;
export declare function dataSet(self: MuxImportContainerInitExt, value: Uint8Array | rt.Bytes): void;
export declare function timebaseGet(self: MuxImportContainerInitExt): MuxCatalogTimebaseExt | undefined;
export declare function timebaseSet(self: MuxImportContainerInitExt, value: MuxCatalogTimebaseExt | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | rt.Bytes): MuxImportContainerInitExt;
export declare function withTimebase(self: MuxImportContainerInitExt, timebase: MuxCatalogTimebaseExt | undefined): MuxImportContainerInitExt;
export { new$ as new };

// MuxImportContainerInitExtra.ts
import * as rt from "./rt.ts";
import type { MuxCatalogTimebaseExtra } from "./MuxCatalogTimebaseExtra.ts";
import type { MuxImportContainerFormat } from "./MuxImportContainerFormat.ts";
export type MuxImportContainerInitExtra = rt.Handle<"MuxImportContainerInitExtra">;
export declare function debug(self: MuxImportContainerInitExtra): string;
export declare function clone(self: MuxImportContainerInitExtra): MuxImportContainerInitExtra;
export declare function formatGet(self: MuxImportContainerInitExtra): MuxImportContainerFormat;
export declare function formatSet(self: MuxImportContainerInitExtra, value: MuxImportContainerFormat): void;
export declare function dataGet(self: MuxImportContainerInitExtra): rt.Bytes;
export declare function dataSet(self: MuxImportContainerInitExtra, value: Uint8Array | rt.Bytes): void;
export declare function timebaseGet(self: MuxImportContainerInitExtra): MuxCatalogTimebaseExtra | undefined;
export declare function timebaseSet(self: MuxImportContainerInitExtra, value: MuxCatalogTimebaseExtra | undefined): void;
export declare function new$(format: MuxImportContainerFormat, data: Uint8Array | rt.Bytes): MuxImportContainerInitExtra;
export declare function withTimebase(self: MuxImportContainerInitExtra, timebase: MuxCatalogTimebaseExtra | undefined): MuxImportContainerInitExtra;
export { new$ as new };

// MuxImportDemuxer.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReserved } from "./MuxCatalogReserved.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinished } from "./MuxImportContainerFinished.ts";
import type { MuxImportContainerInit } from "./MuxImportContainerInit.ts";
export type MuxImportDemuxer = rt.Handle<"MuxImportDemuxer">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReserved, init: MuxImportContainerInit): rt.Result<MuxImportDemuxer, MuxError>;
export declare function decode(self: MuxImportDemuxer, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxer): rt.Result<MuxImportContainerFinished, MuxError>;
export declare function abort(self: MuxImportDemuxer, err: Error_): void;
export declare function cut(self: MuxImportDemuxer): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportDemuxerExt.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExt } from "./MuxCatalogReservedExt.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinishedExt } from "./MuxImportContainerFinishedExt.ts";
import type { MuxImportContainerInitExt } from "./MuxImportContainerInitExt.ts";
export type MuxImportDemuxerExt = rt.Handle<"MuxImportDemuxerExt">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExt, init: MuxImportContainerInitExt): rt.Result<MuxImportDemuxerExt, MuxError>;
export declare function decode(self: MuxImportDemuxerExt, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxerExt): rt.Result<MuxImportContainerFinishedExt, MuxError>;
export declare function abort(self: MuxImportDemuxerExt, err: Error_): void;
export declare function cut(self: MuxImportDemuxerExt): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportDemuxerExtra.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxCatalogReservedExtra } from "./MuxCatalogReservedExtra.ts";
import type { MuxError } from "./MuxError.ts";
import type { MuxImportContainerFinishedExtra } from "./MuxImportContainerFinishedExtra.ts";
import type { MuxImportContainerInitExtra } from "./MuxImportContainerInitExtra.ts";
export type MuxImportDemuxerExtra = rt.Handle<"MuxImportDemuxerExtra">;
export declare function new$(broadcast: BroadcastProducer, reserved: MuxCatalogReservedExtra, init: MuxImportContainerInitExtra): rt.Result<MuxImportDemuxerExtra, MuxError>;
export declare function decode(self: MuxImportDemuxerExtra, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxImportDemuxerExtra): rt.Result<MuxImportContainerFinishedExtra, MuxError>;
export declare function abort(self: MuxImportDemuxerExtra, err: Error_): void;
export declare function cut(self: MuxImportDemuxerExtra): rt.Result<undefined, MuxError>;
export { new$ as new };

// MuxImportFormat.ts
import * as rt from "./rt.ts";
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
export declare function hash(self: MuxImportFormat): rt.u64;
export declare function kind(self: MuxImportFormat): MuxImportKind;

// MuxImportKind.ts
export type MuxImportKind = "Audio" | "Video" | "Container";
export declare function debug(self: MuxImportKind): string;
export declare function name(self: MuxImportKind): string;

// MuxImportTrack.ts
import * as rt from "./rt.ts";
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
export declare function audioExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportAudioInit): rt.Result<MuxImportTrack, MuxError>;
export declare function audioExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportAudioInit): rt.Result<MuxImportTrack, MuxError>;
export declare function audioUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportAudioInit): rt.Result<MuxImportTrack, MuxError>;
export declare function videoExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportVideoInit): rt.Result<MuxImportTrack, MuxError>;
export declare function videoExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportVideoInit): rt.Result<MuxImportTrack, MuxError>;
export declare function videoUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportVideoInit): rt.Result<MuxImportTrack, MuxError>;
export declare function decode(self: MuxImportTrack, frame: Uint8Array | rt.Bytes, pts: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxImportTrack): rt.Result<MuxImportTrackFinished, MuxError>;
export declare function abort(self: MuxImportTrack, err: Error_): void;
export declare function cut(self: MuxImportTrack, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function discontinuity(self: MuxImportTrack): rt.Result<undefined, MuxError>;
export declare function setEnabled(self: MuxImportTrack, enabled: boolean): rt.Result<undefined, MuxError>;
export declare function demand(self: MuxImportTrack): TrackDemand;
export declare function name(self: MuxImportTrack): string;

// MuxImportTrackFinished.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type MuxImportTrackFinished = rt.Handle<"MuxImportTrackFinished">;
export declare function name(self: MuxImportTrackFinished): string;
export declare function abort(self: MuxImportTrackFinished, err: Error_): void;

// MuxImportTrackStream.ts
import * as rt from "./rt.ts";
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
export declare function videoExtra(request: TrackRequest, reserved: MuxCatalogReservedExtra, init: MuxImportVideoInit): rt.Result<MuxImportTrackStream, MuxError>;
export declare function videoExt(request: TrackRequest, reserved: MuxCatalogReservedExt, init: MuxImportVideoInit): rt.Result<MuxImportTrackStream, MuxError>;
export declare function videoUnit(request: TrackRequest, reserved: MuxCatalogReserved, init: MuxImportVideoInit): rt.Result<MuxImportTrackStream, MuxError>;
export declare function initialize(self: MuxImportTrackStream, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function decode(self: MuxImportTrackStream, data: Uint8Array | rt.Bytes): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxImportTrackStream): rt.Result<MuxImportTrackFinished, MuxError>;
export declare function setEnabled(self: MuxImportTrackStream, enabled: boolean): rt.Result<undefined, MuxError>;
export declare function abort(self: MuxImportTrackStream, err: Error_): void;
export declare function cut(self: MuxImportTrackStream, end: Timestamp | undefined): rt.Result<undefined, MuxError>;
export declare function demand(self: MuxImportTrackStream): TrackDemand;
export declare function name(self: MuxImportTrackStream): string;

// MuxImportVideoFormat.ts
export type MuxImportVideoFormat = "Avc1" | "H264" | "Hvc1" | "H265" | "Av01" | "Vp8" | "Vp9";
export declare function toString(self: MuxImportVideoFormat): string;
export declare function debug(self: MuxImportVideoFormat): string;
export declare function trackSuffix(self: MuxImportVideoFormat): string;

// MuxImportVideoInit.ts
import * as rt from "./rt.ts";
import type { MuxCatalogVideoHint } from "./MuxCatalogVideoHint.ts";
import type { MuxImportVideoFormat } from "./MuxImportVideoFormat.ts";
export type MuxImportVideoInit = rt.Handle<"MuxImportVideoInit">;
export declare function debug(self: MuxImportVideoInit): string;
export declare function clone(self: MuxImportVideoInit): MuxImportVideoInit;
export declare function eq(a: MuxImportVideoInit, b: MuxImportVideoInit): boolean;
export declare function formatGet(self: MuxImportVideoInit): MuxImportVideoFormat;
export declare function formatSet(self: MuxImportVideoInit, value: MuxImportVideoFormat): void;
export declare function dataGet(self: MuxImportVideoInit): rt.Bytes;
export declare function dataSet(self: MuxImportVideoInit, value: Uint8Array | rt.Bytes): void;
export declare function labelGet(self: MuxImportVideoInit): string | undefined;
export declare function labelSet(self: MuxImportVideoInit, value: string | undefined): void;
export declare function hintGet(self: MuxImportVideoInit): MuxCatalogVideoHint;
export declare function hintSet(self: MuxImportVideoInit, value: MuxCatalogVideoHint): void;
export declare function priorityGet(self: MuxImportVideoInit): number;
export declare function prioritySet(self: MuxImportVideoInit, value: number): void;
export declare function new$(format: MuxImportVideoFormat, data: Uint8Array | rt.Bytes): MuxImportVideoInit;
export { new$ as new };

// MuxIngest.ts
import * as rt from "./rt.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthLimit } from "./BandwidthLimit.ts";
import type { MuxCatalogConfig } from "./MuxCatalogConfig.ts";
export type MuxIngest = rt.Handle<"MuxIngest">;
export declare function debug(self: MuxIngest): string;
export declare function clone(self: MuxIngest): MuxIngest;
export declare function default$(): MuxIngest;
export declare function maxAgeGet(self: MuxIngest): rt.Duration | undefined;
export declare function maxAgeSet(self: MuxIngest, value: rt.Duration | undefined): void;
export declare function bandwidthGet(self: MuxIngest): BandwidthAllocator;
export declare function bandwidthSet(self: MuxIngest, value: BandwidthAllocator): void;
export declare function lingerGet(self: MuxIngest): rt.Duration;
export declare function lingerSet(self: MuxIngest, value: rt.Duration): void;
export declare function rateGet(self: MuxIngest): BandwidthLimit | undefined;
export declare function rateSet(self: MuxIngest, value: BandwidthLimit | undefined): void;
export declare function catalog(self: MuxIngest): MuxCatalogConfig;
export { default$ as default };

// MuxJsonConfig.ts
import * as rt from "./rt.ts";
export type MuxJsonConfig = rt.Handle<"MuxJsonConfig">;
export declare function debug(self: MuxJsonConfig): string;
export declare function clone(self: MuxJsonConfig): MuxJsonConfig;
export declare function default$(): MuxJsonConfig;
export declare function schemaGet(self: MuxJsonConfig): string | undefined;
export declare function schemaSet(self: MuxJsonConfig, value: string | undefined): void;
export declare function withSchema(self: MuxJsonConfig, schema: string): MuxJsonConfig;
export { default$ as default };

// MuxJsonConsumerJson.ts
import * as rt from "./rt.ts";
import type { HangCatalogJsonConfig } from "./HangCatalogJsonConfig.ts";
import type { HangCatalogMode } from "./HangCatalogMode.ts";
import type { MoqJsonTimedJson } from "./MoqJsonTimedJson.ts";
import type { MuxError } from "./MuxError.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
export type MuxJsonConsumerJson = rt.Handle<"MuxJsonConsumerJson">;
export declare function fromTrack(track: TrackConsumer, config: HangCatalogJsonConfig): rt.Call<rt.Result<MuxJsonConsumerJson, MuxError>>;
export declare function mode(self: MuxJsonConsumerJson): HangCatalogMode;
export declare function next(self: MuxJsonConsumerJson): rt.Call<rt.Result<MoqJsonTimedJson | undefined, MuxError>>;
export declare function latest(self: MuxJsonConsumerJson): rt.Call<rt.Result<MoqJsonTimedJson | undefined, MuxError>>;
export declare function values(self: MuxJsonConsumerJson): rt.Stream<rt.Result<MoqJsonTimedJson, MuxError>>;

// MuxJsonOptions.ts
import * as rt from "./rt.ts";
export type MuxJsonOptions = rt.Handle<"MuxJsonOptions">;
export declare function debug(self: MuxJsonOptions): string;
export declare function clone(self: MuxJsonOptions): MuxJsonOptions;
export declare function default$(): MuxJsonOptions;
export declare function deltasGet(self: MuxJsonOptions): boolean;
export declare function deltasSet(self: MuxJsonOptions, value: boolean): void;
export declare function withDeltas(self: MuxJsonOptions, deltas: boolean): MuxJsonOptions;
export { default$ as default };

// MuxJsonSnapshotJson.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxJsonSnapshotJson = rt.Handle<"MuxJsonSnapshotJson">;
export declare function name(self: MuxJsonSnapshotJson): string;
export declare function consume(self: MuxJsonSnapshotJson): TrackSubscriber;
export declare function demand(self: MuxJsonSnapshotJson): TrackDemand;
export declare function refresh(self: MuxJsonSnapshotJson): rt.Call<rt.Result<undefined, MuxError>>;
export declare function update(self: MuxJsonSnapshotJson, value: Json, timestamp: Timestamp): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxJsonSnapshotJson): rt.Result<undefined, MuxError>;
export declare function abort(self: MuxJsonSnapshotJson, err: Error_): rt.Result<undefined, MuxError>;

// MuxJsonStreamJson.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { Json } from "./Json.ts";
import type { MuxError } from "./MuxError.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
export type MuxJsonStreamJson = rt.Handle<"MuxJsonStreamJson">;
export declare function name(self: MuxJsonStreamJson): string;
export declare function consume(self: MuxJsonStreamJson): TrackSubscriber;
export declare function demand(self: MuxJsonStreamJson): TrackDemand;
export declare function append(self: MuxJsonStreamJson, value: Json, timestamp: Timestamp): rt.Result<undefined, MuxError>;
export declare function finish(self: MuxJsonStreamJson): rt.Result<undefined, MuxError>;
export declare function abort(self: MuxJsonStreamJson, err: Error_): rt.Result<undefined, MuxError>;

// MuxLingerUnit.ts
import * as rt from "./rt.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
export type MuxLingerUnit = rt.Handle<"MuxLingerUnit">;
export declare function DEFAULT(): rt.Duration;
export declare function new$(broadcasts: BroadcastProducer[], duration: rt.Duration): MuxLingerUnit;
export declare function wait(self: MuxLingerUnit): rt.Call<void>;
export { new$ as new };

// MuxPacer.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxPacer = rt.Handle<"MuxPacer">;
export declare function default$(): MuxPacer;
export declare function withLead(self: MuxPacer, lead: rt.Duration): MuxPacer;
export declare function withDelay(self: MuxPacer, delay: rt.Duration): MuxPacer;
export declare function pace(self: MuxPacer, ts: Timestamp, now: ClockInstant): ClockInstant;
export declare function due(self: MuxPacer, ts: Timestamp): ClockInstant | undefined;
export declare function slack(self: MuxPacer): rt.Duration;
export declare function hurry(self: MuxPacer, ts: Timestamp, now: ClockInstant): ClockInstant;
export { default$ as default };

// MuxRateControl.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxRatePolicy } from "./MuxRatePolicy.ts";
import type { MuxRateTarget } from "./MuxRateTarget.ts";
export type MuxRateControl = rt.Handle<"MuxRateControl">;
export declare function debug(self: MuxRateControl): string;
export declare function clone(self: MuxRateControl): MuxRateControl;
export declare function new$(policy: MuxRatePolicy): MuxRateControl;
export declare function target(self: MuxRateControl): MuxRateTarget;
export declare function setProbed(self: MuxRateControl, probed: boolean): void;
export declare function update(self: MuxRateControl, estimate: BandwidthRate | undefined, now: ClockInstant): MuxRateTarget | undefined;
export { new$ as new };

// MuxRateGrant.ts
import * as rt from "./rt.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { Error_ } from "./Error_.ts";
import type { MuxRatePolicy } from "./MuxRatePolicy.ts";
import type { MuxRateTarget } from "./MuxRateTarget.ts";
export type MuxRateGrant = rt.Handle<"MuxRateGrant">;
export declare function new$(grant: BandwidthConsumer, policy: MuxRatePolicy): MuxRateGrant;
export declare function assume(self: MuxRateGrant, target: MuxRateTarget): void;
export declare function policy(self: MuxRateGrant): MuxRatePolicy;
export declare function setPolicy(self: MuxRateGrant, policy: MuxRatePolicy): void;
export declare function next(self: MuxRateGrant): rt.Call<rt.Result<MuxRateTarget, Error_>>;
export declare function failed(self: MuxRateGrant): void;
export { new$ as new };

// MuxRatePolicy.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type MuxRatePolicy = rt.Handle<"MuxRatePolicy">;
export declare function debug(self: MuxRatePolicy): string;
export declare function clone(self: MuxRatePolicy): MuxRatePolicy;
export declare function eq(a: MuxRatePolicy, b: MuxRatePolicy): boolean;
export declare function maxGet(self: MuxRatePolicy): BandwidthRate;
export declare function maxSet(self: MuxRatePolicy, value: BandwidthRate): void;
export declare function minGet(self: MuxRatePolicy): BandwidthRate;
export declare function minSet(self: MuxRatePolicy, value: BandwidthRate): void;
export declare function lowerGet(self: MuxRatePolicy): BandwidthRate | undefined;
export declare function lowerSet(self: MuxRatePolicy, value: BandwidthRate | undefined): void;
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
import type { HangCatalogAudioCodecKind } from "./HangCatalogAudioCodecKind.ts";
export type MuxSelectAudio = rt.Handle<"MuxSelectAudio">;
export declare function debug(self: MuxSelectAudio): string;
export declare function clone(self: MuxSelectAudio): MuxSelectAudio;
export declare function default$(): MuxSelectAudio;
export declare function name(self: MuxSelectAudio, name: string): MuxSelectAudio;
export declare function codec(self: MuxSelectAudio, codec: HangCatalogAudioCodecKind): MuxSelectAudio;
export { default$ as default };

// MuxSelectBroadcast.ts
import * as rt from "./rt.ts";
import type { HangCatalog } from "./HangCatalog.ts";
import type { HangCatalogExt } from "./HangCatalogExt.ts";
import type { HangCatalog_Extra } from "./HangCatalog_Extra.ts";
import type { MuxSelectAudio } from "./MuxSelectAudio.ts";
import type { MuxSelectVideo } from "./MuxSelectVideo.ts";
export type MuxSelectBroadcast = rt.Handle<"MuxSelectBroadcast">;
export declare function debug(self: MuxSelectBroadcast): string;
export declare function clone(self: MuxSelectBroadcast): MuxSelectBroadcast;
export declare function default$(): MuxSelectBroadcast;
export declare function video(self: MuxSelectBroadcast, video: MuxSelectVideo): MuxSelectBroadcast;
export declare function audio(self: MuxSelectBroadcast, audio: MuxSelectAudio): MuxSelectBroadcast;
export declare function hasVideo(self: MuxSelectBroadcast): boolean;
export declare function hasAudio(self: MuxSelectBroadcast): boolean;
export declare function retainExtra(self: MuxSelectBroadcast, catalog: HangCatalog_Extra): void;
export declare function retainExt(self: MuxSelectBroadcast, catalog: HangCatalogExt): void;
export declare function retainUnit(self: MuxSelectBroadcast, catalog: HangCatalog): void;
export { default$ as default };

// MuxSelectVideo.ts
import * as rt from "./rt.ts";
import type { HangCatalogVideoCodecKind } from "./HangCatalogVideoCodecKind.ts";
export type MuxSelectVideo = rt.Handle<"MuxSelectVideo">;
export declare function debug(self: MuxSelectVideo): string;
export declare function clone(self: MuxSelectVideo): MuxSelectVideo;
export declare function default$(): MuxSelectVideo;
export declare function name(self: MuxSelectVideo, name: string): MuxSelectVideo;
export declare function codec(self: MuxSelectVideo, codec: HangCatalogVideoCodecKind): MuxSelectVideo;
export { default$ as default };

// MuxSource.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: MuxSource): MuxSource;
export declare function new$(origin: OriginConsumer, broadcast: BroadcastConsumer): MuxSource;
export declare function stats(self: MuxSource): ([string, HangEchoRendition])[];
export declare function broadcast(self: MuxSource): BroadcastConsumer;
export declare function catalogExtra(self: MuxSource, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumerExtra, MuxError>>;
export declare function catalogExt(self: MuxSource, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumerExt, MuxError>>;
export declare function catalogUnit(self: MuxSource, format: MuxCatalogCatalogFormat): rt.Call<rt.Result<MuxCatalogConsumer, MuxError>>;
export declare function resolveReference(self: MuxSource, rel: PathRelative | undefined): Path | undefined;
export declare function resolve(self: MuxSource, rel: PathRelative | undefined): rt.Call<rt.Result<BroadcastConsumer, MuxError>>;
export declare function bind(self: MuxSource, rel: PathRelative | undefined): rt.Result<MuxBinding, MuxError>;
export declare function subscribeTrack(self: MuxSource, rel: PathRelative | undefined, name: string): rt.Call<rt.Result<TrackSubscriber, MuxError>>;
export declare function follow(self: MuxSource, rel: PathRelative | undefined): rt.Result<MuxFollowIdentities, MuxError>;
export { new$ as new };

// MuxSyncConsumer.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxSyncSchedule } from "./MuxSyncSchedule.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncConsumer = rt.Handle<"MuxSyncConsumer">;
export declare function clone(self: MuxSyncConsumer): MuxSyncConsumer;
export declare function delay(self: MuxSyncConsumer): rt.Duration;
export declare function due(self: MuxSyncConsumer, timestamp: Timestamp): ClockInstant | undefined;
export declare function position(self: MuxSyncConsumer, at: ClockInstant): rt.Duration | undefined;
export declare function schedule(self: MuxSyncConsumer): MuxSyncSchedule;
export declare function changed(self: MuxSyncConsumer, seen: MuxSyncSchedule): rt.Call<MuxSyncSchedule>;
export declare function present(self: MuxSyncConsumer, timestamps: Timestamp[], now: ClockInstant): rt.u64 | undefined;

// MuxSyncProducer.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { MuxContainerKind } from "./MuxContainerKind.ts";
import type { MuxSyncConsumer } from "./MuxSyncConsumer.ts";
import type { MuxSyncTrack } from "./MuxSyncTrack.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncProducer = rt.Handle<"MuxSyncProducer">;
export declare function clone(self: MuxSyncProducer): MuxSyncProducer;
export declare function new$(delay: rt.Duration): MuxSyncProducer;
export declare function reset(self: MuxSyncProducer, delay: rt.Duration): MuxSyncProducer;
export declare function consume(self: MuxSyncProducer): MuxSyncConsumer;
export declare function track(self: MuxSyncProducer, kind: MuxContainerKind): MuxSyncTrack;
export declare function due(self: MuxSyncProducer, timestamp: Timestamp): ClockInstant | undefined;
export { new$ as new };

// MuxSyncSchedule.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncSchedule = rt.Handle<"MuxSyncSchedule">;
export declare function debug(self: MuxSyncSchedule): string;
export declare function clone(self: MuxSyncSchedule): MuxSyncSchedule;
export declare function eq(a: MuxSyncSchedule, b: MuxSyncSchedule): boolean;
export declare function delay(self: MuxSyncSchedule): rt.Duration;
export declare function due(self: MuxSyncSchedule, timestamp: Timestamp): ClockInstant | undefined;

// MuxSyncTrack.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Timestamp } from "./Timestamp.ts";
export type MuxSyncTrack = rt.Handle<"MuxSyncTrack">;
export declare function received(self: MuxSyncTrack, timestamp: Timestamp, now: ClockInstant): boolean;
export declare function reset(self: MuxSyncTrack): void;
export declare function setTarget(self: MuxSyncTrack, target: rt.Duration): boolean;
export declare function delayChanged(self: MuxSyncTrack, seen: rt.Duration): rt.Call<rt.Duration>;

// OriginClaim.ts
import * as rt from "./rt.ts";
import type { AuthCredential } from "./AuthCredential.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginRequest } from "./OriginRequest.ts";
export type OriginClaim = rt.Handle<"OriginClaim">;
export declare function clone(self: OriginClaim): OriginClaim;
export declare function identity(self: OriginClaim): Identity;
export declare function announce(self: OriginClaim): rt.Result<undefined, Error_>;
export declare function withdraw(self: OriginClaim): void;
export declare function isAnnounced(self: OriginClaim): boolean;
export declare function setCost(self: OriginClaim, cost: OriginCost): rt.Result<undefined, Error_>;
export declare function setAuth(self: OriginClaim, auth: AuthCredential | undefined): rt.Result<undefined, Error_>;
export declare function requested(self: OriginClaim): rt.Call<OriginRequest | undefined>;

// OriginConfig.ts
import * as rt from "./rt.ts";
import type { CachePool } from "./CachePool.ts";
export type OriginConfig = rt.Handle<"OriginConfig">;
export declare function debug(self: OriginConfig): string;
export declare function clone(self: OriginConfig): OriginConfig;
export declare function default$(): OriginConfig;
export declare function maxHopsGet(self: OriginConfig): rt.u64;
export declare function maxHopsSet(self: OriginConfig, value: rt.u64): void;
export declare function poolGet(self: OriginConfig): CachePool;
export declare function poolSet(self: OriginConfig, value: CachePool): void;
export declare function cacheDurationGet(self: OriginConfig): rt.Duration | undefined;
export declare function cacheDurationSet(self: OriginConfig, value: rt.Duration | undefined): void;
export declare function proxyGet(self: OriginConfig): boolean;
export declare function proxySet(self: OriginConfig, value: boolean): void;
export { default$ as default };

// OriginConsumer.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: OriginConsumer): OriginConsumer;
export declare function node(self: OriginConsumer): rt.u64;
export declare function local(self: OriginConsumer): OriginConsumer;
export declare function withHidden(self: OriginConsumer, hidden: boolean): OriginConsumer;
export declare function covering(self: OriginConsumer): OriginConsumer;
export declare function exclude(self: OriginConsumer, prefix: string): rt.Result<OriginConsumer, Error_>;
export declare function withStats(self: OriginConsumer, session: StatsSession): OriginConsumer;
export declare function announced(self: OriginConsumer): AnnounceConsumer;
export declare function routes(self: OriginConsumer): OriginRoutes;
export declare function consume(self: OriginConsumer): OriginConsumer;
export declare function follow(self: OriginConsumer, path: string, identity: Identity | undefined): rt.Result<OriginFollowing, Error_>;
export declare function scope(self: OriginConsumer, root: string, prefixes: Prefixes): rt.Result<OriginConsumer, Error_>;
export declare function request(self: OriginConsumer, path: string, identity: Identity | undefined): rt.Call<rt.Result<BroadcastConsumer, Error_>>;
export declare function root(self: OriginConsumer): Path;
export declare function allowed(self: OriginConsumer): Prefixes;
export declare function absolute(self: OriginConsumer, path: string): rt.Result<Path, Error_>;

// OriginCost.ts
import * as rt from "./rt.ts";
export type OriginCost = rt.Opaque<"OriginCost">;
export declare function debug(self: OriginCost): string;
export declare function eq(a: OriginCost, b: OriginCost): boolean;
export declare function partialCmp(a: OriginCost, b: OriginCost): number | undefined;
export declare function cmp(a: OriginCost, b: OriginCost): number;
export declare function default$(): OriginCost;
export declare function new$(cost: rt.u64): OriginCost;
export declare function value(self: OriginCost): rt.u64;
export { default$ as default, new$ as new };

// OriginDriver.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { Error_ } from "./Error_.ts";
import type { Waiter } from "./Waiter.ts";
export type OriginDriver = rt.Handle<"OriginDriver">;
export declare function poll(self: OriginDriver, now: ClockInstant, waiter: Waiter): rt.Result<ClockInstant | undefined, Error_>;

// OriginFollowing.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { Error_ } from "./Error_.ts";
export type OriginFollowing = rt.Handle<"OriginFollowing">;
export declare function available(self: OriginFollowing): rt.Call<rt.Result<BroadcastConsumer | undefined, Error_>>;

// OriginLink.ts
export type OriginLink = "Local" | "Peer" | "Upstream";
export declare function debug(self: OriginLink): string;
export declare function default$(): OriginLink;
export { default$ as default };

// OriginPriority.ts
import * as rt from "./rt.ts";
export type OriginPriority = rt.Opaque<"OriginPriority">;
export declare function debug(self: OriginPriority): string;
export declare function eq(a: OriginPriority, b: OriginPriority): boolean;
export declare function hash(self: OriginPriority): rt.u64;
export declare function partialCmp(a: OriginPriority, b: OriginPriority): number | undefined;
export declare function cmp(a: OriginPriority, b: OriginPriority): number;
export declare function default$(): OriginPriority;
export declare function new$(priority: number): OriginPriority;
export declare function value(self: OriginPriority): number;
export { default$ as default, new$ as new };

// OriginProducer.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: OriginProducer): OriginProducer;
export declare function new$(config: OriginConfig): [OriginProducer, OriginDriver];
export declare function withStats(self: OriginProducer, session: StatsSession): OriginProducer;
export declare function withLink(self: OriginProducer, link: OriginLink): OriginProducer;
export declare function withPriority(self: OriginProducer, priority: OriginPriority): OriginProducer;
export declare function config(self: OriginProducer): OriginConfig;
export declare function node(self: OriginProducer): rt.u64;
export declare function isOwn(self: OriginProducer, id: rt.u64): boolean;
export declare function route(self: OriginProducer, path: string, options: OriginRouteOptions): rt.Result<OriginRoute, Error_>;
export declare function claim(self: OriginProducer, prefix: string, options: OriginRouteOptions): rt.Result<OriginClaim, Error_>;
export declare function scope(self: OriginProducer, root: string, prefixes: Prefixes): rt.Result<OriginProducer, Error_>;
export declare function exclude(self: OriginProducer, prefix: string): rt.Result<OriginProducer, Error_>;
export declare function mount(self: OriginProducer, at: string, target: string): rt.Result<OriginProducer, Error_>;
export declare function consume(self: OriginProducer): OriginConsumer;
export declare function root(self: OriginProducer): Path;
export declare function allowed(self: OriginProducer): Prefixes;
export declare function absolute(self: OriginProducer, path: string): rt.Result<Path, Error_>;
export { new$ as new };

// OriginRequest.ts
import * as rt from "./rt.ts";
import type { BroadcastConsumer } from "./BroadcastConsumer.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginRoute } from "./OriginRoute.ts";
import type { OriginRouteOptions } from "./OriginRouteOptions.ts";
import type { Path } from "./Path.ts";
export type OriginRequest = rt.Handle<"OriginRequest">;
export declare function path(self: OriginRequest): Path;
export declare function route(self: OriginRequest, options: OriginRouteOptions): rt.Result<OriginRoute, Error_>;
export declare function serveProducer(self: OriginRequest, broadcast: BroadcastProducer): void;
export declare function serveConsumer(self: OriginRequest, broadcast: BroadcastConsumer): void;
export declare function reject(self: OriginRequest, err: Error_): void;
export declare function unwanted(self: OriginRequest): rt.Call<void>;

// OriginRoute.ts
import * as rt from "./rt.ts";
import type { AuthCredential } from "./AuthCredential.ts";
import type { BroadcastProducer } from "./BroadcastProducer.ts";
import type { Error_ } from "./Error_.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRoute = rt.Handle<"OriginRoute">;
export declare function clone(self: OriginRoute): OriginRoute;
export declare function broadcast(self: OriginRoute): BroadcastProducer;
export declare function identity(self: OriginRoute): Identity;
export declare function announce(self: OriginRoute): rt.Result<undefined, Error_>;
export declare function withdraw(self: OriginRoute): void;
export declare function isAnnounced(self: OriginRoute): boolean;
export declare function setCost(self: OriginRoute, cost: OriginCost): rt.Result<undefined, Error_>;
export declare function setAuth(self: OriginRoute, auth: AuthCredential | undefined): rt.Result<undefined, Error_>;

// OriginRouteEvent.ts
import * as rt from "./rt.ts";
import type { AnnounceAnnounce } from "./AnnounceAnnounce.ts";
import type { OriginRouteKind } from "./OriginRouteKind.ts";
export type OriginRouteEvent = rt.Handle<"OriginRouteEvent">;
export declare function debug(self: OriginRouteEvent): string;
export declare function clone(self: OriginRouteEvent): OriginRouteEvent;
export declare function kindGet(self: OriginRouteEvent): OriginRouteKind;
export declare function kindSet(self: OriginRouteEvent, value: OriginRouteKind): void;
export declare function announceGet(self: OriginRouteEvent): AnnounceAnnounce;
export declare function announceSet(self: OriginRouteEvent, value: AnnounceAnnounce): void;

// OriginRouteInfo.ts
import * as rt from "./rt.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRouteInfo = rt.Handle<"OriginRouteInfo">;
export declare function debug(self: OriginRouteInfo): string;
export declare function clone(self: OriginRouteInfo): OriginRouteInfo;
export declare function eq(a: OriginRouteInfo, b: OriginRouteInfo): boolean;
export declare function identity(self: OriginRouteInfo): Identity;
export declare function cost(self: OriginRouteInfo): OriginCost;
export declare function available(self: OriginRouteInfo): boolean;
export declare function draining(self: OriginRouteInfo): boolean;

// OriginRouteKind.ts
export type OriginRouteKind = "Start" | "Update" | "End" | "Offline" | "Restart";
export declare function debug(self: OriginRouteKind): string;

// OriginRouteOptions.ts
import * as rt from "./rt.ts";
import type { AuthCredential } from "./AuthCredential.ts";
import type { Identity } from "./Identity.ts";
import type { OriginCost } from "./OriginCost.ts";
export type OriginRouteOptions = rt.Handle<"OriginRouteOptions">;
export declare function debug(self: OriginRouteOptions): string;
export declare function clone(self: OriginRouteOptions): OriginRouteOptions;
export declare function default$(): OriginRouteOptions;
export declare function hidden(): OriginRouteOptions;
export declare function withCost(self: OriginRouteOptions, cost: OriginCost): OriginRouteOptions;
export declare function withAuth(self: OriginRouteOptions, auth: AuthCredential): OriginRouteOptions;
export declare function withIdentity(self: OriginRouteOptions, identity: Identity, epoch: rt.u64): OriginRouteOptions;
export { default$ as default };

// OriginRoutes.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { OriginRouteEvent } from "./OriginRouteEvent.ts";
import type { Path } from "./Path.ts";
export type OriginRoutes = rt.Handle<"OriginRoutes">;
export declare function next(self: OriginRoutes): rt.Call<OriginRouteEvent | undefined>;
export declare function tryNext(self: OriginRoutes): OriginRouteEvent | undefined;
export declare function isClosed(self: OriginRoutes): boolean;
export declare function pollSynced(self: OriginRoutes): rt.Call<void>;
export declare function root(self: OriginRoutes): Path;
export declare function absolute(self: OriginRoutes, prefix: string): rt.Result<Path, Error_>;
export declare function values(self: OriginRoutes): rt.Stream<OriginRouteEvent>;

// Park.ts
import * as rt from "./rt.ts";
import type { Waiter } from "./Waiter.ts";
export type Park = rt.Handle<"Park">;
export declare function debug(self: Park): string;
export declare function clone(self: Park): Park;
export declare function default$(): Park;
export declare function new$(waiter: Waiter): Park;
export declare function hold(self: Park, cx: () => void): Waiter;
export { default$ as default, new$ as new };

// Path.ts
import * as rt from "./rt.ts";
import type { PathError } from "./PathError.ts";
import type { PathRelative } from "./PathRelative.ts";
export type Path = rt.Handle<"Path">;
export declare function toString(self: Path): string;
export declare function debug(self: Path): string;
export declare function clone(self: Path): Path;
export declare function eq(a: Path, b: Path): boolean;
export declare function hash(self: Path): rt.u64;
export declare function partialCmp(a: Path, b: Path): number | undefined;
export declare function cmp(a: Path, b: Path): number;
export declare function default$(): Path;
export declare function new$(s: string): rt.Result<Path, PathError>;
export declare function fromStatic(s: string): Path;
export declare function hasPrefix(self: Path, prefix: Path): boolean;
export declare function stripPrefix(self: Path, prefix: Path): Path | undefined;
export declare function head(self: Path, n: rt.u64): Path | undefined;
export declare function asStr(self: Path): string;
export declare function empty(): Path;
export declare function isEmpty(self: Path): boolean;
export declare function len(self: Path): rt.u64;
export declare function join(self: Path, other: Path): rt.Result<Path, PathError>;
export declare function resolve(self: Path, rel: PathRelative): rt.Result<Path, PathError>;
export declare function tryResolve(self: Path, rel: PathRelative): Path | undefined;
export declare function relative(self: Path, base: Path): PathRelative | undefined;
export { default$ as default, new$ as new };

// PathError.ts
export type PathError = "TooLong" | "EmptySegment" | "InvalidEscape" | "TooDeep";
export declare function toString(self: PathError): string;
export declare function debug(self: PathError): string;

// PathRelative.ts
import * as rt from "./rt.ts";
import type { PathError } from "./PathError.ts";
export type PathRelative = rt.Handle<"PathRelative">;
export declare function toString(self: PathRelative): string;
export declare function debug(self: PathRelative): string;
export declare function clone(self: PathRelative): PathRelative;
export declare function eq(a: PathRelative, b: PathRelative): boolean;
export declare function hash(self: PathRelative): rt.u64;
export declare function default$(): PathRelative;
export declare function new$(s: string): rt.Result<PathRelative, PathError>;
export declare function asStr(self: PathRelative): string;
export declare function empty(): PathRelative;
export declare function isEmpty(self: PathRelative): boolean;
export declare function len(self: PathRelative): rt.u64;
export { default$ as default, new$ as new };

// Prefix.ts
import * as rt from "./rt.ts";
import type { InvalidPrefix } from "./InvalidPrefix.ts";
export type Prefix = rt.Handle<"Prefix">;
export declare function toString(self: Prefix): string;
export declare function debug(self: Prefix): string;
export declare function clone(self: Prefix): Prefix;
export declare function eq(a: Prefix, b: Prefix): boolean;
export declare function hash(self: Prefix): rt.u64;
export declare function partialCmp(a: Prefix, b: Prefix): number | undefined;
export declare function cmp(a: Prefix, b: Prefix): number;
export declare function default$(): Prefix;
export declare function all(): Prefix;
export declare function asStr(self: Prefix): string;
export declare function isEmpty(self: Prefix): boolean;
export declare function matches(self: Prefix, path: string): boolean;
export declare function overlaps(self: Prefix, path: string): boolean;
export declare function rooted(self: Prefix, root: string): rt.Result<Prefix, InvalidPrefix>;
export declare function rebase(self: Prefix, root: string): Prefix | undefined;
export { default$ as default };

// Prefixes.ts
import * as rt from "./rt.ts";
import type { InvalidPrefix } from "./InvalidPrefix.ts";
import type { Prefix } from "./Prefix.ts";
export type Prefixes = rt.Handle<"Prefixes">;
export declare function debug(self: Prefixes): string;
export declare function clone(self: Prefixes): Prefixes;
export declare function eq(a: Prefixes, b: Prefixes): boolean;
export declare function hash(self: Prefixes): rt.u64;
export declare function default$(): Prefixes;
export declare function new$(): Prefixes;
export declare function all(): Prefixes;
export declare function insert(self: Prefixes, prefix: Prefix): boolean;
export declare function matches(self: Prefixes, path: string): boolean;
export declare function covers(self: Prefixes, other: Prefixes): boolean;
export declare function overlaps(self: Prefixes, path: string): boolean;
export declare function intersect(self: Prefixes, other: Prefixes): Prefixes;
export declare function rebase(self: Prefixes, root: string): Prefixes;
export declare function rooted(self: Prefixes, root: string): rt.Result<Prefixes, InvalidPrefix>;
export declare function iter(self: Prefixes): Prefix[];
export declare function len(self: Prefixes): rt.u64;
export declare function isEmpty(self: Prefixes): boolean;
export { default$ as default, new$ as new };

// ReconnectBackoff.ts
import * as rt from "./rt.ts";
export type ReconnectBackoff = rt.Handle<"ReconnectBackoff">;
export declare function debug(self: ReconnectBackoff): string;
export declare function clone(self: ReconnectBackoff): ReconnectBackoff;
export declare function eq(a: ReconnectBackoff, b: ReconnectBackoff): boolean;
export declare function default$(): ReconnectBackoff;
export declare function initialGet(self: ReconnectBackoff): rt.Duration;
export declare function initialSet(self: ReconnectBackoff, value: rt.Duration): void;
export declare function multiplierGet(self: ReconnectBackoff): number;
export declare function multiplierSet(self: ReconnectBackoff, value: number): void;
export declare function maxGet(self: ReconnectBackoff): rt.Duration | undefined;
export declare function maxSet(self: ReconnectBackoff, value: rt.Duration | undefined): void;
export declare function healthyGet(self: ReconnectBackoff): rt.Duration;
export declare function healthySet(self: ReconnectBackoff, value: rt.Duration): void;
export declare function timeoutGet(self: ReconnectBackoff): rt.Duration | undefined;
export declare function timeoutSet(self: ReconnectBackoff, value: rt.Duration | undefined): void;
export { default$ as default };

// ReconnectConfig.ts
import * as rt from "./rt.ts";
import type { ReconnectBackoff } from "./ReconnectBackoff.ts";
import type { ReconnectHandover } from "./ReconnectHandover.ts";
import type { TokioRestart } from "./TokioRestart.ts";
export type ReconnectConfig = rt.Handle<"ReconnectConfig">;
export declare function debug(self: ReconnectConfig): string;
export declare function clone(self: ReconnectConfig): ReconnectConfig;
export declare function eq(a: ReconnectConfig, b: ReconnectConfig): boolean;
export declare function default$(): ReconnectConfig;
export declare function backoffGet(self: ReconnectConfig): ReconnectBackoff;
export declare function backoffSet(self: ReconnectConfig, value: ReconnectBackoff): void;
export declare function goawayGet(self: ReconnectConfig): ReconnectHandover;
export declare function goawaySet(self: ReconnectConfig, value: ReconnectHandover): void;
export declare function restartGet(self: ReconnectConfig): TokioRestart;
export declare function restartSet(self: ReconnectConfig, value: TokioRestart): void;
export declare function timeoutGet(self: ReconnectConfig): rt.Duration | undefined;
export declare function timeoutSet(self: ReconnectConfig, value: rt.Duration | undefined): void;
export declare function onceGet(self: ReconnectConfig): boolean;
export declare function onceSet(self: ReconnectConfig, value: boolean): void;
export declare function pinnedGet(self: ReconnectConfig): boolean;
export declare function pinnedSet(self: ReconnectConfig, value: boolean): void;
export { default$ as default };

// ReconnectConfigError.ts
export type ReconnectConfigError = "Empty" | "Healthy";
export declare function toString(self: ReconnectConfigError): string;
export declare function debug(self: ReconnectConfigError): string;

// ReconnectDialError.ts
import * as rt from "./rt.ts";
import type { AuthToken } from "./AuthToken.ts";
import type { TokioError } from "./TokioError.ts";
import type { Url } from "./Url.ts";
export type ReconnectDialError = rt.Handle<"ReconnectDialError">;
export declare function debug(self: ReconnectDialError): string;
export declare function url(self: ReconnectDialError): Url;
export declare function failure(self: ReconnectDialError): TokioError | undefined;
export declare function present(self: ReconnectDialError, tokens: AuthToken[]): void;
export declare function fail(self: ReconnectDialError, err: TokioError): void;

// ReconnectDialsError.ts
import * as rt from "./rt.ts";
import type { ReconnectDialError } from "./ReconnectDialError.ts";
export type ReconnectDialsError = rt.Handle<"ReconnectDialsError">;
export declare function clone(self: ReconnectDialsError): ReconnectDialsError;
export declare function default$(): ReconnectDialsError;
export declare function new$(): ReconnectDialsError;
export declare function next(self: ReconnectDialsError): rt.Call<ReconnectDialError | undefined>;
export declare function values(self: ReconnectDialsError): rt.Stream<ReconnectDialError>;
export { default$ as default, new$ as new };

// ReconnectHandover.ts
import * as rt from "./rt.ts";
import type { ReconnectRedirect } from "./ReconnectRedirect.ts";
export type ReconnectHandover = rt.Handle<"ReconnectHandover">;
export declare function debug(self: ReconnectHandover): string;
export declare function clone(self: ReconnectHandover): ReconnectHandover;
export declare function eq(a: ReconnectHandover, b: ReconnectHandover): boolean;
export declare function default$(): ReconnectHandover;
export declare function redirectGet(self: ReconnectHandover): ReconnectRedirect;
export declare function redirectSet(self: ReconnectHandover, value: ReconnectRedirect): void;
export declare function handoverGet(self: ReconnectHandover): rt.Duration;
export declare function handoverSet(self: ReconnectHandover, value: rt.Duration): void;
export { default$ as default };

// ReconnectRedirect.ts
export type ReconnectRedirect = "Follow" | "SameHost" | "Ignore";
export declare function debug(self: ReconnectRedirect): string;
export declare function default$(): ReconnectRedirect;
export { default$ as default };

// ReconnectVerdict.ts
export type ReconnectVerdict = "Retry" | "Unusable" | "Settled";
export declare function debug(self: ReconnectVerdict): string;

// Retry.ts
export type Retry = "Same" | "Reroute" | "Never";
export declare function debug(self: Retry): string;

// RustlsCertCompressor.ts
import * as rt from "./rt.ts";
export type RustlsCertCompressor = rt.Handle<"RustlsCertCompressor">;

// RustlsCertDecompressor.ts
import * as rt from "./rt.ts";
export type RustlsCertDecompressor = rt.Handle<"RustlsCertDecompressor">;

// RustlsClientConfig.ts
import * as rt from "./rt.ts";
import type { RustlsCertCompressor } from "./RustlsCertCompressor.ts";
import type { RustlsCertDecompressor } from "./RustlsCertDecompressor.ts";
import type { RustlsClientDangerDangerousClientConfig } from "./RustlsClientDangerDangerousClientConfig.ts";
import type { RustlsClientResumption } from "./RustlsClientResumption.ts";
import type { RustlsClientTicketRequest } from "./RustlsClientTicketRequest.ts";
import type { RustlsCompressionCache } from "./RustlsCompressionCache.ts";
import type { RustlsCryptoProvider } from "./RustlsCryptoProvider.ts";
import type { RustlsKeyLog } from "./RustlsKeyLog.ts";
import type { RustlsResolvesClientCert } from "./RustlsResolvesClientCert.ts";
import type { RustlsTimeProvider } from "./RustlsTimeProvider.ts";
export type RustlsClientConfig = rt.Handle<"RustlsClientConfig">;
export declare function debug(self: RustlsClientConfig): string;
export declare function clone(self: RustlsClientConfig): RustlsClientConfig;
export declare function alpnProtocolsGet(self: RustlsClientConfig): Uint8Array[];
export declare function alpnProtocolsSet(self: RustlsClientConfig, value: Uint8Array[]): void;
export declare function checkSelectedAlpnGet(self: RustlsClientConfig): boolean;
export declare function checkSelectedAlpnSet(self: RustlsClientConfig, value: boolean): void;
export declare function resumptionGet(self: RustlsClientConfig): RustlsClientResumption;
export declare function resumptionSet(self: RustlsClientConfig, value: RustlsClientResumption): void;
export declare function maxFragmentSizeGet(self: RustlsClientConfig): rt.u64 | undefined;
export declare function maxFragmentSizeSet(self: RustlsClientConfig, value: rt.u64 | undefined): void;
export declare function clientAuthCertResolverGet(self: RustlsClientConfig): RustlsResolvesClientCert;
export declare function clientAuthCertResolverSet(self: RustlsClientConfig, value: RustlsResolvesClientCert): void;
export declare function enableSniGet(self: RustlsClientConfig): boolean;
export declare function enableSniSet(self: RustlsClientConfig, value: boolean): void;
export declare function keyLogGet(self: RustlsClientConfig): RustlsKeyLog;
export declare function keyLogSet(self: RustlsClientConfig, value: RustlsKeyLog): void;
export declare function enableSecretExtractionGet(self: RustlsClientConfig): boolean;
export declare function enableSecretExtractionSet(self: RustlsClientConfig, value: boolean): void;
export declare function enableEarlyDataGet(self: RustlsClientConfig): boolean;
export declare function enableEarlyDataSet(self: RustlsClientConfig, value: boolean): void;
export declare function requireEmsGet(self: RustlsClientConfig): boolean;
export declare function requireEmsSet(self: RustlsClientConfig, value: boolean): void;
export declare function timeProviderGet(self: RustlsClientConfig): RustlsTimeProvider;
export declare function timeProviderSet(self: RustlsClientConfig, value: RustlsTimeProvider): void;
export declare function certDecompressorsGet(self: RustlsClientConfig): RustlsCertDecompressor[];
export declare function certDecompressorsSet(self: RustlsClientConfig, value: RustlsCertDecompressor[]): void;
export declare function certCompressorsGet(self: RustlsClientConfig): RustlsCertCompressor[];
export declare function certCompressorsSet(self: RustlsClientConfig, value: RustlsCertCompressor[]): void;
export declare function certCompressionCacheGet(self: RustlsClientConfig): RustlsCompressionCache;
export declare function certCompressionCacheSet(self: RustlsClientConfig, value: RustlsCompressionCache): void;
export declare function sendTicketRequestGet(self: RustlsClientConfig): RustlsClientTicketRequest | undefined;
export declare function sendTicketRequestSet(self: RustlsClientConfig, value: RustlsClientTicketRequest | undefined): void;
export declare function fips(self: RustlsClientConfig): boolean;
export declare function cryptoProvider(self: RustlsClientConfig): RustlsCryptoProvider;
export declare function dangerous(self: RustlsClientConfig): RustlsClientDangerDangerousClientConfig;

// RustlsClientDangerDangerousClientConfig.ts
import * as rt from "./rt.ts";
import type { RustlsClientConfig } from "./RustlsClientConfig.ts";
export type RustlsClientDangerDangerousClientConfig = rt.Handle<"RustlsClientDangerDangerousClientConfig">;
export declare function debug(self: RustlsClientDangerDangerousClientConfig): string;
export declare function cfgGet(self: RustlsClientDangerDangerousClientConfig): RustlsClientConfig;

// RustlsClientResumption.ts
import * as rt from "./rt.ts";
import type { RustlsClientTls12Resumption } from "./RustlsClientTls12Resumption.ts";
export type RustlsClientResumption = rt.Handle<"RustlsClientResumption">;
export declare function debug(self: RustlsClientResumption): string;
export declare function clone(self: RustlsClientResumption): RustlsClientResumption;
export declare function default$(): RustlsClientResumption;
export declare function inMemorySessions(num: rt.u64): RustlsClientResumption;
export declare function disabled(): RustlsClientResumption;
export declare function tls12Resumption(self: RustlsClientResumption, tls12: RustlsClientTls12Resumption): RustlsClientResumption;
export { default$ as default };

// RustlsClientTicketRequest.ts
export type RustlsClientTicketRequest = {
    newSessionCount: number;
    resumptionCount: number;
};
export declare function debug(self: RustlsClientTicketRequest): string;
export declare function eq(a: RustlsClientTicketRequest, b: RustlsClientTicketRequest): boolean;

// RustlsClientTls12Resumption.ts
export type RustlsClientTls12Resumption = "Disabled" | "SessionIdOnly" | "SessionIdOrTickets";
export declare function debug(self: RustlsClientTls12Resumption): string;

// RustlsCompressionCache.ts
import * as rt from "./rt.ts";
export type RustlsCompressionCache = rt.Handle<"RustlsCompressionCache">;
export declare function clone(self: RustlsCompressionCache): RustlsCompressionCache;

// RustlsCryptoHpkeHpkePublicKey.ts
export type RustlsCryptoHpkeHpkePublicKey = {
    _0: Uint8Array;
};
export declare function debug(self: RustlsCryptoHpkeHpkePublicKey): string;

// RustlsCryptoProvider.ts
import * as rt from "./rt.ts";
export type RustlsCryptoProvider = rt.Handle<"RustlsCryptoProvider">;
export declare function clone(self: RustlsCryptoProvider): RustlsCryptoProvider;

// RustlsDistinguishedName.ts
import * as rt from "./rt.ts";
export type RustlsDistinguishedName = rt.Handle<"RustlsDistinguishedName">;
export declare function debug(self: RustlsDistinguishedName): string;
export declare function clone(self: RustlsDistinguishedName): RustlsDistinguishedName;
export declare function inSequence(bytes: Uint8Array | rt.Bytes): RustlsDistinguishedName;

// RustlsKeyLog.ts
import * as rt from "./rt.ts";
export type RustlsKeyLog = rt.Handle<"RustlsKeyLog">;
export declare function clone(self: RustlsKeyLog): RustlsKeyLog;

// RustlsPkiTypesCertificateDer.ts
import * as rt from "./rt.ts";
export type RustlsPkiTypesCertificateDer = rt.Handle<"RustlsPkiTypesCertificateDer">;
export declare function debug(self: RustlsPkiTypesCertificateDer): string;
export declare function clone(self: RustlsPkiTypesCertificateDer): RustlsPkiTypesCertificateDer;
export declare function eq(a: RustlsPkiTypesCertificateDer, b: RustlsPkiTypesCertificateDer): boolean;
export declare function hash(self: RustlsPkiTypesCertificateDer): rt.u64;
export declare function fromSlice(bytes: Uint8Array | rt.Bytes): RustlsPkiTypesCertificateDer;
export declare function intoOwned(self: RustlsPkiTypesCertificateDer): RustlsPkiTypesCertificateDer;

// RustlsPkiTypesDer.ts
import * as rt from "./rt.ts";
export type RustlsPkiTypesDer = rt.Handle<"RustlsPkiTypesDer">;
export declare function debug(self: RustlsPkiTypesDer): string;
export declare function clone(self: RustlsPkiTypesDer): RustlsPkiTypesDer;
export declare function eq(a: RustlsPkiTypesDer, b: RustlsPkiTypesDer): boolean;
export declare function hash(self: RustlsPkiTypesDer): rt.u64;
export declare function fromSlice(der: Uint8Array | rt.Bytes): RustlsPkiTypesDer;

// RustlsPkiTypesTrustAnchor.ts
import * as rt from "./rt.ts";
import type { RustlsPkiTypesDer } from "./RustlsPkiTypesDer.ts";
export type RustlsPkiTypesTrustAnchor = rt.Handle<"RustlsPkiTypesTrustAnchor">;
export declare function debug(self: RustlsPkiTypesTrustAnchor): string;
export declare function clone(self: RustlsPkiTypesTrustAnchor): RustlsPkiTypesTrustAnchor;
export declare function eq(a: RustlsPkiTypesTrustAnchor, b: RustlsPkiTypesTrustAnchor): boolean;
export declare function hash(self: RustlsPkiTypesTrustAnchor): rt.u64;
export declare function subjectGet(self: RustlsPkiTypesTrustAnchor): RustlsPkiTypesDer;
export declare function subjectSet(self: RustlsPkiTypesTrustAnchor, value: RustlsPkiTypesDer): void;
export declare function subjectPublicKeyInfoGet(self: RustlsPkiTypesTrustAnchor): RustlsPkiTypesDer;
export declare function subjectPublicKeyInfoSet(self: RustlsPkiTypesTrustAnchor, value: RustlsPkiTypesDer): void;
export declare function nameConstraintsGet(self: RustlsPkiTypesTrustAnchor): RustlsPkiTypesDer | undefined;
export declare function nameConstraintsSet(self: RustlsPkiTypesTrustAnchor, value: RustlsPkiTypesDer | undefined): void;
export declare function toOwned(self: RustlsPkiTypesTrustAnchor): RustlsPkiTypesTrustAnchor;

// RustlsProtocolVersion.ts
export type RustlsProtocolVersion = {
    tag: "SSLv2";
} | {
    tag: "SSLv3";
} | {
    tag: "TLSv1_0";
} | {
    tag: "TLSv1_1";
} | {
    tag: "TLSv1_2";
} | {
    tag: "TLSv1_3";
} | {
    tag: "DTLSv1_0";
} | {
    tag: "DTLSv1_2";
} | {
    tag: "DTLSv1_3";
} | {
    tag: "Unknown";
    _0: number;
};
export declare function debug(self: RustlsProtocolVersion): string;
export declare function eq(a: RustlsProtocolVersion, b: RustlsProtocolVersion): boolean;
export declare function toArray(self: RustlsProtocolVersion): Uint8Array;
export declare function asStr(self: RustlsProtocolVersion): string | undefined;

// RustlsResolvesClientCert.ts
import * as rt from "./rt.ts";
export type RustlsResolvesClientCert = rt.Handle<"RustlsResolvesClientCert">;
export declare function clone(self: RustlsResolvesClientCert): RustlsResolvesClientCert;

// RustlsRootCertStore.ts
import * as rt from "./rt.ts";
import type { RustlsDistinguishedName } from "./RustlsDistinguishedName.ts";
import type { RustlsPkiTypesCertificateDer } from "./RustlsPkiTypesCertificateDer.ts";
import type { RustlsPkiTypesTrustAnchor } from "./RustlsPkiTypesTrustAnchor.ts";
export type RustlsRootCertStore = rt.Handle<"RustlsRootCertStore">;
export declare function debug(self: RustlsRootCertStore): string;
export declare function clone(self: RustlsRootCertStore): RustlsRootCertStore;
export declare function rootsGet(self: RustlsRootCertStore): RustlsPkiTypesTrustAnchor[];
export declare function rootsSet(self: RustlsRootCertStore, value: RustlsPkiTypesTrustAnchor[]): void;
export declare function empty(): RustlsRootCertStore;
export declare function addParsableCertificates(self: RustlsRootCertStore, derCerts: RustlsPkiTypesCertificateDer[]): [rt.u64, rt.u64];
export declare function add(self: RustlsRootCertStore, der: RustlsPkiTypesCertificateDer): rt.Result<undefined, string>;
export declare function subjects(self: RustlsRootCertStore): RustlsDistinguishedName[];
export declare function isEmpty(self: RustlsRootCertStore): boolean;
export declare function len(self: RustlsRootCertStore): rt.u64;

// RustlsServerConfig.ts
import * as rt from "./rt.ts";
export type RustlsServerConfig = rt.Handle<"RustlsServerConfig">;
export declare function clone(self: RustlsServerConfig): RustlsServerConfig;

// RustlsTimeProvider.ts
import * as rt from "./rt.ts";
export type RustlsTimeProvider = rt.Handle<"RustlsTimeProvider">;
export declare function clone(self: RustlsTimeProvider): RustlsTimeProvider;

// Server.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: Server): Server;
export declare function default$(): Server;
export declare function new$(): Server;
export declare function withPublisherProducer(self: Server, publish: OriginProducer): Server;
export declare function withPublisherConsumer(self: Server, publish: OriginConsumer): Server;
export declare function withSubscriber(self: Server, subscribe: OriginProducer): Server;
export declare function withAllocator(self: Server, allocator: BandwidthAllocator): Server;
export declare function withStats(self: Server, stats: StatsSession): Server;
export declare function withLimits(self: Server, limits: SessionLimits): Server;
export declare function withVersions(self: Server, versions: Versions): Server;
export declare function withImplementation(self: Server, implementation: string): Server;
export declare function withTimeout(self: Server, timeout: rt.Duration | undefined): Server;
export declare function deadline(self: Server, arrived: ClockInstant): ClockInstant | undefined;
export declare function withReceiveWindow(self: Server, window: rt.u64): Server;
export declare function withCost(self: Server, cost: OriginCost): Server;
export declare function acceptSession(self: Server, now: ClockInstant, session: TransportMemorySession): rt.Call<rt.Result<[Session, Driver], Error_>>;
export declare function handshakeSession(self: Server, now: ClockInstant, session: TransportMemorySession): rt.Call<rt.Result<ServerHandshake, Error_>>;
export { default$ as default, new$ as new };

// ServerHandshake.ts
import * as rt from "./rt.ts";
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
export declare function path(self: ServerHandshake): string;
export declare function role(self: ServerHandshake): SetupRole | undefined;
export declare function peerNode(self: ServerHandshake): rt.u64 | undefined;
export declare function peerImplementation(self: ServerHandshake): string | undefined;
export declare function auth(self: ServerHandshake): AuthHandle;
export declare function requests(self: ServerHandshake): AuthRequests;
export declare function token(self: ServerHandshake): SetupToken | undefined;
export declare function withPublisherProducer(self: ServerHandshake, publish: OriginProducer): ServerHandshake;
export declare function withPublisherConsumer(self: ServerHandshake, publish: OriginConsumer): ServerHandshake;
export declare function withSubscriber(self: ServerHandshake, subscribe: OriginProducer): ServerHandshake;
export declare function withPeerNode(self: ServerHandshake, node: rt.u64): ServerHandshake;
export declare function withStats(self: ServerHandshake, stats: StatsSession): ServerHandshake;
export declare function withLimits(self: ServerHandshake, limits: SessionLimits): ServerHandshake;
export declare function withCost(self: ServerHandshake, cost: OriginCost): ServerHandshake;
export declare function withReceiveWindow(self: ServerHandshake, window: rt.u64): ServerHandshake;
export declare function expired(self: ServerHandshake): rt.Call<void>;
export declare function ok(self: ServerHandshake): rt.Call<rt.Result<[Session, Driver], Error_>>;
export declare function close(self: ServerHandshake, err: Error_): void;

// Session.ts
import * as rt from "./rt.ts";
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
export declare function debug(self: Session): string;
export declare function clone(self: Session): Session;
export declare function eq(a: Session, b: Session): boolean;
export declare function version(self: Session): Version;
export declare function peerImplementation(self: Session): rt.Call<string | undefined>;
export declare function sendBandwidth(self: Session): BandwidthConsumer | undefined;
export declare function allocator(self: Session): BandwidthAllocator;
export declare function recvBandwidth(self: Session): BandwidthConsumer | undefined;
export declare function viewers(self: Session): BandwidthViewers;
export declare function stats(self: Session): SessionStats;
export declare function abort(self: Session, err: Error_): void;
export declare function close(self: Session): rt.Call<rt.Result<undefined, Error_>>;
export declare function closed(self: Session): rt.Call<Error_>;
export declare function goaway(self: Session, goaway: GoawayGoaway): rt.Result<undefined, Error_>;
export declare function draining(self: Session): GoawayConsumer;
export declare function idle(self: Session): rt.Call<void>;
export declare function liveness(self: Session): TransportLiveness | undefined;
export declare function livenessChanged(self: Session, last: TransportLiveness): rt.Call<TransportLiveness | undefined>;
export declare function auth(self: Session): AuthHandle;

// SessionError.ts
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
export declare function toCode(self: SessionError): number;
export declare function fromCode(code: number): SessionError;

// SessionLimits.ts
import * as rt from "./rt.ts";
export type SessionLimits = rt.Handle<"SessionLimits">;
export declare function debug(self: SessionLimits): string;
export declare function clone(self: SessionLimits): SessionLimits;
export declare function eq(a: SessionLimits, b: SessionLimits): boolean;
export declare function default$(): SessionLimits;
export declare function announcesGet(self: SessionLimits): rt.u64;
export declare function announcesSet(self: SessionLimits, value: rt.u64): void;
export declare function liveEdgesGet(self: SessionLimits): rt.u64 | undefined;
export declare function liveEdgesSet(self: SessionLimits, value: rt.u64 | undefined): void;
export { default$ as default };

// SessionStats.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type SessionStats = rt.Handle<"SessionStats">;
export declare function debug(self: SessionStats): string;
export declare function clone(self: SessionStats): SessionStats;
export declare function eq(a: SessionStats, b: SessionStats): boolean;
export declare function default$(): SessionStats;
export declare function rttGet(self: SessionStats): rt.Duration | undefined;
export declare function rttSet(self: SessionStats, value: rt.Duration | undefined): void;
export declare function estimatedSendRateGet(self: SessionStats): BandwidthRate | undefined;
export declare function estimatedSendRateSet(self: SessionStats, value: BandwidthRate | undefined): void;
export declare function bytesSentGet(self: SessionStats): rt.u64 | undefined;
export declare function bytesSentSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function bytesReceivedGet(self: SessionStats): rt.u64 | undefined;
export declare function bytesReceivedSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function bytesLostGet(self: SessionStats): rt.u64 | undefined;
export declare function bytesLostSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function packetsSentGet(self: SessionStats): rt.u64 | undefined;
export declare function packetsSentSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function packetsReceivedGet(self: SessionStats): rt.u64 | undefined;
export declare function packetsReceivedSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function packetsLostGet(self: SessionStats): rt.u64 | undefined;
export declare function packetsLostSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function streamsEvictedGet(self: SessionStats): rt.u64 | undefined;
export declare function streamsEvictedSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function creditStallsGet(self: SessionStats): rt.u64 | undefined;
export declare function creditStallsSet(self: SessionStats, value: rt.u64 | undefined): void;
export declare function creditStalledGet(self: SessionStats): rt.Duration | undefined;
export declare function creditStalledSet(self: SessionStats, value: rt.Duration | undefined): void;
export declare function ageGet(self: SessionStats): rt.Duration | undefined;
export declare function ageSet(self: SessionStats, value: rt.Duration | undefined): void;
export declare function datagramsUnroutedGet(self: SessionStats): rt.u64 | undefined;
export declare function datagramsUnroutedSet(self: SessionStats, value: rt.u64 | undefined): void;
export { default$ as default };

// SetupRole.ts
export type SetupRole = "Publisher" | "Subscriber";
export declare function toString(self: SetupRole): string;
export declare function debug(self: SetupRole): string;
export declare function asStr(self: SetupRole): string;

// SetupToken.ts
import * as rt from "./rt.ts";
export type SetupToken = {
    kind: rt.u64;
    value: Uint8Array;
};
export declare function debug(self: SetupToken): string;
export declare function eq(a: SetupToken, b: SetupToken): boolean;

// StatsActivity.ts
import * as rt from "./rt.ts";
export type StatsActivity = rt.Opaque<"StatsActivity">;
export declare function debug(self: StatsActivity): string;
export declare function eq(a: StatsActivity, b: StatsActivity): boolean;
export declare function default$(): StatsActivity;
export declare function idleGet(self: StatsActivity): rt.u64;
export declare function idleSet(self: StatsActivity, value: rt.u64): StatsActivity;
export declare function activeGet(self: StatsActivity): rt.u64;
export declare function activeSet(self: StatsActivity, value: rt.u64): StatsActivity;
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
export type StatsBill = rt.Handle<"StatsBill">;
export declare function debug(self: StatsBill): string;
export declare function clone(self: StatsBill): StatsBill;
export declare function default$(): StatsBill;
export declare function deliver(self: StatsBill, bytes: rt.u64): void;
export { default$ as default };

// StatsConfig.ts
import * as rt from "./rt.ts";
import type { Prefix } from "./Prefix.ts";
import type { Prefixes } from "./Prefixes.ts";
export type StatsConfig = rt.Handle<"StatsConfig">;
export declare function debug(self: StatsConfig): string;
export declare function clone(self: StatsConfig): StatsConfig;
export declare function default$(): StatsConfig;
export declare function excludeGet(self: StatsConfig): Prefixes;
export declare function excludeSet(self: StatsConfig, value: Prefixes): void;
export declare function excludeRootedGet(self: StatsConfig): Prefixes;
export declare function excludeRootedSet(self: StatsConfig, value: Prefixes): void;
export declare function new$(): StatsConfig;
export declare function withExclude(self: StatsConfig, prefix: Prefix): StatsConfig;
export declare function withExcludeRooted(self: StatsConfig, prefix: Prefix): StatsConfig;
export { default$ as default, new$ as new };

// StatsContent.ts
import * as rt from "./rt.ts";
export type StatsContent = rt.Opaque<"StatsContent">;
export declare function debug(self: StatsContent): string;
export declare function eq(a: StatsContent, b: StatsContent): boolean;
export declare function default$(): StatsContent;
export declare function bytesGet(self: StatsContent): rt.u64;
export declare function bytesSet(self: StatsContent, value: rt.u64): StatsContent;
export declare function framesGet(self: StatsContent): rt.u64;
export declare function framesSet(self: StatsContent, value: rt.u64): StatsContent;
export declare function groupsGet(self: StatsContent): rt.u64;
export declare function groupsSet(self: StatsContent, value: rt.u64): StatsContent;
export { default$ as default };

// StatsFailure.ts
export type StatsFailure = "IdleTimeout" | "Transport" | "Application" | "Expired";
export declare function debug(self: StatsFailure): string;
export declare function ALL(): StatsFailure[];
export declare function asStr(self: StatsFailure): string;

// StatsFailures.ts
import * as rt from "./rt.ts";
import type { StatsFailure } from "./StatsFailure.ts";
export type StatsFailures = rt.Opaque<"StatsFailures">;
export declare function debug(self: StatsFailures): string;
export declare function eq(a: StatsFailures, b: StatsFailures): boolean;
export declare function default$(): StatsFailures;
export declare function idleTimeoutGet(self: StatsFailures): rt.u64;
export declare function idleTimeoutSet(self: StatsFailures, value: rt.u64): StatsFailures;
export declare function transportGet(self: StatsFailures): rt.u64;
export declare function transportSet(self: StatsFailures, value: rt.u64): StatsFailures;
export declare function applicationGet(self: StatsFailures): rt.u64;
export declare function applicationSet(self: StatsFailures, value: rt.u64): StatsFailures;
export declare function expiredGet(self: StatsFailures): rt.u64;
export declare function expiredSet(self: StatsFailures, value: rt.u64): StatsFailures;
export declare function count(self: StatsFailures, kind: StatsFailure): rt.u64;
export declare function add(self: StatsFailures, other: StatsFailures): StatsFailures;
export declare function regressed(self: StatsFailures, previous: StatsFailures): boolean;
export { default$ as default };

// StatsHandle.ts
import * as rt from "./rt.ts";
import type { StatsRefusal } from "./StatsRefusal.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { StatsSessionInfo } from "./StatsSessionInfo.ts";
export type StatsHandle = rt.Handle<"StatsHandle">;
export declare function clone(self: StatsHandle): StatsHandle;
export declare function default$(): StatsHandle;
export declare function refuse(self: StatsHandle, refusal: StatsRefusal): void;
export declare function session(self: StatsHandle, session: StatsSessionInfo): StatsSession;
export declare function request(self: StatsHandle, request: StatsSessionInfo): StatsSession;
export { default$ as default };

// StatsMessage.ts
export type StatsMessage = "Session" | "Announce" | "TrackInfo" | "Subscribe" | "Fetch" | "Probe" | "Auth" | "Goaway" | "Other";
export declare function debug(self: StatsMessage): string;
export declare function asStr(self: StatsMessage): string;

// StatsPresence.ts
import * as rt from "./rt.ts";
import type { StatsFailures } from "./StatsFailures.ts";
import type { StatsRefusals } from "./StatsRefusals.ts";
import type { StatsRoutes } from "./StatsRoutes.ts";
export type StatsPresence = rt.Opaque<"StatsPresence">;
export declare function debug(self: StatsPresence): string;
export declare function eq(a: StatsPresence, b: StatsPresence): boolean;
export declare function default$(): StatsPresence;
export declare function sessionsRefusedGet(self: StatsPresence): StatsRefusals;
export declare function sessionsRefusedSet(self: StatsPresence, value: StatsRefusals): StatsPresence;
export declare function sessionsFailedGet(self: StatsPresence): StatsFailures;
export declare function sessionsFailedSet(self: StatsPresence, value: StatsFailures): StatsPresence;
export declare function requestsGet(self: StatsPresence): rt.u64;
export declare function requestsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function sessionsStartedGet(self: StatsPresence): rt.u64;
export declare function sessionsStartedSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function sessionsEndedGet(self: StatsPresence): rt.u64;
export declare function sessionsEndedSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function sentBytesGet(self: StatsPresence): rt.u64;
export declare function sentBytesSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function receivedBytesGet(self: StatsPresence): rt.u64;
export declare function receivedBytesSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function announcesPeakGet(self: StatsPresence): rt.u64;
export declare function announcesPeakSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function subscriptionsPeakGet(self: StatsPresence): rt.u64;
export declare function subscriptionsPeakSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function wireTxGet(self: StatsPresence): rt.u64;
export declare function wireTxSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function wireRxGet(self: StatsPresence): rt.u64;
export declare function wireRxSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function wireLostGet(self: StatsPresence): rt.u64;
export declare function wireLostSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function creditStallsGet(self: StatsPresence): rt.u64;
export declare function creditStallsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function creditStalledUsGet(self: StatsPresence): rt.u64;
export declare function creditStalledUsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function creditHeldReadersUsGet(self: StatsPresence): rt.u64;
export declare function creditHeldReadersUsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function creditHeldEvictedUsGet(self: StatsPresence): rt.u64;
export declare function creditHeldEvictedUsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function cwndBlockedUsGet(self: StatsPresence): rt.u64;
export declare function cwndBlockedUsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function pacingBlockedUsGet(self: StatsPresence): rt.u64;
export declare function pacingBlockedUsSet(self: StatsPresence, value: rt.u64): StatsPresence;
export declare function routesGet(self: StatsPresence): StatsRoutes;
export declare function routesSet(self: StatsPresence, value: StatsRoutes): StatsPresence;
export declare function rebaseWire(self: StatsPresence, start: StatsPresence): StatsPresence;
export declare function add(self: StatsPresence, other: StatsPresence): StatsPresence;
export declare function active(self: StatsPresence): rt.u64;
export { default$ as default };

// StatsRefusal.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
import type { StatsRefusalKind } from "./StatsRefusalKind.ts";
export type StatsRefusal = rt.Handle<"StatsRefusal">;
export declare function debug(self: StatsRefusal): string;
export declare function clone(self: StatsRefusal): StatsRefusal;
export declare function labelGet(self: StatsRefusal): Path;
export declare function labelSet(self: StatsRefusal, value: Path): void;
export declare function reasonGet(self: StatsRefusal): StatsRefusalKind;
export declare function reasonSet(self: StatsRefusal, value: StatsRefusalKind): void;
export declare function new$(label: Path, reason: StatsRefusalKind): StatsRefusal;
export { new$ as new };

// StatsRefusalKind.ts
export type StatsRefusalKind = "Refused" | "Unavailable" | "Request" | "Forbidden" | "Membership" | "Expired";
export declare function debug(self: StatsRefusalKind): string;
export declare function ALL(): StatsRefusalKind[];
export declare function asStr(self: StatsRefusalKind): string;

// StatsRefusals.ts
import * as rt from "./rt.ts";
import type { StatsRefusalKind } from "./StatsRefusalKind.ts";
export type StatsRefusals = rt.Opaque<"StatsRefusals">;
export declare function debug(self: StatsRefusals): string;
export declare function eq(a: StatsRefusals, b: StatsRefusals): boolean;
export declare function default$(): StatsRefusals;
export declare function refusedGet(self: StatsRefusals): rt.u64;
export declare function refusedSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function unavailableGet(self: StatsRefusals): rt.u64;
export declare function unavailableSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function requestGet(self: StatsRefusals): rt.u64;
export declare function requestSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function forbiddenGet(self: StatsRefusals): rt.u64;
export declare function forbiddenSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function membershipGet(self: StatsRefusals): rt.u64;
export declare function membershipSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function expiredGet(self: StatsRefusals): rt.u64;
export declare function expiredSet(self: StatsRefusals, value: rt.u64): StatsRefusals;
export declare function count(self: StatsRefusals, kind: StatsRefusalKind): rt.u64;
export declare function add(self: StatsRefusals, other: StatsRefusals): StatsRefusals;
export declare function regressed(self: StatsRefusals, previous: StatsRefusals): boolean;
export { default$ as default };

// StatsRegistry.ts
import * as rt from "./rt.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { StatsConfig } from "./StatsConfig.ts";
import type { StatsHandle } from "./StatsHandle.ts";
import type { StatsReport } from "./StatsReport.ts";
import type { StatsSnapshot } from "./StatsSnapshot.ts";
import type { StatsTier } from "./StatsTier.ts";
export type StatsRegistry = rt.Handle<"StatsRegistry">;
export declare function clone(self: StatsRegistry): StatsRegistry;
export declare function default$(): StatsRegistry;
export declare function new$(config: StatsConfig): StatsRegistry;
export declare function disabled(): StatsRegistry;
export declare function isEnabled(self: StatsRegistry): boolean;
export declare function tier(self: StatsRegistry, tier: StatsTier): StatsHandle;
export declare function snapshot(self: StatsRegistry): StatsSnapshot;
export declare function report(self: StatsRegistry, report: StatsReport, now: ClockInstant): void;
export { default$ as default, new$ as new };

// StatsReport.ts
import * as rt from "./rt.ts";
import type { StatsSessionEntry } from "./StatsSessionEntry.ts";
import type { StatsTrafficEntry } from "./StatsTrafficEntry.ts";
export type StatsReport = rt.Handle<"StatsReport">;
export declare function debug(self: StatsReport): string;
export declare function clone(self: StatsReport): StatsReport;
export declare function default$(): StatsReport;
export declare function trafficGet(self: StatsReport): StatsTrafficEntry[];
export declare function trafficSet(self: StatsReport, value: StatsTrafficEntry[]): void;
export declare function sessionsGet(self: StatsReport): StatsSessionEntry[];
export declare function sessionsSet(self: StatsReport, value: StatsSessionEntry[]): void;
export { default$ as default };

// StatsRole.ts
export type StatsRole = "Publisher" | "Subscriber";
export declare function debug(self: StatsRole): string;
export declare function asStr(self: StatsRole): string;

// StatsRouteClose.ts
export type StatsRouteClose = "Stalled" | "Overrun" | "Malformed" | "Role" | "Unasked" | "Other";
export declare function debug(self: StatsRouteClose): string;
export declare function ALL(): StatsRouteClose[];
export declare function asStr(self: StatsRouteClose): string;

// StatsRouteCloses.ts
import * as rt from "./rt.ts";
import type { StatsRouteClose } from "./StatsRouteClose.ts";
export type StatsRouteCloses = rt.Opaque<"StatsRouteCloses">;
export declare function debug(self: StatsRouteCloses): string;
export declare function eq(a: StatsRouteCloses, b: StatsRouteCloses): boolean;
export declare function default$(): StatsRouteCloses;
export declare function stalledGet(self: StatsRouteCloses): rt.u64;
export declare function stalledSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function overrunGet(self: StatsRouteCloses): rt.u64;
export declare function overrunSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function malformedGet(self: StatsRouteCloses): rt.u64;
export declare function malformedSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function roleGet(self: StatsRouteCloses): rt.u64;
export declare function roleSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function unaskedGet(self: StatsRouteCloses): rt.u64;
export declare function unaskedSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function otherGet(self: StatsRouteCloses): rt.u64;
export declare function otherSet(self: StatsRouteCloses, value: rt.u64): StatsRouteCloses;
export declare function count(self: StatsRouteCloses, kind: StatsRouteClose): rt.u64;
export declare function total(self: StatsRouteCloses): rt.u64;
export declare function add(self: StatsRouteCloses, other: StatsRouteCloses): StatsRouteCloses;
export declare function regressed(self: StatsRouteCloses, previous: StatsRouteCloses): boolean;
export { default$ as default };

// StatsRouteRefusal.ts
export type StatsRouteRefusal = "Path" | "Scope" | "Looped";
export declare function debug(self: StatsRouteRefusal): string;
export declare function ALL(): StatsRouteRefusal[];
export declare function asStr(self: StatsRouteRefusal): string;

// StatsRouteRefusals.ts
import * as rt from "./rt.ts";
import type { StatsRouteRefusal } from "./StatsRouteRefusal.ts";
export type StatsRouteRefusals = rt.Opaque<"StatsRouteRefusals">;
export declare function debug(self: StatsRouteRefusals): string;
export declare function eq(a: StatsRouteRefusals, b: StatsRouteRefusals): boolean;
export declare function default$(): StatsRouteRefusals;
export declare function pathGet(self: StatsRouteRefusals): rt.u64;
export declare function pathSet(self: StatsRouteRefusals, value: rt.u64): StatsRouteRefusals;
export declare function scopeGet(self: StatsRouteRefusals): rt.u64;
export declare function scopeSet(self: StatsRouteRefusals, value: rt.u64): StatsRouteRefusals;
export declare function loopedGet(self: StatsRouteRefusals): rt.u64;
export declare function loopedSet(self: StatsRouteRefusals, value: rt.u64): StatsRouteRefusals;
export declare function count(self: StatsRouteRefusals, kind: StatsRouteRefusal): rt.u64;
export declare function total(self: StatsRouteRefusals): rt.u64;
export declare function add(self: StatsRouteRefusals, other: StatsRouteRefusals): StatsRouteRefusals;
export declare function regressed(self: StatsRouteRefusals, previous: StatsRouteRefusals): boolean;
export { default$ as default };

// StatsRoutes.ts
import * as rt from "./rt.ts";
import type { StatsRouteCloses } from "./StatsRouteCloses.ts";
import type { StatsRouteRefusals } from "./StatsRouteRefusals.ts";
import type { StatsWithdrawals } from "./StatsWithdrawals.ts";
export type StatsRoutes = rt.Opaque<"StatsRoutes">;
export declare function debug(self: StatsRoutes): string;
export declare function eq(a: StatsRoutes, b: StatsRoutes): boolean;
export declare function default$(): StatsRoutes;
export declare function changedGet(self: StatsRoutes): rt.u64;
export declare function changedSet(self: StatsRoutes, value: rt.u64): StatsRoutes;
export declare function rewrittenGet(self: StatsRoutes): rt.u64;
export declare function rewrittenSet(self: StatsRoutes, value: rt.u64): StatsRoutes;
export declare function sentGet(self: StatsRoutes): StatsWithdrawals;
export declare function sentSet(self: StatsRoutes, value: StatsWithdrawals): StatsRoutes;
export declare function receivedGet(self: StatsRoutes): StatsWithdrawals;
export declare function receivedSet(self: StatsRoutes, value: StatsWithdrawals): StatsRoutes;
export declare function refusedGet(self: StatsRoutes): StatsRouteRefusals;
export declare function refusedSet(self: StatsRoutes, value: StatsRouteRefusals): StatsRoutes;
export declare function closedGet(self: StatsRoutes): StatsRouteCloses;
export declare function closedSet(self: StatsRoutes, value: StatsRouteCloses): StatsRoutes;
export declare function add(self: StatsRoutes, other: StatsRoutes): StatsRoutes;
export declare function regressed(self: StatsRoutes, previous: StatsRoutes): boolean;
export { default$ as default };

// StatsSession.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsWire } from "./StatsWire.ts";
import type { TransportWire } from "./TransportWire.ts";
export type StatsSession = rt.Handle<"StatsSession">;
export declare function clone(self: StatsSession): StatsSession;
export declare function default$(): StatsSession;
export declare function wire(self: StatsSession, counters: TransportWire): StatsWire;
export declare function retag(self: StatsSession, tier: StatsTier, label: Path): void;
export { default$ as default };

// StatsSessionEntry.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { StatsTier } from "./StatsTier.ts";
export type StatsSessionEntry = rt.Handle<"StatsSessionEntry">;
export declare function debug(self: StatsSessionEntry): string;
export declare function clone(self: StatsSessionEntry): StatsSessionEntry;
export declare function tierGet(self: StatsSessionEntry): StatsTier;
export declare function tierSet(self: StatsSessionEntry, value: StatsTier): void;
export declare function rootGet(self: StatsSessionEntry): Path;
export declare function rootSet(self: StatsSessionEntry, value: Path): void;
export declare function labelGet(self: StatsSessionEntry): Path;
export declare function labelSet(self: StatsSessionEntry, value: Path): void;
export declare function presenceGet(self: StatsSessionEntry): StatsPresence;
export declare function presenceSet(self: StatsSessionEntry, value: StatsPresence): void;
export declare function closedGet(self: StatsSessionEntry): boolean;
export declare function closedSet(self: StatsSessionEntry, value: boolean): void;

// StatsSessionInfo.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
export type StatsSessionInfo = rt.Handle<"StatsSessionInfo">;
export declare function debug(self: StatsSessionInfo): string;
export declare function clone(self: StatsSessionInfo): StatsSessionInfo;
export declare function labelGet(self: StatsSessionInfo): Path;
export declare function labelSet(self: StatsSessionInfo, value: Path): void;
export declare function rootGet(self: StatsSessionInfo): Path;
export declare function rootSet(self: StatsSessionInfo, value: Path): void;
export declare function new$(label: Path): StatsSessionInfo;
export declare function withRoot(self: StatsSessionInfo, root: Path): StatsSessionInfo;
export { new$ as new };

// StatsSnapshot.ts
import * as rt from "./rt.ts";
import type { StatsActivity } from "./StatsActivity.ts";
import type { StatsMessage } from "./StatsMessage.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { StatsRole } from "./StatsRole.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsTotals } from "./StatsTotals.ts";
import type { StatsTraffic } from "./StatsTraffic.ts";
export type StatsSnapshot = rt.Handle<"StatsSnapshot">;
export declare function debug(self: StatsSnapshot): string;
export declare function clone(self: StatsSnapshot): StatsSnapshot;
export declare function eq(a: StatsSnapshot, b: StatsSnapshot): boolean;
export declare function default$(): StatsSnapshot;
export declare function control(self: StatsSnapshot): ([StatsTier, StatsMessage, StatsTotals])[];
export declare function traffic(self: StatsSnapshot): ([StatsTier, StatsRole, StatsTraffic])[];
export declare function sessions(self: StatsSnapshot): ([StatsTier, StatsPresence])[];
export declare function activity(self: StatsSnapshot): ([StatsTier, StatsActivity])[];
export { default$ as default };

// StatsTier.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
export type StatsTier = rt.Handle<"StatsTier">;
export declare function toString(self: StatsTier): string;
export declare function debug(self: StatsTier): string;
export declare function clone(self: StatsTier): StatsTier;
export declare function eq(a: StatsTier, b: StatsTier): boolean;
export declare function hash(self: StatsTier): rt.u64;
export declare function default$(): StatsTier;
export declare function new$(label: Path): StatsTier;
export declare function label(self: StatsTier): Path;
export declare function asStr(self: StatsTier): string;
export { default$ as default, new$ as new };

// StatsTotals.ts
import * as rt from "./rt.ts";
export type StatsTotals = rt.Opaque<"StatsTotals">;
export declare function debug(self: StatsTotals): string;
export declare function eq(a: StatsTotals, b: StatsTotals): boolean;
export declare function default$(): StatsTotals;
export declare function txGet(self: StatsTotals): rt.u64;
export declare function txSet(self: StatsTotals, value: rt.u64): StatsTotals;
export declare function rxGet(self: StatsTotals): rt.u64;
export declare function rxSet(self: StatsTotals, value: rt.u64): StatsTotals;
export declare function txMessagesGet(self: StatsTotals): rt.u64;
export declare function txMessagesSet(self: StatsTotals, value: rt.u64): StatsTotals;
export declare function rxMessagesGet(self: StatsTotals): rt.u64;
export declare function rxMessagesSet(self: StatsTotals, value: rt.u64): StatsTotals;
export { default$ as default };

// StatsTraffic.ts
import * as rt from "./rt.ts";
import type { StatsContent } from "./StatsContent.ts";
export type StatsTraffic = rt.Opaque<"StatsTraffic">;
export declare function debug(self: StatsTraffic): string;
export declare function eq(a: StatsTraffic, b: StatsTraffic): boolean;
export declare function default$(): StatsTraffic;
export declare function announcesStartedGet(self: StatsTraffic): rt.u64;
export declare function announcesStartedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function announcesEndedGet(self: StatsTraffic): rt.u64;
export declare function announcesEndedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function announcedBytesGet(self: StatsTraffic): rt.u64;
export declare function announcedBytesSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function broadcastsStartedGet(self: StatsTraffic): rt.u64;
export declare function broadcastsStartedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function broadcastsEndedGet(self: StatsTraffic): rt.u64;
export declare function broadcastsEndedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function subscriptionsStartedGet(self: StatsTraffic): rt.u64;
export declare function subscriptionsStartedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function subscriptionsEndedGet(self: StatsTraffic): rt.u64;
export declare function subscriptionsEndedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function fetchesGet(self: StatsTraffic): rt.u64;
export declare function fetchesSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function bytesGet(self: StatsTraffic): rt.u64;
export declare function bytesSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function framesGet(self: StatsTraffic): rt.u64;
export declare function framesSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function groupsGet(self: StatsTraffic): rt.u64;
export declare function groupsSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function datagramsGet(self: StatsTraffic): rt.u64;
export declare function datagramsSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function inflatedGet(self: StatsTraffic): rt.u64;
export declare function inflatedSet(self: StatsTraffic, value: rt.u64): StatsTraffic;
export declare function staleGet(self: StatsTraffic): StatsContent;
export declare function staleSet(self: StatsTraffic, value: StatsContent): StatsTraffic;
export declare function add(self: StatsTraffic, other: StatsTraffic): StatsTraffic;
export declare function activeBroadcasts(self: StatsTraffic): rt.u64;
export declare function activeSubscriptions(self: StatsTraffic): rt.u64;
export declare function isIdle(self: StatsTraffic): boolean;
export { default$ as default };

// StatsTrafficEntry.ts
import * as rt from "./rt.ts";
import type { Path } from "./Path.ts";
import type { StatsAnnounced } from "./StatsAnnounced.ts";
import type { StatsTier } from "./StatsTier.ts";
import type { StatsTraffic } from "./StatsTraffic.ts";
export type StatsTrafficEntry = rt.Handle<"StatsTrafficEntry">;
export declare function debug(self: StatsTrafficEntry): string;
export declare function clone(self: StatsTrafficEntry): StatsTrafficEntry;
export declare function pathGet(self: StatsTrafficEntry): Path;
export declare function pathSet(self: StatsTrafficEntry, value: Path): void;
export declare function tierGet(self: StatsTrafficEntry): StatsTier;
export declare function tierSet(self: StatsTrafficEntry, value: StatsTier): void;
export declare function publisherGet(self: StatsTrafficEntry): StatsTraffic;
export declare function publisherSet(self: StatsTrafficEntry, value: StatsTraffic): void;
export declare function subscriberGet(self: StatsTrafficEntry): StatsTraffic;
export declare function subscriberSet(self: StatsTrafficEntry, value: StatsTraffic): void;
export declare function announcedGet(self: StatsTrafficEntry): StatsAnnounced;
export declare function announcedSet(self: StatsTrafficEntry, value: StatsAnnounced): void;
export declare function closedGet(self: StatsTrafficEntry): boolean;
export declare function closedSet(self: StatsTrafficEntry, value: boolean): void;

// StatsWire.ts
import * as rt from "./rt.ts";
export type StatsWire = rt.Handle<"StatsWire">;
export declare function default$(): StatsWire;
export { default$ as default };

// StatsWithdrawal.ts
export type StatsWithdrawal = "Dead" | "Drain";
export declare function debug(self: StatsWithdrawal): string;
export declare function ALL(): StatsWithdrawal[];
export declare function asStr(self: StatsWithdrawal): string;

// StatsWithdrawals.ts
import * as rt from "./rt.ts";
import type { StatsWithdrawal } from "./StatsWithdrawal.ts";
export type StatsWithdrawals = rt.Opaque<"StatsWithdrawals">;
export declare function debug(self: StatsWithdrawals): string;
export declare function eq(a: StatsWithdrawals, b: StatsWithdrawals): boolean;
export declare function default$(): StatsWithdrawals;
export declare function deadGet(self: StatsWithdrawals): rt.u64;
export declare function deadSet(self: StatsWithdrawals, value: rt.u64): StatsWithdrawals;
export declare function drainGet(self: StatsWithdrawals): rt.u64;
export declare function drainSet(self: StatsWithdrawals, value: rt.u64): StatsWithdrawals;
export declare function count(self: StatsWithdrawals, kind: StatsWithdrawal): rt.u64;
export declare function total(self: StatsWithdrawals): rt.u64;
export declare function add(self: StatsWithdrawals, other: StatsWithdrawals): StatsWithdrawals;
export declare function regressed(self: StatsWithdrawals, previous: StatsWithdrawals): boolean;
export { default$ as default };

// StreamError.ts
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
export declare function toCode(self: StreamError): number;
export declare function fromCode(code: number): StreamError;

// TimeOverflow.ts
import * as rt from "./rt.ts";
export type TimeOverflow = rt.Opaque<"TimeOverflow">;
export declare function toString(self: TimeOverflow): string;
export declare function debug(self: TimeOverflow): string;
export declare function eq(a: TimeOverflow, b: TimeOverflow): boolean;

// Timescale.ts
import * as rt from "./rt.ts";
import type { TimeOverflow } from "./TimeOverflow.ts";
export type Timescale = rt.Opaque<"Timescale">;
export declare function toString(self: Timescale): string;
export declare function debug(self: Timescale): string;
export declare function eq(a: Timescale, b: Timescale): boolean;
export declare function hash(self: Timescale): rt.u64;
export declare function partialCmp(a: Timescale, b: Timescale): number | undefined;
export declare function cmp(a: Timescale, b: Timescale): number;
export declare function SECOND(): Timescale;
export declare function MILLI(): Timescale;
export declare function MICRO(): Timescale;
export declare function NANO(): Timescale;
export declare function new$(unitsPerSecond: rt.u64): rt.Result<Timescale, TimeOverflow>;
export declare function asU64(self: Timescale): rt.u64;
export { new$ as new };

// Timestamp.ts
import * as rt from "./rt.ts";
import type { TimeOverflow } from "./TimeOverflow.ts";
import type { Timescale } from "./Timescale.ts";
export type Timestamp = rt.Opaque<"Timestamp">;
export declare function debug(self: Timestamp): string;
export declare function eq(a: Timestamp, b: Timestamp): boolean;
export declare function hash(self: Timestamp): rt.u64;
export declare function partialCmp(a: Timestamp, b: Timestamp): number | undefined;
export declare function ZERO(): Timestamp;
export declare function new$(value: rt.u64, scale: Timescale): rt.Result<Timestamp, TimeOverflow>;
export declare function unscaled(key: rt.u64): Timestamp;
export declare function fromScale(value: rt.u64, unitsPerSecond: rt.u64): rt.Result<Timestamp, TimeOverflow>;
export declare function fromSecs(seconds: rt.u64): rt.Result<Timestamp, TimeOverflow>;
export declare function fromMillis(millis: rt.u64): rt.Result<Timestamp, TimeOverflow>;
export declare function fromMicros(micros: rt.u64): rt.Result<Timestamp, TimeOverflow>;
export declare function fromNanos(nanos: rt.u64): rt.Result<Timestamp, TimeOverflow>;
export declare function value(self: Timestamp): rt.u64;
export declare function scale(self: Timestamp): Timescale | undefined;
export declare function isZero(self: Timestamp): boolean;
export declare function convert(self: Timestamp, newScale: Timescale): rt.Result<Timestamp, TimeOverflow>;
export declare function asScale(self: Timestamp, target: Timescale): rt.Result<rt.u128, TimeOverflow>;
export declare function asSecs(self: Timestamp): rt.Result<rt.u64, TimeOverflow>;
export declare function asMillis(self: Timestamp): rt.Result<rt.u128, TimeOverflow>;
export declare function asMicros(self: Timestamp): rt.Result<rt.u128, TimeOverflow>;
export declare function asNanos(self: Timestamp): rt.Result<rt.u128, TimeOverflow>;
export declare function checkedAdd(self: Timestamp, rhs: Timestamp): rt.Result<Timestamp, TimeOverflow>;
export declare function checkedSub(self: Timestamp, rhs: Timestamp): rt.Result<Timestamp, TimeOverflow>;
export { new$ as new };

// TokioBackoff.ts
import * as rt from "./rt.ts";
import type { MoqTokioCliBound } from "./MoqTokioCliBound.ts";
import type { TokioDuration } from "./TokioDuration.ts";
export type TokioBackoff = rt.Handle<"TokioBackoff">;
export declare function debug(self: TokioBackoff): string;
export declare function clone(self: TokioBackoff): TokioBackoff;
export declare function default$(): TokioBackoff;
export declare function initialGet(self: TokioBackoff): TokioDuration | undefined;
export declare function initialSet(self: TokioBackoff, value: TokioDuration | undefined): void;
export declare function multiplierGet(self: TokioBackoff): number;
export declare function multiplierSet(self: TokioBackoff, value: number): void;
export declare function maxGet(self: TokioBackoff): MoqTokioCliBound | undefined;
export declare function maxSet(self: TokioBackoff, value: MoqTokioCliBound | undefined): void;
export declare function healthyGet(self: TokioBackoff): TokioDuration | undefined;
export declare function healthySet(self: TokioBackoff, value: TokioDuration | undefined): void;
export declare function timeoutGet(self: TokioBackoff): MoqTokioCliBound | undefined;
export declare function timeoutSet(self: TokioBackoff, value: MoqTokioCliBound | undefined): void;
export declare function initial(self: TokioBackoff): rt.Duration;
export declare function max(self: TokioBackoff): rt.Duration | undefined;
export declare function timeout(self: TokioBackoff): rt.Duration | undefined;
export { default$ as default };

// TokioClient.ts
import * as rt from "./rt.ts";
import type { AuthToken } from "./AuthToken.ts";
import type { MoqTokioAddrs } from "./MoqTokioAddrs.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginCost } from "./OriginCost.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { ReconnectDialsError } from "./ReconnectDialsError.ts";
import type { SessionLimits } from "./SessionLimits.ts";
import type { SetupToken } from "./SetupToken.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { TokioClientConfig } from "./TokioClientConfig.ts";
import type { TokioConnecting } from "./TokioConnecting.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioRestart } from "./TokioRestart.ts";
export type TokioClient = rt.Handle<"TokioClient">;
export declare function clone(self: TokioClient): TokioClient;
export declare function new$(config: TokioClientConfig): rt.Result<TokioClient, TokioError>;
export declare function withPublisherProducer(self: TokioClient, publish: OriginProducer): TokioClient;
export declare function withPublisherConsumer(self: TokioClient, publish: OriginConsumer): TokioClient;
export declare function withSubscriber(self: TokioClient, subscribe: OriginProducer): TokioClient;
export declare function withLimits(self: TokioClient, limits: SessionLimits): TokioClient;
export declare function withStats(self: TokioClient, stats: StatsSession): TokioClient;
export declare function withCost(self: TokioClient, cost: OriginCost): TokioClient;
export declare function withPeerNode(self: TokioClient, node: rt.u64): TokioClient;
export declare function withToken(self: TokioClient, token: SetupToken): TokioClient;
export declare function withTokens(self: TokioClient, tokens: AuthToken[]): TokioClient;
export declare function withDials(self: TokioClient, dials: ReconnectDialsError): TokioClient;
export declare function withReconnect(self: TokioClient, reconnect: boolean): TokioClient;
export declare function withRestart(self: TokioClient, restart: TokioRestart): TokioClient;
export declare function connect(self: TokioClient, addrs: MoqTokioAddrs): TokioConnecting;
export declare function close(self: TokioClient): rt.Call<void>;
export declare function publish(self: TokioClient, origin: OriginConsumer): TokioConnecting | undefined;
export declare function consume(self: TokioClient, origin: OriginProducer): TokioConnecting | undefined;
export { new$ as new };

// TokioClientConfig.ts
import * as rt from "./rt.ts";
import type { TokioClient } from "./TokioClient.ts";
import type { TokioConnectConfig } from "./TokioConnectConfig.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioQuicConfig } from "./TokioQuicConfig.ts";
export type TokioClientConfig = rt.Handle<"TokioClientConfig">;
export declare function debug(self: TokioClientConfig): string;
export declare function clone(self: TokioClientConfig): TokioClientConfig;
export declare function default$(): TokioClientConfig;
export declare function connectGet(self: TokioClientConfig): TokioConnectConfig;
export declare function connectSet(self: TokioClientConfig, value: TokioConnectConfig): void;
export declare function quicGet(self: TokioClientConfig): TokioQuicConfig;
export declare function quicSet(self: TokioClientConfig, value: TokioQuicConfig): void;
export declare function init(self: TokioClientConfig): rt.Result<TokioClient, TokioError>;
export { default$ as default };

// TokioConnectConfig.ts
import * as rt from "./rt.ts";
import type { AuthToken } from "./AuthToken.ts";
import type { MoqTokioCliBound } from "./MoqTokioCliBound.ts";
import type { MoqTokioCliDeprecated } from "./MoqTokioCliDeprecated.ts";
import type { MoqTokioConnectResolved } from "./MoqTokioConnectResolved.ts";
import type { MoqTokioConnectionHandover } from "./MoqTokioConnectionHandover.ts";
import type { MoqTokioWebsocketConfig } from "./MoqTokioWebsocketConfig.ts";
import type { TokioBackoff } from "./TokioBackoff.ts";
import type { TokioClient } from "./TokioClient.ts";
import type { TokioDuration } from "./TokioDuration.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioQuicConfig } from "./TokioQuicConfig.ts";
import type { TokioTlsConnect } from "./TokioTlsConnect.ts";
import type { Url } from "./Url.ts";
import type { Version } from "./Version.ts";
import type { Versions } from "./Versions.ts";
export type TokioConnectConfig = rt.Handle<"TokioConnectConfig">;
export declare function debug(self: TokioConnectConfig): string;
export declare function clone(self: TokioConnectConfig): TokioConnectConfig;
export declare function default$(): TokioConnectConfig;
export declare function urlGet(self: TokioConnectConfig): Url | undefined;
export declare function urlSet(self: TokioConnectConfig, value: Url | undefined): void;
export declare function tokensGet(self: TokioConnectConfig): AuthToken[];
export declare function tokensSet(self: TokioConnectConfig, value: AuthToken[]): void;
export declare function bindGet(self: TokioConnectConfig): rt.SocketAddr | undefined;
export declare function bindSet(self: TokioConnectConfig, value: rt.SocketAddr | undefined): void;
export declare function raceGet(self: TokioConnectConfig): TokioDuration | undefined;
export declare function raceSet(self: TokioConnectConfig, value: TokioDuration | undefined): void;
export declare function resolutionDelayGet(self: TokioConnectConfig): TokioDuration | undefined;
export declare function resolutionDelaySet(self: TokioConnectConfig, value: TokioDuration | undefined): void;
export declare function timeoutGet(self: TokioConnectConfig): MoqTokioCliBound | undefined;
export declare function timeoutSet(self: TokioConnectConfig, value: MoqTokioCliBound | undefined): void;
export declare function versionGet(self: TokioConnectConfig): Version[];
export declare function versionSet(self: TokioConnectConfig, value: Version[]): void;
export declare function implementationGet(self: TokioConnectConfig): string | undefined;
export declare function implementationSet(self: TokioConnectConfig, value: string | undefined): void;
export declare function tlsGet(self: TokioConnectConfig): TokioTlsConnect;
export declare function tlsSet(self: TokioConnectConfig, value: TokioTlsConnect): void;
export declare function backoffGet(self: TokioConnectConfig): TokioBackoff;
export declare function backoffSet(self: TokioConnectConfig, value: TokioBackoff): void;
export declare function goawayGet(self: TokioConnectConfig): MoqTokioConnectionHandover;
export declare function goawaySet(self: TokioConnectConfig, value: MoqTokioConnectionHandover): void;
export declare function websocketGet(self: TokioConnectConfig): MoqTokioWebsocketConfig;
export declare function websocketSet(self: TokioConnectConfig, value: MoqTokioWebsocketConfig): void;
export declare function deprecated(self: TokioConnectConfig): MoqTokioCliDeprecated;
export declare function init(self: TokioConnectConfig, quic: TokioQuicConfig): rt.Result<TokioClient, TokioError>;
export declare function versions(self: TokioConnectConfig): Versions;
export declare function resolve(self: TokioConnectConfig): MoqTokioConnectResolved;
export { default$ as default };

// TokioConnectError.ts
export type TokioConnectError = "Unauthorized" | "Forbidden";
export declare function toString(self: TokioConnectError): string;
export declare function debug(self: TokioConnectError): string;
export declare function isAuth(self: TokioConnectError): boolean;

// TokioConnecting.ts
import * as rt from "./rt.ts";
import type { AuthHandle } from "./AuthHandle.ts";
import type { AuthTokens } from "./AuthTokens.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthViewers } from "./BandwidthViewers.ts";
import type { Error_ } from "./Error_.ts";
import type { TokioConnection } from "./TokioConnection.ts";
import type { TokioConnectionMonitor } from "./TokioConnectionMonitor.ts";
import type { TokioError } from "./TokioError.ts";
export type TokioConnecting = rt.Handle<"TokioConnecting">;
export declare function clone(self: TokioConnecting): TokioConnecting;
export declare function pollEstablished(self: TokioConnecting): rt.Call<rt.Result<TokioConnection, TokioError>>;
export declare function abort(self: TokioConnecting, err: Error_): void;
export declare function close(self: TokioConnecting): rt.Call<rt.Result<undefined, TokioError>>;
export declare function monitor(self: TokioConnecting): TokioConnectionMonitor;
export declare function allocator(self: TokioConnecting): BandwidthAllocator;
export declare function sendBandwidth(self: TokioConnecting): BandwidthConsumer;
export declare function recvBandwidth(self: TokioConnecting): BandwidthConsumer;
export declare function viewers(self: TokioConnecting): BandwidthViewers;
export declare function tokens(self: TokioConnecting): AuthTokens;
export declare function auth(self: TokioConnecting): AuthHandle;

// TokioConnection.ts
import * as rt from "./rt.ts";
import type { AuthHandle } from "./AuthHandle.ts";
import type { AuthTokens } from "./AuthTokens.ts";
import type { BandwidthAllocator } from "./BandwidthAllocator.ts";
import type { BandwidthConsumer } from "./BandwidthConsumer.ts";
import type { BandwidthViewers } from "./BandwidthViewers.ts";
import type { Error_ } from "./Error_.ts";
import type { GoawayConsumer } from "./GoawayConsumer.ts";
import type { MoqTokioHold } from "./MoqTokioHold.ts";
import type { TokioConnectionMonitor } from "./TokioConnectionMonitor.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioTransport } from "./TokioTransport.ts";
import type { Version } from "./Version.ts";
export type TokioConnection = rt.Handle<"TokioConnection">;
export declare function debug(self: TokioConnection): string;
export declare function clone(self: TokioConnection): TokioConnection;
export declare function abort(self: TokioConnection, err: Error_): void;
export declare function close(self: TokioConnection): rt.Call<rt.Result<undefined, TokioError>>;
export declare function hold(self: TokioConnection): MoqTokioHold;
export declare function drain(self: TokioConnection, timeout: rt.Duration): rt.Call<rt.Result<undefined, TokioError>>;
export declare function connected(self: TokioConnection): boolean;
export declare function connects(self: TokioConnection): rt.u64;
export declare function version(self: TokioConnection): Version | undefined;
export declare function transport(self: TokioConnection): TokioTransport | undefined;
export declare function draining(self: TokioConnection): GoawayConsumer | undefined;
export declare function sendBandwidth(self: TokioConnection): BandwidthConsumer;
export declare function allocator(self: TokioConnection): BandwidthAllocator;
export declare function recvBandwidth(self: TokioConnection): BandwidthConsumer;
export declare function viewers(self: TokioConnection): BandwidthViewers;
export declare function closed(self: TokioConnection): rt.Call<rt.Result<undefined, TokioError>>;
export declare function auth(self: TokioConnection): AuthHandle;
export declare function tokens(self: TokioConnection): AuthTokens;
export declare function monitor(self: TokioConnection): TokioConnectionMonitor;

// TokioConnectionMonitor.ts
import * as rt from "./rt.ts";
import type { MoqTokioConnectionObservation } from "./MoqTokioConnectionObservation.ts";
import type { MoqTokioConnectionSnapshot } from "./MoqTokioConnectionSnapshot.ts";
import type { SessionStats } from "./SessionStats.ts";
import type { StatsPresence } from "./StatsPresence.ts";
import type { TokioError } from "./TokioError.ts";
export type TokioConnectionMonitor = rt.Handle<"TokioConnectionMonitor">;
export declare function clone(self: TokioConnectionMonitor): TokioConnectionMonitor;
export declare function state(self: TokioConnectionMonitor): MoqTokioConnectionObservation;
export declare function stateChanged(self: TokioConnectionMonitor, after: rt.u64): rt.Call<rt.Result<MoqTokioConnectionObservation, TokioError>>;
export declare function presence(self: TokioConnectionMonitor): StatsPresence;
export declare function pollPresence(self: TokioConnectionMonitor): rt.Call<rt.Result<StatsPresence, TokioError>>;
export declare function presenceChanged(self: TokioConnectionMonitor): rt.Call<rt.Result<StatsPresence, TokioError>>;
export declare function stats(self: TokioConnectionMonitor): SessionStats | undefined;
export declare function failure(self: TokioConnectionMonitor): TokioError | undefined;
export declare function snapshot(self: TokioConnectionMonitor): MoqTokioConnectionSnapshot | undefined;

// TokioDuration.ts
import * as rt from "./rt.ts";
export type TokioDuration = rt.Handle<"TokioDuration">;
export declare function toString(self: TokioDuration): string;
export declare function debug(self: TokioDuration): string;
export declare function clone(self: TokioDuration): TokioDuration;
export declare function eq(a: TokioDuration, b: TokioDuration): boolean;
export declare function hash(self: TokioDuration): rt.u64;
export declare function partialCmp(a: TokioDuration, b: TokioDuration): number | undefined;
export declare function cmp(a: TokioDuration, b: TokioDuration): number;
export declare function default$(): TokioDuration;
export { default$ as default };

// TokioError.ts
import * as rt from "./rt.ts";
import type { TokioConnectError } from "./TokioConnectError.ts";
export type TokioError = rt.Handle<"TokioError">;
export declare function toString(self: TokioError): string;
export declare function debug(self: TokioError): string;
export declare function clone(self: TokioError): TokioError;
export declare function connectError(self: TokioError): TokioConnectError | undefined;
export declare function isAuth(self: TokioError): boolean;
export declare function status(self: TokioError): number | undefined;

// TokioListenBind.ts
import * as rt from "./rt.ts";
import type { IoError } from "./IoError.ts";
export type TokioListenBind = {
    tag: "Addr";
    _0: rt.SocketAddr;
} | {
    tag: "Host";
    _0: string;
    _1: number;
};
export declare function toString(self: TokioListenBind): string;
export declare function debug(self: TokioListenBind): string;
export declare function eq(a: TokioListenBind, b: TokioListenBind): boolean;
export declare function resolve(self: TokioListenBind): rt.Result<rt.SocketAddr, IoError>;

// TokioListenConfig.ts
import * as rt from "./rt.ts";
import type { MoqTokioCliBound } from "./MoqTokioCliBound.ts";
import type { MoqTokioCliDeprecated } from "./MoqTokioCliDeprecated.ts";
import type { MoqTokioListenLoadBalancer } from "./MoqTokioListenLoadBalancer.ts";
import type { MoqTokioListenReset } from "./MoqTokioListenReset.ts";
import type { MoqTokioListenResolved } from "./MoqTokioListenResolved.ts";
import type { MoqTokioTcpConfig } from "./MoqTokioTcpConfig.ts";
import type { MoqTokioUnixConfig } from "./MoqTokioUnixConfig.ts";
import type { Server } from "./Server.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioListenBind } from "./TokioListenBind.ts";
import type { TokioQuicConfig } from "./TokioQuicConfig.ts";
import type { TokioServer } from "./TokioServer.ts";
import type { TokioTlsListen } from "./TokioTlsListen.ts";
import type { Version } from "./Version.ts";
import type { Versions } from "./Versions.ts";
export type TokioListenConfig = rt.Handle<"TokioListenConfig">;
export declare function debug(self: TokioListenConfig): string;
export declare function clone(self: TokioListenConfig): TokioListenConfig;
export declare function default$(): TokioListenConfig;
export declare function bindGet(self: TokioListenConfig): TokioListenBind | undefined;
export declare function bindSet(self: TokioListenConfig, value: TokioListenBind | undefined): void;
export declare function tcpGet(self: TokioListenConfig): MoqTokioTcpConfig;
export declare function tcpSet(self: TokioListenConfig, value: MoqTokioTcpConfig): void;
export declare function unixGet(self: TokioListenConfig): MoqTokioUnixConfig;
export declare function unixSet(self: TokioListenConfig, value: MoqTokioUnixConfig): void;
export declare function versionGet(self: TokioListenConfig): Version[];
export declare function versionSet(self: TokioListenConfig, value: Version[]): void;
export declare function implementationGet(self: TokioListenConfig): string | undefined;
export declare function implementationSet(self: TokioListenConfig, value: string | undefined): void;
export declare function timeoutGet(self: TokioListenConfig): MoqTokioCliBound | undefined;
export declare function timeoutSet(self: TokioListenConfig, value: MoqTokioCliBound | undefined): void;
export declare function tlsGet(self: TokioListenConfig): TokioTlsListen;
export declare function tlsSet(self: TokioListenConfig, value: TokioTlsListen): void;
export declare function preferredV4Get(self: TokioListenConfig): rt.SocketAddrV4 | undefined;
export declare function preferredV4Set(self: TokioListenConfig, value: rt.SocketAddrV4 | undefined): void;
export declare function preferredV6Get(self: TokioListenConfig): rt.SocketAddrV6 | undefined;
export declare function preferredV6Set(self: TokioListenConfig, value: rt.SocketAddrV6 | undefined): void;
export declare function lbGet(self: TokioListenConfig): MoqTokioListenLoadBalancer;
export declare function lbSet(self: TokioListenConfig, value: MoqTokioListenLoadBalancer): void;
export declare function resetGet(self: TokioListenConfig): MoqTokioListenReset;
export declare function resetSet(self: TokioListenConfig, value: MoqTokioListenReset): void;
export declare function deprecated(self: TokioListenConfig): MoqTokioCliDeprecated;
export declare function resolvedTimeout(self: TokioListenConfig): rt.Result<rt.Duration | undefined, TokioError>;
export declare function resolve(self: TokioListenConfig): rt.Result<MoqTokioListenResolved, TokioError>;
export declare function init(self: TokioListenConfig, quic: TokioQuicConfig): rt.Result<TokioServer, TokioError>;
export declare function initStreams(self: TokioListenConfig): rt.Result<TokioServer, TokioError>;
export declare function versions(self: TokioListenConfig): Versions;
export declare function server(self: TokioListenConfig): rt.Result<Server, TokioError>;
export declare function hasExplicitBind(self: TokioListenConfig): boolean;
export declare function servesQuic(self: TokioListenConfig): boolean;
export { default$ as default };

// TokioLog.ts
import * as rt from "./rt.ts";
import type { Level } from "./Level.ts";
import type { TokioError } from "./TokioError.ts";
export type TokioLog = rt.Handle<"TokioLog">;
export declare function debug(self: TokioLog): string;
export declare function clone(self: TokioLog): TokioLog;
export declare function default$(): TokioLog;
export declare function levelGet(self: TokioLog): Level;
export declare function levelSet(self: TokioLog, value: Level): void;
export declare function new$(level: Level): TokioLog;
export declare function level(self: TokioLog): Level | undefined;
export declare function init(self: TokioLog): rt.Result<undefined, TokioError>;
export { default$ as default, new$ as new };

// TokioQuicConfig.ts
import * as rt from "./rt.ts";
import type { MoqTokioCliBound } from "./MoqTokioCliBound.ts";
import type { MoqTokioCliDeprecated } from "./MoqTokioCliDeprecated.ts";
import type { MoqTokioQuicCongestionControl } from "./MoqTokioQuicCongestionControl.ts";
import type { MoqTokioQuicResolved } from "./MoqTokioQuicResolved.ts";
import type { TokioDuration } from "./TokioDuration.ts";
import type { TokioError } from "./TokioError.ts";
export type TokioQuicConfig = rt.Handle<"TokioQuicConfig">;
export declare function debug(self: TokioQuicConfig): string;
export declare function clone(self: TokioQuicConfig): TokioQuicConfig;
export declare function default$(): TokioQuicConfig;
export declare function maxStreamsGet(self: TokioQuicConfig): rt.u64 | undefined;
export declare function maxStreamsSet(self: TokioQuicConfig, value: rt.u64 | undefined): void;
export declare function gsoGet(self: TokioQuicConfig): boolean | undefined;
export declare function gsoSet(self: TokioQuicConfig, value: boolean | undefined): void;
export declare function idleTimeoutGet(self: TokioQuicConfig): MoqTokioCliBound | undefined;
export declare function idleTimeoutSet(self: TokioQuicConfig, value: MoqTokioCliBound | undefined): void;
export declare function pingIntervalGet(self: TokioQuicConfig): TokioDuration | undefined;
export declare function pingIntervalSet(self: TokioQuicConfig, value: TokioDuration | undefined): void;
export declare function mtuDiscoveryGet(self: TokioQuicConfig): boolean | undefined;
export declare function mtuDiscoverySet(self: TokioQuicConfig, value: boolean | undefined): void;
export declare function congestionControlGet(self: TokioQuicConfig): MoqTokioQuicCongestionControl | undefined;
export declare function congestionControlSet(self: TokioQuicConfig, value: MoqTokioQuicCongestionControl | undefined): void;
export declare function receiveWindowGet(self: TokioQuicConfig): rt.u64 | undefined;
export declare function receiveWindowSet(self: TokioQuicConfig, value: rt.u64 | undefined): void;
export declare function streamReceiveWindowGet(self: TokioQuicConfig): rt.u64 | undefined;
export declare function streamReceiveWindowSet(self: TokioQuicConfig, value: rt.u64 | undefined): void;
export declare function sendWindowGet(self: TokioQuicConfig): rt.u64 | undefined;
export declare function sendWindowSet(self: TokioQuicConfig, value: rt.u64 | undefined): void;
export declare function qlogGet(self: TokioQuicConfig): rt.PathBuf | undefined;
export declare function qlogSet(self: TokioQuicConfig, value: rt.PathBuf | undefined): void;
export declare function keylogGet(self: TokioQuicConfig): rt.PathBuf | undefined;
export declare function keylogSet(self: TokioQuicConfig, value: rt.PathBuf | undefined): void;
export declare function deprecated(self: TokioQuicConfig): MoqTokioCliDeprecated;
export declare function validate(self: TokioQuicConfig): rt.Result<undefined, TokioError>;
export declare function resolve(self: TokioQuicConfig): MoqTokioQuicResolved;
export { default$ as default };

// TokioRestart.ts
export type TokioRestart = "Redial" | "Handoff";
export declare function debug(self: TokioRestart): string;
export declare function default$(): TokioRestart;
export { default$ as default };

// TokioServer.ts
import * as rt from "./rt.ts";
import type { MoqTokioAcceptHealth } from "./MoqTokioAcceptHealth.ts";
import type { MoqTokioTcpTlsAcceptor } from "./MoqTokioTcpTlsAcceptor.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioServerConfig } from "./TokioServerConfig.ts";
import type { TokioServerListener } from "./TokioServerListener.ts";
import type { TokioTlsCertificates } from "./TokioTlsCertificates.ts";
export type TokioServer = rt.Handle<"TokioServer">;
export declare function new$(config: TokioServerConfig): rt.Result<TokioServer, TokioError>;
export declare function servePublish(self: TokioServer, origin: OriginConsumer): rt.Call<rt.Result<undefined, TokioError>>;
export declare function tlsAcceptor(self: TokioServer): MoqTokioTcpTlsAcceptor | undefined;
export declare function certificates(self: TokioServer): TokioTlsCertificates;
export declare function acceptHealth(self: TokioServer): MoqTokioAcceptHealth[];
export declare function bind(self: TokioServer): rt.Call<rt.Result<TokioServerListener, TokioError>>;
export declare function listen(self: TokioServer): rt.Call<rt.Result<TokioServerListener, TokioError>>;
export declare function localAddr(self: TokioServer): rt.SocketAddr | undefined;
export declare function websocketLocalAddr(self: TokioServer): rt.SocketAddr | undefined;
export { new$ as new };

// TokioServerConfig.ts
import * as rt from "./rt.ts";
import type { KuicSockAdmissionAdmission } from "./KuicSockAdmissionAdmission.ts";
import type { MoqTokioQuicDemuxDemux } from "./MoqTokioQuicDemuxDemux.ts";
import type { MoqTokioServerStreams } from "./MoqTokioServerStreams.ts";
import type { MoqTokioWebsocketListener } from "./MoqTokioWebsocketListener.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioListenConfig } from "./TokioListenConfig.ts";
import type { TokioQuicConfig } from "./TokioQuicConfig.ts";
import type { TokioServer } from "./TokioServer.ts";
import type { TokioTlsServe } from "./TokioTlsServe.ts";
export type TokioServerConfig = rt.Handle<"TokioServerConfig">;
export declare function default$(): TokioServerConfig;
export declare function tlsGet(self: TokioServerConfig): TokioTlsServe | undefined;
export declare function tlsSet(self: TokioServerConfig, value: TokioTlsServe | undefined): void;
export declare function admissionGet(self: TokioServerConfig): KuicSockAdmissionAdmission;
export declare function admissionSet(self: TokioServerConfig, value: KuicSockAdmissionAdmission): void;
export declare function listenGet(self: TokioServerConfig): TokioListenConfig;
export declare function listenSet(self: TokioServerConfig, value: TokioListenConfig): void;
export declare function quicGet(self: TokioServerConfig): TokioQuicConfig;
export declare function quicSet(self: TokioServerConfig, value: TokioQuicConfig): void;
export declare function websocketGet(self: TokioServerConfig): MoqTokioWebsocketListener | undefined;
export declare function websocketSet(self: TokioServerConfig, value: MoqTokioWebsocketListener | undefined): void;
export declare function publisherGet(self: TokioServerConfig): OriginConsumer | undefined;
export declare function publisherSet(self: TokioServerConfig, value: OriginConsumer | undefined): void;
export declare function subscriberGet(self: TokioServerConfig): OriginProducer | undefined;
export declare function subscriberSet(self: TokioServerConfig, value: OriginProducer | undefined): void;
export declare function statsGet(self: TokioServerConfig): StatsSession;
export declare function statsSet(self: TokioServerConfig, value: StatsSession): void;
export declare function demuxGet(self: TokioServerConfig): MoqTokioQuicDemuxDemux;
export declare function demuxSet(self: TokioServerConfig, value: MoqTokioQuicDemuxDemux): void;
export declare function streamsGet(self: TokioServerConfig): MoqTokioServerStreams;
export declare function streamsSet(self: TokioServerConfig, value: MoqTokioServerStreams): void;
export declare function init(self: TokioServerConfig): rt.Result<TokioServer, TokioError>;
export declare function initStreams(self: TokioServerConfig): rt.Result<TokioServer, TokioError>;
export { default$ as default };

// TokioServerListener.ts
import * as rt from "./rt.ts";
import type { MoqTokioAcceptHealth } from "./MoqTokioAcceptHealth.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioServerRequest } from "./TokioServerRequest.ts";
import type { TokioTlsCertificates } from "./TokioTlsCertificates.ts";
export type TokioServerListener = rt.Handle<"TokioServerListener">;
export declare function accept(self: TokioServerListener): rt.Call<rt.Result<TokioServerRequest, TokioError>>;
export declare function close(self: TokioServerListener): rt.Call<void>;
export declare function closeStreams(self: TokioServerListener): rt.Call<void>;
export declare function localAddr(self: TokioServerListener): rt.SocketAddr | undefined;
export declare function websocketLocalAddr(self: TokioServerListener): rt.SocketAddr | undefined;
export declare function tcpLocalAddr(self: TokioServerListener): rt.SocketAddr | undefined;
export declare function certificates(self: TokioServerListener): TokioTlsCertificates;
export declare function acceptHealth(self: TokioServerListener): MoqTokioAcceptHealth[];

// TokioServerRequest.ts
import * as rt from "./rt.ts";
import type { AuthHandle } from "./AuthHandle.ts";
import type { AuthRequests } from "./AuthRequests.ts";
import type { KuicLimits } from "./KuicLimits.ts";
import type { MoqTokioServerQuicLimits } from "./MoqTokioServerQuicLimits.ts";
import type { OriginConsumer } from "./OriginConsumer.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Session } from "./Session.ts";
import type { SessionError } from "./SessionError.ts";
import type { SessionLimits } from "./SessionLimits.ts";
import type { SetupRole } from "./SetupRole.ts";
import type { SetupToken } from "./SetupToken.ts";
import type { StatsSession } from "./StatsSession.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioTlsPeerIdentity } from "./TokioTlsPeerIdentity.ts";
import type { TokioTransport } from "./TokioTransport.ts";
import type { Url } from "./Url.ts";
export type TokioServerRequest = rt.Handle<"TokioServerRequest">;
export declare function reject(self: TokioServerRequest, code: SessionError): void;
export declare function withPublisherProducer(self: TokioServerRequest, publish: OriginProducer): TokioServerRequest;
export declare function withPublisherConsumer(self: TokioServerRequest, publish: OriginConsumer): TokioServerRequest;
export declare function withSubscriber(self: TokioServerRequest, subscribe: OriginProducer): TokioServerRequest;
export declare function withPeerNode(self: TokioServerRequest, node: rt.u64): TokioServerRequest;
export declare function withStats(self: TokioServerRequest, stats: StatsSession): TokioServerRequest;
export declare function withLimits(self: TokioServerRequest, limits: SessionLimits): TokioServerRequest;
export declare function quicLimits(self: TokioServerRequest): MoqTokioServerQuicLimits | undefined;
export declare function withQuicLimits(self: TokioServerRequest, limits: KuicLimits): rt.Result<TokioServerRequest, string>;
export declare function expired(self: TokioServerRequest): rt.Call<void>;
export declare function ok(self: TokioServerRequest): rt.Call<rt.Result<Session, TokioError>>;
export declare function transport(self: TokioServerRequest): TokioTransport;
export declare function url(self: TokioServerRequest): Url | undefined;
export declare function authority(self: TokioServerRequest): string | undefined;
export declare function path(self: TokioServerRequest): string;
export declare function query(self: TokioServerRequest): string | undefined;
export declare function remoteAddr(self: TokioServerRequest): rt.SocketAddr | undefined;
export declare function localAddr(self: TokioServerRequest): rt.SocketAddr | undefined;
export declare function serverName(self: TokioServerRequest): string | undefined;
export declare function alpn(self: TokioServerRequest): string | undefined;
export declare function role(self: TokioServerRequest): SetupRole | undefined;
export declare function auth(self: TokioServerRequest): AuthHandle;
export declare function requests(self: TokioServerRequest): AuthRequests;
export declare function peerNode(self: TokioServerRequest): rt.u64 | undefined;
export declare function peerImplementation(self: TokioServerRequest): string | undefined;
export declare function token(self: TokioServerRequest): SetupToken | undefined;
export declare function peerIdentity(self: TokioServerRequest): TokioTlsPeerIdentity | undefined;

// TokioTlsCertificates.ts
import * as rt from "./rt.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
export type TokioTlsCertificates = rt.Handle<"TokioTlsCertificates">;
export declare function debug(self: TokioTlsCertificates): string;
export declare function clone(self: TokioTlsCertificates): TokioTlsCertificates;
export declare function fromPem(chain: Uint8Array | rt.Bytes): rt.Result<TokioTlsCertificates, TokioTlsError>;
export declare function fingerprints(self: TokioTlsCertificates): string[];

// TokioTlsConnect.ts
import * as rt from "./rt.ts";
import type { MoqTokioCliDeprecated } from "./MoqTokioCliDeprecated.ts";
import type { RustlsClientConfig } from "./RustlsClientConfig.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
import type { TokioTlsIdentity } from "./TokioTlsIdentity.ts";
export type TokioTlsConnect = rt.Handle<"TokioTlsConnect">;
export declare function debug(self: TokioTlsConnect): string;
export declare function clone(self: TokioTlsConnect): TokioTlsConnect;
export declare function default$(): TokioTlsConnect;
export declare function rootGet(self: TokioTlsConnect): rt.PathBuf[];
export declare function rootSet(self: TokioTlsConnect, value: rt.PathBuf[]): void;
export declare function systemRootsGet(self: TokioTlsConnect): boolean | undefined;
export declare function systemRootsSet(self: TokioTlsConnect, value: boolean | undefined): void;
export declare function fingerprintGet(self: TokioTlsConnect): string[];
export declare function fingerprintSet(self: TokioTlsConnect, value: string[]): void;
export declare function identityGet(self: TokioTlsConnect): TokioTlsIdentity | undefined;
export declare function identitySet(self: TokioTlsConnect, value: TokioTlsIdentity | undefined): void;
export declare function certGet(self: TokioTlsConnect): rt.PathBuf | undefined;
export declare function certSet(self: TokioTlsConnect, value: rt.PathBuf | undefined): void;
export declare function keyGet(self: TokioTlsConnect): rt.PathBuf | undefined;
export declare function keySet(self: TokioTlsConnect, value: rt.PathBuf | undefined): void;
export declare function insecureGet(self: TokioTlsConnect): boolean | undefined;
export declare function insecureSet(self: TokioTlsConnect, value: boolean | undefined): void;
export declare function hostNameGet(self: TokioTlsConnect): string | undefined;
export declare function hostNameSet(self: TokioTlsConnect, value: string | undefined): void;
export declare function deprecated(self: TokioTlsConnect): MoqTokioCliDeprecated;
export declare function build(self: TokioTlsConnect): rt.Result<RustlsClientConfig, TokioTlsError>;
export { default$ as default };

// TokioTlsError.ts
import * as rt from "./rt.ts";
export type TokioTlsError = rt.Handle<"TokioTlsError">;
export declare function toString(self: TokioTlsError): string;
export declare function debug(self: TokioTlsError): string;

// TokioTlsIdentity.ts
import * as rt from "./rt.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
export type TokioTlsIdentity = rt.Handle<"TokioTlsIdentity">;
export declare function debug(self: TokioTlsIdentity): string;
export declare function clone(self: TokioTlsIdentity): TokioTlsIdentity;
export declare function generate(hostnames: string[]): rt.Result<TokioTlsIdentity, TokioTlsError>;
export declare function fingerprint(self: TokioTlsIdentity): string;

// TokioTlsKeyLog.ts
import * as rt from "./rt.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
export type TokioTlsKeyLog = rt.Handle<"TokioTlsKeyLog">;
export declare function debug(self: TokioTlsKeyLog): string;
export declare function open(path: rt.PathBuf): rt.Result<TokioTlsKeyLog, TokioTlsError>;

// TokioTlsListen.ts
import * as rt from "./rt.ts";
import type { MoqTokioCliDeprecated } from "./MoqTokioCliDeprecated.ts";
import type { RustlsRootCertStore } from "./RustlsRootCertStore.ts";
import type { RustlsServerConfig } from "./RustlsServerConfig.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
import type { TokioTlsIdentity } from "./TokioTlsIdentity.ts";
import type { TokioTlsServe } from "./TokioTlsServe.ts";
export type TokioTlsListen = rt.Handle<"TokioTlsListen">;
export declare function debug(self: TokioTlsListen): string;
export declare function clone(self: TokioTlsListen): TokioTlsListen;
export declare function default$(): TokioTlsListen;
export declare function certGet(self: TokioTlsListen): rt.PathBuf[];
export declare function certSet(self: TokioTlsListen, value: rt.PathBuf[]): void;
export declare function keyGet(self: TokioTlsListen): rt.PathBuf[];
export declare function keySet(self: TokioTlsListen, value: rt.PathBuf[]): void;
export declare function generateGet(self: TokioTlsListen): string[];
export declare function generateSet(self: TokioTlsListen, value: string[]): void;
export declare function identityGet(self: TokioTlsListen): TokioTlsIdentity | undefined;
export declare function identitySet(self: TokioTlsListen, value: TokioTlsIdentity | undefined): void;
export declare function requireGet(self: TokioTlsListen): boolean;
export declare function requireSet(self: TokioTlsListen, value: boolean): void;
export declare function rootGet(self: TokioTlsListen): rt.PathBuf[];
export declare function rootSet(self: TokioTlsListen, value: rt.PathBuf[]): void;
export declare function load(self: TokioTlsListen): rt.Result<TokioTlsServe, TokioTlsError>;
export declare function deprecated(self: TokioTlsListen): MoqTokioCliDeprecated;
export declare function loadRoots(self: TokioTlsListen): rt.Result<RustlsRootCertStore, TokioTlsError>;
export declare function serverConfig(self: TokioTlsListen, alpn: Uint8Array[]): rt.Result<RustlsServerConfig, TokioTlsError>;
export { default$ as default };

// TokioTlsPeerIdentity.ts
import * as rt from "./rt.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { RustlsPkiTypesCertificateDer } from "./RustlsPkiTypesCertificateDer.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
export type TokioTlsPeerIdentity = rt.Handle<"TokioTlsPeerIdentity">;
export declare function debug(self: TokioTlsPeerIdentity): string;
export declare function clone(self: TokioTlsPeerIdentity): TokioTlsPeerIdentity;
export declare function chain(self: TokioTlsPeerIdentity): RustlsPkiTypesCertificateDer[];
export declare function fingerprint(self: TokioTlsPeerIdentity): string | undefined;
export declare function name(self: TokioTlsPeerIdentity): string | undefined;
export declare function lineage(self: TokioTlsPeerIdentity): rt.Result<string[], TokioTlsError>;
export declare function issuer(self: TokioTlsPeerIdentity): string | undefined;
export declare function expiry(self: TokioTlsPeerIdentity): ClockWall | undefined;

// TokioTlsServe.ts
import * as rt from "./rt.ts";
import type { RustlsPkiTypesCertificateDer } from "./RustlsPkiTypesCertificateDer.ts";
import type { RustlsServerConfig } from "./RustlsServerConfig.ts";
import type { TokioTlsCertificates } from "./TokioTlsCertificates.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
import type { TokioTlsPeerIdentity } from "./TokioTlsPeerIdentity.ts";
export type TokioTlsServe = rt.Handle<"TokioTlsServe">;
export declare function debug(self: TokioTlsServe): string;
export declare function clone(self: TokioTlsServe): TokioTlsServe;
export declare function certificates(self: TokioTlsServe): TokioTlsCertificates;
export declare function config(self: TokioTlsServe, alpn: Uint8Array[]): rt.Result<RustlsServerConfig, TokioTlsError>;
export declare function peer(self: TokioTlsServe, chain: RustlsPkiTypesCertificateDer[]): TokioTlsPeerIdentity;

// TokioTransport.ts
export type TokioTransport = "Quic" | "WebSocket" | "Tcp" | "Unix" | "WebTransport" | "Tls";
export declare function toString(self: TokioTransport): string;
export declare function debug(self: TokioTransport): string;
export declare function asStr(self: TokioTransport): string;

// TrackAbortHandle.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type TrackAbortHandle = rt.Handle<"TrackAbortHandle">;
export declare function clone(self: TrackAbortHandle): TrackAbortHandle;
export declare function isClosed(self: TrackAbortHandle): boolean;
export declare function abort(self: TrackAbortHandle, err: Error_): void;

// TrackCompression.ts
export type TrackCompression = "None" | "Deflate";
export declare function debug(self: TrackCompression): string;
export declare function default$(): TrackCompression;
export { default$ as default };

// TrackConsumer.ts
import * as rt from "./rt.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { GroupFetch } from "./GroupFetch.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackConsumer = rt.Handle<"TrackConsumer">;
export declare function clone(self: TrackConsumer): TrackConsumer;
export declare function unmetered(self: TrackConsumer): TrackConsumer;
export declare function name(self: TrackConsumer): string;
export declare function broadcast(self: TrackConsumer): BroadcastInfo;
export declare function subscribe(self: TrackConsumer, subscription: TrackSubscription | undefined): rt.Call<rt.Result<TrackSubscriber, Error_>>;
export declare function fetchGroup(self: TrackConsumer, key: rt.u64, options: GroupFetch | undefined): rt.Call<rt.Result<GroupConsumer, Error_>>;
export declare function info(self: TrackConsumer): rt.Call<rt.Result<TrackInfo, Error_>>;
export declare function largest(self: TrackConsumer): rt.Call<TrackPosition | undefined>;

// TrackControl.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackControl = rt.Handle<"TrackControl">;
export declare function clone(self: TrackControl): TrackControl;
export declare function subscription(self: TrackControl): TrackSubscription;
export declare function update(self: TrackControl, subscription: TrackSubscription): rt.Result<undefined, Error_>;
export declare function refresh(self: TrackControl): rt.Call<rt.Result<undefined, Error_>>;

// TrackDemand.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
export type TrackDemand = rt.Handle<"TrackDemand">;
export declare function clone(self: TrackDemand): TrackDemand;
export declare function name(self: TrackDemand): string;
export declare function wanted(self: TrackDemand): boolean;
export declare function wantedChanged(self: TrackDemand): rt.Call<rt.Result<boolean, Error_>>;
export declare function refresh(self: TrackDemand): rt.Call<rt.Result<undefined, Error_>>;
export declare function closed(self: TrackDemand): rt.Call<rt.Result<undefined, Error_>>;

// TrackFillGroups.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackOrder } from "./TrackOrder.ts";
import type { TrackPosition } from "./TrackPosition.ts";
export type TrackFillGroups = rt.Handle<"TrackFillGroups">;
export declare function clone(self: TrackFillGroups): TrackFillGroups;
export declare function start(self: TrackFillGroups): TrackPosition;
export declare function floor(self: TrackFillGroups): rt.u64;
export declare function isTimeStart(self: TrackFillGroups): boolean;
export declare function frameStart(self: TrackFillGroups, key: rt.u64): rt.u64;
export declare function end(self: TrackFillGroups): rt.u64;
export declare function priority(self: TrackFillGroups): number;
export declare function order(self: TrackFillGroups): TrackOrder;
export declare function accept(self: TrackFillGroups, key: rt.u64, info: TrackInfo | undefined): rt.Result<GroupProducer | undefined, Error_>;
export declare function dropGroups(self: TrackFillGroups, groups: {
    start: rt.u64;
    end: rt.u64;
}): void;
export declare function refuseGroups(self: TrackFillGroups, groups: {
    start: rt.u64;
    end: rt.u64;
}, err: Error_): void;
export declare function isWanted(self: TrackFillGroups, key: rt.u64): boolean;
export declare function unwanted(self: TrackFillGroups, key: rt.u64): rt.Call<void>;
export declare function wanted(self: TrackFillGroups): rt.u64 | undefined;
export declare function wantedChanged(self: TrackFillGroups): rt.Call<rt.u64 | undefined>;

// TrackFinished.ts
import * as rt from "./rt.ts";
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscriber } from "./TrackSubscriber.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackFinished = rt.Handle<"TrackFinished">;
export declare function name(self: TrackFinished): string;
export declare function broadcast(self: TrackFinished): BroadcastInfo;
export declare function info(self: TrackFinished): TrackInfo;
export declare function requests(self: TrackFinished): TrackRequests;
export declare function abort(self: TrackFinished, err: Error_): rt.Result<undefined, Error_>;
export declare function closed(self: TrackFinished): rt.Call<rt.Result<undefined, Error_>>;
export declare function consume(self: TrackFinished): TrackConsumer;
export declare function subscribe(self: TrackFinished, subscription: TrackSubscription | undefined): TrackSubscriber;

// TrackInfo.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { Timescale } from "./Timescale.ts";
import type { Timestamp } from "./Timestamp.ts";
import type { TrackCompression } from "./TrackCompression.ts";
import type { TrackRefresh } from "./TrackRefresh.ts";
export type TrackInfo = rt.Handle<"TrackInfo">;
export declare function debug(self: TrackInfo): string;
export declare function clone(self: TrackInfo): TrackInfo;
export declare function eq(a: TrackInfo, b: TrackInfo): boolean;
export declare function default$(): TrackInfo;
export declare function timescaleGet(self: TrackInfo): Timescale | undefined;
export declare function timescaleSet(self: TrackInfo, value: Timescale | undefined): void;
export declare function maxAgeGet(self: TrackInfo): rt.Duration | undefined;
export declare function maxAgeSet(self: TrackInfo, value: rt.Duration | undefined): void;
export declare function priorityGet(self: TrackInfo): number;
export declare function prioritySet(self: TrackInfo, value: number): void;
export declare function compressionGet(self: TrackInfo): TrackCompression;
export declare function compressionSet(self: TrackInfo, value: TrackCompression): void;
export declare function refreshGet(self: TrackInfo): TrackRefresh;
export declare function refreshSet(self: TrackInfo, value: TrackRefresh): void;
export declare function withTimescale(self: TrackInfo, timescale: Timescale | undefined): TrackInfo;
export declare function withMaxAge(self: TrackInfo, maxAge: rt.Duration | undefined): TrackInfo;
export declare function withPriority(self: TrackInfo, priority: number): TrackInfo;
export declare function withCompression(self: TrackInfo, compression: TrackCompression): TrackInfo;
export declare function withRefresh(self: TrackInfo, refresh: TrackRefresh): TrackInfo;
export declare function rescale(self: TrackInfo, timestamp: Timestamp): rt.Result<Timestamp, Error_>;
export declare function rescaleIn(self: TrackInfo, timestamp: Timestamp, key: rt.u64): rt.Result<Timestamp, Error_>;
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
import type { BroadcastInfo } from "./BroadcastInfo.ts";
import type { Error_ } from "./Error_.ts";
import type { GroupConsumer } from "./GroupConsumer.ts";
import type { TrackControl } from "./TrackControl.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackItem } from "./TrackItem.ts";
import type { TrackPosition } from "./TrackPosition.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackOrdered = rt.Handle<"TrackOrdered">;
export declare function info(self: TrackOrdered): TrackInfo;
export declare function name(self: TrackOrdered): string;
export declare function broadcast(self: TrackOrdered): BroadcastInfo;
export declare function nextGroup(self: TrackOrdered): rt.Call<rt.Result<GroupConsumer | undefined, Error_>>;
export declare function nextItem(self: TrackOrdered): rt.Call<rt.Result<TrackItem | undefined, Error_>>;
export declare function control(self: TrackOrdered): TrackControl;
export declare function refresh(self: TrackOrdered): rt.Call<rt.Result<undefined, Error_>>;
export declare function subscription(self: TrackOrdered): TrackSubscription;
export declare function update(self: TrackOrdered, subscription: TrackSubscription): rt.Result<undefined, Error_>;
export declare function finished(self: TrackOrdered): rt.Call<rt.Result<TrackPosition, Error_>>;
export declare function largest(self: TrackOrdered): rt.Call<TrackPosition | undefined>;
export declare function isSkipped(self: TrackOrdered, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function isClone(self: TrackOrdered, other: TrackOrdered): boolean;

// TrackPosition.ts
import * as rt from "./rt.ts";
export type TrackPosition = rt.Opaque<"TrackPosition">;
export declare function debug(self: TrackPosition): string;
export declare function eq(a: TrackPosition, b: TrackPosition): boolean;
export declare function hash(self: TrackPosition): rt.u64;
export declare function partialCmp(a: TrackPosition, b: TrackPosition): number | undefined;
export declare function cmp(a: TrackPosition, b: TrackPosition): number;
export declare function default$(): TrackPosition;
export declare function groupGet(self: TrackPosition): rt.u64;
export declare function groupSet(self: TrackPosition, value: rt.u64): TrackPosition;
export declare function frameGet(self: TrackPosition): rt.u64;
export declare function frameSet(self: TrackPosition, value: rt.u64): TrackPosition;
export declare function new$(group: rt.u64, frame: rt.u64): TrackPosition;
export declare function group(group: rt.u64): TrackPosition;
export { default$ as default, new$ as new };

// TrackProducer.ts
import * as rt from "./rt.ts";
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
export declare function clone(self: TrackProducer): TrackProducer;
export declare function name(self: TrackProducer): string;
export declare function broadcast(self: TrackProducer): BroadcastInfo;
export declare function info(self: TrackProducer): TrackInfo;
export declare function appendGroup(self: TrackProducer, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function appendFrame(self: TrackProducer, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function writeFrame(self: TrackProducer, frame: FrameFrame): rt.Result<undefined, Error_>;
export declare function finish(self: TrackProducer): rt.Result<TrackFinished, Error_>;
export declare function fail(self: TrackProducer, err: Error_): rt.Result<TrackFinished, Error_>;
export declare function finishAt(self: TrackProducer, end: TrackPosition): rt.Result<undefined, Error_>;
export declare function finished(self: TrackProducer): TrackPosition | undefined;
export declare function abort(self: TrackProducer, err: Error_): rt.Result<undefined, Error_>;
export declare function abandon(self: TrackProducer): void;
export declare function closed(self: TrackProducer): rt.Call<rt.Result<undefined, Error_>>;
export declare function isClosed(self: TrackProducer): boolean;
export declare function largest(self: TrackProducer): TrackPosition | undefined;
export declare function isClone(self: TrackProducer, other: TrackProducer): boolean;
export declare function abortHandle(self: TrackProducer): TrackAbortHandle;
export declare function demand(self: TrackProducer): TrackDemand;
export declare function consume(self: TrackProducer): TrackConsumer;
export declare function subscribe(self: TrackProducer, subscription: TrackSubscription | undefined): TrackSubscriber;
export declare function subscription(self: TrackProducer): TrackSubscription | undefined;
export declare function subscriptionChanged(self: TrackProducer): rt.Call<rt.Result<TrackSubscription | undefined, Error_>>;
export declare function requests(self: TrackProducer): TrackRequests;

// TrackRange.ts
import * as rt from "./rt.ts";
import type { TrackOrder } from "./TrackOrder.ts";
import type { TrackStart } from "./TrackStart.ts";
export type TrackRange = {
    start: TrackStart;
    end: rt.u64 | undefined;
    priority: number;
    order: TrackOrder;
};
export declare function debug(self: TrackRange): string;
export declare function eq(a: TrackRange, b: TrackRange): boolean;
export declare function hash(self: TrackRange): rt.u64;
export declare function partialCmp(a: TrackRange, b: TrackRange): number | undefined;
export declare function cmp(a: TrackRange, b: TrackRange): number;
export declare function default$(): TrackRange;
export declare function withPriority(self: TrackRange, priority: number): TrackRange;
export declare function withOrder(self: TrackRange, order: TrackOrder): TrackRange;
export declare function ALL(): TrackRange;
export { default$ as default };

// TrackRefresh.ts
import * as rt from "./rt.ts";
export type TrackRefresh = rt.Handle<"TrackRefresh">;
export declare function debug(self: TrackRefresh): string;
export declare function clone(self: TrackRefresh): TrackRefresh;
export declare function eq(a: TrackRefresh, b: TrackRefresh): boolean;
export declare function hash(self: TrackRefresh): rt.u64;
export declare function default$(): TrackRefresh;
export declare function ratioGet(self: TrackRefresh): number | undefined;
export declare function ratioSet(self: TrackRefresh, value: number | undefined): void;
export declare function intervalGet(self: TrackRefresh): rt.Duration | undefined;
export declare function intervalSet(self: TrackRefresh, value: rt.Duration | undefined): void;
export declare function withRatio(self: TrackRefresh, ratio: number | undefined): TrackRefresh;
export declare function withInterval(self: TrackRefresh, interval: rt.Duration | undefined): TrackRefresh;
export { default$ as default };

// TrackRequest.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { TrackConsumer } from "./TrackConsumer.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TrackProducer } from "./TrackProducer.ts";
import type { TrackRequests } from "./TrackRequests.ts";
import type { TrackSubscription } from "./TrackSubscription.ts";
export type TrackRequest = rt.Handle<"TrackRequest">;
export declare function name(self: TrackRequest): string;
export declare function consume(self: TrackRequest): TrackConsumer;
export declare function requests(self: TrackRequest): TrackRequests;
export declare function demand(self: TrackRequest): TrackDemand;
export declare function accept(self: TrackRequest, info: TrackInfo | undefined): TrackProducer;
export declare function reject(self: TrackRequest, err: Error_): void;
export declare function subscription(self: TrackRequest): TrackSubscription | undefined;
export declare function subscriptionChanged(self: TrackRequest): rt.Call<TrackSubscription | undefined>;

// TrackRequests.ts
import * as rt from "./rt.ts";
import type { Error_ } from "./Error_.ts";
import type { FrameFrame } from "./FrameFrame.ts";
import type { FrameInfo } from "./FrameInfo.ts";
import type { FrameProducer } from "./FrameProducer.ts";
import type { GroupProducer } from "./GroupProducer.ts";
import type { TrackDemand } from "./TrackDemand.ts";
import type { TrackFillGroups } from "./TrackFillGroups.ts";
export type TrackRequests = rt.Handle<"TrackRequests">;
export declare function clone(self: TrackRequests): TrackRequests;
export declare function name(self: TrackRequests): string;
export declare function requestedFill(self: TrackRequests): rt.Call<rt.Result<TrackFillGroups, Error_>>;
export declare function demand(self: TrackRequests): TrackDemand;
export declare function createGroup(self: TrackRequests, frame: FrameFrame): rt.Result<GroupProducer, Error_>;
export declare function claimGroup(self: TrackRequests, frame: FrameFrame): rt.Result<GroupProducer | undefined, Error_>;
export declare function createFrame(self: TrackRequests, frame: FrameInfo): rt.Result<FrameProducer, Error_>;
export declare function hasGroup(self: TrackRequests, start: rt.u64): boolean;
export declare function dropGroups(self: TrackRequests, groups: {
    start: rt.u64;
    end: rt.u64;
}): void;
export declare function skipGroups(self: TrackRequests, groups: {
    start: rt.u64;
    end: rt.u64;
}): void;

// TrackStart.ts
import * as rt from "./rt.ts";
export type TrackStart = {
    tag: "Oldest";
} | {
    tag: "Time";
    _0: rt.u64;
} | {
    tag: "Live";
    min: rt.Duration | undefined;
    max: rt.Duration | undefined;
};
export declare function debug(self: TrackStart): string;
export declare function eq(a: TrackStart, b: TrackStart): boolean;
export declare function hash(self: TrackStart): rt.u64;
export declare function partialCmp(a: TrackStart, b: TrackStart): number | undefined;
export declare function cmp(a: TrackStart, b: TrackStart): number;
export declare function LATEST(): TrackStart;

// TrackSubscriber.ts
import * as rt from "./rt.ts";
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
export declare function bill(self: TrackSubscriber): StatsBill;
export declare function info(self: TrackSubscriber): TrackInfo;
export declare function name(self: TrackSubscriber): string;
export declare function broadcast(self: TrackSubscriber): BroadcastInfo;
export declare function control(self: TrackSubscriber): TrackControl;
export declare function recvGroup(self: TrackSubscriber): rt.Call<rt.Result<GroupConsumer | undefined, Error_>>;
export declare function ordered(self: TrackSubscriber): TrackOrdered;
export declare function isClone(self: TrackSubscriber, other: TrackSubscriber): boolean;
export declare function floor(self: TrackSubscriber): rt.u64 | undefined;
export declare function isSkipped(self: TrackSubscriber, groups: {
    start: rt.u64;
    end: rt.u64;
}): boolean;
export declare function finished(self: TrackSubscriber): rt.Call<rt.Result<TrackPosition, Error_>>;
export declare function withRange(self: TrackSubscriber, groups: {
    start: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
}): TrackSubscriber;
export declare function subscription(self: TrackSubscriber): TrackSubscription;
export declare function update(self: TrackSubscriber, subscription: TrackSubscription): rt.Result<undefined, Error_>;
export declare function largest(self: TrackSubscriber): rt.Call<TrackPosition | undefined>;
export declare function newestGroup(self: TrackSubscriber): rt.Call<rt.Result<GroupConsumer | undefined, Error_>>;
export declare function refresh(self: TrackSubscriber): rt.Call<rt.Result<undefined, Error_>>;

// TrackSubscription.ts
import * as rt from "./rt.ts";
import type { TrackRange } from "./TrackRange.ts";
export type TrackSubscription = rt.Handle<"TrackSubscription">;
export declare function debug(self: TrackSubscription): string;
export declare function clone(self: TrackSubscription): TrackSubscription;
export declare function eq(a: TrackSubscription, b: TrackSubscription): boolean;
export declare function default$(): TrackSubscription;
export declare function rangesGet(self: TrackSubscription): TrackRange[];
export declare function rangesSet(self: TrackSubscription, value: TrackRange[]): void;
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
export type TransportLimits = rt.Opaque<"TransportLimits">;
export declare function debug(self: TransportLimits): string;
export declare function eq(a: TransportLimits, b: TransportLimits): boolean;
export declare function default$(): TransportLimits;
export declare function receiveWindowGet(self: TransportLimits): rt.u64 | undefined;
export declare function receiveWindowSet(self: TransportLimits, value: rt.u64 | undefined): TransportLimits;
export { default$ as default };

// TransportLimitsError.ts
export type TransportLimitsError = {
    tag: "Unsupported";
} | {
    tag: "Refused";
    _0: string;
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
export type TransportMemoryCloser = rt.Handle<"TransportMemoryCloser">;
export declare function clone(self: TransportMemoryCloser): TransportMemoryCloser;
export declare function close(self: TransportMemoryCloser, code: number, reason: string): void;
export declare function isClosed(self: TransportMemoryCloser): boolean;

// TransportMemoryConfig.ts
import * as rt from "./rt.ts";
export type TransportMemoryConfig = rt.Handle<"TransportMemoryConfig">;
export declare function debug(self: TransportMemoryConfig): string;
export declare function clone(self: TransportMemoryConfig): TransportMemoryConfig;
export declare function default$(): TransportMemoryConfig;
export declare function streamBufferGet(self: TransportMemoryConfig): rt.u64;
export declare function streamBufferSet(self: TransportMemoryConfig, value: rt.u64): void;
export declare function protocolGet(self: TransportMemoryConfig): string | undefined;
export declare function protocolSet(self: TransportMemoryConfig, value: string | undefined): void;
export declare function maxConcurrentUniStreamsGet(self: TransportMemoryConfig): rt.u64 | undefined;
export declare function maxConcurrentUniStreamsSet(self: TransportMemoryConfig, value: rt.u64 | undefined): void;
export declare function maxConcurrentBiStreamsGet(self: TransportMemoryConfig): rt.u64 | undefined;
export declare function maxConcurrentBiStreamsSet(self: TransportMemoryConfig, value: rt.u64 | undefined): void;
export declare function latencyGet(self: TransportMemoryConfig): rt.Duration;
export declare function latencySet(self: TransportMemoryConfig, value: rt.Duration): void;
export { default$ as default };

// TransportMemoryError.ts
export type TransportMemoryError = {
    tag: "Session";
    code: number;
    reason: string;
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
import type { TransportMemoryCloser } from "./TransportMemoryCloser.ts";
export type TransportMemorySession = rt.Handle<"TransportMemorySession">;
export declare function clone(self: TransportMemorySession): TransportMemorySession;
export declare function closer(self: TransportMemorySession): TransportMemoryCloser;

// TransportMetrics.ts
export interface TransportMetrics {
    close?(): void;
}

// TransportProbe.ts
import * as rt from "./rt.ts";
import type { BandwidthRate } from "./BandwidthRate.ts";
export type TransportProbe = rt.Handle<"TransportProbe">;
export declare function debug(self: TransportProbe): string;
export declare function clone(self: TransportProbe): TransportProbe;
export declare function default$(): TransportProbe;
export declare function new$(): TransportProbe;
export declare function target(self: TransportProbe): BandwidthRate;
export declare function setTarget(self: TransportProbe, rate: BandwidthRate): void;
export { default$ as default, new$ as new };

// TransportReceiveWindow.ts
import * as rt from "./rt.ts";
export type TransportReceiveWindow = rt.Opaque<"TransportReceiveWindow">;
export declare function debug(self: TransportReceiveWindow): string;
export declare function eq(a: TransportReceiveWindow, b: TransportReceiveWindow): boolean;
export declare function connectionGet(self: TransportReceiveWindow): rt.u64 | undefined;
export declare function connectionSet(self: TransportReceiveWindow, value: rt.u64 | undefined): TransportReceiveWindow;
export declare function streamGet(self: TransportReceiveWindow): rt.u64;
export declare function streamSet(self: TransportReceiveWindow, value: rt.u64): TransportReceiveWindow;
export declare function new$(connection: rt.u64 | undefined, stream: rt.u64): TransportReceiveWindow;
export { new$ as new };

// TransportWire.ts
import * as rt from "./rt.ts";
export type TransportWire = rt.Handle<"TransportWire">;
export declare function debug(self: TransportWire): string;
export declare function clone(self: TransportWire): TransportWire;
export declare function default$(): TransportWire;
export declare function new$(): TransportWire;
export declare function sentBytes(self: TransportWire): rt.u64;
export declare function receivedBytes(self: TransportWire): rt.u64;
export declare function setSentBytes(self: TransportWire, total: rt.u64): void;
export declare function setReceivedBytes(self: TransportWire, total: rt.u64): void;
export declare function lostBytes(self: TransportWire): rt.u64;
export declare function setLostBytes(self: TransportWire, total: rt.u64): void;
export declare function cwndBlocked(self: TransportWire): rt.Duration;
export declare function pacingBlocked(self: TransportWire): rt.Duration;
export declare function setCongestionBlocked(self: TransportWire, cwnd: rt.Duration, pacing: rt.Duration): void;
export declare function creditStalls(self: TransportWire): rt.u64;
export declare function creditStalled(self: TransportWire): rt.Duration;
export declare function setCreditStalls(self: TransportWire, stalls: rt.u64, stalled: rt.Duration): void;
export declare function creditHeldReaders(self: TransportWire): rt.Duration;
export declare function creditHeldEvicted(self: TransportWire): rt.Duration;
export declare function setCreditHeld(self: TransportWire, readers: rt.Duration, evicted: rt.Duration): void;
export { default$ as default, new$ as new };

// Url.ts
import * as rt from "./rt.ts";
export type Url = rt.Handle<"Url">;
export declare function toString(self: Url): string;
export declare function debug(self: Url): string;
export declare function clone(self: Url): Url;
export declare function eq(a: Url, b: Url): boolean;
export declare function hash(self: Url): rt.u64;
export declare function partialCmp(a: Url, b: Url): number | undefined;
export declare function cmp(a: Url, b: Url): number;
export declare function parse(input: string): rt.Result<Url, string>;

// Version.ts
import * as rt from "./rt.ts";
export type Version = rt.Handle<"Version">;
export declare function toString(self: Version): string;
export declare function debug(self: Version): string;
export declare function clone(self: Version): Version;
export declare function eq(a: Version, b: Version): boolean;
export declare function hash(self: Version): rt.u64;
export declare function ALL(): Version[];
export declare function hasRequestPath(self: Version): boolean;
export declare function asStr(self: Version): string;
export declare function alpn(self: Version): string;
export declare function isLite(self: Version): boolean;

// Versions.ts
import * as rt from "./rt.ts";
import type { Version } from "./Version.ts";
export type Versions = rt.Handle<"Versions">;
export declare function debug(self: Versions): string;
export declare function clone(self: Versions): Versions;
export declare function default$(): Versions;
export declare function alpns(self: Versions): string[];
export declare function filter(self: Versions, other: Versions): Versions | undefined;
export declare function select(self: Versions, version: Version): Version | undefined;
export declare function contains(self: Versions, version: Version): boolean;
export declare function iter(self: Versions): Version[];
export { default$ as default };

// Waiter.ts
import * as rt from "./rt.ts";
import type { WaiterList } from "./WaiterList.ts";
export type Waiter = rt.Handle<"Waiter">;
export declare function clone(self: Waiter): Waiter;
export declare function new$(waker: () => void): Waiter;
export declare function noop(): Waiter;
export declare function isNoop(self: Waiter): boolean;
export declare function register(self: Waiter, list: WaiterList): void;
export declare function waker(self: Waiter): rt.Waker;
export declare function context(self: Waiter): rt.Waker;
export declare function batch(self: Waiter, poll: () => string): string;
export declare function pollFuture(future: Promise<unknown>): rt.Call<void>;
export { new$ as new };

// WaiterList.ts
import * as rt from "./rt.ts";
import type { Waiter } from "./Waiter.ts";
export type WaiterList = rt.Handle<"WaiterList">;
export declare function debug(self: WaiterList): string;
export declare function default$(): WaiterList;
export declare function new$(): WaiterList;
export declare function register(self: WaiterList, waiter: Waiter): void;
export declare function take(self: WaiterList): WaiterList;
export declare function isEmpty(self: WaiterList): boolean;
export declare function wake(self: WaiterList): void;
export { default$ as default, new$ as new };

// glue.ts
import * as rt from "./rt.ts";
import type { AnnounceEvent } from "./AnnounceEvent.ts";
import type { AuthGrant } from "./AuthGrant.ts";
import type { AuthRequest } from "./AuthRequest.ts";
import type { AuthToken } from "./AuthToken.ts";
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
import type { IoErrorKind } from "./IoErrorKind.ts";
import type { Json } from "./Json.ts";
import type { KuicRate } from "./KuicRate.ts";
import type { KuicSockDemuxDiscard } from "./KuicSockDemuxDiscard.ts";
import type { KuicSockUdpEcnCodepoint } from "./KuicSockUdpEcnCodepoint.ts";
import type { Level } from "./Level.ts";
import type { MetaGroup } from "./MetaGroup.ts";
import type { MetaSubscriber } from "./MetaSubscriber.ts";
import type { MoqJsonTimedCatalog } from "./MoqJsonTimedCatalog.ts";
import type { MoqJsonTimedCatalogExt } from "./MoqJsonTimedCatalogExt.ts";
import type { MoqJsonTimedCatalogExtra } from "./MoqJsonTimedCatalogExtra.ts";
import type { MoqJsonTimedJson } from "./MoqJsonTimedJson.ts";
import type { MoqTokioAcceptFailure } from "./MoqTokioAcceptFailure.ts";
import type { MoqTokioAcceptHealth } from "./MoqTokioAcceptHealth.ts";
import type { MoqTokioConnectAddr } from "./MoqTokioConnectAddr.ts";
import type { MoqTokioConnectError } from "./MoqTokioConnectError.ts";
import type { MoqTokioConnectionObservation } from "./MoqTokioConnectionObservation.ts";
import type { MoqTokioQuicCongestionControl } from "./MoqTokioQuicCongestionControl.ts";
import type { MoqTokioQuicDemuxDatagram } from "./MoqTokioQuicDemuxDatagram.ts";
import type { MoqTokioRedirect } from "./MoqTokioRedirect.ts";
import type { MoqTokioWebsocketError } from "./MoqTokioWebsocketError.ts";
import type { MoqTokioWebsocketListener } from "./MoqTokioWebsocketListener.ts";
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
import type { ReconnectDialError } from "./ReconnectDialError.ts";
import type { ReconnectRedirect } from "./ReconnectRedirect.ts";
import type { ReconnectVerdict } from "./ReconnectVerdict.ts";
import type { Retry } from "./Retry.ts";
import type { RustlsCertCompressor } from "./RustlsCertCompressor.ts";
import type { RustlsCertDecompressor } from "./RustlsCertDecompressor.ts";
import type { RustlsClientTicketRequest } from "./RustlsClientTicketRequest.ts";
import type { RustlsClientTls12Resumption } from "./RustlsClientTls12Resumption.ts";
import type { RustlsCryptoHpkeHpkePublicKey } from "./RustlsCryptoHpkeHpkePublicKey.ts";
import type { RustlsDistinguishedName } from "./RustlsDistinguishedName.ts";
import type { RustlsPkiTypesCertificateDer } from "./RustlsPkiTypesCertificateDer.ts";
import type { RustlsPkiTypesTrustAnchor } from "./RustlsPkiTypesTrustAnchor.ts";
import type { RustlsProtocolVersion } from "./RustlsProtocolVersion.ts";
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
import type { TokioConnectError } from "./TokioConnectError.ts";
import type { TokioConnection } from "./TokioConnection.ts";
import type { TokioError } from "./TokioError.ts";
import type { TokioListenBind } from "./TokioListenBind.ts";
import type { TokioRestart } from "./TokioRestart.ts";
import type { TokioServerListener } from "./TokioServerListener.ts";
import type { TokioServerRequest } from "./TokioServerRequest.ts";
import type { TokioTransport } from "./TokioTransport.ts";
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
export declare function e_Level(v: Level): number;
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
export declare function e_kuic_sock_demux_Discard(v: KuicSockDemuxDiscard): number;
export declare function e_kuic_sock_udp_EcnCodepoint(v: KuicSockUdpEcnCodepoint): number;
export declare function e_moq_tokio_Redirect(v: MoqTokioRedirect): number;
export declare function e_moq_tokio_accept_Failure(v: MoqTokioAcceptFailure): number;
export declare function e_moq_tokio_quic_CongestionControl(v: MoqTokioQuicCongestionControl): number;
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
export declare function e_reconnect_Verdict(v: ReconnectVerdict): number;
export declare function e_rustls_client_Tls12Resumption(v: RustlsClientTls12Resumption): number;
export declare function e_setup_Role(v: SetupRole): number;
export declare function e_stats_Failure(v: StatsFailure): number;
export declare function e_stats_Message(v: StatsMessage): number;
export declare function e_stats_RefusalKind(v: StatsRefusalKind): number;
export declare function e_stats_Role(v: StatsRole): number;
export declare function e_stats_RouteClose(v: StatsRouteClose): number;
export declare function e_stats_RouteRefusal(v: StatsRouteRefusal): number;
export declare function e_stats_Withdrawal(v: StatsWithdrawal): number;
export declare function e_tokio_ConnectError(v: TokioConnectError): number;
export declare function e_tokio_Restart(v: TokioRestart): number;
export declare function e_tokio_Transport(v: TokioTransport): number;
export declare function e_track_Compression(v: TrackCompression): number;
export declare function e_track_Order(v: TrackOrder): number;
export declare function e_transport_Address(v: TransportAddress): number;
export declare function e_transport_CloseKind(v: TransportCloseKind): number;
export declare function e_transport_Liveness(v: TransportLiveness): number;
export declare function f0(): bigint;
export declare function f1(): bigint;
export declare function f2(): bigint;
export declare function f3(): bigint;
export declare function f4(): bigint;
export declare function f_EncodeError(c: number): EncodeError;
export declare function f_Level(c: number): Level;
export declare function f_Retry(c: number): Retry;
export declare function f_clock_MissedTickBehavior(c: number): ClockMissedTickBehavior;
export declare function f_hang_catalog_AudioCodecKind(c: number): HangCatalogAudioCodecKind;
export declare function f_hang_catalog_ColorRange(c: number): HangCatalogColorRange;
export declare function f_hang_catalog_Orientation(c: number): HangCatalogOrientation;
export declare function f_hang_catalog_VideoCodecKind(c: number): HangCatalogVideoCodecKind;
export declare function f_hang_health_Input(c: number): HangHealthInput;
export declare function f_hang_health_Verdict(c: number): HangHealthVerdict;
export declare function f_kuic_sock_demux_Discard(c: number): KuicSockDemuxDiscard;
export declare function f_kuic_sock_udp_EcnCodepoint(c: number): KuicSockUdpEcnCodepoint;
export declare function f_moq_tokio_Redirect(c: number): MoqTokioRedirect;
export declare function f_moq_tokio_accept_Failure(c: number): MoqTokioAcceptFailure;
export declare function f_moq_tokio_quic_CongestionControl(c: number): MoqTokioQuicCongestionControl;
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
export declare function f_setup_Role(c: number): SetupRole;
export declare function f_stats_Failure(c: number): StatsFailure;
export declare function f_stats_Message(c: number): StatsMessage;
export declare function f_stats_RefusalKind(c: number): StatsRefusalKind;
export declare function f_stats_Role(c: number): StatsRole;
export declare function f_stats_RouteClose(c: number): StatsRouteClose;
export declare function f_stats_RouteRefusal(c: number): StatsRouteRefusal;
export declare function f_stats_Withdrawal(c: number): StatsWithdrawal;
export declare function f_tokio_ConnectError(c: number): TokioConnectError;
export declare function f_tokio_Restart(c: number): TokioRestart;
export declare function f_tokio_Transport(c: number): TokioTransport;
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
export declare const k_IoError: rt.Kind;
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
export declare const k_auth_Token: rt.Kind;
export declare const k_auth_Tokens: rt.Kind;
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
export declare const k_kuic_Limits: rt.Kind;
export declare const k_kuic_sock_admission_Admission: rt.Kind;
export declare const k_kuic_sock_admission_Admitted: rt.Kind;
export declare const k_kuic_sock_demux_Counters: rt.Kind;
export declare const k_kuic_sock_demux_Pin: rt.Kind;
export declare const k_meta_Consumer: rt.Kind;
export declare const k_meta_Group: rt.Kind;
export declare const k_meta_Subscriber: rt.Kind;
export declare const k_moq_json_Timed_Catalog: rt.Kind;
export declare const k_moq_json_Timed_Catalog_Ext: rt.Kind;
export declare const k_moq_json_Timed_Catalog_Extra: rt.Kind;
export declare const k_moq_json_Timed_Json: rt.Kind;
export declare const k_moq_tokio_Addrs: rt.Kind;
export declare const k_moq_tokio_Hold: rt.Kind;
export declare const k_moq_tokio_accept_Health: rt.Kind;
export declare const k_moq_tokio_cli_Bound: rt.Kind;
export declare const k_moq_tokio_cli_Deprecated: rt.Kind;
export declare const k_moq_tokio_connect_Addr: rt.Kind;
export declare const k_moq_tokio_connect_Resolved: rt.Kind;
export declare const k_moq_tokio_connection_Handover: rt.Kind;
export declare const k_moq_tokio_connection_Observation: rt.Kind;
export declare const k_moq_tokio_connection_Phase: rt.Kind;
export declare const k_moq_tokio_connection_Snapshot: rt.Kind;
export declare const k_moq_tokio_listen_Forward: rt.Kind;
export declare const k_moq_tokio_listen_LoadBalancer: rt.Kind;
export declare const k_moq_tokio_listen_Reset: rt.Kind;
export declare const k_moq_tokio_listen_Resolved: rt.Kind;
export declare const k_moq_tokio_quic_Resolved: rt.Kind;
export declare const k_moq_tokio_quic_ServerId: rt.Kind;
export declare const k_moq_tokio_quic_demux_Datagram: rt.Kind;
export declare const k_moq_tokio_quic_demux_Demux: rt.Kind;
export declare const k_moq_tokio_quic_demux_WebRtc: rt.Kind;
export declare const k_moq_tokio_server_QuicLimits: rt.Kind;
export declare const k_moq_tokio_server_Streams: rt.Kind;
export declare const k_moq_tokio_tcp_Config: rt.Kind;
export declare const k_moq_tokio_tcp_TlsAcceptor: rt.Kind;
export declare const k_moq_tokio_unix_Allow: rt.Kind;
export declare const k_moq_tokio_unix_Config: rt.Kind;
export declare const k_moq_tokio_websocket_Config: rt.Kind;
export declare const k_moq_tokio_websocket_Error: rt.Kind;
export declare const k_moq_tokio_websocket_Listener: rt.Kind;
export declare const k_moq_tokio_websocket_Resolved: rt.Kind;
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
export declare const k_reconnect_Dial_Error: rt.Kind;
export declare const k_reconnect_Dials_Error: rt.Kind;
export declare const k_reconnect_Handover: rt.Kind;
export declare const k_rustls_CertCompressor: rt.Kind;
export declare const k_rustls_CertDecompressor: rt.Kind;
export declare const k_rustls_ClientConfig: rt.Kind;
export declare const k_rustls_CompressionCache: rt.Kind;
export declare const k_rustls_CryptoProvider: rt.Kind;
export declare const k_rustls_DistinguishedName: rt.Kind;
export declare const k_rustls_KeyLog: rt.Kind;
export declare const k_rustls_ResolvesClientCert: rt.Kind;
export declare const k_rustls_RootCertStore: rt.Kind;
export declare const k_rustls_ServerConfig: rt.Kind;
export declare const k_rustls_TimeProvider: rt.Kind;
export declare const k_rustls_client_Resumption: rt.Kind;
export declare const k_rustls_client_danger_DangerousClientConfig: rt.Kind;
export declare const k_rustls_pki_types_CertificateDer: rt.Kind;
export declare const k_rustls_pki_types_Der: rt.Kind;
export declare const k_rustls_pki_types_TrustAnchor: rt.Kind;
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
export declare const k_tokio_Backoff: rt.Kind;
export declare const k_tokio_Client: rt.Kind;
export declare const k_tokio_Connecting: rt.Kind;
export declare const k_tokio_Connection: rt.Kind;
export declare const k_tokio_Duration: rt.Kind;
export declare const k_tokio_Error: rt.Kind;
export declare const k_tokio_Log: rt.Kind;
export declare const k_tokio_Server: rt.Kind;
export declare const k_tokio_client_Config: rt.Kind;
export declare const k_tokio_connect_Config: rt.Kind;
export declare const k_tokio_connection_Monitor: rt.Kind;
export declare const k_tokio_listen_Config: rt.Kind;
export declare const k_tokio_quic_Config: rt.Kind;
export declare const k_tokio_server_Config: rt.Kind;
export declare const k_tokio_server_Listener: rt.Kind;
export declare const k_tokio_server_Request: rt.Kind;
export declare const k_tokio_tls_Certificates: rt.Kind;
export declare const k_tokio_tls_Connect: rt.Kind;
export declare const k_tokio_tls_Error: rt.Kind;
export declare const k_tokio_tls_Identity: rt.Kind;
export declare const k_tokio_tls_KeyLog: rt.Kind;
export declare const k_tokio_tls_Listen: rt.Kind;
export declare const k_tokio_tls_PeerIdentity: rt.Kind;
export declare const k_tokio_tls_Serve: rt.Kind;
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
export declare function p_Client_connect_Session(f: number, w$: number): [boolean, rt.Result<[Session, Driver], Error_>];
export declare function p_Server_accept_Session(f: number, w$: number): [boolean, rt.Result<[Session, Driver], Error_>];
export declare function p_Server_handshake_Session(f: number, w$: number): [boolean, rt.Result<ServerHandshake, Error_>];
export declare function p_Session_close(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_Session_closed(f: number, w$: number): [boolean, Error_];
export declare function p_Session_idle(f: number, w$: number): [boolean, void];
export declare function p_Session_liveness_changed(f: number, w$: number): [boolean, TransportLiveness | undefined];
export declare function p_Session_peer_implementation(f: number, w$: number): [boolean, string | undefined];
export declare function p_Waiter_poll_future(f: number, w$: number): [boolean, void];
export declare function p_announce_Consumer_next(f: number, w$: number): [boolean, AnnounceEvent | undefined];
export declare function p_announce_Consumer_poll_synced(f: number, w$: number): [boolean, void];
export declare function p_auth_Credential_answered(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_auth_Credential_closed(f: number, w$: number): [boolean, Error_];
export declare function p_auth_Issued_closed(f: number, w$: number): [boolean, Error_];
export declare function p_auth_Request_closed(f: number, w$: number): [boolean, Error_];
export declare function p_auth_Requests_next(f: number, w$: number): [boolean, AuthRequest | undefined];
export declare function p_auth_Tokens_answered(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_auth_Watch_changed(f: number, w$: number): [boolean, rt.Result<AuthGrant | undefined, Error_>];
export declare function p_bandwidth_Consumer_changed(f: number, w$: number): [boolean, rt.Result<BandwidthRate | undefined, Error_>];
export declare function p_bandwidth_Demand_wanted_changed(f: number, w$: number): [boolean, rt.Result<boolean, Error_>];
export declare function p_bandwidth_Limit_changed(f: number, w$: number): [boolean, BandwidthCap | undefined];
export declare function p_broadcast_Consumer_closed(f: number, w$: number): [boolean, void];
export declare function p_broadcast_DatagramRequests_requested(f: number, w$: number): [boolean, rt.Result<DatagramRequest, Error_>];
export declare function p_broadcast_Demand_wanted_changed(f: number, w$: number): [boolean, rt.Result<boolean, Error_>];
export declare function p_broadcast_Lister_poll_unwanted(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_broadcast_Lister_poll_wanted(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_broadcast_Requests_closed(f: number, w$: number): [boolean, void];
export declare function p_broadcast_Requests_requested_track(f: number, w$: number): [boolean, rt.Result<TrackRequest, Error_>];
export declare function p_broadcast_Tracks_next(f: number, w$: number): [boolean, rt.Result<BroadcastTracksEvent | undefined, Error_>];
export declare function p_clock_Deadline_poll(f: number, w$: number): [boolean, void];
export declare function p_clock_Interval_tick(f: number, w$: number): [boolean, ClockInstant];
export declare function p_clock_drive(f: number, w$: number): [boolean, string];
export declare function p_clock_sleep(f: number, w$: number): [boolean, void];
export declare function p_clock_sleep_until(f: number, w$: number): [boolean, void];
export declare function p_clock_timeout(f: number, w$: number): [boolean, rt.Result<unknown, ClockElapsed>];
export declare function p_clock_timeout_at(f: number, w$: number): [boolean, rt.Result<unknown, ClockElapsed>];
export declare function p_coop_Budget_poll_yield(f: number, w$: number): [boolean, void];
export declare function p_datagram_Consumer_info(f: number, w$: number): [boolean, rt.Result<DatagramInfo, Error_>];
export declare function p_datagram_Consumer_recv(f: number, w$: number): [boolean, rt.Result<DatagramDatagram | undefined, Error_>];
export declare function p_datagram_Producer_priority_changed(f: number, w$: number): [boolean, number | undefined];
export declare function p_frame_Consumer_read_all(f: number, w$: number): [boolean, rt.Result<rt.Bytes, Error_>];
export declare function p_frame_Consumer_read_chunk(f: number, w$: number): [boolean, rt.Result<rt.Bytes | undefined, Error_>];
export declare function p_goaway_Consumer_poll(f: number, w$: number): [boolean, rt.Result<GoawayGoaway, Error_>];
export declare function p_group_Consumer_finished(f: number, w$: number): [boolean, rt.Result<rt.u64, Error_>];
export declare function p_group_Consumer_next_frame(f: number, w$: number): [boolean, rt.Result<FrameConsumer | undefined, Error_>];
export declare function p_group_Consumer_read_frame(f: number, w$: number): [boolean, rt.Result<FrameFrame | undefined, Error_>];
export declare function p_group_Demand_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_group_Demand_wanted_changed(f: number, w$: number): [boolean, rt.Result<boolean, Error_>];
export declare function p_group_Producer_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_group_Producer_ready(f: number, w$: number): [boolean, void];
export declare function p_hang_catalog_Consumer_poll_info(f: number, w$: number): [boolean, rt.Result<TrackInfo, HangError>];
export declare function p_hang_catalog_Consumer_poll_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalog | undefined, HangError>];
export declare function p_kuic_sock_admission_Admission_close(f: number, w$: number): [boolean, ClockInstant];
export declare function p_meta_Consumer_subscribe(f: number, w$: number): [boolean, rt.Result<MetaSubscriber, Error_>];
export declare function p_meta_Group_next_header(f: number, w$: number): [boolean, rt.Result<FrameInfo | undefined, Error_>];
export declare function p_meta_Subscriber_finished(f: number, w$: number): [boolean, rt.Result<TrackPosition, Error_>];
export declare function p_meta_Subscriber_recv_group(f: number, w$: number): [boolean, rt.Result<MetaGroup | undefined, Error_>];
export declare function p_moq_tokio_quic_demux_WebRtc_recv(f: number, w$: number): [boolean, MoqTokioQuicDemuxDatagram | undefined];
export declare function p_moq_tokio_websocket_Listener_bind(f: number, w$: number): [boolean, rt.Result<MoqTokioWebsocketListener, MoqTokioWebsocketError>];
export declare function p_mux_Binding_broadcast(f: number, w$: number): [boolean, rt.Result<BroadcastConsumer, MuxError>];
export declare function p_mux_Linger_unit_wait(f: number, w$: number): [boolean, void];
export declare function p_mux_Source_catalog_Ext(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumerExt, MuxError>];
export declare function p_mux_Source_catalog_Extra(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumerExtra, MuxError>];
export declare function p_mux_Source_catalog_unit(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumer, MuxError>];
export declare function p_mux_Source_resolve(f: number, w$: number): [boolean, rt.Result<BroadcastConsumer, MuxError>];
export declare function p_mux_Source_subscribe_track(f: number, w$: number): [boolean, rt.Result<TrackSubscriber, MuxError>];
export declare function p_mux_catalog_Consumer_Ext_new(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumerExt, MuxError>];
export declare function p_mux_catalog_Consumer_Extra_new(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumerExtra, MuxError>];
export declare function p_mux_catalog_Consumer_new(f: number, w$: number): [boolean, rt.Result<MuxCatalogConsumer, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Ext_info(f: number, w$: number): [boolean, rt.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Ext_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalogExt | undefined, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Extra_info(f: number, w$: number): [boolean, rt.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_Extra_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>];
export declare function p_mux_catalog_hang_Consumer_info(f: number, w$: number): [boolean, rt.Result<TrackInfo, MuxError>];
export declare function p_mux_catalog_hang_Consumer_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalog | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_Ext_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalogExt | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_Extra_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalogExtra | undefined, MuxError>];
export declare function p_mux_catalog_msf_Consumer_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedCatalog | undefined, MuxError>];
export declare function p_mux_container_Consumer_cts_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_fmp4_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxContainerFmp4Error>];
export declare function p_mux_container_Consumer_hang_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_legacy_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_loc_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_Consumer_raw_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerRead | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_cts_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_fmp4_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxContainerFmp4Error>];
export declare function p_mux_container_GroupConsumer_hang_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_legacy_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_loc_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_GroupConsumer_raw_Wire_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_Producer_cts_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_cts_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_fmp4_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_hang_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_legacy_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_loc_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_AudioConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_BinaryConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_JsonConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_TextConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_VideoConfig_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_Producer_raw_Wire_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_mux_container_fmp4_Muxer_read(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame[], MuxError>];
export declare function p_mux_container_ts_Export_Consumer_next(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Follower_Release_next(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Follower_next(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_container_ts_Release_new(f: number, w$: number): [boolean, rt.Result<MuxContainerTsRelease, MuxError>];
export declare function p_mux_container_ts_Release_next(f: number, w$: number): [boolean, rt.Result<MuxContainerFrame | undefined, MuxError>];
export declare function p_mux_follow_Identities_next(f: number, w$: number): [boolean, rt.Result<BroadcastConsumer | undefined, MuxError>];
export declare function p_mux_json_Consumer_Json_from_track(f: number, w$: number): [boolean, rt.Result<MuxJsonConsumerJson, MuxError>];
export declare function p_mux_json_Consumer_Json_latest(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedJson | undefined, MuxError>];
export declare function p_mux_json_Consumer_Json_next(f: number, w$: number): [boolean, rt.Result<MoqJsonTimedJson | undefined, MuxError>];
export declare function p_mux_json_Snapshot_Json_refresh(f: number, w$: number): [boolean, rt.Result<undefined, MuxError>];
export declare function p_mux_rate_Grant_next(f: number, w$: number): [boolean, rt.Result<MuxRateTarget, Error_>];
export declare function p_mux_sync_Consumer_changed(f: number, w$: number): [boolean, MuxSyncSchedule];
export declare function p_mux_sync_Track_delay_changed(f: number, w$: number): [boolean, rt.Duration];
export declare function p_origin_Claim_requested(f: number, w$: number): [boolean, OriginRequest | undefined];
export declare function p_origin_Consumer_request(f: number, w$: number): [boolean, rt.Result<BroadcastConsumer, Error_>];
export declare function p_origin_Following_available(f: number, w$: number): [boolean, rt.Result<BroadcastConsumer | undefined, Error_>];
export declare function p_origin_Request_unwanted(f: number, w$: number): [boolean, void];
export declare function p_origin_Routes_next(f: number, w$: number): [boolean, OriginRouteEvent | undefined];
export declare function p_origin_Routes_poll_synced(f: number, w$: number): [boolean, void];
export declare function p_reconnect_Dials_Error_next(f: number, w$: number): [boolean, ReconnectDialError | undefined];
export declare function p_server_Handshake_expired(f: number, w$: number): [boolean, void];
export declare function p_server_Handshake_ok(f: number, w$: number): [boolean, rt.Result<[Session, Driver], Error_>];
export declare function p_tokio_Client_close(f: number, w$: number): [boolean, void];
export declare function p_tokio_Connecting_close(f: number, w$: number): [boolean, rt.Result<undefined, TokioError>];
export declare function p_tokio_Connecting_poll_established(f: number, w$: number): [boolean, rt.Result<TokioConnection, TokioError>];
export declare function p_tokio_Connection_close(f: number, w$: number): [boolean, rt.Result<undefined, TokioError>];
export declare function p_tokio_Connection_closed(f: number, w$: number): [boolean, rt.Result<undefined, TokioError>];
export declare function p_tokio_Connection_drain(f: number, w$: number): [boolean, rt.Result<undefined, TokioError>];
export declare function p_tokio_Server_bind(f: number, w$: number): [boolean, rt.Result<TokioServerListener, TokioError>];
export declare function p_tokio_Server_listen(f: number, w$: number): [boolean, rt.Result<TokioServerListener, TokioError>];
export declare function p_tokio_Server_serve_publish(f: number, w$: number): [boolean, rt.Result<undefined, TokioError>];
export declare function p_tokio_connection_Monitor_poll_presence(f: number, w$: number): [boolean, rt.Result<StatsPresence, TokioError>];
export declare function p_tokio_connection_Monitor_presence_changed(f: number, w$: number): [boolean, rt.Result<StatsPresence, TokioError>];
export declare function p_tokio_connection_Monitor_state_changed(f: number, w$: number): [boolean, rt.Result<MoqTokioConnectionObservation, TokioError>];
export declare function p_tokio_server_Listener_accept(f: number, w$: number): [boolean, rt.Result<TokioServerRequest, TokioError>];
export declare function p_tokio_server_Listener_close(f: number, w$: number): [boolean, void];
export declare function p_tokio_server_Listener_close_streams(f: number, w$: number): [boolean, void];
export declare function p_tokio_server_Request_expired(f: number, w$: number): [boolean, void];
export declare function p_tokio_server_Request_ok(f: number, w$: number): [boolean, rt.Result<Session, TokioError>];
export declare function p_track_Consumer_fetch_group(f: number, w$: number): [boolean, rt.Result<GroupConsumer, Error_>];
export declare function p_track_Consumer_info(f: number, w$: number): [boolean, rt.Result<TrackInfo, Error_>];
export declare function p_track_Consumer_largest(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_track_Consumer_subscribe(f: number, w$: number): [boolean, rt.Result<TrackSubscriber, Error_>];
export declare function p_track_Control_refresh(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Demand_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Demand_refresh(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Demand_wanted_changed(f: number, w$: number): [boolean, rt.Result<boolean, Error_>];
export declare function p_track_FillGroups_unwanted(f: number, w$: number): [boolean, void];
export declare function p_track_FillGroups_wanted_changed(f: number, w$: number): [boolean, rt.u64 | undefined];
export declare function p_track_Finished_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Ordered_finished(f: number, w$: number): [boolean, rt.Result<TrackPosition, Error_>];
export declare function p_track_Ordered_largest(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_track_Ordered_next_group(f: number, w$: number): [boolean, rt.Result<GroupConsumer | undefined, Error_>];
export declare function p_track_Ordered_next_item(f: number, w$: number): [boolean, rt.Result<TrackItem | undefined, Error_>];
export declare function p_track_Ordered_refresh(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Producer_closed(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function p_track_Producer_subscription_changed(f: number, w$: number): [boolean, rt.Result<TrackSubscription | undefined, Error_>];
export declare function p_track_Request_subscription_changed(f: number, w$: number): [boolean, TrackSubscription | undefined];
export declare function p_track_Requests_requested_fill(f: number, w$: number): [boolean, rt.Result<TrackFillGroups, Error_>];
export declare function p_track_Subscriber_finished(f: number, w$: number): [boolean, rt.Result<TrackPosition, Error_>];
export declare function p_track_Subscriber_largest(f: number, w$: number): [boolean, TrackPosition | undefined];
export declare function p_track_Subscriber_newest_group(f: number, w$: number): [boolean, rt.Result<GroupConsumer | undefined, Error_>];
export declare function p_track_Subscriber_recv_group(f: number, w$: number): [boolean, rt.Result<GroupConsumer | undefined, Error_>];
export declare function p_track_Subscriber_refresh(f: number, w$: number): [boolean, rt.Result<undefined, Error_>];
export declare function r_InvalidPrefix(p: number, o: boolean): InvalidPrefix;
export declare function r_IoErrorKind(p: number, o: boolean): IoErrorKind;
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
export declare function r_kuic_Rate(p: number, o: boolean): KuicRate;
export declare function r_moq_tokio_connect_Error(p: number, o: boolean): MoqTokioConnectError;
export declare function r_mux_codec_aac_adts_Error(p: number, o: boolean): MuxCodecAacAdtsError;
export declare function r_mux_codec_flac_Config(p: number, o: boolean): MuxCodecFlacConfig;
export declare function r_mux_codec_h264_Sps(p: number, o: boolean): MuxCodecH264Sps;
export declare function r_mux_codec_mp3_Config(p: number, o: boolean): MuxCodecMp3Config;
export declare function r_mux_codec_opus_Error(p: number, o: boolean): MuxCodecOpusError;
export declare function r_mux_codec_opus_Mapping(p: number, o: boolean): MuxCodecOpusMapping;
export declare function r_mux_container_Delay(p: number, o: boolean): MuxContainerDelay;
export declare function r_mux_container_Frame(p: number, o: boolean): MuxContainerFrame;
export declare function r_mux_container_Playout(p: number, o: boolean): MuxContainerPlayout;
export declare function r_mux_container_fmp4_Fragment(p: number, o: boolean): MuxContainerFmp4Fragment;
export declare function r_mux_container_ts_Descriptor(p: number, o: boolean): MuxContainerTsDescriptor;
export declare function r_mux_container_ts_Step(p: number, o: boolean): MuxContainerTsStep;
export declare function r_mux_rate_Target(p: number, o: boolean): MuxRateTarget;
export declare function r_option_Level(p: number, o: boolean): Level | undefined;
export declare function r_option_SessionError(p: number, o: boolean): SessionError | undefined;
export declare function r_option_StreamError(p: number, o: boolean): StreamError | undefined;
export declare function r_option_Timescale(p: number, o: boolean): Timescale | undefined;
export declare function r_option_Timestamp(p: number, o: boolean): Timestamp | undefined;
export declare function r_option_bandwidth_Rate(p: number, o: boolean): BandwidthRate | undefined;
export declare function r_option_bool(p: number, o: boolean): boolean | undefined;
export declare function r_option_clock_Instant(p: number, o: boolean): ClockInstant | undefined;
export declare function r_option_clock_Wall(p: number, o: boolean): ClockWall | undefined;
export declare function r_option_datagram_Datagram(p: number, o: boolean): DatagramDatagram | undefined;
export declare function r_option_duration(p: number, o: boolean): rt.Duration | undefined;
export declare function r_option_f64(p: number, o: boolean): rt.f64 | undefined;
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
export declare function r_option_i32(p: number, o: boolean): number | undefined;
export declare function r_option_i64(p: number, o: boolean): rt.i64 | undefined;
export declare function r_option_i8(p: number, o: boolean): number | undefined;
export declare function r_option_ip_addr(p: number, o: boolean): rt.IpAddr | undefined;
export declare function r_option_kuic_Rate(p: number, o: boolean): KuicRate | undefined;
export declare function r_option_kuic_sock_udp_EcnCodepoint(p: number, o: boolean): KuicSockUdpEcnCodepoint | undefined;
export declare function r_option_moq_tokio_quic_CongestionControl(p: number, o: boolean): MoqTokioQuicCongestionControl | undefined;
export declare function r_option_mux_catalog_CatalogFormat(p: number, o: boolean): MuxCatalogCatalogFormat | undefined;
export declare function r_option_mux_codec_opus_Mapping(p: number, o: boolean): MuxCodecOpusMapping | undefined;
export declare function r_option_mux_container_Frame(p: number, o: boolean): MuxContainerFrame | undefined;
export declare function r_option_mux_container_fmp4_Fragment(p: number, o: boolean): MuxContainerFmp4Fragment | undefined;
export declare function r_option_mux_rate_Target(p: number, o: boolean): MuxRateTarget | undefined;
export declare function r_option_non_zero_u64(p: number, o: boolean): rt.u64 | undefined;
export declare function r_option_rustls_client_TicketRequest(p: number, o: boolean): RustlsClientTicketRequest | undefined;
export declare function r_option_setup_Role(p: number, o: boolean): SetupRole | undefined;
export declare function r_option_setup_Token(p: number, o: boolean): SetupToken | undefined;
export declare function r_option_socket_addr(p: number, o: boolean): rt.SocketAddr | undefined;
export declare function r_option_socket_addr_v4(p: number, o: boolean): rt.SocketAddrV4 | undefined;
export declare function r_option_socket_addr_v6(p: number, o: boolean): rt.SocketAddrV6 | undefined;
export declare function r_option_tokio_ConnectError(p: number, o: boolean): TokioConnectError | undefined;
export declare function r_option_tokio_Transport(p: number, o: boolean): TokioTransport | undefined;
export declare function r_option_tokio_listen_Bind(p: number, o: boolean): TokioListenBind | undefined;
export declare function r_option_track_Position(p: number, o: boolean): TrackPosition | undefined;
export declare function r_option_transport_Liveness(p: number, o: boolean): TransportLiveness | undefined;
export declare function r_option_tuple_u32_u32(p: number, o: boolean): [number, number] | undefined;
export declare function r_option_tuple_usize_usize(p: number, o: boolean): [rt.u64, rt.u64] | undefined;
export declare function r_option_u16(p: number, o: boolean): number | undefined;
export declare function r_option_u32(p: number, o: boolean): number | undefined;
export declare function r_option_u64(p: number, o: boolean): rt.u64 | undefined;
export declare function r_option_u8(p: number, o: boolean): number | undefined;
export declare function r_option_usize(p: number, o: boolean): rt.u64 | undefined;
export declare function r_origin_Cost(p: number, o: boolean): OriginCost;
export declare function r_origin_Priority(p: number, o: boolean): OriginPriority;
export declare function r_rustls_client_TicketRequest(p: number, o: boolean): RustlsClientTicketRequest;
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
export declare function r_tokio_listen_Bind(p: number, o: boolean): TokioListenBind;
export declare function r_track_Position(p: number, o: boolean): TrackPosition;
export declare function r_track_Range(p: number, o: boolean): TrackRange;
export declare function r_track_Start(p: number, o: boolean): TrackStart;
export declare function r_transport_Limits(p: number, o: boolean): TransportLimits;
export declare function r_transport_ReceiveWindow(p: number, o: boolean): TransportReceiveWindow;
export declare function r_tuple_stats_Tier_stats_Activity(p: number, o: boolean): [StatsTier, StatsActivity];
export declare function r_tuple_stats_Tier_stats_Message_stats_Totals(p: number, o: boolean): [StatsTier, StatsMessage, StatsTotals];
export declare function r_tuple_stats_Tier_stats_Presence(p: number, o: boolean): [StatsTier, StatsPresence];
export declare function r_tuple_stats_Tier_stats_Role_stats_Traffic(p: number, o: boolean): [StatsTier, StatsRole, StatsTraffic];
export declare function r_tuple_string_Json(p: number, o: boolean): [string, Json];
export declare function r_tuple_string_Json_2(p: number, o: boolean): [string, Json];
export declare function r_tuple_string_hang_catalog_AudioConfig(p: number, o: boolean): [string, HangCatalogAudioConfig];
export declare function r_tuple_string_hang_catalog_AudioConfig_2(p: number, o: boolean): [string, HangCatalogAudioConfig];
export declare function r_tuple_string_hang_catalog_BinaryConfig(p: number, o: boolean): [string, HangCatalogBinaryConfig];
export declare function r_tuple_string_hang_catalog_Include(p: number, o: boolean): [string, HangCatalogInclude];
export declare function r_tuple_string_hang_catalog_JsonConfig(p: number, o: boolean): [string, HangCatalogJsonConfig];
export declare function r_tuple_string_hang_catalog_TextConfig(p: number, o: boolean): [string, HangCatalogTextConfig];
export declare function r_tuple_string_hang_catalog_VideoConfig(p: number, o: boolean): [string, HangCatalogVideoConfig];
export declare function r_tuple_string_hang_catalog_VideoConfig_2(p: number, o: boolean): [string, HangCatalogVideoConfig];
export declare function r_tuple_string_hang_echo_Rendition(p: number, o: boolean): [string, HangEchoRendition];
export declare function r_tuple_string_hang_stats_Rendition(p: number, o: boolean): [string, HangStatsRendition];
export declare function r_tuple_string_mux_container_ts_Track(p: number, o: boolean): [string, MuxContainerTsTrack];
export declare function r_tuple_string_u64(p: number, o: boolean): [string, rt.u64];
export declare function r_tuple_u16_mux_container_ts_stats_Stream(p: number, o: boolean): [number, MuxContainerTsStatsStream];
export declare function r_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): [number, ([number, MuxContainerTsSiEntry])[]];
export declare function r_tuple_u32_u32(p: number, o: boolean): [number, number];
export declare function r_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): [number, MuxContainerTsSiEntry];
export declare function r_tuple_usize_usize(p: number, o: boolean): [rt.u64, rt.u64];
export declare function r_vec_Prefix(p: number, o: boolean): Prefix[];
export declare function r_vec_Version(p: number, o: boolean): Version[];
export declare function r_vec_Version_2(p: number, o: boolean): Version[];
export declare function r_vec_Version_3(p: number, o: boolean): Version[];
export declare function r_vec_auth_Token(p: number, o: boolean): AuthToken[];
export declare function r_vec_broadcast_Producer(p: number, o: boolean): BroadcastProducer[];
export declare function r_vec_bytes(p: number, o: boolean): Uint8Array[];
export declare function r_vec_bytes_2(p: number, o: boolean): Uint8Array[];
export declare function r_vec_hang_health_Evidence(p: number, o: boolean): HangHealthEvidence[];
export declare function r_vec_i32(p: number, o: boolean): Int32Array;
export declare function r_vec_kuic_sock_demux_Discard(p: number, o: boolean): KuicSockDemuxDiscard[];
export declare function r_vec_moq_tokio_accept_Failure(p: number, o: boolean): MoqTokioAcceptFailure[];
export declare function r_vec_moq_tokio_accept_Health(p: number, o: boolean): MoqTokioAcceptHealth[];
export declare function r_vec_moq_tokio_connect_Addr(p: number, o: boolean): MoqTokioConnectAddr[];
export declare function r_vec_mux_container_Frame(p: number, o: boolean): MuxContainerFrame[];
export declare function r_vec_mux_container_ts_Descriptor(p: number, o: boolean): MuxContainerTsDescriptor[];
export declare function r_vec_path(p: number, o: boolean): rt.PathBuf[];
export declare function r_vec_rustls_CertCompressor(p: number, o: boolean): RustlsCertCompressor[];
export declare function r_vec_rustls_CertDecompressor(p: number, o: boolean): RustlsCertDecompressor[];
export declare function r_vec_rustls_DistinguishedName(p: number, o: boolean): RustlsDistinguishedName[];
export declare function r_vec_rustls_pki_types_CertificateDer(p: number, o: boolean): RustlsPkiTypesCertificateDer[];
export declare function r_vec_rustls_pki_types_TrustAnchor(p: number, o: boolean): RustlsPkiTypesTrustAnchor[];
export declare function r_vec_socket_addr(p: number, o: boolean): rt.SocketAddr[];
export declare function r_vec_stats_Failure(p: number, o: boolean): StatsFailure[];
export declare function r_vec_stats_RefusalKind(p: number, o: boolean): StatsRefusalKind[];
export declare function r_vec_stats_RouteClose(p: number, o: boolean): StatsRouteClose[];
export declare function r_vec_stats_RouteRefusal(p: number, o: boolean): StatsRouteRefusal[];
export declare function r_vec_stats_SessionEntry(p: number, o: boolean): StatsSessionEntry[];
export declare function r_vec_stats_TrafficEntry(p: number, o: boolean): StatsTrafficEntry[];
export declare function r_vec_stats_Withdrawal(p: number, o: boolean): StatsWithdrawal[];
export declare function r_vec_string(p: number, o: boolean): string[];
export declare function r_vec_string_2(p: number, o: boolean): string[];
export declare function r_vec_string_3(p: number, o: boolean): string[];
export declare function r_vec_track_Range(p: number, o: boolean): TrackRange[];
export declare function r_vec_tuple_stats_Tier_stats_Activity(p: number, o: boolean): ([StatsTier, StatsActivity])[];
export declare function r_vec_tuple_stats_Tier_stats_Message_stats_Totals(p: number, o: boolean): ([StatsTier, StatsMessage, StatsTotals])[];
export declare function r_vec_tuple_stats_Tier_stats_Presence(p: number, o: boolean): ([StatsTier, StatsPresence])[];
export declare function r_vec_tuple_stats_Tier_stats_Role_stats_Traffic(p: number, o: boolean): ([StatsTier, StatsRole, StatsTraffic])[];
export declare function r_vec_tuple_string_Json(p: number, o: boolean): ([string, Json])[];
export declare function r_vec_tuple_string_Json_2(p: number, o: boolean): ([string, Json])[];
export declare function r_vec_tuple_string_hang_catalog_AudioConfig(p: number, o: boolean): ([string, HangCatalogAudioConfig])[];
export declare function r_vec_tuple_string_hang_catalog_AudioConfig_2(p: number, o: boolean): ([string, HangCatalogAudioConfig])[];
export declare function r_vec_tuple_string_hang_catalog_BinaryConfig(p: number, o: boolean): ([string, HangCatalogBinaryConfig])[];
export declare function r_vec_tuple_string_hang_catalog_Include(p: number, o: boolean): ([string, HangCatalogInclude])[];
export declare function r_vec_tuple_string_hang_catalog_JsonConfig(p: number, o: boolean): ([string, HangCatalogJsonConfig])[];
export declare function r_vec_tuple_string_hang_catalog_TextConfig(p: number, o: boolean): ([string, HangCatalogTextConfig])[];
export declare function r_vec_tuple_string_hang_catalog_VideoConfig(p: number, o: boolean): ([string, HangCatalogVideoConfig])[];
export declare function r_vec_tuple_string_hang_catalog_VideoConfig_2(p: number, o: boolean): ([string, HangCatalogVideoConfig])[];
export declare function r_vec_tuple_string_hang_echo_Rendition(p: number, o: boolean): ([string, HangEchoRendition])[];
export declare function r_vec_tuple_string_hang_stats_Rendition(p: number, o: boolean): ([string, HangStatsRendition])[];
export declare function r_vec_tuple_string_mux_container_ts_Track(p: number, o: boolean): ([string, MuxContainerTsTrack])[];
export declare function r_vec_tuple_string_u64(p: number, o: boolean): ([string, rt.u64])[];
export declare function r_vec_tuple_u16_mux_container_ts_stats_Stream(p: number, o: boolean): ([number, MuxContainerTsStatsStream])[];
export declare function r_vec_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): ([number, ([number, MuxContainerTsSiEntry])[]])[];
export declare function r_vec_tuple_u8_mux_container_ts_SiEntry(p: number, o: boolean): ([number, MuxContainerTsSiEntry])[];
export declare function r_vec_u32(p: number, o: boolean): Uint32Array;
export declare function t0(f: () => string, r$: number): void;
export declare function t1(f: (a0: HangCatalog) => void, p0: number): void;
export declare function t2(f: (a0: HangCatalog_Extra) => void, p0: number): void;
export declare function t3(f: (a0: HangCatalogExt) => void, p0: number): void;
export declare function t4(f: (a0: ClockInstant, a1: Waiter) => rt.Result<ClockInstant | undefined, string>, p0: bigint, p1: number, p2: number, p3: number): number;
export declare function t_clock_Instant(p: number, v: ClockInstant): void;
export declare function t_option_clock_Instant(p: number, v: ClockInstant | undefined): void;
export declare function w_InvalidPrefix(p: number, v: InvalidPrefix): void;
export declare function w_IoErrorKind(p: number, v: IoErrorKind): void;
export declare function w_SessionError(p: number, v: SessionError): void;
export declare function w_StreamError(p: number, v: StreamError): void;
export declare function w_TimeOverflow(p: number, v: TimeOverflow): void;
export declare function w_Timescale(p: number, v: Timescale): void;
export declare function w_Timestamp(p: number, v: Timestamp): void;
export declare function w_bandwidth_Rate(p: number, v: BandwidthRate): void;
export declare function w_bound_u64(p: number, v: {
    readonly tag: "Included";
    readonly _0: rt.u64;
} | {
    readonly tag: "Excluded";
    readonly _0: rt.u64;
} | {
    readonly tag: "Unbounded";
}): void;
export declare function w_bounds_u64(p: number, v: {
    start: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
    end: {
        readonly tag: "Included";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Excluded";
        readonly _0: rt.u64;
    } | {
        readonly tag: "Unbounded";
    };
}): void;
export declare function w_clock_Elapsed(p: number, v: ClockElapsed): void;
export declare function w_clock_Instant(p: number, v: ClockInstant): void;
export declare function w_clock_Wall(p: number, v: ClockWall): void;
export declare function w_datagram_Datagram(p: number, v: DatagramDatagram): void;
export declare function w_frame_Frame(p: number, v: FrameFrame): void;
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
export declare function w_hang_container_Frame(p: number, v: HangContainerFrame): void;
export declare function w_hang_health_Limits_duration(p: number, v: HangHealthLimitsDuration): void;
export declare function w_hang_health_Limits_f64(p: number, v: HangHealthLimitsF64): void;
export declare function w_kuic_Rate(p: number, v: KuicRate): void;
export declare function w_moq_tokio_connect_Error(p: number, v: MoqTokioConnectError): void;
export declare function w_mux_catalog_msf_Error(p: number, v: MuxCatalogMsfError): void;
export declare function w_mux_codec_aac_adts_Error(p: number, v: MuxCodecAacAdtsError): void;
export declare function w_mux_codec_flac_Config(p: number, v: MuxCodecFlacConfig): void;
export declare function w_mux_codec_h264_Sps(p: number, v: MuxCodecH264Sps): void;
export declare function w_mux_codec_legacy_Error(p: number, v: MuxCodecLegacyError): void;
export declare function w_mux_codec_opus_Error(p: number, v: MuxCodecOpusError): void;
export declare function w_mux_codec_opus_Mapping(p: number, v: MuxCodecOpusMapping): void;
export declare function w_mux_container_Delay(p: number, v: MuxContainerDelay): void;
export declare function w_mux_container_Frame(p: number, v: MuxContainerFrame): void;
export declare function w_mux_container_Playout(p: number, v: MuxContainerPlayout): void;
export declare function w_mux_container_ReorderError(p: number, v: MuxContainerReorderError): void;
export declare function w_mux_container_TimestampRewind(p: number, v: MuxContainerTimestampRewind): void;
export declare function w_mux_container_cts_Wire(p: number, v: MuxContainerCtsWire): void;
export declare function w_mux_container_fmp4_Chunk(p: number, v: MuxContainerFmp4Chunk): void;
export declare function w_mux_container_fmp4_Fragment(p: number, v: MuxContainerFmp4Fragment): void;
export declare function w_mux_container_legacy_Wire(p: number, v: MuxContainerLegacyWire): void;
export declare function w_mux_container_loc_Wire(p: number, v: MuxContainerLocWire): void;
export declare function w_mux_container_mp4_Chapter(p: number, v: MuxContainerMp4Chapter): void;
export declare function w_mux_container_raw_Wire(p: number, v: MuxContainerRawWire): void;
export declare function w_mux_container_ts_Descriptor(p: number, v: MuxContainerTsDescriptor): void;
export declare function w_mux_container_ts_Step(p: number, v: MuxContainerTsStep): void;
export declare function w_mux_import_Format(p: number, v: MuxImportFormat): void;
export declare function w_mux_rate_Target(p: number, v: MuxRateTarget): void;
export declare function w_option_Timescale(p: number, v: Timescale | undefined): void;
export declare function w_option_Timestamp(p: number, v: Timestamp | undefined): void;
export declare function w_option_bandwidth_Rate(p: number, v: BandwidthRate | undefined): void;
export declare function w_option_bool(p: number, v: boolean | undefined): void;
export declare function w_option_clock_Instant(p: number, v: ClockInstant | undefined): void;
export declare function w_option_clock_Wall(p: number, v: ClockWall | undefined): void;
export declare function w_option_duration(p: number, v: rt.Duration | undefined): void;
export declare function w_option_f64(p: number, v: rt.f64 | undefined): void;
export declare function w_option_hang_catalog_AudioLayout(p: number, v: HangCatalogAudioLayout | undefined): void;
export declare function w_option_hang_catalog_Clock(p: number, v: HangCatalogClock | undefined): void;
export declare function w_option_hang_catalog_ColorRange(p: number, v: HangCatalogColorRange | undefined): void;
export declare function w_option_hang_catalog_ContentLight(p: number, v: HangCatalogContentLight | undefined): void;
export declare function w_option_hang_catalog_Display(p: number, v: HangCatalogDisplay | undefined): void;
export declare function w_option_hang_catalog_Mastering(p: number, v: HangCatalogMastering | undefined): void;
export declare function w_option_hang_catalog_Stereo(p: number, v: HangCatalogStereo | undefined): void;
export declare function w_option_hang_catalog_VideoCodec(p: number, v: HangCatalogVideoCodec | undefined): void;
export declare function w_option_i64(p: number, v: rt.i64 | undefined): void;
export declare function w_option_ip_addr(p: number, v: rt.IpAddr | undefined): void;
export declare function w_option_kuic_Rate(p: number, v: KuicRate | undefined): void;
export declare function w_option_moq_tokio_quic_CongestionControl(p: number, v: MoqTokioQuicCongestionControl | undefined): void;
export declare function w_option_mux_codec_opus_Mapping(p: number, v: MuxCodecOpusMapping | undefined): void;
export declare function w_option_non_zero_u64(p: number, v: rt.u64 | undefined): void;
export declare function w_option_rustls_client_TicketRequest(p: number, v: RustlsClientTicketRequest | undefined): void;
export declare function w_option_socket_addr(p: number, v: rt.SocketAddr | undefined): void;
export declare function w_option_socket_addr_v4(p: number, v: rt.SocketAddrV4 | undefined): void;
export declare function w_option_socket_addr_v6(p: number, v: rt.SocketAddrV6 | undefined): void;
export declare function w_option_tokio_listen_Bind(p: number, v: TokioListenBind | undefined): void;
export declare function w_option_u16(p: number, v: number | undefined): void;
export declare function w_option_u32(p: number, v: number | undefined): void;
export declare function w_option_u64(p: number, v: rt.u64 | undefined): void;
export declare function w_option_u8(p: number, v: number | undefined): void;
export declare function w_option_usize(p: number, v: rt.u64 | undefined): void;
export declare function w_origin_Cost(p: number, v: OriginCost): void;
export declare function w_origin_Priority(p: number, v: OriginPriority): void;
export declare function w_range_u64(p: number, v: {
    start: rt.u64;
    end: rt.u64;
}): void;
export declare function w_rustls_ProtocolVersion(p: number, v: RustlsProtocolVersion): void;
export declare function w_rustls_client_TicketRequest(p: number, v: RustlsClientTicketRequest): void;
export declare function w_rustls_crypto_hpke_HpkePublicKey(p: number, v: RustlsCryptoHpkeHpkePublicKey): void;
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
export declare function w_tokio_listen_Bind(p: number, v: TokioListenBind): void;
export declare function w_track_Position(p: number, v: TrackPosition): void;
export declare function w_track_Range(p: number, v: TrackRange): void;
export declare function w_track_Start(p: number, v: TrackStart): void;
export declare function w_transport_Limits(p: number, v: TransportLimits): void;
export declare function w_transport_LimitsError(p: number, v: TransportLimitsError): void;
export declare function w_transport_ReceiveWindow(p: number, v: TransportReceiveWindow): void;
export declare function w_transport_memory_Error(p: number, v: TransportMemoryError): void;
export declare function w_tuple_string_Json(p: number, v: [string, Json]): void;
export declare function w_tuple_string_hang_catalog_AudioConfig(p: number, v: [string, HangCatalogAudioConfig]): void;
export declare function w_tuple_string_hang_catalog_BinaryConfig(p: number, v: [string, HangCatalogBinaryConfig]): void;
export declare function w_tuple_string_hang_catalog_Include(p: number, v: [string, HangCatalogInclude]): void;
export declare function w_tuple_string_hang_catalog_JsonConfig(p: number, v: [string, HangCatalogJsonConfig]): void;
export declare function w_tuple_string_hang_catalog_TextConfig(p: number, v: [string, HangCatalogTextConfig]): void;
export declare function w_tuple_string_hang_catalog_VideoConfig(p: number, v: [string, HangCatalogVideoConfig]): void;
export declare function w_tuple_string_hang_echo_Rendition(p: number, v: [string, HangEchoRendition]): void;
export declare function w_tuple_string_hang_stats_Rendition(p: number, v: [string, HangStatsRendition]): void;
export declare function w_tuple_string_mux_container_ts_Track(p: number, v: [string, MuxContainerTsTrack]): void;
export declare function w_tuple_string_u64(p: number, v: [string, rt.u64]): void;
export declare function w_tuple_u16_mux_container_ts_stats_Stream(p: number, v: [number, MuxContainerTsStatsStream]): void;
export declare function w_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: [number, ([number, MuxContainerTsSiEntry])[]]): void;
export declare function w_tuple_u8_mux_container_ts_SiEntry(p: number, v: [number, MuxContainerTsSiEntry]): void;
export declare function w_vec_Timestamp(p: number, v: Timestamp[] | undefined): void;
export declare function w_vec_Version(p: number, v: Version[] | undefined): void;
export declare function w_vec_auth_Token(p: number, v: AuthToken[] | undefined): void;
export declare function w_vec_broadcast_Producer(p: number, v: BroadcastProducer[] | undefined): void;
export declare function w_vec_bytes(p: number, v: Uint8Array[] | undefined): void;
export declare function w_vec_bytes_2(p: number, v: Uint8Array[] | undefined): void;
export declare function w_vec_bytes_3(p: number, v: Uint8Array[] | undefined): void;
export declare function w_vec_bytes_4(p: number, v: Uint8Array[] | undefined): void;
export declare function w_vec_hang_health_Evidence(p: number, v: HangHealthEvidence[] | undefined): void;
export declare function w_vec_i32(p: number, v: Int32Array | undefined): void;
export declare function w_vec_moq_tokio_connect_Addr(p: number, v: MoqTokioConnectAddr[] | undefined): void;
export declare function w_vec_mux_container_Frame(p: number, v: MuxContainerFrame[] | undefined): void;
export declare function w_vec_mux_container_Frame_2(p: number, v: MuxContainerFrame[] | undefined): void;
export declare function w_vec_mux_container_mp4_Chapter(p: number, v: MuxContainerMp4Chapter[] | undefined): void;
export declare function w_vec_mux_container_ts_Descriptor(p: number, v: MuxContainerTsDescriptor[] | undefined): void;
export declare function w_vec_path(p: number, v: rt.PathBuf[] | undefined): void;
export declare function w_vec_rustls_CertCompressor(p: number, v: RustlsCertCompressor[] | undefined): void;
export declare function w_vec_rustls_CertDecompressor(p: number, v: RustlsCertDecompressor[] | undefined): void;
export declare function w_vec_rustls_pki_types_CertificateDer(p: number, v: RustlsPkiTypesCertificateDer[] | undefined): void;
export declare function w_vec_rustls_pki_types_TrustAnchor(p: number, v: RustlsPkiTypesTrustAnchor[] | undefined): void;
export declare function w_vec_socket_addr(p: number, v: rt.SocketAddr[] | undefined): void;
export declare function w_vec_stats_SessionEntry(p: number, v: StatsSessionEntry[] | undefined): void;
export declare function w_vec_stats_TrafficEntry(p: number, v: StatsTrafficEntry[] | undefined): void;
export declare function w_vec_string(p: number, v: string[] | undefined): void;
export declare function w_vec_track_Range(p: number, v: TrackRange[] | undefined): void;
export declare function w_vec_tuple_string_Json(p: number, v: ([string, Json])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_AudioConfig(p: number, v: ([string, HangCatalogAudioConfig])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_BinaryConfig(p: number, v: ([string, HangCatalogBinaryConfig])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_Include(p: number, v: ([string, HangCatalogInclude])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_JsonConfig(p: number, v: ([string, HangCatalogJsonConfig])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_TextConfig(p: number, v: ([string, HangCatalogTextConfig])[] | undefined): void;
export declare function w_vec_tuple_string_hang_catalog_VideoConfig(p: number, v: ([string, HangCatalogVideoConfig])[] | undefined): void;
export declare function w_vec_tuple_string_hang_echo_Rendition(p: number, v: ([string, HangEchoRendition])[] | undefined): void;
export declare function w_vec_tuple_string_hang_stats_Rendition(p: number, v: ([string, HangStatsRendition])[] | undefined): void;
export declare function w_vec_tuple_string_mux_container_ts_Track(p: number, v: ([string, MuxContainerTsTrack])[] | undefined): void;
export declare function w_vec_tuple_string_u64(p: number, v: ([string, rt.u64])[] | undefined): void;
export declare function w_vec_tuple_u16_mux_container_ts_stats_Stream(p: number, v: ([number, MuxContainerTsStatsStream])[] | undefined): void;
export declare function w_vec_tuple_u16_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: ([number, ([number, MuxContainerTsSiEntry])[]])[] | undefined): void;
export declare function w_vec_tuple_u8_mux_container_ts_SiEntry(p: number, v: ([number, MuxContainerTsSiEntry])[] | undefined): void;
export declare function w_vec_u32(p: number, v: Uint32Array | undefined): void;
export declare const imports: {
    moq_node_i_fn_0: (r$: number, data: number) => void;
    moq_node_i_fn_1: (data: number, p0: number) => void;
    moq_node_i_fn_2: (data: number, p0: number) => void;
    moq_node_i_fn_3: (data: number, p0: number) => void;
    moq_node_i_fn_4: (data: number, p0: bigint, p1: number, p2: number, p3: number) => number;
};

// index.ts
import * as rt from "./rt.ts";
import type { ClockElapsed } from "./ClockElapsed.ts";
import type { ClockInstant } from "./ClockInstant.ts";
import type { ClockInterval } from "./ClockInterval.ts";
import type { ClockRng } from "./ClockRng.ts";
import type { ClockWall } from "./ClockWall.ts";
import type { DecodeError } from "./DecodeError.ts";
import type { EncodeError } from "./EncodeError.ts";
import type { HangCatalogAudioConfig } from "./HangCatalogAudioConfig.ts";
import type { HangCatalogPriorities } from "./HangCatalogPriorities.ts";
import type { HangCatalogVideoConfig } from "./HangCatalogVideoConfig.ts";
import type { MuxCodecAnnexbError } from "./MuxCodecAnnexbError.ts";
import type { MuxContainerMp4Chapter } from "./MuxContainerMp4Chapter.ts";
import type { MuxContainerMp4Finish } from "./MuxContainerMp4Finish.ts";
import type { MuxError } from "./MuxError.ts";
import type { OriginProducer } from "./OriginProducer.ts";
import type { Path } from "./Path.ts";
import type { Timescale } from "./Timescale.ts";
import type { TokioTlsError } from "./TokioTlsError.ts";
import type { TrackInfo } from "./TrackInfo.ts";
import type { TransportMemoryConfig } from "./TransportMemoryConfig.ts";
import type { TransportMemorySession } from "./TransportMemorySession.ts";
import type { Waiter } from "./Waiter.ts";
export declare function load(path?: string | URL): Promise<void>;
export declare const PATH_MAX_PARTS: rt.u64;
export declare const PATH_MAX_BYTES: rt.u64;
export declare const SETUP_TOKEN_OUT_OF_BAND: rt.u64;
export declare const TRANSPORT_MIN_RECEIVE_WINDOW: rt.u64;
export declare const TRANSPORT_SETUP_RECEIVE_WINDOW: rt.u64;
export declare const HANG_CATALOG_MAX_SAFE_INTEGER: rt.u64;
export declare function IMPLEMENTATION(): string;
export declare function ALPNS(): string[];
export declare function clockNow(): ClockInstant;
export declare function clockWall(): ClockWall;
export declare function clockOrigin(): [ClockInstant, ClockWall];
export declare function clockRng(): ClockRng;
export declare function clockSeed(): rt.u64;
export declare function clockHostTime(): void;
export declare function clockDrive(poll: (a0: ClockInstant, a1: Waiter) => rt.Result<ClockInstant | undefined, string>): rt.Call<string>;
export declare function clockInterval(period: rt.Duration): ClockInterval;
export declare function clockIntervalAt(start: ClockInstant, period: rt.Duration): ClockInterval;
export declare function clockSleep(duration: rt.Duration): rt.Call<void>;
export declare function clockSleepUntil(at: ClockInstant): rt.Call<void>;
export declare function clockTimeout<T>(duration: rt.Duration, future: Promise<T>): rt.Call<rt.Result<T, ClockElapsed>>;
export declare function clockTimeoutAt<T>(deadline: ClockInstant, future: Promise<T>): rt.Call<rt.Result<T, ClockElapsed>>;
export declare function pathEscape(content: string): string;
export declare function pathUnescape(segment: string): string;
export declare function SERVER_DEFAULT_TIMEOUT(): rt.Duration;
export declare function varintDecodeQuic(r: rt.Place<Uint8Array>): rt.Result<rt.u64, DecodeError>;
export declare function varintEncodeQuic(value: rt.u64, w: rt.Place<Uint8Array>): rt.Result<undefined, EncodeError>;
export declare function CACHE_DEFAULT_EXPIRY(): rt.Duration;
export declare function HANG_ECHO_SUFFIX(): string;
export declare function HANG_ECHO_TRACK(): string;
export declare function hangEchoIsEcho(path: Path): boolean;
export declare function HANG_CATALOG_PRIORITY(): HangCatalogPriorities;
export declare function HANG_CONTAINER_MAX_AGE(): rt.Duration;
export declare function HANG_CONTAINER_TIMESCALE(): Timescale;
export declare function hangContainerTrackInfo(priority: number): TrackInfo;
export declare function MUX_CONTAINER_DELAY_MAX(): rt.Duration;
export declare function MUX_RATE_RETRY(): rt.Duration;
export declare function tokioTlsParseFingerprint(value: string): rt.Result<Uint8Array, TokioTlsError>;
export declare function tokioOriginSpawn(): OriginProducer;
export declare function transportMemoryPair(config: TransportMemoryConfig): [TransportMemorySession, TransportMemorySession];
export declare function muxCodecAacConfig(init: Uint8Array | rt.Bytes): rt.Result<HangCatalogAudioConfig, MuxError>;
export declare function MUX_CODEC_ANNEXB_START_CODE(): rt.Bytes;
export declare function muxCodecAnnexbFromLengthPrefixed(payload: Uint8Array | rt.Bytes, lengthSize: rt.u64, prefix: Uint8Array | rt.Bytes | undefined): rt.Result<rt.Bytes, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbBuildPrefix(nals: Uint8Array[]): rt.Bytes;
export declare function muxCodecAnnexbLengthPrefixedToAnnexb(data: Uint8Array | rt.Bytes, lengthSize: rt.u64, out: rt.Place<Uint8Array>): rt.Result<undefined, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbAfterStartCode(b: Uint8Array | rt.Bytes): rt.Result<rt.u64 | undefined, MuxCodecAnnexbError>;
export declare function muxCodecAnnexbFindStartCode(b: Uint8Array | rt.Bytes): [rt.u64, rt.u64] | undefined;
export declare function muxCodecFlacConfig(init: Uint8Array | rt.Bytes): rt.Result<HangCatalogAudioConfig, MuxError>;
export declare function muxCodecH264Config(buf: Uint8Array | rt.Bytes): rt.Result<HangCatalogVideoConfig, MuxError>;
export declare function muxCodecH265Config(buf: Uint8Array | rt.Bytes): rt.Result<HangCatalogVideoConfig, MuxError>;
export declare function muxCodecMp3Config(init: Uint8Array | rt.Bytes): rt.Result<HangCatalogAudioConfig, MuxError>;
export declare function MUX_CODEC_OPUS_WARMUP(): rt.Duration;
export declare function muxCodecOpusPacketSamples(packet: Uint8Array | rt.Bytes): number | undefined;
export declare function muxCodecOpusConfig(init: Uint8Array | rt.Bytes): rt.Result<HangCatalogAudioConfig, MuxError>;
export declare function muxContainerMp4Repair(file: rt.Reader, chapters: MuxContainerMp4Chapter[]): rt.Result<MuxContainerMp4Finish | undefined, MuxError>;

// rt.ts
declare const brand: unique symbol;
export type U64Limbs = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "u64";
};
export type I64Limbs = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "i64";
};
export type U128Limbs = {
    readonly hi: number;
    readonly w2: number;
    readonly w1: number;
    readonly lo: number;
    readonly [brand]: "u128";
};
type Num<T extends string> = number & {
    readonly [brand]?: T;
};
export type u64 = Num<"u64"> | U64Limbs;
export type i64 = Num<"i64"> | I64Limbs;
export type u128 = Num<"u128"> | U128Limbs;
export type F32Nan = {
    readonly bits: number;
    readonly [brand]: "f32";
};
export type F64Nan = {
    readonly hi: number;
    readonly lo: number;
    readonly [brand]: "f64";
};
export type f32 = Num<"f32"> | F32Nan;
export type f64 = Num<"f64"> | F64Nan;
export type Result<T, E> = {
    readonly ok: true;
    readonly value: T;
} | {
    readonly ok: false;
    readonly error: E;
};
export declare function Ok<T>(value: T): Result<T, never>;
export declare function Err<E>(error: E): Result<never, E>;
export declare const None: unique symbol;
export type None = typeof None;
export type Place<T> = {
    v: T;
};
export interface Opaque<T extends string = string> {
    readonly [brand]: T;
}
export declare class Opaque<T extends string = string> {
    #private;
    private constructor();
}
export declare function opaqueMade(bytes: Uint8Array): Opaque;
export type Duration = {
    readonly secs: u64;
    readonly nanos: number;
};
export type PathBuf = {
    readonly bytes: Uint8Array;
};
export declare function pathFrom(text: string): PathBuf;
export declare function pathText(path: PathBuf): string;
export type Ipv4Addr = {
    readonly octets: Uint8Array;
};
export type Ipv6Addr = {
    readonly octets: Uint8Array;
};
export type IpAddr = {
    readonly tag: "V4";
    readonly _0: Ipv4Addr;
} | {
    readonly tag: "V6";
    readonly _0: Ipv6Addr;
};
export type SocketAddrV4 = {
    readonly ip: Ipv4Addr;
    readonly port: number;
};
export type SocketAddrV6 = {
    readonly ip: Ipv6Addr;
    readonly port: number;
    readonly flowinfo: number;
    readonly scopeId: number;
};
export type SocketAddr = {
    readonly tag: "V4";
    readonly _0: SocketAddrV4;
} | {
    readonly tag: "V6";
    readonly _0: SocketAddrV6;
};
export type SeekFrom = "Start" | "Current" | "End";
export interface Reader {
    read(buffer: Uint8Array): number;
    seek(offset: u64 | i64, from: SeekFrom): u64;
}
export type Call<T> = Promise<T> & {
    cancel(): void;
};
export declare class Cancelled extends Error {
    constructor();
}
export type Waker = {
    wake(): void;
    [Symbol.dispose](): void;
};
export declare function opaquePut(v: Opaque, n: number, p: number): void;
type Exports = Record<string, any>;
export declare let w: Exports;
export declare function dv(): DataView;
export declare function mem(): Uint8Array<ArrayBuffer>;
export type Addr = bigint;
export declare const s: {
    d: number;
};
export declare function abort(message: string): never;
export declare function enter(): number;
export declare function leave(mark: number): void;
export declare function alloc(size: number, align: number): number;
export declare function status(p: number, what: string): void;
export interface Handle<T extends string = string> {
    readonly [brand]: T;
}
export type Kind = {
    readonly name: string;
    readonly free: number;
    readonly drop?: string;
};
export declare class Handle<T extends string = string> {
    p: number;
    readonly i: number;
    readonly k: Kind;
    readonly owned: boolean;
    n: number;
    constructor(p: number, k: Kind, owned: boolean);
    evict(): void;
    release(): void;
    [Symbol.dispose](): void;
}
export declare function open(handle: Handle): number;
export declare function openOr(handle: Handle | undefined): number;
export declare function lentHandle<T extends string>(p: number, k: Kind): Handle<T>;
export declare function put8(p: number, v: number): void;
export declare function put16(p: number, v: number): void;
export declare function put32(p: number, v: number): void;
export declare function int(v: number, min: number, max: number, what: string): number;
export declare function nonZero<T extends number | u64 | i64>(v: T): T;
export declare function f32Number(v: f32): number;
export declare function f64Number(v: f64): number;
export declare function char(v: number): number;
export declare function u64Of(hi: number, lo: number): u64;
export declare function i64Of(hi: number, lo: number): i64;
export declare function u64Halves(v: u64): [number, number];
export declare function i64Halves(v: i64): [number, number];
export declare function u64Big(v: u64): bigint;
export declare function i64Big(v: i64): bigint;
export declare function u64OfBig(v: bigint): u64;
export declare function i64OfBig(v: bigint): i64;
export declare function u64ToBig(v: u64): bigint;
export declare function i64ToBig(v: i64): bigint;
export declare function u128ToBig(v: u128): bigint;
export declare function u64FromBig(v: bigint): u64;
export declare function i64FromBig(v: bigint): i64;
export declare function u128FromBig(v: bigint): u128;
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
export declare function typedBytes(v: unknown, kind: string, size: number): Uint8Array;
export declare function encoded(text: string): Uint8Array;
export declare function putStr(dst: number, text: string): void;
export declare function putBytes(dst: number, data: Uint8Array | Bytes): void;
export declare function shared(dst: number, data: Uint8Array | Bytes | undefined): void;
export declare function putNone(dst: number): void;
export declare function isNone(p: number): boolean;
export declare function bytesLent(p: number): Uint8Array;
export declare function strLent(p: number): string;
export declare function bytes_(p: number): Uint8Array;
export declare class Bytes {
    #private;
    private constructor();
    get length(): number;
    at(index: number): number | undefined;
    slice(start?: number, end?: number): Uint8Array<ArrayBuffer>;
    [Symbol.iterator](): IterableIterator<number>;
    [Symbol.dispose](): void;
}
export declare function returnedBytes(p: number): Bytes;
export declare function str(p: number): string;
export declare function copied(dst: number, text: string, message?: boolean): void;
export declare function copiedBytes(dst: number, data: Uint8Array): void;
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
export declare function callbackPut(p: number, vtable: Addr, value: {
    close?(): void;
}): void;
export declare function lend(value: unknown): number;
export declare function find<T>(t: number): T;
export declare const fn: {
    wake: Addr;
    wakerDrop: Addr;
    free: Addr;
    poll: Addr;
    read: Addr;
    seek: Addr;
};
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
};
export declare function futurePrepare(promise: Promise<unknown>, payload?: boolean): Foreign;
export declare function futurePut(dst: number, f: Foreign): void;
export declare function futureOf(dst: number, promise: Promise<unknown>, payload?: boolean): void;
export declare function payloadGet(p: number): unknown;
export declare function readyWith<T>(value: () => T): Call<T>;
export declare function readerOf(dst: number, reader: Reader): void;
export declare function pending<T>(f: number, poll: (f: number, waker: number) => [boolean, T], free: string): Call<T>;
export declare function ready<T>(value: T): Call<T>;
export declare function failed<T>(error: unknown): Call<T>;
export type Stream<T> = AsyncIterableIterator<T>;
export declare function values<T>(next: () => Call<unknown>, none: unknown, fallible: boolean): Stream<T>;
export declare function on(mask: bigint, name: string): void;
export declare function lenAt(p: number): number;
export declare function mirror(p: number, n: number, align: number): number;
type Block = Uint8Array | Int8Array | Uint16Array | Int16Array | Uint32Array | Int32Array | BigUint64Array | BigInt64Array | Float32Array | Float64Array;
export declare function readInto(p: number, out: Block): void;
export declare function putList(p: number, at: number, n: number): void;
export declare function handleAt(p: number): number;
export declare function u64Plain(v: u64): u64;
export declare function i64Plain(v: i64): i64;
export declare function putHandle(p: number, h: Handle | undefined): void;
export type Glue = {
    readonly prefix: string;
    readonly space: string;
    readonly file: string;
    readonly contract: bigint;
    readonly stdAbi: number;
    readonly targets: readonly number[];
    readonly imports: Record<string, (...args: never[]) => unknown>;
};
export declare function load(path: string | URL, glue: Glue): Promise<void>;
export {};
