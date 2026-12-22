"""Check sh/dispatch.sh's map against what each module reads, as the nightly does.

usage: coverage.py MODULE...

Runs each module's checks and tests, `sh/dispatch.sh ci --only=MODULE`, under strace, and
records every path of the checkout that the module or anything it starts opens, stats, lists,
or executes. A diff of any one of them must select the module: dispatch is asked what that
diff alone selects, and the check fails on each path whose diff leaves the module out. A
directory stands for a file added to it, which changes what a listing of it reads, and a file
the module only looked at, never opened, for its addition or removal, which is all such a look
reads, as cargo looks for every workspace member's targets.

Ignored paths, such as target directories, are no source a diff touches. A module's builds
must run cold, outside a compilation cache, since a cached build reads no source it would
compile.
"""

import os
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# strace reports Linux paths, so they are joined with posixpath on any host the tests run on.

# The syscalls that name a path, and those that make a process, whose working directory a
# relative path in it resolves against.
SYSCALLS = "%file,fchdir,clone,clone3,fork,vfork"

# A directory file descriptor as `strace -y` decodes it, then the path relative to it.
AT = re.compile(r'(?:AT_FDCWD|-?\d+)<([^>]*)>, "((?:[^"\\]|\\.)*)"')
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"')
CALL = re.compile(r"^(\w+)\((.*)\)\s+= (.*)$")
# A descriptor a call returned, decoded to the path it opened.
OPENED = re.compile(r"^\d+<([^>]*)>")
CLONED = re.compile(r"^(\d+)")

# The name a probe of a directory adds to it.
PROBE = "coverage-probe"


def unescape(text):
    """A path as strace quoted it: C escapes, and hex or octal bytes."""
    out = bytearray()
    i = 0
    raw = text.encode("utf-8", "surrogateescape")
    while i < len(raw):
        c = raw[i]
        if c != ord("\\"):
            out.append(c)
            i += 1
            continue
        nxt = chr(raw[i + 1])
        if nxt == "x":
            out.append(int(raw[i + 2:i + 4], 16))
            i += 4
        elif nxt.isdigit():
            j = i + 1
            while j < len(raw) and j < i + 4 and chr(raw[j]).isdigit():
                j += 1
            out.append(int(raw[i + 1:j], 8))
            i = j
        else:
            out.append(ord({"n": "\n", "t": "\t", "r": "\r", "v": "\v", "f": "\f"}.get(nxt, nxt)))
            i += 2
    return os.fsdecode(bytes(out))


def events(lines):
    """Each path-naming event of one process's trace, in order.

    ("cwd", path) is a working directory strace decoded, ("chdir", path) one the process
    changed to, ("clone", pid) a process it made, and ("path", path, absolute, opened) a path it
    named: `absolute` is whether it resolves without the working directory, and `opened` whether
    a call opened it, which is how a directory is listed rather than only looked at: an open of a path
    that isn't there, such as cargo's listing of a target directory a member lacks, read only its absence.
    """
    out = []
    for line in lines:
        call = CALL.match(line.rstrip("\n"))
        if not call:
            continue
        name, args, result = call.groups()
        ok = not result.startswith("-1")
        # A path that isn't there, which is all such a call read of it.
        absent = result.startswith(("-1 ENOENT", "-1 ENOTDIR"))
        if name in ("clone", "clone3", "fork", "vfork"):
            child = CLONED.match(result)
            if ok and child:
                out.append(("clone", int(child.group(1))))
            continue
        if name == "fchdir":
            directory = re.match(r"\d+<([^>]*)>", args)
            if ok and directory:
                out.append(("cwd", directory.group(1)))
            continue
        at = AT.match(args)
        if at:
            base, path = at.group(1), unescape(at.group(2))
            if args.startswith("AT_FDCWD"):
                out.append(("cwd", base))
            out.append(("path", posixpath.join(base, path), True, not absent and name.startswith("open")))
        else:
            string = STRING.search(args)
            if not string:
                continue
            path = unescape(string.group(1))
            if name == "chdir":
                if ok:
                    out.append(("chdir", path))
                continue
            out.append(("path", path, posixpath.isabs(path), not absent and name in ("open", "creat")))
        opened = OPENED.match(result)
        if opened:
            out.append(("path", opened.group(1), True, True))
    return out


class Unresolved(Exception):
    """A trace that leaves a path a process named unknown."""


def resolve(traces):
    """Every absolute path the processes of `traces`, each pid's events, named, and whether
    any opened it.

    A process starts in its parent's working directory as it was when the parent made it. No
    clone names the first process, nor one whose maker ended during the call, as when another
    thread exits the program: strace then prints `= ?` for the child's pid. The child's own
    trace still holds all it named, so it only needs a directory where it names a relative path
    before strace decodes one.
    """
    traces = {pid: evs for pid, evs in traces.items() if evs}
    if not traces:
        raise Unresolved("no traced process named a path")
    children = {ev[1] for evs in traces.values() for ev in evs if ev[0] == "clone"}
    paths = {}
    # An unknown directory is empty, which joins only with an absolute path.
    start = {pid: "" for pid in traces if pid not in children}
    pending = list(start)
    while pending:
        pid = pending.pop()
        cwd = start[pid]
        for ev in traces.get(pid, []):
            if ev[0] == "cwd":
                cwd = ev[1]
            elif ev[0] == "clone":
                start[ev[1]] = cwd
                pending.append(ev[1])
            elif not cwd and not posixpath.isabs(ev[1]):
                raise Unresolved(f"process {pid} named {ev[1]} in an unknown directory, and no traced process made it")
            elif ev[0] == "chdir":
                cwd = posixpath.normpath(posixpath.join(cwd, ev[1]))
            else:
                path = posixpath.normpath(ev[1] if ev[2] else posixpath.join(cwd, ev[1]))
                paths[path] = paths.get(path, False) or ev[3]
    unreached = set(traces) - set(start)
    if unreached:
        raise Unresolved(f"no traced process made {sorted(unreached)}")
    return paths


