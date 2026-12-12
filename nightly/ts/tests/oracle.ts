// A fixture's harness both ways on one input: as the fixture's wasm32 build, the oracle,
// and as its TypeScript translation, in this process. `differential.ts` runs it on the
// inputs `inputs.ts` picks, and `fuzz.ts` on inputs it mutates toward new coverage.
//
// A harness, or a hand-written caller wrapping one, exports `run(input: rs.ByteSlice):
// Vec<u8>`, what `inputs.ts` reads to pick its inputs, and may export `within(input,
// native, translated)`, which accepts outputs that differ only where Rust leaves the
// result to the platform, as libm's are. One whose panic hooks write a note exports
// `note()`, and its wasm build `note` and `note_len`, which the two compare after each case.
// The wasm build exports `input`, `run`, and `output` around the crate's entry, which
// `wasm.ts` calls. A panic traps natively and throws `Panic` in
// TypeScript, and the two agree only if their messages do. An abort traps natively
// without a panic message, as wasm32 has nowhere to print std's, and throws `Abort` in
// TypeScript, so the two agree that it aborted but not on why. Either leaves the native
// side a fresh instance, so the translation's hook is reset after one. A module that
// wasm-bindgen's CLI processed runs with its glue, the `_bg.js` of its CLI's output, and
// a JS exception thrown through either side agrees only if its text does.

import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

import type { Harness } from "./inputs.ts";
import { type Glue, type Outcome, Wasm } from "./wasm.ts";

/** How one input ran both ways. */
export type Verdict =
	/** The two agreed, on `outcome`. */
	| { agree: true; outcome: Outcome }
	/** The two differ, as `report` shows. */
	| { agree: false; report: string };

/** A harness's oracle and translation, side by side. */
export interface Oracle {
	harness: Harness & Record<string, unknown>;
	/** Run `input` both ways. */
	check(input: Uint8Array): Promise<Verdict>;
}

function show(outcome: Outcome): string {
	if (outcome === "abort") return outcome;
	if ("thrown" in outcome) return `threw ${outcome.thrown}`;
	return outcome instanceof Uint8Array ? Buffer.from(outcome).toString("hex") : `panic ${JSON.stringify(outcome.panic)}`;
}

/** An outcome to read: as text if it is lines of printable ASCII, as a log is. */
function display(outcome: Outcome): string {
	if (outcome instanceof Uint8Array && outcome.every((b) => b === 0x0a || (b >= 0x20 && b < 0x7f))) {
		return `\n${Buffer.from(outcome).toString()}`;
	}
	return show(outcome);
}

/** The harness at `harnessPath` beside the wasm32 build at `wasmPath`, with wasm-bindgen's `gluePath` if it has glue. */
export async function oracle(wasmPath: string, harnessPath: string, gluePath?: string): Promise<Oracle> {
	const harness = await import(pathToFileURL(harnessPath).href);
	// The translation's runtime, beside the harness, which makes the input its slice type.
	const rs = await import(pathToFileURL(join(dirname(harnessPath), "rs.ts")).href);
	// The glue's module, loaded anew for each instance, whose memory it caches views of.
	let loads = 0;
	const glue = async (): Promise<Glue | undefined> => (gluePath ? import(`${pathToFileURL(gluePath).href}?instance=${loads++}`) : undefined);
	const wasm = new Wasm(await WebAssembly.compile(await readFile(wasmPath)), await glue());

	function translated(input: Uint8Array): Outcome {
		try {
			const out = harness.run(rs.byteSliceFrom(input));
			return out.data.slice(0, out.length);
		} catch (err) {
			if (gluePath && !(err instanceof Error && (err.name === "Abort" || err.name === "Panic"))) return { thrown: `${err}` };
			if (!(err instanceof Error) || (err.name !== "Abort" && err.name !== "Panic")) throw err;
			rs.takeHook();
			return err.name === "Abort" ? "abort" : { panic: err.message };
		}
	}

	/** The name of the case whose op `input` starts with, and a space, or nothing. */
	function named(input: Uint8Array): string {
		// A harness that builds its inputs through `input()` needn't start one with its case's op.
		if (harness.input) return "";
		for (const [name, op] of (harness.ops ?? new Map()) as Map<string, Uint8Array>) {
			if (op.length <= input.length && op.every((b, i) => input[i] === b)) return `${name} `;
		}
		return "";
	}

	async function check(input: Uint8Array): Promise<Verdict> {
		if (wasm.stale) wasm.renew((await glue()) as Glue);
		const want = wasm.call(input);
		const wantNote = wasm.note;
		let got: Outcome;
		let gotNote = "";
		try {
			got = translated(input);
			gotNote = harness.note?.() ?? "";
		} catch (err) {
			return { agree: false, report: `input ${named(input)}${show(input)}: the translation threw ${err}` };
		}
		const close = want instanceof Uint8Array && got instanceof Uint8Array && harness.within?.(input, want, got) === true;
		if ((show(want) !== show(got) && !close) || wantNote !== gotNote) {
			const note = (note: string) => (note ? `\nnoted\n${note}` : "");
			return {
				agree: false,
				report: `input  ${named(input)}${show(input)}\nnative ${display(want)}${note(wantNote)}\nts     ${display(got)}${note(gotNote)}\n`,
			};
		}
		return { agree: true, outcome: want };
	}

	return { harness, check };
}
