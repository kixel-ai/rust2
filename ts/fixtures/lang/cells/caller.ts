// The inputs this crate's cases name, which run with the generated ones.

import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/**
 * `borrows::guards` scripts: each operation on cells empty and not, cloned while borrowed
 * shared and exclusive, and borrowed exclusively while a mapped or cloned guard holds it.
 */
const guards = [
	[0x04, 0x05, 0x06, 0x03, 0x07, 0x02, 0x01],
	[0x10, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0b, 0x0c, 0x0d],
	[0x08, 0xe1, 0xf1],
	[0x08, 0xe6],
	[0xf6],
].map((bytes) => Uint8Array.of(...op("borrows::guards"), 0, ...bytes));

/**
 * `borrows::maps` scripts: each operation through mapped, filtered, and split guards, with
 * parts written whole and split parts dropped in either order, and each borrow again
 * while one holds the cell, which panics.
 */
const maps = [
	[0x00, 0x01, 0x02, 0x03, 0x03, 0x04, 0x05, 0x15, 0x07, 0xf1, 0xf2, 0x0b, 0x06, 0x13, 0x0c],
	[0x02, 0x22, 0x0d, 0xc6],
	[0x0a, 0xd6],
	[0xe6],
	[0x02, 0xf6],
].map((bytes) => Uint8Array.of(...op("borrows::maps"), 0, ...bytes));

/**
 * `borrows::tries` scripts: each operation through tried guards, given back beside each
 * error, printed, and each borrow again while a tried guard holds the cell, which panics.
 */
const tries = [
	[0x00, 0x00, 0x10, 0xf0, 0xe0, 0x01, 0x02, 0x05, 0x20, 0x21, 0x06, 0x03],
	[0x01, 0x10, 0x01, 0x12, 0xe2],
	[0xd3],
	[0xe3],
	[0x00, 0xf3],
].map((bytes) => Uint8Array.of(...op("borrows::tries"), 0, ...bytes));

/**
 * `borrows::leaks` scripts: guards leaked and undone, whole byte arrays mapped, and each
 * borrow again while a leak holds the cell, which panics.
 */
const leaks = [[0x00, 0x01, 0x02, 0xf1, 0xf2, 0x04, 0x05, 0x03, 0x06], [0xe3], [0x00, 0xf3]].map((bytes) =>
	Uint8Array.of(...op("borrows::leaks"), 0, ...bytes),
);

/**
 * `borrows::printed` scripts: each cell printed, free, shared, and borrowed exclusively,
 * nested, through guards, and borrowed while it writes what it holds, more than once so
 * that what each holds grows.
 */
const borrowsPrinted = [[0x00, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x18, 0xf1, 0x12, 0xfb, 0x24, 0x2d], []].map((bytes) =>
	Uint8Array.of(...op("borrows::printed"), 0, ...bytes),
);

/**
 * `cells` scripts of (op, operand) pairs on every kind, so each cell and value type: reads
 * and sets, a `None` and a `()` held, initializing from within initialization and
 * panicking in it, empty and full, and a cell replaced; clones, `Debug`, and `get_mut`,
 * empty and full; and `get_or_try_init` failing, succeeding, set, and set or initialized
 * again from within, failing after or not.
 */
const cellsOp = op("cells::cells");
const cellScripts = [
	[0, 0, 1, 5, 0, 0, 1, 6, 2, 7, 4, 0, 0, 0, 4, 0, 2, 9, 0, 0],
	[1, 3, 0, 0, 1, 4, 4, 0, 1, 6, 2, 3],
	[3, 4, 3, 5],
	[5, 3],
	[6, 3],
	[7, 1],
	[2, 1, 5, 3, 6, 3, 7, 1],
	[8, 4, 0, 0, 8, 5, 0, 0, 1, 3, 8, 6],
	[9, 0, 9, 1, 0, 0],
	[10, 0, 10, 1, 11, 2, 0, 0],
	[11, 1, 2, 1, 11, 4, 0, 0, 4, 0, 11, 5],
	[12, 0, 12, 6, 0, 0, 12, 1],
	[12, 1, 12, 2],
	[12, 2],
	[12, 3, 4, 0, 12, 7],
	[12, 11],
	[12, 7, 12, 4],
	[],
];
const cells = Array.from({ length: 256 }, (_, kind) => cellScripts.map((script) => Uint8Array.of(...cellsOp, kind, ...script))).flat();

/**
 * `locks` scripts: writes through guards and reads, `get_mut`, and a lock matched.
 */
