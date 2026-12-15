"""Build a rust2-ffi binding's wheel from its sdist with cargo, needing only the standard library.

An sdist names this module as its PEP 517 backend, beside PKG-INFO, the binding's generated
crate in binding/, and the local crates that crate builds with in sources/. package.py writes
both distributions through the functions here, so a wheel built from the sdist holds what a
prebuilt one does.
"""

import base64
import csv
import email.parser
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import struct
import subprocess
import sys
import sysconfig
import tarfile
import time
import tomllib
import zipfile

# The oldest macOS each architecture's Rust target supports, which a wheel built here claims
# unless MACOSX_DEPLOYMENT_TARGET asks for a newer one.
MACOS_FLOORS = {"aarch64": "11.0", "x86_64": "10.12"}
# 1980-01-01, the first time a ZIP entry can hold.
ZIP_EPOCH = 315532800


def dist_name(name):
    """The project's name as a distribution's file names spell it."""
    return re.sub(r"[-_.]+", "_", name).lower()


def library_name(lib, target):
    """The file the generated module loads from beside itself."""
    if "windows" in target:
        return f"{lib}.dll"
    return f"lib{lib}.dylib" if "apple" in target else f"lib{lib}.so"


def python_floor(manifest):
    """The oldest CPython the generated crate's `abi3` extension loads in, from its pyo3 feature."""
    found = set(re.findall(r'"pyo3-ffi/abi3-py3([0-9]+)"', manifest))
    if len(found) != 1:
        raise SystemExit(f"the generated Cargo.toml names no single abi3 floor: {sorted(found)}")
    return int(found.pop())


def write_zip(path, entries, stamp):
    """A ZIP of `(name, data, permissions)` entries in the order given, the same bytes whoever writes it and whenever.

    Every entry takes `stamp`, a name ending in `/` is a directory, and nothing else of the
    writer, such as its host or umask, is recorded.
    """
    date = time.gmtime(stamp)[:6]
    with zipfile.ZipFile(path, "w") as archive:
        for name, data, mode in entries:
            entry = zipfile.ZipInfo(name, date)
            entry.create_system = 3
            if name.endswith("/"):
                entry.external_attr = (0o040000 | mode) << 16 | 0x10
            else:
                entry.external_attr = (0o100000 | mode) << 16
                # An XZ stream is compressed already, so deflate would only cost its reader time.
                entry.compress_type = zipfile.ZIP_STORED if name.endswith(".xz") else zipfile.ZIP_DEFLATED
            archive.writestr(entry, data, compresslevel=9)


def seal(path, files, stamp):
    """Write `files`, `{name: (data, permissions)}`, as a wheel: sorted with the dist-info last, and its RECORD hashing the rest."""
    meta = {name.split("/")[0] for name in files if name.split("/")[0].endswith(".dist-info")}
    if len(meta) != 1:
        raise SystemExit(f"{path} needs one .dist-info directory, has {sorted(meta)}")
    record = f"{meta.pop()}/RECORD"
    entries = sorted(files, key=lambda name: (name.split("/")[0].endswith(".dist-info"), name))
    rows = io.StringIO(newline="")
    writer = csv.writer(rows, lineterminator="\n")
    for name in entries:
        digest = base64.urlsafe_b64encode(hashlib.sha256(files[name][0]).digest()).rstrip(b"=").decode()
        writer.writerow([name, f"sha256={digest}", len(files[name][0])])
    writer.writerow([record, "", ""])
    write_zip(path, [(name, *files[name]) for name in entries] + [(record, rows.getvalue().encode(), 0o644)], stamp)



