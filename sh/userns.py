"""Probe the namespace and ID mappings used by vango-cache's Mounts in a disposable process."""

import errno
import os
from pathlib import Path

DENIED = "needs unprivileged user namespaces, which this host denies"


def probe():
    uid, gid = os.getuid(), os.getgid()
    try:
        os.unshare(os.CLONE_NEWUSER | os.CLONE_NEWNS)
    except PermissionError:
        return DENIED
    except OSError as error:
        # These fixed flags are valid together unless the kernel lacks namespace support.
        if error.errno == errno.EINVAL:
            return "needs kernel support for user and mount namespaces"
        # A nonzero quota may be temporarily exhausted. Don't hide that as host policy.
        if error.errno == errno.ENOSPC:
            for kind in ("user", "mnt"):
                limit = Path(f"/proc/sys/user/max_{kind}_namespaces")
                if int(limit.read_text()) == 0:
                    return f"needs namespaces disabled by {limit}"
        raise
    # AppArmor can allow unshare itself but deny the first mapping.
    try:
        Path("/proc/self/uid_map").write_text(f"{uid} {uid} 1")
        Path("/proc/self/setgroups").write_text("deny")
        Path("/proc/self/gid_map").write_text(f"{gid} {gid} 1")
    except PermissionError:
        return DENIED


reason = probe()
if reason:
    print(reason)
