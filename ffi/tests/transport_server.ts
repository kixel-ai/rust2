// The loopback HTTP and WebSocket server tests/transport.ts's fetches and sockets reach, on
// Bun: it prints `{"http":"http://127.0.0.1:<port>"}` once it listens, then serves until its
// stdin closes. Every response allows any origin, so a page of another port reads it.
//
// - `/echo?status=<n>`: the request's body back, with status n (200 by default), the method
//   as `x-method`, the bytes of the request's `x-test` header in hex as `x-test-hex`, and
//   `x-latin1: café`, its é the one byte 0xE9.
// - `/redirect`: a 302 to `/echo`.
// - `/hang?id=<id>`: no response, until the client aborts; `/started?id=<id>` answers once it
//   arrived, and `/aborted?id=<id>` once the client aborted it.
// - `/ws?id=<id>`: a WebSocket, picking the subprotocol `b` where offered, echoing each
//   message as it came; the text `close <code> <reason>` closes it so, and `drop` drops the
//   connection without a close, each once it echoed. `/ws-closed?id=<id>` answers with the code and reason the
//   client closed it with, once it has.
// - `/refuse`: a 403, which refuses a WebSocket's handshake.

type Socket = { readonly id: string };

/** What a test waits for, by its id: the value once it arrives, and who waits for it. */
class Board {
	readonly #values = new Map<string, string>();
	readonly #waiting = new Map<string, ((value: string) => void)[]>();

	post(id: string, value: string): void {
		this.#values.set(id, value);
		for (const wake of this.#waiting.get(id) ?? []) wake(value);
		this.#waiting.delete(id);
	}

	wait(id: string): Promise<string> {
		const value = this.#values.get(id);
		if (value !== undefined) return Promise.resolve(value);
		return new Promise((resolve) => this.#waiting.set(id, [...(this.#waiting.get(id) ?? []), resolve]));
	}
}

const started = new Board();
const aborted = new Board();
const closes = new Board();

const cors = {
	"access-control-allow-origin": "*",
	"access-control-allow-methods": "*",
	"access-control-allow-headers": "*",
	"access-control-expose-headers": "*",
};

function hex(text: string): string {
	return Array.from(text, (c) => c.charCodeAt(0).toString(16).padStart(2, "0")).join("");
}

const server = Bun.serve<Socket, undefined>({
	hostname: "127.0.0.1",
	port: 0,
	// No idle timeout, which would end a hung request as its client's abort does.
	idleTimeout: 0,
	async fetch(req, server) {
		const url = new URL(req.url);
		const id = url.searchParams.get("id") ?? "";
		if (req.method === "OPTIONS") return new Response(null, { status: 204, headers: cors });
		switch (url.pathname) {
			case "/echo":
				return new Response(req.method === "HEAD" ? null : await req.arrayBuffer(), {
					status: Number(url.searchParams.get("status") ?? 200),
					headers: {
						...cors,
						"x-method": req.method,
						"x-test-hex": hex(req.headers.get("x-test") ?? ""),
						"x-latin1": "café",
					},
				});
			case "/redirect":
				return new Response(null, { status: 302, headers: { ...cors, location: "/echo" } });
			case "/hang":
				started.post(id, "started");
				return new Promise((resolve) => {
					req.signal.addEventListener("abort", () => {
						aborted.post(id, "aborted");
						resolve(new Response(null, { headers: cors }));
					});
				});
			case "/started":
				return new Response(await started.wait(id), { headers: cors });
			case "/aborted":
				return new Response(await aborted.wait(id), { headers: cors });
			case "/ws": {
				const offered = (req.headers.get("sec-websocket-protocol") ?? "").split(",").map((p) => p.trim());
				const headers = offered.includes("b") ? { "sec-websocket-protocol": "b" } : undefined;
				if (server.upgrade(req, { data: { id }, headers })) return undefined;
				return new Response("not a WebSocket", { status: 400, headers: cors });
			}
			case "/ws-closed":
				return new Response(await closes.wait(id), { headers: cors });
			case "/refuse":
				return new Response("refused", { status: 403, headers: cors });
			default:
				return new Response(null, { status: 404, headers: cors });
		}
	},
	websocket: {
		message(ws, message) {
			ws.send(message);
			if (typeof message === "string" && message.startsWith("close ")) {
				const [, code, ...reason] = message.split(" ");
				ws.close(Number(code), reason.join(" "));
			} else if (message === "drop") {
				ws.terminate();
			}
		},
		close(ws, code, reason) {
			closes.post(ws.data.id, `${code} ${reason}`);
		},
	},
});

console.log(JSON.stringify({ http: `http://127.0.0.1:${server.port}` }));
// Serve until whoever started it closes its stdin, as its exit does.
for await (const _ of Bun.stdin.stream()) {
	// Nothing it writes means anything.
}
await server.stop(true);
process.exit(0);