def write_wheel(out, metadata, tag, lib, module, library, target, licenses, stamp, sbom=None, *, native=None):
    """A wheel holding the generated module as the typed package `lib` beside its library,
    and the SBOM of what the library was built from, if given, stamped `stamp`."""
    meta = email.parser.HeaderParser().parsestr(metadata)
    base = f"{dist_name(meta['Name'])}-{meta['Version']}"
    info = f"{base}.dist-info"
    files = {}
    if module is not None:
        files[f"{lib}/__init__.py"] = (module, 0o644)
        files[f"{lib}/py.typed"] = (b"", 0o644)
    if native or (module is not None and library is None):
        files[f"{native or lib}/_release"] = (meta["Version"].encode(), 0o644)
    if library is not None:
        files[f"{native or lib}/{library_name(lib, target)}"] = (library, 0o755)
    for name, data in licenses.items():
        files[f"{info}/licenses/{name}"] = (data, 0o644)
    if sbom is not None:
        # PEP 770: the dependencies the library was built from, where a scanner looks.
        files[f"{info}/sboms/{meta['Name']}.cdx.json"] = (sbom, 0o644)
    files[f"{info}/METADATA"] = (metadata.encode(), 0o644)
    files[f"{info}/WHEEL"] = (
        f"Wheel-Version: 1.0\nGenerator: rust2-ffi\nRoot-Is-Purelib: {str(library is None).lower()}\nTag: {tag}\n".encode(), 0o644)
    path = Path(out) / f"{base}-{tag}.whl"
    seal(path, files, stamp)
    return path


EXECUTABLES = "rust2/executables"


def lines(text, what):
    """The LF-ended records of `text`, a list of paths, each of which may hold any other line break, such as U+2028."""
    records = text.split("\n")
    if records.pop() != "":
        raise SystemExit(f"{what} does not end its last path with a newline")
    return records


