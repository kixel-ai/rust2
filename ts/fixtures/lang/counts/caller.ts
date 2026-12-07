import { ops } from "./lang.ts";

export { ops, run } from "./lang.ts";

// Create another owner, fill the slot with its Weak, then drop that owner and the first entry.
// The Drop implementation compares the Weak with self and records both answers.
export const cases = ["counts::pointed_arcs", "counts::pointed_rcs"].map((name) =>
	Uint8Array.of(...ops.get(name)!, 0, 8, 9, 11, 20, 16, 4),
);
