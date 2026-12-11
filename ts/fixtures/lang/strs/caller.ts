// The inputs this crate's cases name, which run with the generated ones.

import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/**
 * `ascii` cases of each kind: bytes and slices on each prefix of text padded by ASCII
 * whitespace, vertical tab among it, holding a byte of each escape and class, so escapes
 * are read from both ends; slices on text of each char `ascii.rs` tries; chars on the
 * scalars either side of the surrogates and past the last.
 */
const asciiText = [0x20, 0x09, 0x0b, 0x48, 0x7a, 0x22, 0x5c, 0x27, 0x7f, 0x80, 0xff, 0x0a, 0x0c, 0x0d, 0x20];
const asciiCases = [
	...["ascii::bytes", "ascii::slices"].flatMap((name) =>
		Array.from({ length: 4 * (asciiText.length + 1) }, (_, i) => Uint8Array.of(...op(name), i % 4, ...asciiText.slice(0, Math.floor(i / 4)))),
	),
	// Text of every char `ascii.rs` tries, each once.
	...[0, 1, 2, 3].map((kind) => Uint8Array.of(...op("ascii::slices"), kind, ...Array.from({ length: 41 }, (_, i) => i))),
	Uint8Array.of(...op("ascii::chars"), 0, ...[0xd7ff, 0xd800, 0xdfff, 0xe000, 0x1f600, 0x10ffff, 0x110000].flatMap((n) => [n >>> 24, (n >>> 16) & 0xff, (n >>> 8) & 0xff, n & 0xff])),
	// `parts` of each kind at every pair of byte offsets up to two past the end of its
	// 14 bytes of text, and of no text.
	...Array.from({ length: 8 * 17 * 17 }, (_, i) => Uint8Array.of(...op("ascii::parts"), i % 8, Math.floor(i / 8) % 17, Math.floor(i / 8 / 17))),
	...Array.from({ length: 8 * 3 * 3 }, (_, i) => Uint8Array.of(...op("ascii::parts"), 0x10 | (i % 8), Math.floor(i / 8) % 3, Math.floor(i / 24))),
];

/** `chars::unicode` of every block of 4096 scalars, by method and as function values, so every char is tried. */
const blocks = [0, 1].flatMap((kind) => Array.from({ length: 0x110 }, (_, block) => Uint8Array.of(...op("chars::unicode"), kind, block >> 8, block & 0xff)));

/** `chars::encodes` into a buffer of each length, of the chars at each UTF-8 and UTF-16 width, which `chars.rs` always tries. */
const encodes = [0, 1, 2, 3, 4].map((len) => Uint8Array.of(...op("chars::encodes"), 2, len));

/**
 * `chars::decodes` of units that pair, a leading surrogate before another, before a
 * non-surrogate, and at the end, and a trailing surrogate alone.
 */
const decodes = [
	[0xd83d, 0xde00, 0x61],
	[0xd800, 0xd800, 0xdc00],
	[0xd800, 0x41, 0xdfff],
	[0xdc00, 0xd7ff, 0xe000, 0xdbff],
	[0xdbff, 0xdfff, 0xd800],
].flatMap((units) => [0, 1].map((kind) => Uint8Array.of(...op("chars::decodes"), kind, ...units.flatMap((u) => [u >> 8, u & 0xff]))));

/** `chars::converts` at each radix's edge, and past it, where `from_digit` and `is_digit` panic. */
const converts = [0, 1, 2, 10, 16, 35, 36, 37].flatMap((radix) => [0, 1].map((kind) => Uint8Array.of(...op("chars::converts"), kind, radix)));

/**
 * `searches::searches` of each search and pattern, by chars, needles, and counts its first
 * byte picks: an empty needle, one, two, and three chars, and counts from 0 to 4. Of no
 * text, a separator alone, twice, and at either end, runs a two-char needle overlaps in,
 * chars of each UTF-8 width, and digits the closure matches, read from either end.
 */
