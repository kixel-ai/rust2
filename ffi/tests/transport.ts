// Requests, sockets, and sessions the transport fixture's web module makes through
// rust2-web-transport, against loopback servers. A request's method, header bytes, and body
// reach tests/transport_server.ts, and its response's status, headers, and body return
// exactly; a header the runtime would leave out, or a body for a `GET`, fails before sending,
// and a cancelled or unloaded request aborts. A socket picks a subprotocol, echoes binary and
// text messages in order, waits while the runtime buffers too much, and reports each close's
// code, reason, and cleanness; a dropped or unloaded one closes.
//
// With RUST2_TEST_WT naming tests/transport_server.py and RUST2_TEST_WT_HASH its
// certificate's hash, a browser's sessions pin it: streams each way echo whole, a reset or
// stop reaches the other side with its code, datagrams echo, and a close reaches the other
// side with its code and reason, as a dropped or unloaded session's does. A runtime without
// `WebTransport` fails to connect as unsupported.
//
// It runs on Node, Deno, or Bun from beside the binding, with RUST2_WASM naming the module
// and RUST2_TEST_HTTP the HTTP server, or in a browser through browser.ts, and prints `ok`.

import * as transport from "./web/index.ts";
import * as Reply from "./web/Reply.ts";
import * as Session from "./web/Session.ts";
import * as Socket from "./web/Socket.ts";
import * as rt from "./web/rt.ts";
import * as std from "@rust2/std";

// Node's globals, which the binding's types leave out.
declare const process: {
	readonly env: Record<string, string | undefined>;
	exit(code: number): never;
	readonly stderr: { write(text: string): boolean };
	readonly stdout: { write(text: string): boolean };
	getBuiltinModule(id: "node:fs"): { readFileSync(path: string): Uint8Array<ArrayBuffer> };
};

function check(ok: boolean, what: string): void {
	if (!ok) {
		process.stderr.write(`failed: ${what}\n`);
		process.exit(1);
	}
}

const macrotask = globalThis.setTimeout;
/** Run every microtask queued, and those they queue. */
const settle = (): Promise<void> => new Promise((resolve) => macrotask(resolve, 0));

/** What `call` settled to so far: its value, `cancelled`, `failed` with an error, or `pending`. */
function watch<T>(call: Promise<T>): { state: T | "pending" | "cancelled" | "failed" } {
	const seen: { state: T | "pending" | "cancelled" | "failed" } = { state: "pending" };
	call.then(
		(value) => {
			seen.state = value;
		},
		(e) => {
			seen.state = e instanceof std.Cancelled ? "cancelled" : "failed";
		},
	);
	return seen;
}

/** Rust's `Ok` value of `result`, failing with `what` and its error otherwise. */
function ok<T>(result: std.Result<T, std.Str>, what: string): T {
	if (!result.ok) {
		check(false, `${what}: ${result.error}`);
		throw new Error("unreachable");
	}
	return result.value;
}

/** Rust's error of `result`, as a string, failing with `what` if it is `Ok`. */
function error<T>(result: std.Result<T, std.Str>, what: string): string {
	check(!result.ok, `${what} succeeded`);
	return result.ok ? "" : result.error.toString();
}

const s = std.str;
const utf8 = new TextEncoder();
const bytes = (text: string): Uint8Array<ArrayBuffer> => utf8.encode(text);
const text = (data: Uint8Array | std.Bytes): string => new TextDecoder().decode(data instanceof Uint8Array ? data : data.slice());

/** `n` bytes, each distinct from its neighbours, starting at `from`. */
function pattern(n: number, from = 0): Uint8Array<ArrayBuffer> {
	return Uint8Array.from({ length: n }, (_, i) => (from + i * 7) & 0xff);
}

function same(a: Uint8Array, b: Uint8Array): boolean {
	return a.length === b.length && a.every((x, i) => x === b[i]);
}

/** The fixture's sum of a binary message's bytes. */
function sum(data: Uint8Array): number {
	return data.reduce((sum, b) => (Math.imul(sum, 31) + b) >>> 0, 0);
}

/** The tokens the loaded module's runtime holds of a value, by scanning every one made so far. */
function live(): number[] {
	const top = rt.give(null);
	rt.dropToken(top);
	const held: number[] = [];
	for (let t = 1; t < top; t++) if (rt.find(t) !== undefined) held.push(t);
	return held;
}

