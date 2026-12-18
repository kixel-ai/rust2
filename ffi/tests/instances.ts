// Two instances of the api fixture's module, each loaded through its own copy of the web
// binding, `a/` and `b/`, as two exports in one page are: separate memories whose addresses
// mean nothing to each other, sharing one `@rust2/std`. Bytes one instance lends cross into
// the other as a copy in its memory, read the same there, and stay the lender's to free.
// It runs on Node, Deno, or Bun from beside both, with RUST2_WASM naming the module.

import * as ADer from "./a/Der.ts";
import * as BDer from "./b/Der.ts";
import * as a from "./a/index.ts";
import * as b from "./b/index.ts";
import * as ABook from "./a/Book.ts";
import * as AShelf from "./a/Shelf.ts";
import * as BBook from "./b/Book.ts";
import * as BChannel from "./b/Channel.ts";
import * as std from "@rust2/std";
import { cancelSibling } from "./call-cancel.ts";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

/** `f` throws an error whose message is `message`. */
function throws(f: () => unknown, message: string, what: string): void {
	try {
		f();
	} catch (e) {
		check(e instanceof Error && e.message === message, `${what}: ${String(e)}`);
		return;
	}
	check(false, what);
}

/** Whether `got` holds exactly the bytes of `want`. */
function same(got: Uint8Array, want: Uint8Array): boolean {
	return got.length === want.length && got.every((v, i) => v === want[i]);
}

const close = (v: Disposable) => v[Symbol.dispose]();

const module = await WebAssembly.compile(process.getBuiltinModule("node:fs").readFileSync(process.env["RUST2_WASM"]!));
await a.load(module);
await b.load(module);

const text = new std.StaticStr("shared");
const bytes = new std.StaticBytes(Uint8Array.of(1, 2));
check(String(a.internedName(text)) === "shared" && String(b.internedName(text)) === "shared", "one StaticStr crosses memories");
const da = ADer.fromSlice(bytes);
const db = BDer.fromSlice(bytes);
for (const read of [ADer.bytes(da), BDer.bytes(db)]) {
	check(same(read.slice(), Uint8Array.of(1, 2)), "one StaticBytes crosses memories");
	close(read);
}
close(da);
close(db);

// Past the most a copy holds, a call's bytes lend its instance's buffer.
const n = 65537;
const pattern = Uint8Array.from({ length: n }, (_, i) => (i * 7) % 251);
const enc = (text: string) => new TextEncoder().encode(text);

let aBefore = a.dropped();
const bBefore = b.dropped();
const lent = a.tokenBytes(3, n);
check(a.dropped() === aBefore, "a's bytes lend its buffer");

// Borrowed by a call into b: read as the same bytes, out of b's own memory.
check(b.len(lent) === n, "a's lent bytes cross into b borrowed");
const prefixed = b.prefixed(lent, enc("ab"));
const want = new Uint8Array(n + 2);
want.set(enc("ab"));
want.fill(3, 2);
check(same(prefixed.slice(), want), "a's lent bytes read in b as a's");
close(prefixed);

// Owned by a call into b, which keeps them past it: b holds its own copy, and a still holds
// its buffer for the caller, which a frees once disposed.
const channel = BChannel.new();
BChannel.send(channel, lent);
check(a.dropped() === aBefore && lent.at(0) === 3, "b's copy leaves a's buffer to a");
close(lent);
check(a.dropped() === ++aBefore, "a frees its lent bytes once disposed, after b copied them");
throws(() => b.len(lent), "Bytes is closed", "a's disposed bytes refuse a call into b");
const got = await BChannel.recv(channel);
check(same(got.slice(), new Uint8Array(n).fill(3)), "b's copy of a's bytes outlives a's buffer");
close(got);
check(b.dropped() === bBefore, "b's copies own no token of a's");

// Either way: b's lent bytes of a pattern cross into a, byte for byte.
BChannel.send(channel, pattern);
const patterned = await BChannel.recv(channel);
const echoed = a.prefixed(patterned, undefined);
check(same(echoed.slice(), pattern), "b's lent bytes read in a as b's");
close(echoed);
close(patterned);

const message = Uint8Array.of(7);
await cancelSibling(BChannel.recv(channel), a.within, () => BChannel.send(channel, message));
const kept = await BChannel.recv(channel);
check(same(kept.slice(), message), "a's drop leaves b's next message for its next receive");
close(kept);
close(channel);

// Bytes a copy holds, up to the most, cross as they cross within one instance.
const small = a.tokenBytes(4, 10);
check(a.dropped() === ++aBefore, "a's copied bytes free a's buffer at the call");
const copied = b.prefixed(small, undefined);
check(b.len(small) === 10 && same(copied.slice(), new Uint8Array(10).fill(4)), "a's copied bytes cross into b");
close(copied);
close(small);

// ReadonlyBytes and StrRef cross into another instance's call-scoped views via safe copy,
// while escaping/strict Ref parameters reject foreign-instance refs.
using aBytesRef = a.bufAsRef(enc("hello"));
const found = b.find(aBytesRef, enc("ell"));
check(found !== undefined && found[0] === 1 && found[1] === 3, "a's ReadonlyBytes crosses into b's view");
using aStrRef = a.strAsRef(std.str("cross"));
using bBook = BBook.new(aStrRef, 42);
check(BBook.title(bBook).toString() === "cross", "a's StrRef crosses into b's view");
throws(() => b.head(aBytesRef, 2), "a borrow from another instance cannot cross as a reference", "a's ReadonlyBytes refuses b's escaping head");
throws(() => b.firstWord(aStrRef), "a borrow from another instance cannot cross as a reference", "a's StrRef refuses b's escaping firstWord");
using aShelf = AShelf.new(std.str("s"));
AShelf.add(aShelf, ABook.new(std.str("x"), 7));
const aBookRef = AShelf.book(aShelf, 0);
throws(
	() => BBook.pages(aBookRef as unknown as std.Ref<BBook.Book>),
	"a borrow from another instance cannot cross as a reference",
	"a's Ref<Book> refuses b's Book.pages",
);

console.log("ok");
