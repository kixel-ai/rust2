"""Probe the namespace and ID mappings used by vango-cache's Mounts in a disposable process."""

import os
from pathlib import Path

uid, gid = os.getuid(), os.getgid()
try:
    os.unshare(os.CLONE_NEWUSER | os.CLONE_NEWNS)
    # AppArmor can allow unshare itself but deny the first mapping.
    Path("/proc/self/uid_map").write_text(f"{uid} {uid} 1")
    Path("/proc/self/setgroups").write_text("deny")
    Path("/proc/self/gid_map").write_text(f"{gid} {gid} 1")
except PermissionError:
    print("needs unprivileged user namespaces, which this host denies")