def write_sdist(out, name, version, files, stamp):
    """An sdist of `files`, each path's bytes and whether it is executable, in sorted order,
    every entry and the gzip header stamped `stamp`, with the executable paths listed in
    `rust2/executables`, which a rebuild reads as no Windows file system can tell it."""
    if EXECUTABLES in files:
        raise SystemExit(f"{EXECUTABLES} is the sdist's own list of executable paths, not a source")
    if odd := [n for n in files if "\n" in n]:
        raise SystemExit(f"{EXECUTABLES} cannot list a path holding a newline: {odd!r}")
    listed = "".join(f"{n}\n" for n in sorted(files) if files[n][1])
    files = {**files, EXECUTABLES: (listed.encode(), False)}
    base = f"{dist_name(name)}-{version}"
    path = Path(out) / f"{base}.tar.gz"
    with open(path, "wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=stamp) as zipped, \
            tarfile.open(fileobj=zipped, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for name in sorted(files):
            data, executable = files[name]
            entry = tarfile.TarInfo(f"{base}/{name}")
            entry.size, entry.mtime, entry.mode = len(data), stamp, 0o755 if executable else 0o644
            tar.addfile(entry, io.BytesIO(data))
    return path


def stamp(root):
    """The time a build from the sdist at `root` stamps: SOURCE_DATE_EPOCH, else the sdist's own,
    which its files carry, no earlier than a ZIP entry can hold."""
    raw = os.environ.get("SOURCE_DATE_EPOCH")
    return max(int(raw) if raw else int((root / "PKG-INFO").stat().st_mtime), ZIP_EPOCH)


def host(crate):
    """The target rustc builds for here, as rustup resolves the toolchain from the crate's directory."""
    try:
        version = subprocess.run(["rustc", "-vV"], cwd=crate, stdout=subprocess.PIPE, text=True)
    except FileNotFoundError:
        raise SystemExit("building this package needs Rust's cargo and rustc on PATH: see https://rustup.rs") from None
    if version.returncode:
        raise SystemExit(f"rustc -vV failed with status {version.returncode}")
    return re.search(r"^host: (\S+)$", version.stdout, re.M).group(1)


def python_platform(width):
    """CPython's platform as pip names it on a 64-bit Linux kernel hosting a 32-bit Python."""
    tag = sysconfig.get_platform()
    if width == 4:
        tag = {"linux-x86_64": "linux-i686", "linux-aarch64": "linux-armv8l"}.get(tag, tag)
    return tag


def check_target(target):
    """Require a desktop target whose OS, ABI, and architecture match this Python."""
    width = struct.calcsize("P")
    here = python_platform(width)
    arch, _, abi = target.partition("-")
    if sys.platform == "darwin":
        # A universal Python's platform tag names both slices, but a process loads one.
        machine = platform.machine()
        machine = {"arm64": "aarch64"}.get(machine, machine)
        native = abi == "apple-darwin" and arch in MACOS_FLOORS and (arch, width) == (machine, 8)
    elif sys.platform == "linux":
        # The build's host tuple names the C ABI, including musl and 32-bit hard float.
        host = sysconfig.get_config_var("HOST_GNU_TYPE") or ""
        host_abi = host.partition("-linux-")[2]
        machine, native_width = {
            "linux-x86_64": ("x86_64", 8), "linux-aarch64": ("aarch64", 8), "linux-i686": ("i686", 4),
            "linux-armv7l": ("armv7", 4), "linux-armv8l": ("armv7", 4),
        }.get(here, (None, None))
        native = (arch, width) == (machine, native_width) and host_abi in {"gnu", "musl", "gnueabihf", "musleabihf"} \
            and abi == f"unknown-linux-{host_abi}"
    elif sys.platform == "win32":
        compatible = {"pc-windows-gnu", "pc-windows-gnullvm"}
        # MSYS2's wheel tags also name its CRT and compiler.
        mingw = re.fullmatch(r"mingw_(i686|x86_64|aarch64)(?:_(?:msvcrt|ucrt))?(?:_(?:gnu|llvm|clang))?", here)
        if mingw:
            machine = mingw[1]
            native_width = 4 if machine == "i686" else 8
        else:
            machine, native_width = {
                "win32": ("i686", 4), "win-amd64": ("x86_64", 8), "win-arm64": ("aarch64", 8),
            }.get(here, (None, None))
            compatible.add("pc-windows-msvc")
        native = (arch, width) == (machine, native_width) and abi in compatible
    else:
        native = False
    if not native:
        raise SystemExit(f"Rust target {target} is incompatible with this Python ({here}, {width * 8}-bit): "
                         "set CARGO_BUILD_TARGET to an exported target that runs here")


def platform_tag(target, env):
    """The platform tag pip installs this build's wheel under. On macOS, the deployment target
    it claims, set in `env` for cargo, so the library's minimum OS is the tag's: the one asked
    for, or the target's oldest, which rustc raises an older request to."""
    if sys.platform == "darwin":
        arch = target.split("-")[0]
        if arch not in MACOS_FLOORS:
            raise SystemExit(f"no wheel tag spells {target}")
        floor = [int(part) for part in MACOS_FLOORS[arch].split(".")]
        asked = env.get("MACOSX_DEPLOYMENT_TARGET") or MACOS_FLOORS[arch]
        try:
            major, minor = max([int(part) for part in (asked.split(".") + ["0"])[:2]], floor)
        except ValueError:
            raise SystemExit(f"MACOSX_DEPLOYMENT_TARGET {asked!r} is no macOS version") from None
        env["MACOSX_DEPLOYMENT_TARGET"] = f"{major}.{minor}"
        # From macOS 11, pip's tags name each major version's .0 alone.
        return f"macosx_{major}_{minor if major < 11 else 0}_{'arm64' if arch == 'aarch64' else arch}"
    return re.sub(r"[-. ]", "_", python_platform(struct.calcsize("P")))


def dynamic_crt(target, env):
    """On musl, whose targets link the C runtime statically and so build no cdylib, the flag
    that links it dynamically, as CPython does: in the rustflags cargo reads first, since it
    checks a crate type against them before any `cargo rustc -- <flag>` applies. With neither
    variable set, cargo reads the target's rustflags in place of a config's `build.rustflags`."""
    if "musl" not in target:
        return []
    flag = "-Ctarget-feature=-crt-static"
    # Set at all, even empty, either variable is what cargo reads.
    if "CARGO_ENCODED_RUSTFLAGS" in env:
        env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(filter(None, [env["CARGO_ENCODED_RUSTFLAGS"], flag]))
    elif "RUSTFLAGS" in env:
        env["RUSTFLAGS"] = f"{env['RUSTFLAGS']} {flag}".strip()
    else:
        return ["--config", f'target.{target}.rustflags = ["{flag}"]']
    return []


def build_wheel(wheel_directory, config_settings=None, metadata_directory=None):
    """PEP 517: build this platform's wheel with cargo, into `wheel_directory`."""
    # A free-threaded CPython loads no `abi3` extension.
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        raise SystemExit("this package's abi3 extension loads only in a CPython with the GIL, not this free-threaded one")
    root = Path.cwd()
    metadata = (root / "PKG-INFO").read_text(encoding="utf-8")
    crate = root / "binding"
    manifest = (crate / "Cargo.toml").read_text(encoding="utf-8")
    lib = tomllib.loads(manifest)["lib"]["name"]
    exported = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))["tool"]["rust2-ffi"]["targets"]
    env = {**os.environ, "PYO3_PYTHON": sys.executable}
    target = env.get("CARGO_BUILD_TARGET") or host(crate)
    if target not in exported:
        raise SystemExit(f"this package builds for the targets it was exported for, {', '.join(exported)}, "
                         f"not {target}: set CARGO_BUILD_TARGET to one that runs here")
    check_target(target)
    floor = python_floor(manifest)
    if sys.version_info < (3, floor):
        raise SystemExit(f"this package's abi3 extension loads in CPython 3.{floor} and later, not this "
                         f"{sys.version_info.major}.{sys.version_info.minor}")
    tag = f"cp3{floor}-abi3-{platform_tag(target, env)}"
    built = subprocess.run(["cargo", "rustc", "--locked", "--release", "--lib", "--crate-type", "cdylib",
                            "--features", "python", "--message-format", "json-render-diagnostics",
                            # The target checked above, whatever a cargo config's build.target says.
                            "--target", target, *dynamic_crt(target, env)],
                           cwd=crate, env=env, stdout=subprocess.PIPE, text=True)
    if built.returncode:
        raise SystemExit(f"cargo failed with status {built.returncode}")
    want = library_name(lib, target)
    found = [file for line in built.stdout.splitlines() if (message := json.loads(line))["reason"] == "compiler-artifact"
             and message["target"]["name"] == lib and "cdylib" in message["target"]["crate_types"]
             for file in message["filenames"] if Path(file).name == want]
    if len(found) != 1:
        raise SystemExit(f"cargo built {len(found)} files named {want}")
    meta = email.parser.HeaderParser().parsestr(metadata)
    licenses = {name: (root / name).read_bytes() for name in meta.get_all("License-File", [])}
    native = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))["tool"]["rust2-ffi"].get("native")
    module = None if native else (crate / "python" / f"{lib}.py").read_bytes()
    sbom = root / "rust2" / "sbom.cdx.json"
    path = write_wheel(wheel_directory, metadata, tag, lib, module, Path(found[0]).read_bytes(), target, licenses,
                       stamp(root), sbom.read_bytes() if sbom.is_file() else None, native=native)
    return path.name


def build_sdist(sdist_directory, config_settings=None):
    """PEP 517: this sdist again, of the files an sdist holds and nothing a build wrote beside them."""
    root = Path.cwd()
    meta = email.parser.HeaderParser().parsestr((root / "PKG-INFO").read_text(encoding="utf-8"))
    names = ["PKG-INFO", "pyproject.toml", "rust-toolchain.toml", *meta.get_all("License-File", [])]
    paths = [root / name for name in names if (root / name).is_file()]
    paths += [p for top in ("rust2", "binding", "sources") for p in sorted((root / top).rglob("*")) if p.is_file()]
    executable = set(lines((root / EXECUTABLES).read_bytes().decode("utf-8"), EXECUTABLES))
    files = {}
    for path in paths:
        rel = path.relative_to(root)
        if "__pycache__" not in rel.parts and rel.parts[:2] != ("binding", "target") and rel.as_posix() != EXECUTABLES:
            files[rel.as_posix()] = (path.read_bytes(), rel.as_posix() in executable)
    if missing := executable - set(files):
        raise SystemExit(f"{EXECUTABLES} lists {sorted(missing)}, which the sdist does not hold")
    return write_sdist(sdist_directory, meta["Name"], meta["Version"], files, stamp(root)).name
