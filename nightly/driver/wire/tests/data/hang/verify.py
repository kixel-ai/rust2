"""Replay the native probe and exercise the complete library at the moq wire pin."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

fixture = Path(__file__).resolve().parent
archive, driver = map(Path, sys.argv[1:])


def verify(tree):
    subprocess.run(["tar", "xf", archive.resolve(), "-C", tree], check=True)
    crate = tree / "rs/hang"
    manifest = ["--manifest-path", crate / "Cargo.toml"]
    lock = crate / "wire.json"
    original = (fixture / "wire.json").read_bytes()
    binary = crate / "src/bin/wire-samples.rs"
    binary.parent.mkdir()
    binary.write_bytes((fixture / "native.rs").read_bytes())
    samples = subprocess.check_output(["cargo", "run", "--locked", *manifest, "--bin", "wire-samples"])
    assert samples == (fixture / "samples.jsonl").read_bytes()

    def run(action, success=True):
        result = subprocess.run(
            [driver.resolve(), action, *manifest, "--", "--locked", "--lib"],
            stderr=subprocess.PIPE,
            text=True,
        )
        assert result.returncode == (0 if success else 1), result.stderr
        return result.stderr

    for action in ("lock", "lock", "check"):
        run(action)
        assert lock.read_bytes() == original

    catalog = crate / "src/catalog"
    root = catalog / "root.rs"
    config = catalog / "video/mod.rs"
    mirror = root.read_text()
    video = config.read_text()
    for codec, broken, unchanged in (("deserialize", "Input", "Output"), ("serialize", "Output", "Input")):
        # Change the remote mirror and the independently derived entry payload.
        root.write_text(mirror.replace("\n\tvideo: Video,", f'\n\t#[serde(rename({codec} = "image"))] video: Video,'))
        config.write_text(video.replace("pub codec:", f'#[serde(rename({codec} = "encoding"))] pub codec:'))
        for reverse in (False, True):
            if reverse:
                run("lock")
                root.write_text(mirror)
                config.write_text(video)
            err = run("check", False)
            for site, name in (("root.rs", "Catalog"), ("mod.rs", "VideoConfig")):
                assert f"{site}:" in err and f"{name} {broken}" in err and f"{name} {unchanged}" not in err, err
        lock.write_bytes(original)

    # A required duration selects the other MillisCeil impl. Its writer
    # can emit zero and cannot emit null.
    module = catalog / "mod.rs"
    source = module.read_text()
    module.write_text(source + """
#[serde_with::serde_as]
#[derive(serde::Serialize)]
pub struct Required {
    #[serde_as(as = "millis::MillisCeil")]
    pub delay: std::time::Duration,
}
""")
    run("lock")
    required = json.loads(lock.read_bytes())["Output"]["hang::catalog::Required"]
    assert required["shape"]["Record"]["fields"]["delay"]["value"] == {"Scalar": "hang-safe-integer"}
    module.write_text(source)
    lock.write_bytes(original)

    # A new override or changed helper must invalidate the verified boundary.
    for file, before, after, message in (
        (catalog / "include.rs", "Entry for Include {}",
         "Entry for Include {fn version(&self, _: &str) -> Option<u64> { Some(4) }}", "unsupported serde adapter"),
        (root, 'root.remove("version")', 'root.remove("other")', "opaque manual Input codec"),
        (catalog / "mod.rs", "version)? > VERSION", "version)? >= VERSION", "unsupported serde adapter"),
        (tree / "rs/kixel-net/src/path/mod.rs", "Self::any_depth(s)?", 'Self::any_depth("")?', "opaque manual"),
        (tree / "rs/moq-msf/src/lib.rs", '"isComplete" | "tracks"', '"isComplete" | "other"', "unverified workspace codec"),
    ):
        source = file.read_text()
        assert before in source
        file.write_text(source.replace(before, after, 1))
        err = run("lock", False)
        assert message in err and ".rs:" in err, err
        assert lock.read_bytes() == original
        file.write_text(source)


with tempfile.TemporaryDirectory(dir=archive.resolve().parent) as scratch:
    verify(Path(scratch))