const searchesOp = op("searches::searches");
const searchesCases = [0x00, 0x12, 0x22, 0x31, 0x4e, 0x57].flatMap((pick) =>
	[[], [0], [0, 0], [0, 2], [2, 0], [0, 2, 0], [2, 2, 2], [2, 2, 2, 2], [14, 7, 14], [0x80, 2, 0x80], [0x82, 0x8e, 0x07, 0x83]].flatMap((text) =>
		Array.from({ length: 85 }, (_, kind) => Uint8Array.of(...searchesOp, kind, pick, ...text)),
	),
);

/**
 * `searches::texts` of each iterator and the trims, of no text, a line end of each kind
 * alone, between lines and doubled, a `\r` without a `\n`, and whitespace of each UTF-8
 * width between the chars JS's `\s` alone counts, read from either end.
 */
const textsOp = op("searches::texts");
const textsCases = [[], [0], [1, 0], [2, 1, 0, 2], [2, 0, 0, 2], [0, 2], [2, 1], [1, 1, 0], [3, 2, 3], [6, 7, 8, 9, 2, 10, 2, 11, 12, 13, 2, 14, 15, 4, 5], [0x83, 2, 0x8d, 0x0a, 0x84]].flatMap(
	(text) => Array.from({ length: 4 }, (_, kind) => Uint8Array.of(...textsOp, kind, ...text)),
);

/**
 * `strs::edits` of each edit on `aé\u{800}😀`, a char of each UTF-8 width, at every byte
 * offset into it and up to two past its end, each made a raw offset by its byte's bits.
 */
const editsOp = op("strs::edits");
const edits = Array.from({ length: 14 * 16 * 16 }, (_, i) => Uint8Array.of(...editsOp, 4, 2, 7, 9, 14, i >> 8, (i >> 4) & 15, i & 15));

/**
 * `strs::drains` of each range and way to end the drain on `aé\u{800}😀`, at every byte
 * offset into it and up to two past its end, reading none, two from either end, or three
 * from the back.
 */
const drainsOp = op("strs::drains");
const drains = Array.from({ length: 32 * 13 * 13 }, (_, i) => {
	const [form, a, b] = [i % 32, Math.floor(i / 32) % 13, Math.floor(i / 416)];
	return Uint8Array.of(...drainsOp, 4, 2, 7, 9, 14, form, a, b, [0, 0x0a, 0x1f][(form + a + b) % 3]);
});

/** `strs::iters` of each kind, on no text, text of each UTF-8 width, and parts between `/`s, empty ones too. */
const iters = Array.from({ length: 12 }, (_, kind) => [[], [2, 7, 9, 14], [0, 2, 0, 0, 7, 9], [14, 0]].map((data) => Uint8Array.of(...op("strs::iters"), kind, ...data))).flat();

/**
 * `strs::strs`' splits and `rsplit_once` by `/`, and `strs::slices`' by an empty and a
 * one-char pattern, on no text, a separator alone, twice, and at either end, read from
 * either end.
 */
const separatorEnds = [[], [0], [0, 0], [0, 2], [2, 0], [0, 2, 0], [0x80, 2, 0], [2, 0x80, 0x80], [0, 0x82, 0x80, 7]];
const splitEnds = separatorEnds.flatMap((data) => [
	...[1, 3].map((kind) => Uint8Array.of(...op("strs::strs"), kind, ...data)),
	...[2, 2 | 8].map((kind) => Uint8Array.of(...op("strs::slices"), kind, ...data)),
]);

/** `strs::hinted` of each adaptor and each pair of range lengths, each way, on `aé` alone. */
const hintedOp = op("strs::hinted");
const hinted = Array.from({ length: 10 * 7 * 21 }, (_, i) => Uint8Array.of(...hintedOp, i % 10, Math.floor(i / 10) % 7, Math.floor(i / 70)));

/**
 * `strs::gets` of each kind at every pair of byte offsets up to two past the end of its 13
 * bytes of text, and of no text, and at `usize::MAX`.
 */
const getsOp = op("strs::gets");
const getsAt = (n: number) => [...Array.from({ length: n + 3 }, (_, i) => i), 0xff];
const gets = [0, 0x10].flatMap((text) => {
	const at = getsAt(text === 0 ? 13 : 0);
	return Array.from({ length: 16 * at.length * at.length }, (_, i) =>
		Uint8Array.of(...getsOp, text | (i % 16), at[Math.floor(i / 16) % at.length], at[Math.floor(i / 16 / at.length)]),
	);
});

