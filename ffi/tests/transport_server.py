"""The loopback WebTransport server tests/transport.ts's sessions reach, on aioquic.

It prints `{"url": "https://127.0.0.1:<port>/", "hash": "<hex>"}` once it listens, the hash
the SHA-256 of its certificate, which a browser pins through `serverCertificateHashes`, then
serves until its stdin closes. It picks the subprotocol `b` where a client offers it, and
echoes each datagram.

Each bidirectional stream a client opens starts with a command line:

- `echo`: what follows back, finished once the client finishes.
- `uni`: once the client finishes, what followed on a unidirectional stream of the server's,
  then `ok`.
- `bi`: once the client finishes, what followed on a bidirectional stream of the server's,
  then what the client answered there.
- `reset <code>`: a reset with the code.
- `stop <code>`: a STOP_SENDING with the code.
- `hold`: nothing, leaving the stream open.
- `event`: the session's next event, once it has one: `uni <text>` for a unidirectional stream
  the client finished, or `reset <code>` or `stop <code>` for one it reset or stopped.
- `close <code> <reason>`: the session closed so.
- `closed <name>`: how the session at the path `/<name>` ended, once it has: `closed <code>
  <reason>` for the close the client sent, or `gone` where its connection ended without one.
"""

import asyncio
import datetime
import ipaddress
import json
import sys

from aioquic.asyncio import QuicConnectionProtocol, serve
from aioquic.h3.connection import H3_ALPN, H3Connection
from aioquic.h3.events import DatagramReceived, DataReceived, HeadersReceived, WebTransportStreamDataReceived
from aioquic.quic.configuration import QuicConfiguration
from aioquic.quic.events import (
    ConnectionTerminated,
    ProtocolNegotiated,
    StopSendingReceived,
    StreamDataReceived,
    StreamReset,
)
from cryptography import x509
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec

HOST = "127.0.0.1"
# The HTTP/3 error code of a WebTransport stream's application code, which skips each
# reserved code of the form 0x1f * N + 0x21 (RFC 9297's greasing), and back.
FIRST = 0x52E4A40FA8DB


def h3_code(code: int) -> int:
    return FIRST + code + code // 0x1E