const fs = process.getBuiltinModule("node:fs");
const wasm = (): Uint8Array<ArrayBuffer> => fs.readFileSync(process.env.RUST2_WASM!);
await transport.load(wasm());
const before = live();
const http = process.env.RUST2_TEST_HTTP!;
check(http !== undefined, "RUST2_TEST_HTTP names no server");

/** What the server answers at `path`, once it does, failing after 30 s, as a server waiting for what never comes does. */
async function asked(path: string): Promise<string> {
	try {
		return await (await fetch(`${http}${path}`, { signal: AbortSignal.timeout(30_000) })).text();
	} catch (e) {
		check(false, `asking ${path}: ${e}`);
		throw e;
	}
}

// ---- fetch ----

/** The reply to `method` of `path`, with `headers`, each a name and its value's bytes, and `body`. */
async function request(
	method: string,
	path: string,
	headers: [string, Uint8Array][] = [],
	body = new Uint8Array(0),
): Promise<std.Result<Reply.Reply, std.Str>> {
	const lines = headers.map(([name, value]) => new Uint8Array([...bytes(`${name}: `), ...value]));
	return transport.request(s(`${http}${path}`), s(method), lines, body);
}

/** The one value of `reply`'s header `name`, as its bytes. */
function header(reply: Reply.Reply, name: string): Uint8Array {
	const values = Reply.header(reply, s(name));
	check(values.length === 1, `${name} has ${values.length} values`);
	return values[0]!;
}

/** The bytes of a header's value as `Headers` holds it, a `ByteString`, a character each. */
const byteString = (value: string | null): Uint8Array => Uint8Array.from(value ?? "", (c) => c.charCodeAt(0));
// What the runtime's own `fetch()` makes of a header's bytes each way, which the module's
// requests match: the server's é as the byte 0xE9, and a request's sent as given, except
// where the runtime decodes them otherwise, as WebKit decodes a response's as UTF-8.
const own = await fetch(`${http}/echo`, { headers: { "x-test": "caf\u00e9" } });
const ownLatin1 = byteString(own.headers.get("x-latin1"));
const ownSent = own.headers.get("x-test-hex");
{
	// A response's status, headers, and body return exactly, its header's bytes each a byte.
	using got = ok(await request("GET", "/echo"), "the GET");
	check(Reply.status(got) === 200, `the GET's status: ${Reply.status(got)}`);
	check(text(header(got, "x-method")) === "GET", "the GET's method");
	check(same(header(got, "x-latin1"), ownLatin1), `the GET's Latin-1 header: ${header(got, "x-latin1")}, not ${ownLatin1}`);
	check(Reply.body(got).length === 0, "the GET's body");
	check(Reply.header(got, s("x-absent")).length === 0, "a header the response lacks");
}
{
	// A request's method, header bytes, and body reach the server whole.
	const body = pattern(100_000);
	using got = ok(await request("POST", "/echo?status=201", [["x-test", new Uint8Array([0x63, 0x61, 0x66, 0xe9])]], body), "the POST");
	check(Reply.status(got) === 201, `the POST's status: ${Reply.status(got)}`);
	check(text(header(got, "x-method")) === "POST", "the POST's method");
	check(text(header(got, "x-test-hex")) === ownSent, `the POST's header reached the server as ${text(header(got, "x-test-hex"))}, not ${ownSent}`);
	check(same(Reply.body(got).slice(), body), "the POST's body came back other bytes");
}
{
	// An empty body sends none, and a status that is no success is still a response.
	using put = ok(await request("PUT", "/echo?status=404"), "the PUT");
	check(Reply.status(put) === 404 && text(header(put, "x-method")) === "PUT", "the PUT");
	check(Reply.body(put).length === 0, "the PUT's body");
	// A redirect is followed.
	using followed = ok(await request("GET", "/redirect"), "the redirect");
	check(Reply.status(followed) === 200 && text(header(followed, "x-method")) === "GET", "the redirect was not followed");
}
// A body for a `GET`, or a forbidden method, fails before sending where the runtime's
// `new Request()` throws, as every browser's does; Bun's sends them.
for (const [method, body] of [["GET", pattern(3)], ["TRACE", new Uint8Array(0)]] as const) {
	let refuses = false;
	try {
		new Request(`${http}/echo`, { method, body: body.length === 0 ? null : body });
	} catch {
		refuses = true;
	}
	const sent = await request(method, "/echo", [], body);
	if (refuses) check(error(sent, `a refused ${method}`).startsWith("refused "), `a refused ${method}`);
	// Where `new Request()` takes it, `fetch()` may still reject it, as Bun's does a body for a `GET`.
	else if (sent.ok) sent.value[Symbol.dispose]();
	else check(sent.error.toString().startsWith("failed "), `a ${method} the runtime's Request takes: ${sent.error}`);
}
// A header the runtime's `Request` leaves out, as a browser does `Cookie`, fails before
// sending rather than sending without it, named after a header of two values.
{
	const kept = new Request(`${http}/echo`, { headers: { cookie: "a=b" } }).headers.has("cookie");
	const sent = await request("GET", "/echo", [
		["x-two", bytes("1")],
		["x-two", bytes("2")],
		["cookie", bytes("a=b")],
	]);
	if (kept) ok(sent, "a Cookie header the runtime keeps")[Symbol.dispose]();
	else check(error(sent, "a forbidden header") === "forbidden cookie", "a forbidden header");
}
// A request the network fails rejects.
const unreached = error(await transport.request(s("http://127.0.0.1:1/"), s("GET"), [], new Uint8Array(0)), "a refused connection");
check(unreached.startsWith("failed "), `a refused connection: ${unreached}`);
{
	// A cancelled request aborts, as does one the module's unload leaves.
	const cancelled = transport.request(s(`${http}/hang?id=cancelled`), s("GET"), [], new Uint8Array(0));
	const cancelling = watch(cancelled);
	await asked("/started?id=cancelled");
	cancelled.cancel();
	check((await asked("/aborted?id=cancelled")) === "aborted", "the cancelled request");
	check(cancelling.state === "cancelled", `the cancelled request's call: ${String(cancelling.state)}`);
	const unloaded = watch(transport.request(s(`${http}/hang?id=unloaded`), s("GET"), [], new Uint8Array(0)));
	await asked("/started?id=unloaded");
	transport.unload();
	check((await asked("/aborted?id=unloaded")) === "aborted", "the unloaded request");
	check(unloaded.state === "failed", `the unloaded request's call: ${String(unloaded.state)}`);
	await transport.load(wasm());
}

