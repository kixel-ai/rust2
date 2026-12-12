// kio's timers in the clock fixture's web module, which runs no Tokio reactor, on a clock
// this script moves: `performance.now`, which the module reads its clocks from, and
// `setTimeout`, which the module's clock arms for its earliest deadline, are the script's own,
// so a deadline passes only when the script says. Each case is what kio's timers do natively:
// an accept's deadline ends it with no handshake and no poll after its first, a handshake
// before it wins and disarms it, and a cancelled accept leaves no timer behind.
// Unloading the module clears its timer, and a deadline whose wake panics leaves it able to
// unload. A queue the caller enters stays the ambient clock across calls, as it would
// natively, until its guard drops back to the module's own.
// It runs on Node, Deno, or Bun from beside the binding, with RUST2_WASM naming the module,
// and prints `ok`.

import * as clock from "./web/index.ts";
import * as Queue from "./web/Queue.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

// The script's clock, in milliseconds, and the timers armed on it.
let now = 1000;
const timers = new Map<number, { at: number; run: () => void }>();
let ids = 0;
const macrotask = globalThis.setTimeout;
Object.defineProperty(performance, "now", { value: () => now, configurable: true });
globalThis.setTimeout = ((run: () => void, ms: number) => {
	const id = ++ids;
	timers.set(id, { at: now + ms, run });
	return id;
}) as unknown as typeof setTimeout;
globalThis.clearTimeout = ((id: number) => {
	timers.delete(id);
}) as unknown as typeof clearTimeout;

/** Run every microtask queued, and those they queue. */
const settle = (): Promise<void> => new Promise((resolve) => macrotask(resolve, 0));

/** Move the clock `ms` on, running each timer due on the way at its own instant. */
async function advance(ms: number): Promise<void> {
	const end = now + ms;
	for (;;) {
		const due = [...timers].filter(([, t]) => t.at <= end).sort(([, a], [, b]) => a.at - b.at)[0];
		if (due === undefined) break;
		timers.delete(due[0]);
		now = Math.max(now, due[1].at);
		due[1].run();
		await settle();
	}
	now = end;
	await settle();
}

/** When each armed timer fires, on the script's clock. */
const armed = (): number[] => [...timers.values()].map((t) => t.at).sort((a, b) => a - b);

/** What `call` settled to so far: its value, `cancelled`, or `pending`. */
function watch<T>(call: Promise<T>): { state: T | "pending" | "cancelled" } {
	const seen: { state: T | "pending" | "cancelled" } = { state: "pending" };
	call.then(
		(value) => {
			seen.state = value;
		},
		(e) => {
			check(e instanceof std.Cancelled, `a call rejected with ${String(e)}`);
			seen.state = "cancelled";
		},
	);
	return seen;
}

const fs = process.getBuiltinModule("node:fs");
await clock.load(fs.readFileSync(process.env.RUST2_WASM!));
const secs = (secs: number): std.Duration => ({ secs, nanos: 0 });
const never = new Promise<void>(() => {});

// An accept's deadline, armed as its first poll, ends it with no handshake: the module's own
// clock, which JavaScript's timer moves, wakes it, as nothing else polls it again.
const expiring = watch(clock.accept(secs(5), never));
await settle();
check(armed().join() === "6000", `the accept armed ${armed()}`);
await advance(4999);
check(expiring.state === "pending", `the accept ended early: ${expiring.state}`);
await advance(1);
check(expiring.state === false, `the accept did not expire: ${expiring.state}`);
check(timers.size === 0, `a timer outlived the accept: ${armed()}`);

// One armed as the accept is made, before any poll, does the same.
const made = watch(clock.acceptArmed(secs(2), never));
await advance(2000);
check(made.state === false, `the armed accept did not expire: ${made.state}`);

