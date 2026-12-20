import { op } from "./lang.ts";

export { ops, run } from "./lang.ts";

/** Empty unwrap, one packet, matching replacements and an inconsistent header. */
export const cases = [
	Uint8Array.of(...op("awaits::awaits"), 11),
	Uint8Array.of(...op("awaits::awaits"), 11, 0),
	Uint8Array.of(...op("awaits::awaits"), 11, 7, 7, 7),
	Uint8Array.of(...op("awaits::awaits"), 11, 7, 8),
	Uint8Array.of(...op("awaits::awaits"), 12, 7, 8),
	Uint8Array.of(...op("awaits::awaits"), 13, 7, 8),
];