/**
 * `strs::split_ats` of a `str` and a `String` at every byte offset up to two past the end of
 * its 13 bytes of text, among them each inside a char, and of no text, and at `usize::MAX`.
 */
const splitAtsOp = op("strs::split_ats");
const splitAts = [0, 1].flatMap((text) =>
	[0, 2].flatMap((via) => [...getsAt(text === 0 ? 13 : 0)].map((at) => Uint8Array.of(...splitAtsOp, text | via, at))),
);

/**
 * `strs::unicode`'s case maps of a capital sigma (0) alone, twice, and beside a cased char
 * (`A` 3, `ǅ` 5, `\u{10400}` 6), a case-ignorable one (`.` 11, `\u{345}` 15, which is cased
 * too, `\u{1d167}` 17), and one that is neither (space 18, `1` 19, `中` 20), each before and
 * after it; and its escapes and UTF-16 of every char of its alphabet, and of a grapheme
 * extender (14, 17) first and later.
 */
const sigmas = [
	[0], [0, 0], [3, 0], [0, 3], [3, 0, 3], [3, 0, 0], [3, 0, 0, 18, 0], [3, 0, 18, 3], [5, 0], [6, 0], [19, 0], [20, 0, 20], [9, 0],
	[11, 0], [3, 11, 0], [3, 0, 11], [3, 0, 11, 4], [15, 0], [3, 15, 0], [3, 0, 15], [3, 0, 15, 4], [3, 17, 0], [3, 0, 17], [3, 0, 17, 3],
	[3, 0, 2], [3, 12, 13, 14, 16, 0, 12, 4],
];
const every = Array.from({ length: 32 }, (_, i) => i);
const unicode = [
	...sigmas.map((data) => Uint8Array.of(...op("strs::unicode"), 0, ...data)),
	...[1, 2, 3, 4].flatMap((kind) => [every, [14, 3, 14], [17, 14, 0]].map((data) => Uint8Array.of(...op("strs::unicode"), kind, ...data))),
];

/**
 * Raw bytes for `utf8::decodes` and `utf8::lossy`: a byte order mark, which std keeps, and
 * the sequences at each edge of what it takes: surrogates, overlongs, past U+10FFFF, and
 * cut short at the end or by another byte.
 */
const bytes = [
	[0xef, 0xbb, 0xbf, 0x61],
	[0xed, 0x9f, 0xbf, 0xed, 0xa0, 0x80, 0xed, 0xbf, 0xbf],
	[0xc0, 0x80, 0xc1, 0xbf, 0xc2, 0x80],
	[0xe0, 0x80, 0x80, 0xe0, 0x9f, 0xbf, 0xe0, 0xa0, 0x80],
	[0xf0, 0x80, 0x80, 0x80, 0xf0, 0x8f, 0xbf, 0xbf, 0xf0, 0x90, 0x80, 0x80],
	[0xf4, 0x8f, 0xbf, 0xbf, 0xf4, 0x90, 0x80, 0x80, 0xf5, 0x80, 0x80, 0x80],
	[0xf0, 0x9f, 0x98, 0x80, 0xf0, 0x9f, 0x98, 0x41, 0xe2, 0x82, 0x41, 0xf0, 0x9f, 0x98],
	[0xe2, 0x82],
	[0xc2],
	[0x80, 0xf8, 0xff],
	[],
	[0x61, 0xc3, 0xa9, 0xe2, 0x82, 0xac, 0xf0, 0x9f, 0x98, 0x80],
];

const utf8Cases: Uint8Array[] = ["utf8::decodes", "utf8::lossy"].flatMap((name) =>
	bytes.map((b) => Uint8Array.of(...op(name), 0, ...b)),
);

export const cases: Uint8Array[] = [...asciiCases, ...blocks, ...encodes, ...decodes, ...converts, ...searchesCases, ...textsCases, ...edits, ...drains, ...iters, ...splitEnds, ...hinted, ...gets, ...splitAts, ...unicode, ...utf8Cases];
