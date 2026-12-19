"""Link the generated media.sh export on Apple Silicon, including the iOS device slice."""

import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tarfile
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from ffi.release import package  # noqa: E402

root = Path(".work/ffi-media").resolve()
export = root / "out"
manifest = root / "Cargo.toml"
info = package.facts(manifest)
mac = "aarch64-apple-darwin"
ios = "aarch64-apple-ios"


def check(target, archive, native):
    clang, _ = package.apple_clang(archive, target)
    for app in ("net", "media"):
        exe = root / f"{app}-{target}"
        link_map = exe.with_suffix(".map")
        package.run(*clang, "-Os", "-I", export / "include", root / f"{app}.c", archive, *shlex.split(native),
                    f"-Wl,-dead_strip,-map,{link_map}", "-o", exe)
        package.run("xcrun", "strip", exe)
        if target == mac:
            expected = b""
            if app == "media":
                for codec in ("h264", "opus"):
                    packet = (root / codec).read_bytes()
                    assert packet, codec
                    expected += f"{len(packet)}\n".encode() + packet
            assert subprocess.check_output([exe]) == expected, exe

        live, _, _ = link_map.read_bytes().partition(b"# Dead Stripped Symbols:")
        files, symbols = live.split(b"# Symbols:")
        neon = set(re.findall(rb"^\[\s*(\d+)\].*aarch64_neon\.o\)", files, re.M))
        rows = re.findall(rb"^0x\w+\s+(0x\w+)\s+\[\s*(\d+)\] (.*)", symbols, re.M)
        print(exe.name, exe.stat().st_size, "bytes")
        for group, sizes in {
            "Wels": [size for size, _, name in rows if b"Wels" in name],
            "Opus": [size for size, _, name in rows if b"kodecs_opus" in name],
            "media": [size for size, _, name in rows if name.startswith((b"_moq_audio_", b"_moq_video_"))],
            "NEON": [size for size, member, _ in rows if member in neon],
        }.items():
            print(group, len(sizes), "symbols", sum(int(size, 16) for size in sizes), "bytes")
            assert bool(sizes) == (app == "media"), (exe, group)


(root / "net.c").write_text("""#include "moq.h"
int main(void) {
    moq_net_Rate rate = moq_net_Rate_from_kbps(96);
    return moq_net_Rate_as_bps(&rate) != 96000;
}
""")
(root / "media.c").write_text("""#include "moq.h"
#include <stdio.h>
#include <stdlib.h>
static void emit(std_buf buf) {
    printf("%zu\\n", buf.len);
    if (fwrite(buf.ptr, 1, buf.len, stdout) != buf.len) abort();
    moq_buf_free(buf);
}
int main(void) {
    emit(moq_video_h264());
    emit(moq_audio_opus());
}
""")

with tarfile.open(package.c_archive(info, manifest, export, mac, root)) as tar:
    tar.extractall(root, filter="data")
    lib = root / tar.getnames()[0] / "lib"
    flags = (lib / "pkgconfig/moq.pc").read_text().split("Libs.private: ")[1].splitlines()[0]
    check(mac, lib / "libmoq.a", flags)

crate = export / "Cargo.toml"
env = package.reproducible(info, export, ios)
env["IPHONEOS_DEPLOYMENT_TARGET"] = package.SWIFT_PLATFORMS["ios"]
if "IOS_STD" in os.environ:
    env["CARGO_ENCODED_RUSTFLAGS"] += "\x1f--sysroot=" + os.environ["IOS_STD"]
static, flags = package.staticlib(manifest, crate, "moq", ios, env, package.line_tables(crate))
with tempfile.TemporaryDirectory() as work:
    shipped = package.isolated(static, package.c_abi(export, ios), flags, "moq", ios, manifest, export, Path(work))
    check(ios, shipped, flags)