// ---- WebSocket ----

const ws = http.replace(/^http/, "ws");

/** A socket to the server, as `id`, offering `protocols` and buffering at most `buffer` bytes. */
async function socket(id: string, protocols: string[] = [], buffer = 64 * 1024): Promise<std.Result<Socket.Socket, std.Str>> {
	return transport.socket(s(`${ws}/ws?id=${id}`), protocols.map(s), buffer);
}

/** The next message `socket` receives, as the fixture says it. */
async function recv(socket: Socket.Socket): Promise<string> {
	return ok(await Socket.recv(socket), "a receive").toString();
}

{
	// The server picks a subprotocol of those offered, or none.
	using offered = ok(await socket("offered", ["a", "b"]), "the socket offering subprotocols");
	check(Socket.protocol(offered)?.toString() === "b", `the picked subprotocol: ${Socket.protocol(offered)}`);
	using plain = ok(await socket("plain"), "the plain socket");
	check(Socket.protocol(plain) === undefined, "a subprotocol none offered");

	// Binary and text messages echo whole and in order, empty ones too.
	const data = pattern(1000);
	ok(await Socket.send(plain, data), "the binary send");
	ok(await Socket.sendText(plain, s("héllo ✓")), "the text send");
	ok(await Socket.send(plain, new Uint8Array(0)), "the empty send");
	ok(await Socket.sendText(plain, s("")), "the empty text send");
	check((await recv(plain)) === `binary 1000 ${sum(data)}`, "the binary echo");
	check((await recv(plain)) === "text héllo ✓", "the text echo");
	check((await recv(plain)) === "binary 0 0", "the empty echo");
	check((await recv(plain)) === "text ", "the empty text echo");

	// The server's close ends the messages with its code and reason, after each that arrived
	// before it: cleanly, or as a failure where the browser judges the close unclean, as
	// Firefox does Bun's.
	ok(await Socket.sendText(plain, s("close 4000 bye now")), "the close command");
	const how = (await Socket.closed(plain)).toString();
	check((await recv(plain)) === "text close 4000 bye now", "the echo before the server's close");
	const ended = await Socket.recv(plain);
	const clean = how === "4000 bye now clean" && ended.ok && ended.value.toString() === "end";
	const unclean = how === "4000 bye now unclean" && !ended.ok && ended.error.toString() === `closed ${how}`;
	check(clean || unclean, `the server's close: ${how}, ${ended.ok ? ended.value : ended.error}`);
	check(error(await Socket.send(plain, data), "a send after the close") === "done", "a send after the close");
	// A socket closed already stays as it is.
	ok(Socket.close(plain, 4002, s("again")), "a close after the close");
	check((await Socket.closed(plain)).toString() === how, "a close after the close changed how it closed");
}
{
	// A send waits while the runtime buffers more than the socket's bound, then sends in order.
	using bounded = ok(await socket("bounded", [], 1024), "the bounded socket");
	const big = pattern(4 << 20);
	ok(await Socket.send(bounded, big), "the big send");
	const now = Socket.sendNow(bounded, pattern(10)).toString();
	// `send()` counts what it buffers at once, as a browser does by the standard; a runtime
	// whose socket writes at once may have buffered nothing.
	check(now === "waits" || (now === "sent" && typeof document === "undefined"), `the send past the bound: ${now}`);
	if (now === "waits") ok(await Socket.send(bounded, pattern(10)), "the send once drained");
	check((await recv(bounded)) === `binary ${4 << 20} ${sum(big)}`, "the big echo");
	check((await recv(bounded)) === `binary 10 ${sum(pattern(10))}`, "the echo after the drain");
}
{
	// This side's close reaches the server with its code and reason; a code or reason the
	// runtime refuses fails, leaving the socket open.
	using closing = ok(await socket("closing"), "the closing socket");
	// What the runtime's own `close()` refuses, as a browser's, Node's, and Deno's do a code
	// but 1000 or 3000 to 4999 and a reason past 123 bytes, before anything else.
	const refuses = (code: number, reason: string): boolean => {
		const probe = new WebSocket(`${ws}/ws?id=probe`);
		try {
			probe.close(code, reason);
			return false;
		} catch {
			probe.close();
			return true;
		}
	};
	for (const [code, reason] of [[1001, ""], [4000, "x".repeat(124)]] as const) {
		if (!refuses(code, reason)) continue;
		const refused = error(Socket.close(closing, code, s(reason)), `the close with ${code}`);
		check(refused.startsWith("refused "), `the close with ${code}: ${refused}`);
	}
	ok(Socket.close(closing, 4001, s("done")), "the close");
	check((await Socket.closed(closing)).toString() === "4001 done clean", "this side's close");
	check((await asked("/ws-closed?id=closing")) === "4001 done", "the close the server saw");
	check(error(await Socket.send(closing, pattern(1)), "a send while closing") === "done", "a send while closing");
}
{
	// A dropped connection, or a refused handshake, ends unclean, with 1006.
	using dropped = ok(await socket("dropped"), "the dropped socket");
	ok(await Socket.sendText(dropped, s("drop")), "the drop command");
	// What arrived before the connection dropped is still read.
	await Socket.closed(dropped);
	check((await recv(dropped)) === "text drop", "the echo before the drop");
	const broken = error(await Socket.recv(dropped), "the dropped receive");
	// Deno's `close` event says 0 where the standard says 1006.
	const abnormal = "Deno" in globalThis ? 0 : 1006;
	check(broken === `closed ${abnormal}  unclean`, `the dropped receive: ${broken}`);
	const refused = error(await transport.socket(s(`${ws}/refuse`), [], 1024), "the refused socket");
	check(refused === `closed ${abnormal}  unclean`, `the refused socket: ${refused}`);
}
{
	// Dropping a socket closes it, as unloading the module does.
	ok(await socket("disposed"), "the disposed socket")[Symbol.dispose]();
	check((await asked("/ws-closed?id=disposed")) === "1005 ", "the disposed socket's close");
	ok(await socket("unloaded"), "the unloaded socket");
	transport.unload();
	check((await asked("/ws-closed?id=unloaded")) === "1005 ", "the unloaded socket's close");
	await transport.load(wasm());
}