// A handshake before the deadline wins, and disarms it.
let finish!: () => void;
const handshake = new Promise<void>((resolve) => {
	finish = resolve;
});
const accepting = watch(clock.accept(secs(5), handshake));
await advance(2000);
finish();
await settle();
check(accepting.state === true, `the handshake did not win: ${accepting.state}`);
check(timers.size === 0, `the won accept left a timer: ${armed()}`);

// The timer follows the earliest deadline: a sooner one moves it in, and once it passes,
// the later one's takes its place.
const later = watch(clock.accept(secs(5), never));
await settle();
const sooner = watch(clock.sleep(secs(3)));
await settle();
check(armed().join() === `${now + 3000}`, `the clock armed ${armed()}, not the sooner deadline`);
await advance(3000);
check(sooner.state === undefined && later.state === "pending", `the sooner deadline: ${sooner.state}, ${later.state}`);
check(armed().join() === `${now + 2000}`, `the clock armed ${armed()}, not the later deadline`);
await advance(2000);
check(later.state === false, `the later accept did not expire: ${later.state}`);

// A cancelled accept leaves no timer, and nothing wakes once its deadline would have passed.
const cancelling = clock.accept(secs(5), never);
const cancelled = watch(cancelling);
await settle();
check(timers.size === 1, `the accept armed ${armed()}`);
cancelling.cancel();
await settle();
check(cancelled.state === "cancelled", `the accept was not cancelled: ${cancelled.state}`);
check(timers.size === 0, `a timer outlived the cancelled accept: ${armed()}`);
await advance(10000);

// Unloading the module clears its clock's timer, as its deadlines were the instance's, and
// a module loaded again arms its own.
let unloaded: unknown;
clock.accept(secs(5), never).catch((e) => {
	unloaded = e;
});
await settle();
check(timers.size === 1, `the accept armed ${armed()}`);
clock.unload();
await settle();
check(timers.size === 0, `a timer outlived the unloaded module: ${armed()}`);
check(unloaded instanceof Error && !(unloaded instanceof std.Cancelled), `the unloaded accept settled with ${String(unloaded)}`);
await clock.load(fs.readFileSync(process.env.RUST2_WASM!));
const reloaded = watch(clock.accept(secs(1), never));
await settle();
check(armed().join() === `${now + 1000}`, `the reloaded module armed ${armed()}`);
await advance(1000);
check(reloaded.state === false, `the reloaded accept did not expire: ${reloaded.state}`);

// A deadline whose wake panics aborts the module, and leaves no call running behind it: the
// module unloads, and one loaded again serves its timers.
clock.armPanicking(secs(1));
const [panicking] = [...timers];
check(panicking !== undefined && timers.size === 1, `the panicking timer armed ${armed()}`);
timers.delete(panicking![0]);
now = panicking![1].at;
let panicked = false;
try {
	panicking![1].run();
} catch {
	panicked = true;
}
check(panicked, "the deadline's panicking wake did not throw");
try {
	clock.unload();
} catch (e) {
	check(false, `the module did not unload after a panicking deadline: ${String(e)}`);
}
await clock.load(fs.readFileSync(process.env.RUST2_WASM!));
const recovered = watch(clock.sleep(secs(1)));
await advance(1000);
check(recovered.state === undefined, `the reloaded sleep did not finish: ${String(recovered.state)}`);

// A queue the caller keeps entered across calls takes the timers armed meanwhile, as its own
// thread's ambient clock would natively, and once its guard drops, the module's clock serves
// them again.
const queue = Queue.new$();
const entered = Queue.enter(queue);
const queued = watch(clock.sleep(secs(1)));
await settle();
check(Queue.armed(queue) && timers.size === 0, `the caller's queue did not take the sleep: ${armed()}`);
entered[Symbol.dispose]();
const own = watch(clock.sleep(secs(1)));
await settle();
check(armed().join() === `${now + 1000}`, `the module's clock did not take the sleep: ${armed()}`);
await advance(1000);
check(own.state === undefined && queued.state === "pending", `after the module's deadline: ${own.state}, ${queued.state}`);
queue[Symbol.dispose]();

process.stdout.write("ok\n");
