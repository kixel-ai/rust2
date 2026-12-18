// The host modules a web module's crates import typed Web APIs from, by token: rust2-ffi
// copies this beside the binding as `host.ts` with only the regions of the modules the
// export's walk found the module reaching, so a module that reaches none ships none. Each
// region is one module, named as the crates' `#[link(wasm_import_module = "...")]` names it,
// with a version a change to its ABI bumps, and holds the object of its functions, each a
// method at one tab. Each runs inside a call out of Rust, and a callback calls back in only
// on a microtask, never inside a call.

import * as rt from "./rt.ts";

// #region host rust2-web/handle@1
/** What `rust2-web-host`'s `JsHandle`, `Js`, and `JsRef` do with the value a token holds. */
const handle = {
	handle_clone(t: number): number {
		return rt.out("a JavaScript value's clone", () => rt.give(rt.find(t)));
	},
	handle_clone_object(t: number): number {
		return rt.out("a JavaScript object's clone()", () => rt.give(rt.find<{ clone(): unknown }>(t).clone()));
	},
	handle_drop(t: number): void {
		rt.out("a JavaScript value's drop", () => rt.dropToken(t));
	},
	handle_close(t: number): void {
		rt.out("a JavaScript object's close()", () => {
			const value = rt.find<{ close(): void }>(t);
			rt.dropToken(t);
			value.close();
		});
	},
	handle_is(t: number, name: number, len: number): number {
		return rt.out("a JavaScript value's class", () => (rt.isInstance(rt.find(t), rt.textAt(name, len)) ? 1 : 0));
	},
};
// #endregion host rust2-web/handle@1

// #region host rust2-web/promise@1
/**
 * A promise `rust2-web-host`'s `JsPromise` awaits: 1 once fulfilled or 2 once rejected, with
 * its outcome, and the wake of the instance that watches it, until released.
 */
type Watch = {
	readonly promise: Promise<unknown>;
	state: 0 | 1 | 2;
	outcome: unknown;
	live: boolean;
};

/** How many watches of the instance of generation `g` each promise has, which hold its call. */
const watching = new WeakMap<Promise<unknown>, { g: number; n: number }>();

/** Count a watch of `promise` in or out, and whether one of the loaded instance's remains. */
function watched(promise: Promise<unknown>, by: 1 | -1): boolean {
	const g = rt.generation();
	const was = watching.get(promise);
	const n = (was?.g === g ? was.n : 0) + by;
	watching.set(promise, { g, n });
	return n > 0;
}

/** Subscribe to `promise`, waking `wake(data)` of the instance of generation `g` once it settles. */
function watch(promise: Promise<unknown>, g: number, wake: number, data: number): Watch {
	const w: Watch = { promise, state: 0, outcome: undefined, live: true };
	const settle = (state: 1 | 2, outcome: unknown): void => {
		if (!w.live || w.state !== 0) return;
		w.state = state;
		w.outcome = outcome;
		rt.callIn(g, wake, data);
	};
	// The promise's own `then`, which a subclass's may still override.
	try {
		Promise.prototype.then.call(
			promise,
			(value) => settle(1, value),
			(reason) => settle(2, reason),
		);
	} catch (e) {
		// Settled now, inside the call, so Rust's next poll finds it with no wake.
		w.state = 2;
		w.outcome = e;
	}
	return w;
}

/** What `rust2-web-host`'s `JsPromise` does with the promise a token holds. */
const promise = {
	promise_watch(t: number, wake: number, data: number): number {
		return rt.out("a promise's watch", () => {
			const p = rt.find<Promise<unknown>>(t);
			rt.dropToken(t);
			watched(p, 1);
			return rt.give(watch(p, rt.generation(), wake, data));
		});
	},
	promise_poll(t: number, out: number): number {
		return rt.out("a promise's poll", () => {
			const w = rt.find<Watch>(t);
			if (w.state === 0) return 0;
			w.live = false;
			rt.dropToken(t);
			watched(w.promise, -1);
			rt.put32(out, rt.give(w.outcome));
			return w.state;
		});
	},
	promise_cancel(t: number): void {
		rt.out("a promise's cancel", () => {
			const w = rt.find<Watch>(t);
			w.live = false;
			rt.dropToken(t);
			// A `std.Call` serves each watch of it, so only the last one's drop cancels it.
			if (!watched(w.promise, -1)) rt.cancelLater(w.promise);
		});
	},
};
// #endregion host rust2-web/promise@1

/** What the module imports from each host module, by its name. */
export const imports: Record<string, Record<string, (...args: never[]) => unknown>> = {
	"rust2-web/handle@1": handle,
	"rust2-web/promise@1": promise,
};
