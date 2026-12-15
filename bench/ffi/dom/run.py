"""Run from the repository root in the bench shell on Linux."""

import argparse
import asyncio
import datetime
import ipaddress
import json
import statistics
import subprocess
import tempfile
from pathlib import Path

import psutil
from aiohttp import web
from aioquic.asyncio import QuicConnectionProtocol, serve
from aioquic.h3.connection import H3_ALPN, H3Connection
from aioquic.h3.events import HeadersReceived, WebTransportStreamDataReceived
from aioquic.quic.events import ConnectionTerminated, ProtocolNegotiated
from aioquic.quic.configuration import QuicConfiguration
from cryptography import x509
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec

OUT = Path(".tmp/dom")
HOST = "127.0.0.1"


def video():
    # One independently decodable keyframe, without the IVF file and packet headers.
    ivf = subprocess.check_output([
        "ffmpeg", "-loglevel", "error", "-f", "lavfi", "-i", "testsrc2=size=320x180",
        "-frames:v", "1", "-threads", "1", "-c:v", "libvpx", "-f", "ivf", "-",
    ])
    data = ivf[44:]
    assert 1200 < len(data) < 16384 and len(data) == int.from_bytes(ivf[32:36], "little")
    return (0x4000 | len(data)).to_bytes(2, "big") + data


class Publisher(QuicConnectionProtocol):
    """One credit requests one Lite-06 frame on the same bidirectional stream."""

    def __init__(self, *args, packet, **kwargs):
        super().__init__(*args, **kwargs)
        self.http = None
        self.packet = packet

    def quic_event_received(self, event):
        if isinstance(event, ProtocolNegotiated):
            self.http = H3Connection(self._quic, enable_webtransport=True)
        if isinstance(event, ConnectionTerminated):
            print(event)
        if self.http is None:
            return
        for message in self.http.handle_event(event):
            if isinstance(message, HeadersReceived):
                self.http.send_headers(message.stream_id, [
                    (b":status", b"200"), (b"sec-webtransport-http3-draft", b"draft02"),
                ])
            elif isinstance(message, WebTransportStreamDataReceived) and message.data:
                if message.data != b"x":
                    self.close()
                    return
                self._quic.send_stream_data(message.stream_id, self.packet)


def certificate():
    key = ec.generate_private_key(ec.SECP256R1())
    now = datetime.datetime.now(datetime.UTC)
    name = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, HOST)])
    cert = (x509.CertificateBuilder().subject_name(name).issuer_name(name)
            .public_key(key.public_key()).serial_number(x509.random_serial_number())
            .add_extension(x509.SubjectAlternativeName([x509.IPAddress(ipaddress.ip_address(HOST))]), critical=False)
            .not_valid_before(now - datetime.timedelta(minutes=1))
            .not_valid_after(now + datetime.timedelta(days=1)).sign(key, hashes.SHA256()))
    return QuicConfiguration(is_client=False, alpn_protocols=H3_ALPN, max_datagram_frame_size=65536,
                             certificate=cert, private_key=key)


def cpu(pid):
    parent = psutil.Process(pid)
    snapshot = {}
    for process in [parent, *parent.children(recursive=True)]:
        try:
            times = process.cpu_times()
            snapshot[process] = times.user + times.system
        except psutil.NoSuchProcess:
            continue
    return snapshot


async def trial(browser, route, config, assets):
    done = asyncio.get_running_loop().create_future()

    baseline = {}  # psutil.Process identity includes creation time, even if a PID is reused.

    async def handle(request):
        path = request.path[1:]
        if not path:
            return web.Response(content_type="text/html", headers={
                "Cross-Origin-Opener-Policy": "same-origin",
                "Cross-Origin-Embedder-Policy": "require-corp",
            }, text=(
                f'<script>const config={json.dumps(dict(config, route=route))}</script>'
                '<script type="module" src="/page.js"></script>'))
        if path == "start":
            baseline.update(cpu(proc.pid))
            return web.Response()
        if path == "cpu":
            sample = cpu(proc.pid)
            return web.json_response(1000 * sum(t - baseline.get(p, 0) for p, t in sample.items()))
        if path == "done":
            done.set_result(await request.json())
            return web.Response()
        if path in assets:
            return web.Response(body=assets[path], content_type="application/wasm"
                                if path.endswith(".wasm") else "text/javascript")
        raise web.HTTPNotFound()

    app = web.Application()
    app.router.add_route("*", "/{path:.*}", handle)
    runner = web.AppRunner(app)
    await runner.setup()
    await web.TCPSite(runner, HOST, 0).start()
    url = f"http://{HOST}:{runner.addresses[0][1]}/"
    with tempfile.TemporaryDirectory() as profile, (OUT / f"{browser}.log").open("w") as log:
        args = (["--no-sandbox", "--no-first-run", f"--user-data-dir={profile}"] if browser == "chromium"
                else ["--no-remote", "--profile", profile])
        proc = await asyncio.create_subprocess_exec(browser, "--headless", *args, url, stderr=log)
        exit_task = asyncio.create_task(proc.wait())
        try:
            finished, _ = await asyncio.wait([done, exit_task], timeout=120,
                                             return_when=asyncio.FIRST_COMPLETED)
            if done not in finished:
                raise RuntimeError(f"{browser} exit={proc.returncode}, see {log.name}")
            row = done.result()
            if "error" in row:
                raise RuntimeError(row)
            return row
        finally:
            if proc.returncode is None:
                children = psutil.Process(proc.pid).children(recursive=True)
                proc.terminate()
                await asyncio.to_thread(psutil.wait_procs, children, timeout=5)
            await exit_task
            await runner.cleanup()


async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--browser", choices=["chromium", "firefox"])
    parser.add_argument("--replay-only", action="store_true")
    args = parser.parse_args()
    packet = video()
    subprocess.run(["cargo", "run", "--locked", "--quiet", "--manifest-path",
                    "bench/ffi/dom/Cargo.toml"], input=packet, check=True)
    tls = certificate()
    server = await serve(HOST, 0, configuration=tls,
                         create_protocol=lambda *a, **kw: Publisher(*a, packet=packet, **kw))
    port = server._transport.get_extra_info("sockname")[1]
    config = dict(url=f"https://{HOST}:{port}/", hash=list(tls.certificate.fingerprint(hashes.SHA256())),
                  packet=list(packet), replayOnly=args.replay_only)
    routes = ["net", "ts", "wasm"]
    assets = {name: (OUT / name).read_bytes()
              for name in ["page.js", "boundary.wasm", *(r + ".js" for r in routes)]}
    sizes = {name: len(subprocess.check_output(["brotli", "-q", "11", "-c"], input=data))
             for name, data in assets.items()}
    print("Brotli bytes", sizes, "packet", len(packet), flush=True)
    try:
        for browser in ([args.browser] if args.browser else ["chromium", "firefox"]):
            results = {r: [] for r in routes}
            for i in range(6):
                order = routes[i % 3:] + routes[:i % 3]
                for route in (order if i < 3 else reversed(order)):
                    row = await trial(browser, route, config, assets)
                    print(browser, route, json.dumps(row), flush=True)
                    results[route].append(row)
            for route, rows in results.items():
                print(browser, route)
                for key in rows[0]:
                    values = [row[key] for row in rows]
                    print(f"{key} {statistics.median(values):.4f} [{min(values):.4f}, {max(values):.4f}]")
    finally:
        server.close()


if __name__ == "__main__":
    asyncio.run(main())