const locks = [[0, 1, 5, 6, 2, 7, 3, 8, 3, 0, 1], [4, 0, 4, 1], [2, 9, 2, 10, 4, 1], [3, 3, 4, 0]].map(
	(bytes) => Uint8Array.of(...op("locks::locks"), 0, ...bytes),
);

/** `locks::mapped` scripts: writes and reads through mapped and filtered guards. */
const mappedLocks = [[0x04, 0x01, 0x02, 0x86, 0x05, 0x0a, 0x03, 0x02, 0x80, 0x01, 0x03]].map((bytes) =>
	Uint8Array.of(...op("locks::mapped"), 0, ...bytes),
);

/**
 * `locks::relock` with each pick: a mutex locked again while a guard holds it, which
 * panics, and a read-write lock read or written again while a guard, mapped or not, holds
 * it, which aborts but for a read under a read.
 */
const relocks = Array.from({ length: 16 }, (_, pick) => Uint8Array.of(...op("locks::relock"), 0, pick));

/** `locks::mutex_mapped` scripts: writes and reads through mapped and filtered mutex guards. */
const mutexMaps = [[0x04, 0x01, 0x02, 0x86, 0xf5, 0x0a, 0x03, 0x02, 0xe1, 0x80, 0x07, 0x02]].map((bytes) =>
	Uint8Array.of(...op("locks::mutex_mapped"), 0, ...bytes),
);

/** `locks::printed` scripts: each lock's guards printed, empty and not. */
const locksPrinted = [[], [0, 1, 25, 200]].map((bytes) => Uint8Array.of(...op("locks::printed"), 0, ...bytes));

/** `locks::downgraded` scripts: write guards downgraded, each lock's released in either order, and whole byte arrays mapped. */
const downgrades = [[0x00, 0x01, 0x11, 0x02, 0xf2, 0xe2, 0x03, 0x04, 0x13, 0x05]].map((bytes) =>
	Uint8Array.of(...op("locks::downgraded"), 0, ...bytes),
);

/** `locks::rwlocks` scripts: `get_mut` and `into_inner` among writes and reads. */
const rwlocks = [[6, 7, 0, 6, 2, 14, 15, 1]].map((bytes) => Uint8Array.of(...op("locks::rwlocks"), 0, ...bytes));

/** `locks::shown` scripts: each lock printed, free, read, held, and written, nested, and locked while it writes what it holds. */
const shown = [[0, 6, 11, 2, 3, 8, 4, 125, 7]].map((bytes) => Uint8Array.of(...op("locks::shown"), 0, ...bytes));

/** `locks::guarded` scripts: writes through a crate's own guards, held and temporary, and one that puts what it lends as it drops. */
const guarded = [[1, 0, 1, 3, 2, 8, 9, 4, 10, 16, 22, 5, 11, 255, 5]].map((bytes) =>
	Uint8Array.of(...op("locks::guarded"), 0, ...bytes),
);

const locksCases: Uint8Array[] = [
	...locks,
	...mappedLocks,
	...relocks,
	...mutexMaps,
	...locksPrinted,
	...downgrades,
	...rwlocks,
	...shown,
	...guarded,
];

/**
 * `statics::onces` scripts: a `Once` forced, called, and forced again, which drops the
 * function it never runs, each static's, each `call_once` and `call_once_force` run again
 * from within itself, and crossbeam-epoch's `OnceLock` of each kind.
 */
const onces = [[1, 0, 1, 7], [0, 6, 1, 2, 3, 4, 5, 11], [2, 14, 8], [9], [3, 15], [4, 17, 23, 29, 4]].map((bytes) => Uint8Array.of(...op("statics::onces"), 0, ...bytes));

/** `statics::lazies` scripts: each lazy cell and lock printed before it is forced, after, and from within its own function. */
const lazies = [[0, 1, 2, 3, 4, 5, 4, 5, 0]].map((bytes) => Uint8Array.of(...op("statics::lazies"), 0, ...bytes));

/** `statics::writes` scripts: each way of writing a lazy cell and lock, with neither, either, or both forced first. */
const writes = [Array.from({ length: 56 }, (_, i) => i)].map((bytes) => Uint8Array.of(...op("statics::writes"), 0, ...bytes));

export const cases: Uint8Array[] = [...guards, ...maps, ...tries, ...leaks, ...borrowsPrinted, ...cells, ...locksCases, ...onces, ...lazies, ...writes];
