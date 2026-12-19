#!/usr/bin/env bash
# After just ffi standin, exercise the pinned crates through one generated library.
set -euo pipefail
src=$PWD/.work/moq/ffi
dir=$PWD/.work/ffi-media
out=$dir/out
mkdir -p "$dir/src"
cp "$src/Cargo.lock" "$dir/"
cat >"$dir/Cargo.toml" <<TOML
[package]
name = "moq-family"
version = "0.0.1"
edition = "2024"
[workspace]
[lib]
name = "moq"
[features]
default = []
media = ["dep:moq-mux", "dep:moq-video", "dep:moq-audio"]
[dependencies]
moq-net = { path = "$src/rs/moq-net" }
moq-mux = { path = "$src/rs/moq-mux", features = ["async"], optional = true }
moq-video = { path = "$src/rs/moq-video", default-features = false, features = ["openh264"], optional = true }
moq-audio = { path = "$src/rs/moq-audio", optional = true }
TOML
cat >"$dir/src/lib.rs" <<'RS'
pub mod net {
    pub use moq_net::bandwidth::{Rate, Allocator};
    pub use moq_net::{TimeOverflow, Timescale, Timestamp, path::Relative};
}
#[cfg(feature = "media")]
pub mod mux { pub use moq_mux::rate::Policy; }
#[cfg(feature = "media")]
pub mod video {
    pub use moq_video::encode::{Options, Config};
    pub use moq_video::FrameRate;

    pub fn h264() -> Vec<u8> {
        use moq_video::{Frame, Size, Surface, encode::{Backend, Encoder}};
        let mut config = Config::new(320, 240, FrameRate::new(30, 1).unwrap());
        config.backend = Backend::Software;
        let mut encoder = Encoder::new(&config).unwrap();
        assert_eq!(encoder.name(), "openh264");
        let surface = Surface::rgba(&vec![128; 320 * 240 * 4], Size::new(320, 240)).unwrap();
        encoder.encode(&Frame::new(moq_net::Timestamp::from_micros(0).unwrap(), surface)).unwrap();
        encoder.receive().unwrap().unwrap().payload.to_vec()
    }
}
#[cfg(feature = "media")]
pub mod audio {
    pub use moq_audio::encode::{Options, Config, Encoder};

    pub fn opus() -> Vec<u8> {
        let mut encoder = Encoder::new(&Config::default()).unwrap();
        let samples = encoder.frame_size() * encoder.codec_channels() as usize;
        encoder.encode(&vec![0.25; samples]).unwrap();
        encoder.receive().unwrap().unwrap().payload.to_vec()
    }
}
RS
cat >"$dir/src/main.rs" <<'RS'
use std::borrow::Cow;
use moq_audio::Format;

