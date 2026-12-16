"""Exercise the complete library from a git archive of the moq wire pin."""

import subprocess
import sys
import tempfile
from pathlib import Path

fixture = Path(__file__).resolve().parent
archive, driver = map(Path, sys.argv[1:])


def verify(tree):
    subprocess.run(["tar", "xf", archive.resolve(), "-C", tree], check=True)
    crate = tree / "rs/moq-auth"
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

    # Neither an unrelated item nor a comment inside a helper changes its contract.
    wire = crate / "src/wire.rs"
    wire.write_text(wire.read_text().replace("text.strip_suffix", "/* suffix */ text.strip_suffix")
                    + "\nfn unrelated() {}\n")
    run("check")
    grant = wire.read_text()
    request = crate / "src/request.rs"
    source = request.read_text()
    for codec, broken, unchanged in (("deserialize", "Input", "Output"), ("serialize", "Output", "Input")):
        edited = source.replace("pub node:", f'#[serde(rename({codec} = "host_id"))] pub node:')
        request.write_text(edited)
        wire.write_text(grant.replace("expires: Option<", f'#[serde(rename({codec} = "until"))] expires: Option<'))
        for reverse in (False, True):
            if reverse:
                run("lock")
                request.write_text(source)
                wire.write_text(grant)
            err = run("check", False)
            assert "request.rs:" in err and f"Request {broken}" in err and f"Request {unchanged}" not in err, err
            assert "wire.rs:" in err and f"Grant {broken}" in err and f"Grant {unchanged}" not in err, err
        lock.write_bytes(original)

    # An optional serializer emits null for None unless the field is skipped.
    for file, before, after, document in (
        (crate / "src/key.rs", 'rename = "d",\n\t\t\tdefault,\n\t\t\tskip_serializing_if = "Option::is_none",',
         'rename = "d", default,', "KeyMaterial"),
        (wire, '#[serde(with = "seconds", skip_serializing_if = "Option::is_none")]',
         '#[serialize_always] #[serde(with = "seconds")]', "Grant"),
        (wire, '#[serde(with = "revalidate", skip_serializing_if = "Option::is_none")]',
         '#[serialize_always] #[serde(with = "revalidate")]', "Grant"),
    ):
        source = file.read_text()
        assert before in source
        file.write_text(source.replace(before, after))
        err = run("check", False)
        assert f"{document} Output" in err and f"{document} Input" not in err, err
        file.write_text(source)

    # The path, signature and delegating impl are unchanged. A different helper
    # body must invalidate its contract and leave the existing lock byte-identical.
    wire.write_text(wire.read_text().replace('format!("{text}/**")', 'format!("{text}/*")'))
    err = run("lock", False)
    assert "wire.rs:" in err and "opaque manual Output codec for moq_auth::wire::alias::Written" in err, err
    assert lock.read_bytes() == original


with tempfile.TemporaryDirectory(dir=archive.resolve().parent) as scratch:
    verify(Path(scratch))
