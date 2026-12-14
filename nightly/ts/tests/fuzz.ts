// Fuzzes a fixture's harness against its wasm32 build, the oracle, as `oracle.ts` compares
// them: coverage-guided over the translation, by V8's own block coverage of the scripts
// beside the harness, so an input that runs a block of the translation or its runtime a
// new number of times joins the corpus that later inputs mutate from.
//
// usage: node fuzz.ts <fixture.wasm> <harness.ts> <runs> <salt>
//
// It starts from `inputs.ts`'s inputs without random ones and runs <runs> mutated inputs
// from a stream seeded by <salt>, which the summary prints: the run is deterministic, so
// the same salt and runs repeat it, and a difference prints its input as
// `differential.ts` does. It exits nonzero on any difference.

import { realpathSync } from "node:fs";
import { Session } from "node:inspector";
import { dirname } from "node:path";
import { pathToFileURL } from "node:url";

import { inputs, salt as parseSalt, Stream } from "./inputs.ts";
import { oracle } from "./oracle.ts";

const [wasmPath, harnessPath, runsArg, saltArg] = process.argv.slice(2);
if (!wasmPath || !harnessPath || !runsArg || !saltArg) throw new Error("usage: fuzz.ts <fixture.wasm> <harness.ts> <runs> <salt>");
const runs = Number(runsArg);
if (!Number.isSafeInteger(runs) || runs < 0) throw new Error(`runs ${runsArg} is not a count`);
const salt = parseSalt(saltArg);

/** The longest input a mutation makes: past every codec's header, short enough to run fast. */
const MAX_LEN = 256;

interface Range {
	startOffset: number;
	endOffset: number;
	count: number;
}

interface Coverage {
	result: { url: string; functions: { ranges: Range[] }[] }[];
}

const session = new Session();
session.connect();
/** A same-thread session answers before `post` returns, so its result is there to read. */
function post<T>(method: string, params?: object): T {
	let result: T | undefined;
	session.post(method, params, (err, res) => {
		if (err) throw err;
		result = res as T;
	});
	if (result === undefined) throw new Error(`${method} answered asynchronously`);
	return result;
}

// Scripts beside the harness: the translation, its runtime, and the harness itself, by
// the real path Node loads them from.
const covered = pathToFileURL(realpathSync(dirname(harnessPath))).href + "/";
post("Profiler.enable");
post("Profiler.startPreciseCoverage", { callCount: true, detailed: true });

/** Every block range coverage has reported, by script and function, which a later run reads its count for. */
const blocks = new Map<string, [number, number][]>();
/** Every block and bucketed count a run has reached. */
const seen = new Set<string>();

/** AFL's hit-count buckets: a loop that runs a new order of magnitude of times is new. */
function bucket(count: number): number {
	if (count <= 3) return count;
	return Math.min(31 - Math.clz32(count), 16) + 2;
}

/**
 * Whether the run since the last call reached a block or a count bucket none had. V8
 * reports a function's range and each block whose count differs from its enclosing range,
 * so a block's count is that of the innermost range this run reported around it.
 */
function novel(): boolean {
	const { result } = post<Coverage>("Profiler.takePreciseCoverage");
	let fresh = false;
	for (const script of result) {
		if (!script.url.startsWith(covered)) continue;
		for (const { ranges } of script.functions) {
			if (ranges[0].count === 0) continue;
			const key = `${script.url}:${ranges[0].startOffset}`;
			let known = blocks.get(key);
			if (!known) blocks.set(key, (known = []));
			for (const range of ranges) {
				if (!known.some(([start, end]) => start === range.startOffset && end === range.endOffset)) {
					known.push([range.startOffset, range.endOffset]);
				}
			}
			for (const [start, end] of known) {
				let count = 0;
				let width = Infinity;
				for (const range of ranges) {
					if (range.startOffset <= start && end <= range.endOffset && range.endOffset - range.startOffset < width) {
						count = range.count;
						width = range.endOffset - range.startOffset;
					}
				}
				if (count === 0) continue;
				const feature = `${key}:${start}:${end}:${bucket(count)}`;
				if (!seen.has(feature)) {
					seen.add(feature);
					fresh = true;
				}
			}
		}
	}
	return fresh;
}

const { harness, check } = await oracle(wasmPath, harnessPath);
console.log(`fuzzing ${runs} mutations from salt 0x${salt.toString(16)}`);
const stream = new Stream((salt << 1n) | 1n);
const below = (n: number) => Number(stream.next() % BigInt(n));

/** `input` changed by one of a byte-level fuzzer's usual mutations, or by splicing in `other`. */
function mutate(input: Uint8Array, other: Uint8Array): Uint8Array {
	const bytes = [...input];
	const at = (extra = 0) => below(bytes.length + extra);
	switch (below(bytes.length === 0 ? 1 : 8)) {
		case 0:
			bytes.splice(at(1), 0, ...Array.from({ length: 1 + below(8) }, () => stream.interesting()));
			break;
		case 1:
			bytes[at()] ^= 1 << below(8);
			break;
		case 2:
			bytes[at()] = stream.interesting();
			break;
		case 3: {
			const start = at();
			bytes.splice(start, 1 + below(Math.min(8, bytes.length - start)));
			break;
		}
		case 4: {
			// A u64 boundary 2^k - 1, 2^k, or 2^k + 1 in either byte order, which reaches the
			// runtime's edges, such as its switch to two-word integers past 2^53.
			const value = ((1n << BigInt(below(65))) + BigInt(below(3)) - 1n) & 0xffffffffffffffffn;
			const word = new Uint8Array(8);
			const little = below(2) === 0;
			new DataView(word.buffer).setBigUint64(0, value, little);
			// Its low `width` bytes, which lead in little-endian and trail in big-endian.
			const width = [1, 2, 4, 8][below(4)];
			bytes.splice(at(), width, ...(little ? word.subarray(0, width) : word.subarray(8 - width)));
			break;
		}
		case 5: {
			const start = at();
			const len = 1 + below(Math.min(16, bytes.length - start));
			bytes.splice(at(1), 0, ...bytes.slice(start, start + len));
			break;
		}
		case 6:
			bytes.splice(at(1), bytes.length, ...other.subarray(below(other.length + 1)));
			break;
		default:
			bytes[at()] = stream.byte();
	}
	return Uint8Array.from(bytes.slice(0, MAX_LEN));
}

let failures = 0;
const corpus: Uint8Array[] = [];
async function run(input: Uint8Array) {
	const verdict = await check(input);
	if (!verdict.agree && ++failures <= 20) console.error(verdict.report);
	if (novel()) corpus.push(input);
}

let seeds = 0;
for (const input of inputs(harness, 0, salt)) {
	seeds++;
	await run(input);
}
if (corpus.length === 0) throw new Error(`no seed covered a script under ${covered}`);
const fromSeeds = corpus.length;
for (let i = 0; i < runs; i++) {
	let input = corpus[below(corpus.length)];
	for (let n = 1 + below(4); n > 0; n--) input = mutate(input, corpus[below(corpus.length)]);
	await run(input);
}

console.log(
	`${seeds} seeds and ${runs} mutations, salt 0x${salt.toString(16)}: ${seen.size} block counts, a corpus of ${fromSeeds} seeds and ${corpus.length - fromSeeds} mutations, ${failures} differences`,
);
if (failures > 0) process.exit(1);
