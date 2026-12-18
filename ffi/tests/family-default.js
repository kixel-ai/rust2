// A page or program importing only `@family/family-net`, whose crate the default module holds:
// `load()` with no source takes that module where nothing else is installed, as a bundle's
// page does, and the full one beside the installed package. It prints `ok` and the size of
// each module it compiled.

import { check, sizes, thrown } from "./family-check.js";
import { load, NetClient, unload } from "@family/family-net";

await load();
const client = NetClient.new(42);
check(NetClient.value(client) === 42, "net's client holds its value");
unload();
check(thrown(() => NetClient.value(client)).includes("was unloaded"), "unload ends net's client");
await load();
check(NetClient.value(NetClient.new(7)) === 7, "net's client from the reloaded module");
unload();
console.log("ok", sizes());