def wt_code(h3: int) -> str:
    """The application code of `h3`, or `h3/<code>` for an HTTP/3 code of none."""
    if h3 < FIRST:
        return f"h3/{h3}"
    shifted = h3 - FIRST
    return str(shifted - shifted // 0x1F)


def varint(n: int) -> bytes:
    if n < 0x40:
        return bytes([n])
    if n < 0x4000:
        return (n | 0x4000).to_bytes(2, "big")
    return (n | 0x80000000).to_bytes(4, "big")


def read_varint(data: bytes, at: int) -> tuple[int, int]:
    first = data[at]
    size = 1 << (first >> 6)
    value = first & 0x3F
    for b in data[at + 1 : at + size]:
        value = value << 8 | b
    return value, at + size


CLOSE_SESSION = 0x2843


class Board:
    """Values a waiter takes in order, once each arrives."""

    def __init__(self) -> None:
        self.values: list[str] = []
        self.waiting: list[asyncio.Future[str]] = []

    def post(self, value: str) -> None:
        while self.waiting:
            waiter = self.waiting.pop(0)
            if not waiter.done():
                waiter.set_result(value)
                return
        self.values.append(value)

    async def take(self) -> str:
        if self.values:
            return self.values.pop(0)
        waiter = asyncio.get_running_loop().create_future()
        self.waiting.append(waiter)
        return await waiter


# How each session the client ended ended, by its name.
ENDED: dict[str, Board] = {}


def ending(name: str) -> Board:
    return ENDED.setdefault(name, Board())


class Stream:
    def __init__(self) -> None:
        self.data = bytearray()
        self.command: str | None = None


class Session(QuicConnectionProtocol):
    def __init__(self, *args, **kwargs) -> None:
        super().__init__(*args, **kwargs)
        self.http: H3Connection | None = None
        self.session: int | None = None
        self.name = ""
        self.streams: dict[int, Stream] = {}
        self.events = Board()
        # The command stream each `bi` stream of the server's answers on.
        self.answers: dict[int, int] = {}
        self.ended = False
        # The streams the server reset, or aioquic did, which take no more writes.
        self.reset: set[int] = set()

    def end(self, how: str) -> None:
        if not self.ended:
            self.ended = True
            ending(self.name).post(how)

    def quic_event_received(self, event) -> None:
        if isinstance(event, ProtocolNegotiated):
            self.http = H3Connection(self._quic, enable_webtransport=True)
        elif isinstance(event, StreamReset) and event.stream_id != self.session:
            self.events.post(f"reset {wt_code(event.error_code)}")
        elif isinstance(event, StopSendingReceived):
            # aioquic answers a stop with a reset, after which the stream takes no write.
            self.reset.add(event.stream_id)
            self.events.post(f"stop {wt_code(event.error_code)}")
        elif isinstance(event, ConnectionTerminated):
            self.end("gone")
        elif isinstance(event, StreamDataReceived) and event.stream_id in self.answers:
            # aioquic's HTTP/3 layer drops what arrives on a bidirectional stream the server
            # opened, so it is read here.
            self.stream_data(event.stream_id, event.data, event.end_stream)
            self.transmit()
            return
        if self.http is not None:
            for h3 in self.http.handle_event(event):
                self.h3_event(h3)
        self.transmit()

    def h3_event(self, event) -> None:
        if isinstance(event, HeadersReceived) and self.session is None:
            headers = {k.decode(): v.decode() for k, v in event.headers}
            self.session = event.stream_id
            self.name = headers.get(":path", "/").removeprefix("/")
            reply = [(b":status", b"200"), (b"sec-webtransport-http3-draft", b"draft02")]
            offered = [p.strip().strip('"') for p in headers.get("wt-available-protocols", "").split(",")]
            if "b" in offered:
                reply.append((b"wt-protocol", b'"b"'))
            self.http.send_headers(event.stream_id, reply)
        elif isinstance(event, DataReceived) and event.stream_id == self.session:
            self.capsules(event.data)
        elif isinstance(event, DatagramReceived):
            self.http.send_datagram(event.stream_id, event.data)
        elif isinstance(event, WebTransportStreamDataReceived):
            self.stream_data(event.stream_id, event.data, event.stream_ended)

    def capsules(self, data: bytes) -> None:
        at = 0
        while at < len(data):
            kind, at = read_varint(data, at)
            length, at = read_varint(data, at)
            body = data[at : at + length]
            at += length
            if kind == CLOSE_SESSION:
                code = int.from_bytes(body[:4], "big")
                self.end(f"closed {code} {body[4:].decode()}")

    def stream_data(self, stream_id: int, data: bytes, ended: bool) -> None:
        stream = self.streams.setdefault(stream_id, Stream())
        stream.data += data
        if stream_id in self.answers:
            if ended:
                self.send(self.answers.pop(stream_id), bytes(stream.data), True)
            return
        if stream_id % 4 == 2:
            if ended:
                self.events.post(f"uni {stream.data.decode('latin-1')}")
            return
        if stream.command is None:
            line, newline, rest = stream.data.partition(b"\n")
            if not newline:
                return
            stream.command = line.decode()
            stream.data = bytearray(rest)
            self.start(stream_id, stream, ended)
        elif stream.command == "echo":
            self.send(stream_id, bytes(stream.data), ended)
            stream.data.clear()
        elif ended:
            self.finish(stream_id, stream)

    def start(self, stream_id: int, stream: Stream, ended: bool) -> None:
        command, _, arg = stream.command.partition(" ")
        if command == "echo":
            self.send(stream_id, bytes(stream.data), ended)
            stream.data.clear()
        elif command == "reset":
            self.reset.add(stream_id)
            self._quic.reset_stream(stream_id, h3_code(int(arg)))
        elif command == "stop":
            self._quic.stop_stream(stream_id, h3_code(int(arg)))
        elif command == "hold":
            pass
        elif command == "event":
            self.answer(stream_id, self.events.take())
        elif command == "closed":
            self.answer(stream_id, ending(arg).take())
        elif command == "close":
            code, _, reason = arg.partition(" ")
            body = int(code).to_bytes(4, "big") + reason.encode()
            # The server ended it, so no test asks how.
            self.ended = True
            self.http.send_data(self.session, varint(CLOSE_SESSION) + varint(len(body)) + body, end_stream=True)
        elif ended:
            self.finish(stream_id, stream)

    def finish(self, stream_id: int, stream: Stream) -> None:
        """Answer a `uni` or `bi` command, whose stream the client finished."""
        if stream.command == "uni":
            uni = self.http.create_webtransport_stream(self.session, is_unidirectional=True)
            self.send(uni, bytes(stream.data), True)
            self.send(stream_id, b"ok", True)
        elif stream.command == "bi":
            bi = self.http.create_webtransport_stream(self.session, is_unidirectional=False)
            self.answers[bi] = stream_id
            self.send(bi, bytes(stream.data), True)

    def answer(self, stream_id: int, value) -> None:
        async def answered() -> None:
            self.send(stream_id, (await value).encode(), True)
            self.transmit()

        asyncio.ensure_future(answered())

    def send(self, stream_id: int, data: bytes, end: bool) -> None:
        if stream_id not in self.reset:
            self._quic.send_stream_data(stream_id, data, end_stream=end)


def configuration() -> QuicConfiguration:
    # ECDSA, valid for no more than 14 days, as `serverCertificateHashes` requires.
    key = ec.generate_private_key(ec.SECP256R1())
    now = datetime.datetime.now(datetime.UTC)
    name = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, HOST)])
    certificate = (
        x509.CertificateBuilder()
        .subject_name(name)
        .issuer_name(name)
        .public_key(key.public_key())
        .serial_number(x509.random_serial_number())
        .add_extension(x509.SubjectAlternativeName([x509.IPAddress(ipaddress.ip_address(HOST))]), critical=False)
        .not_valid_before(now - datetime.timedelta(minutes=1))
        .not_valid_after(now + datetime.timedelta(days=10))
        .sign(key, hashes.SHA256())
    )
    return QuicConfiguration(
        is_client=False,
        alpn_protocols=H3_ALPN,
        max_datagram_frame_size=65536,
        certificate=certificate,
        private_key=key,
    )


async def main() -> None:
    tls = configuration()
    server = await serve(HOST, 0, configuration=tls, create_protocol=Session)
    port = server._transport.get_extra_info("sockname")[1]
    hash = tls.certificate.fingerprint(hashes.SHA256()).hex()
    print(json.dumps({"url": f"https://{HOST}:{port}/", "hash": hash}), flush=True)
    # Serve until whoever started it closes its stdin, as its exit does.
    await asyncio.get_running_loop().run_in_executor(None, sys.stdin.read)
    server.close()


asyncio.run(main())