// ---- WebTransport ----

const wt = process.env.RUST2_TEST_WT;
const hash = Uint8Array.from((process.env.RUST2_TEST_WT_HASH ?? "").match(/../g) ?? [], (h) => parseInt(h, 16));
if (typeof globalThis.WebTransport !== "function") {
	// No `WebTransport`, as Node, Deno, Bun, and WebKit have none.
	const refused = await transport.connect(s(wt ?? "https://127.0.0.1:4443/"), hash, []);
	check(error(refused, "a session without WebTransport") === "unsupported WebTransport", "a session without WebTransport");
} else if (wt !== undefined) {
	/** A session to the server, named `name`. */
	const connect = async (name: string, protocols: string[] = []): Promise<Session.Session> =>
		ok(await transport.connect(s(`${wt}${name}`), hash, protocols.map(s)), `the session ${name}`);
	/** The server's reply to `command`, sent on a stream of `session`'s and finished. */
	const command = async (session: Session.Session, command: string): Promise<string> =>
		text(ok(await Session.request(session, bytes(`${command}\n`), 1), command));

	const session = await connect("main", ["a", "b"]);
	check(Session.protocol(session)?.toString() === "b", `the session's subprotocol: ${Session.protocol(session)}`);

	// A bidirectional stream echoes whole, however it is written.
	const data = pattern(1 << 20);
	for (const parts of [1, 7]) {
		const echoed = ok(await Session.request(session, new Uint8Array([...bytes("echo\n"), ...data]), parts), "the echo");
		check(same(echoed.slice(), data), `the echo in ${parts} parts came back other bytes`);
	}

	// A stream the server opens is accepted whole, each way; an accept cancelled before one
	// arrives leaves it to the next.
	const cancelled = Session.acceptUni(session);
	await settle();
	cancelled.cancel();
	const uni = Session.request(session, bytes("uni\nfrom the server"), 1);
	check(text(ok(await Session.acceptUni(session), "the accepted stream")) === "from the server", "the accepted stream");
	check(text(ok(await uni, "the uni command")) === "ok", "the uni command");
	const bi = Session.request(session, bytes("bi\nasked"), 1);
	check(text(ok(await Session.acceptBi(session, bytes("answered")), "the accepted bidirectional stream")) === "asked", "the server's question");
	check(text(ok(await bi, "the bi command")) === "answered", "the answer the server received");

	// A finished stream reaches the server whole; one reset, or dropped unfinished, reaches
	// it reset with its code, and a stop with its.
	ok(await Session.sendUni(session, bytes("finished")), "the finished stream");
	check((await command(session, "event")) === "uni finished", "the finished stream the server saw");
	const reset = ok(await Session.reset(session, bytes("half"), 7), "the reset").toString();
	check(reset === 'Some("done") Some("done")', `the reset stream's write and close: ${reset}`);
	check((await command(session, "event")) === "reset 7", "the reset the server saw");
	ok(await Session.abandon(session, bytes("half")), "the abandoned stream");
	check((await command(session, "event")) === "reset 0", "the abandoned stream the server saw");
	const stopped = ok(await Session.stop(session, bytes("hold\n"), 9), "the stop").toString();
	check(stopped === 'Some("done")', `the stopped stream's read: ${stopped}`);
	// Firefox sends no STOP_SENDING for a cancel, only H3_REQUEST_CANCELLED once the session
	// closes, as its own `cancel()` does.
	const firefox = typeof navigator !== "undefined" && navigator.userAgent.includes("Firefox/");
	if (!firefox) check((await command(session, "event")) === "stop 9", "the stop the server saw");

	// The server's reset and stop reach a read and a write with their codes.
	const readFailed = ok(await Session.readError(session, bytes("reset 77\n")), "the server's reset").toString();
	check(readFailed === 'stream 77 Some("stream 77")', `the server's reset: ${readFailed}`);
	const writeFailed = ok(await Session.writeError(session, bytes("stop 88\n")), "the server's stop").toString();
	// Chromium loses the code where the stop reaches the stream mid-write, as the command's may be.
	const chromium = typeof navigator !== "undefined" && navigator.userAgent.includes("Chrome/");
	const lost = chromium && writeFailed === 'Some("stream") Some("stream")';
	check(writeFailed === 'Some("stream 88") Some("stream 88")' || lost, `the server's stop: ${writeFailed}`);

	// Datagrams echo whole.
	check(Session.maxDatagramSize(session) > 100, `the largest datagram: ${Session.maxDatagramSize(session)}`);
	const datagram = pattern(100, 3);
	check(ok(Session.sendDatagram(session, datagram), "the datagram"), "the datagram had no room");
	check(same(ok(await Session.recvDatagram(session), "the echoed datagram").slice(), datagram), "the echoed datagram");
	// A burst queues whole up to 64 KiB the browser has not taken, past which a send drops.
	const burst = ok(Session.sendDatagrams(session, datagram, 1000), "the burst");
	check(burst === Math.floor(65536 / 100), `the burst queued ${burst} datagrams`);

	// A priority and the connection's stats, where the browser has them.
	const sendStream = (globalThis as Record<string, unknown>).WebTransportSendStream as { readonly prototype: object } | undefined;
	const sendOrder = sendStream !== undefined && "sendOrder" in sendStream.prototype;
	const priority = ok(await Session.priority(session, std.i64FromBig(-(2n ** 63n))), "the priority").toString();
	check(priority === (sendOrder ? "ok" : "unsupported sendOrder"), `the priority: ${priority}`);
	const stats = (await Session.stats(session)).toString();
	const getStats = typeof (WebTransport.prototype as { getStats?: unknown }).getStats === "function";
	check(stats === (getStats ? "sent true received true rtt true" : "unsupported getStats"), `the stats: ${stats}`);

	// A handshake with a certificate neither trusted nor pinned fails, as one to an `http:`
	// URL is refused.
	const unpinned = error(await transport.connect(s(`${wt}unpinned`), new Uint8Array(0), []), "the unpinned session");
	check(unpinned.startsWith("session "), `the unpinned session: ${unpinned}`);
	const wrong = error(await transport.connect(s(`${wt}wrong`), new Uint8Array(32), []), "the wrongly pinned session");
	check(wrong.startsWith("session "), `the wrongly pinned session: ${wrong}`);
	const plain = error(await transport.connect(s(wt.replace(/^https/, "http")), hash, []), "the http: session");
	check(plain.startsWith("refused "), `the http: session: ${plain}`);

	// The server's close ends the session with its code and reason, failing what is pending.
	{
		using closing = await connect("server-closed");
		const accepting = Session.accept(closing);
		const asking = Session.request(closing, bytes("close 4321 bye now\n"), 1);
		check((await Session.closed(closing)).toString() === "closed 4321 bye now", "the server's close");
		check((await accepting).toString() === "closed 4321 bye now", "the accept the close ended");
		check((await Session.open(closing)).toString() === "closed 4321 bye now", "an open after the close");
		// A session closed already stays as it ended.
		Session.close(closing, 1, s("again"));
		check((await Session.closed(closing)).toString() === "closed 4321 bye now", "a close after the close");
		// A stream fails as its session does, whose `closed` says how.
		const asked = error(await asking, "the close command's reply");
		check(asked.startsWith("session "), `the close command's reply: ${asked}`);
	}
	// This side's close reaches the server with its code and reason; dropping a session closes
	// it, as unloading the module does.
	{
		using closing = await connect("client-closed");
		Session.close(closing, 1234, s("client bye"));
		check((await Session.closed(closing)).toString() === "closed 1234 client bye", "this side's close");
	}
	check((await command(session, "closed client-closed")) === "closed 1234 client bye", "the close the server saw");
	(await connect("disposed"))[Symbol.dispose]();
	check((await command(session, "closed disposed")) === "closed 0 ", "the disposed session's close");
	session[Symbol.dispose]();
	await connect("unloaded");
	transport.unload();
	await transport.load(wasm());
	using after = await connect("after");
	check((await command(after, "closed unloaded")) === "closed 0 ", "the unloaded session's close");
}

// No token outlives what held it.
await settle();
const after = live().filter((t) => !before.includes(t));
check(after.length === 0, `tokens outlived their requests, sockets, and sessions: ${after.map((t) => String(rt.find(t)))}`);

process.stdout.write("ok\n");
