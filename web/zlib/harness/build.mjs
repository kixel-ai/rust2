// Build with the same pinned compiler and wasm target as the browser differential test.
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = fileURLToPath(new URL("../wasm/", import.meta.url));
const bin = join(process.env.RUST2_TOOLCHAIN, "bin");
const target = "wasm32-unknown-unknown";
execFileSync(join(bin, "cargo"), [
	"build", "--release", "--locked", "--target", target, "--target-dir", "target",
], {
	cwd: dir,
	env: { ...process.env, RUSTC: join(bin, "rustc") },
	stdio: "inherit",
});
execFileSync(process.execPath, [
	fileURLToPath(new URL("embed.mjs", import.meta.url)),
	join(dir, "target", target, "release/rust2_zlib_core.wasm"),
], { stdio: "inherit" });