def trace(module, root, scratch):
    """The absolute paths `module`'s checks and tests name, which must pass."""
    prefix = scratch / "trace"
    # One strace services every compiler and linker. Serialize compiler-heavy tests so they
    # don't spend their nextest timeout waiting on each other's file probes.
    env = os.environ.copy()
    if module in ("driver", "vango"):
        env["NEXTEST_TEST_THREADS"] = "1"
    # Vango's seccomp user notifications take precedence over strace's SECCOMP_RET_TRACE,
    # hiding path and exec calls. Trace every syscall entry with ptrace for this module.
    acceleration = [] if module == "vango" else ["--seccomp-bpf"]
    result = subprocess.run(
        ["strace", "-f", "-ff", "-qq", "-y", *acceleration, "-e", f"trace={SYSCALLS}", "-o", str(prefix),
         str(root / "sh" / "dispatch.sh"), "ci", f"--only={module}"],
        cwd=root, env=env)
    problem = "it failed under strace, so what it reads is unknown"
    if result.returncode == 0:
        traces = {}
        for file in scratch.glob("trace.*"):
            with open(file, encoding="utf-8", errors="surrogateescape") as lines:
                traces[int(file.suffix[1:])] = events(lines)
        try:
            return resolve(traces)
        except Unresolved as error:
            problem = str(error)
    # Each process's trace, named by its pid as strace's own error names it, outlives the
    # scratch directory, and the nightly uploads it.
    kept = root / ".tmp" / "coverage" / module
    shutil.rmtree(kept, ignore_errors=True)
    kept.mkdir(parents=True)
    for file in scratch.glob("trace.*"):
        shutil.move(file, kept / file.name)
    raise SystemExit(f"{module}: {problem}; its traces are in {kept}")


def sources(paths, root):
    """The paths of `paths` within the checkout, relative to it, each with whether it was
    opened: but the ignored, git's own, and a directory only looked at, whose entries were
    not read.
    """
    inside = {}
    real = os.path.realpath(root)

    def add(path, opened):
        inside[path] = inside.get(path, False) or opened

    for path, opened in paths.items():
        for base in {str(root), real}:
            if path == base:
                add(".", opened)
            elif path.startswith(base + "/"):
                add(path[len(base) + 1:], opened)
    # A path through a link in the checkout is the link's and its target's, which git names
    # apart: the link itself is what a diff changes.
    for path, opened in list(inside.items()):
        parts = path.split("/")
        for n in range(1, len(parts)):
            link = "/".join(parts[:n])
            if (root / link).is_symlink():
                del inside[path]
                add(link, False)
                target = os.path.relpath(os.path.realpath(root / path), real)
                if not target.startswith(".."):
                    add(target, opened)
                break
    kept = {p for p, opened in inside.items()
            if p != ".git" and not p.startswith(".git/") and (opened or not (root / p).is_dir())}
    ignored = subprocess.run(["git", "check-ignore", "--stdin"], cwd=root, input="\n".join(sorted(kept)),
                             capture_output=True, text=True)
    if ignored.returncode not in (0, 1):
        raise SystemExit(f"git check-ignore: {ignored.stderr}")
    return {p: inside[p] for p in kept - set(ignored.stdout.splitlines())}


def probe(path, opened, root):
    """The change, as `sh/dispatch.sh --paths` takes it, of a diff that changes what reading
    `path` read: a file added to a directory, the addition of a file only looked at, or a
    modification of one opened."""
    if (root / path).is_dir():
        return "A\t" + (PROBE if path == "." else f"{path}/{PROBE}")
    return path if opened else f"A\t{path}"


def selects(change, root):
    """The modules dispatch selects for a diff of `change` alone."""
    result = subprocess.run(["sh/dispatch.sh", "ci", "--paths", "--query"], cwd=root, input=change + "\n",
                            capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit(f"dispatch failed for {change}: {result.stderr}")
    return set(result.stdout.split())


def holes(module, paths, root, select):
    """Each of `paths`, by whether it was opened, whose diff does not select `module`, with the
    change it was asked for."""
    changes = {path: probe(path, opened, root) for path, opened in paths.items()}
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 1) as pool:
        selected = dict(zip(changes, pool.map(lambda change: select(change, root), changes.values())))
    return sorted((path, changes[path]) for path in paths if module not in selected[path])


def main():
    modules = sys.argv[1:]
    # A module's name also names the directory its failed traces are kept in.
    if not modules or not all(re.fullmatch(r"[a-z]+", m) for m in modules):
        raise SystemExit(__doc__.split("\n\n")[1])
    if shutil.which("strace") is None:
        raise SystemExit("strace is not on PATH")
    root = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                               check=True).stdout.strip())
    failed = False
    for module in modules:
        with tempfile.TemporaryDirectory() as scratch:
            paths = sources(trace(module, root, Path(scratch)), root)
        found = holes(module, paths, root, selects)
        print(f"{module}: reads {len(paths)} paths of the checkout, {len(found)} of whose diffs skip it")
        for path, change in found:
            failed = True
            print(f"  {path}" + ("" if path == change else f" (a diff adding {change.split(chr(9))[1]})"))
    if failed:
        raise SystemExit("a diff can skip a module that reads it: widen that module's pattern in sh/dispatch.sh")


if __name__ == "__main__":
    main()