fn main() {
    let dir = std::env::args_os().nth(1).unwrap();
    let dir = std::path::Path::new(&dir);
    std::fs::write(dir.join("h264"), moq::video::h264()).unwrap();
    std::fs::write(dir.join("opus"), moq::audio::opus()).unwrap();
    let rate = moq::net::Rate::from_kbps(96);
    println!("{}", moq::mux::Policy::new(rate).max.as_bps());
    #[repr(align(4))]
    struct Aligned([u8; 8]);
    let mut data = Aligned([0; 8]);
    data.0[..4].copy_from_slice(&0.25_f32.to_ne_bytes());
    data.0[4..].copy_from_slice(&(-0.5_f32).to_ne_bytes());
    let borrowed = Format::F32.as_interleaved_f32(&data.0, 1).unwrap();
    let owned = Format::S16.as_interleaved_f32(&[0, 32, 0, 192], 1).unwrap();
    assert!(matches!(borrowed, Cow::Borrowed(_)));
    assert!(matches!(owned, Cow::Owned(_)));
    println!("{borrowed:?}\n{owned:?}");
}
RS
export RUST2_STD="$PWD/ffi/std"
host=$(rustc -vV | sed -n 's/^host: //p')
python3 - "$dir" "$host" <<'PY'
from ffi.release.package import default_args
from pathlib import Path
import sys
root = Path(sys.argv[1])
import json
flags, extra = default_args(root / 'Cargo.toml', '', {}, sys.argv[2])
(root / 'extra').write_text(json.dumps(extra))
(root / 'flags').write_text(''.join(f'{flag}\n' for flag in flags))
PY
mapfile -t flags <"$dir/flags"
RUST2_FFI_UNIFY=$(cat "$dir/extra") just ffi run --manifest-path "$dir/Cargo.toml" --api "$dir/default.json" -- "${flags[@]}"
just ffi run --manifest-path "$dir/Cargo.toml" --out "$out" --with-default "$dir/default.json" "$@"
python3 - "$out" "$host" <<'PY'
from ffi.release.package import binding_packages, binding_sources, default_bindings, kotlin_classes
from pathlib import Path
import sys
root = Path(sys.argv[1])
sources = set(binding_sources(root, "moq"))
for language, suffix in (("Swift", "swift"), ("Python", "py"), ("Kotlin", "kt")):
    packages = binding_packages(root, language)
    for owner in ("moq_net", "moq_mux", "moq_video", "moq_audio"):
        path = root / language.lower() / "packages" / f"{packages[owner]}.{suffix}"
        assert path in sources and path.is_file(), path
_, _, compiled = kotlin_classes("moq", root, "dev.moq.family")
assert set(compiled) == set(binding_packages(root, "Kotlin").values())
eligible = default_bindings(root, [sys.argv[2]])
assert "moq_net" in eligible and not eligible.intersection({"moq_mux", "moq_video", "moq_audio"}), eligible
PY
cargo tree --manifest-path "$out/default/Cargo.toml" --locked --features python --edges normal >"$dir/tree"
if grep -E '(moq-(audio|video|mux)|openh264|kodecs-opus) v' "$dir/tree"; then exit 1; fi
export PYTHONPATH="$out/python:$out/python/packages"
case $host in
    *apple*) lib=libmoq.dylib ;;
    *linux*) lib=libmoq.so ;;
    *)
        echo "media.sh needs macOS or Linux" >&2
        exit 1
        ;;
esac
for variant in default .; do
    cargo build --manifest-path "$out/$variant/Cargo.toml" --locked --features python --target-dir "$dir/build"
    cp "$dir/build/debug/$lib" "$out/python/"
    python3 -c 'from moq_net import NetRate; assert NetRate.from_kbps(96).as_bps() == 96000'
done
cargo run --manifest-path "$dir/Cargo.toml" --locked --features media --target-dir "$dir/build" -- "$dir" >"$dir/native"
python3 - >"$dir/python" <<'PY'
import moq_net as net, moq_mux as mux, moq_audio as audio, moq_video as video
import struct
rate = net.NetRate.from_kbps(96)
policy = mux.MuxPolicy.new(rate)
print(policy.max_get.as_bps())
allocator = net.NetAllocator.unlimited()
a = audio.AudioOptions.default()
a.bandwidth_set(allocator.clone())
assert isinstance(a.bandwidth_get, net.NetAllocator)
encoder = audio.AudioEncoder.new(audio.AudioConfig.default())
encoder.set_bitrate(rate)
assert encoder.bitrate() == rate
config = video.VideoConfig.new(640, 480, video.VideoFrameRate.new(30, 1))
config.bitrate_set(rate)
assert config.bitrate_get == rate
v = video.VideoOptions.new(config)
v.bandwidth_set(allocator)
assert isinstance(v.bandwidth_get, net.NetAllocator)
print(audio.MoqAudioFormat.F32.as_interleaved_f32(struct.pack('=ff', 0.25, -0.5), 1).tolist())
print(audio.MoqAudioFormat.S16.as_interleaved_f32(struct.pack('<hh', 8192, -16384), 1).tolist())
PY
diff -u "$dir/native" "$dir/python"
