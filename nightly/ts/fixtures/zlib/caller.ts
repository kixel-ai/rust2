// wasm-bindgen returns a JS string. The translation retains Rust's String allocation.
import { run as report } from "./harness.ts";

export function run(): string {
	return report().v;
}
