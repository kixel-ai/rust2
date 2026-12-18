// A page or program importing `@family/family-net` and `@family/family-mux`, which needs the
// full module: `load()` with no source takes it, a handle net's package returns passes into
// mux's function, and `unload()` through mux ends it. It prints `ok` and the size of each
// module it compiled.

import { check, sizes, thrown } from "./family-check.js";
import { muxRead, unload } from "@family/family-mux";
import { load, NetClient } from "@family/family-net";

await load();
const net = NetClient.new(42);
check(muxRead(net) === 42, "mux's function reads net's client");
unload();
check(thrown(() => NetClient.value(net)).includes("was unloaded"), "unload through mux ends net's client");
await load();
check(muxRead(NetClient.new(9)) === 9, "mux's function reads a client of the reloaded module");
unload();
console.log("ok", sizes());
