import { mutateParameter } from "./pointers.ts";

export { ops, run } from "./lang.ts";

const payload = { tag: "Value" as const, _0: 7 };
if (mutateParameter(payload) !== 248 || payload._0 !== 7) {
	throw new Error("a by-value parameter changed the caller's enum");
}
