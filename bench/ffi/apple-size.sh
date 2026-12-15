#!/usr/bin/env bash
# Run after just ffi standin, from the repository root on an Apple Silicon Mac.
# IOS_STD is the matching rust-std component's prefix if the toolchain lacks it.
set -euo pipefail
export LC_ALL=C
src=$PWD/.work/moq/ffi
case ${1:-split} in
    split) lto=off units=16 ;;
    thin) lto=thin units=16 ;;
    fat) lto=fat units=1 ;;
    *)
        echo "usage: $0 [split|thin|fat]" >&2
        exit 2
        ;;
esac
out=$PWD/.work/apple-$lto
mkdir -p "$out/src"
cp "$src/Cargo.lock" "$out/"
cd "$out"
cat >Cargo.toml <<TOML
[workspace]
[package]
name = "family"
version = "0.0.0"
edition = "2024"
[lib]
crate-type = ["staticlib", "cdylib"]
[dependencies]
moq-net = { path = "$src/rs/moq-net", features = ["async"] }
moq-video = { path = "$src/rs/moq-video", default-features = false, features = ["openh264"], optional = true }
moq-audio = { path = "$src/rs/moq-audio", optional = true }
[profile.release]
lto = "$lto"
codegen-units = $units
TOML
cat >src/lib.rs <<'RS'
#[unsafe(no_mangle)]
pub extern "C" fn moq_net_open() {
    let _ = std::hint::black_box(moq_net::origin::Producer::new(Default::default()));
}
#[cfg(feature = "moq-video")]
pub mod video {
#[unsafe(no_mangle)]
pub extern "C" fn moq_video_open() -> bool {
    let rate = moq_video::FrameRate::new(30, 1).unwrap();
    moq_video::encode::Encoder::new(&moq_video::encode::Config::new(640, 480, rate)).is_ok()
}
}
#[cfg(feature = "moq-audio")]
pub mod audio {
#[unsafe(no_mangle)]
pub extern "C" fn moq_audio_open() -> bool {
    moq_audio::encode::Encoder::new(&Default::default()).is_ok()
}
}
RS
export PATH="/usr/bin:$PATH"
export CC=/usr/bin/clang CXX=/usr/bin/clang++ AR=/usr/bin/ar
unset SDKROOT DEVELOPER_DIR
host=aarch64-apple-darwin
ios=aarch64-apple-ios
if [[ -n ${IOS_STD:-} ]]; then
    export CARGO_TARGET_AARCH64_APPLE_IOS_RUSTFLAGS="--sysroot=$IOS_STD"
fi
for pair in net: video:moq-video audio:moq-audio all:moq-video,moq-audio; do
    name=${pair%:*}
    mkdir -p "$name"
    cargo rustc --target "$host" --release --features "${pair#*:}" -- --print=native-static-libs 2>"$name/mac.log" || {
        cat "$name/mac.log"
        exit 1
    }
    cp "target/$host/release/libfamily.dylib" "$name/"
    strip -x "$name/libfamily.dylib"
    wc -c "$name/libfamily.dylib"
    if [[ $name = net || $name = all ]]; then
        cp "target/$host/release/libfamily.a" "$name/"
        cargo rustc --target "$ios" --release --features "${pair#*:}" --crate-type staticlib -- --print=native-static-libs 2>"$name/ios.log" || {
            cat "$name/ios.log"
            exit 1
        }
        rm -rf "$name/Family.xcframework"
        xcodebuild -create-xcframework -library "target/$ios/release/libfamily.a" -output "$name/Family.xcframework"
    fi
done

# The iOS executable links the device slice as an app would. The maps identify live
# code even when Go strips its symbol table. Compare against a caller of both encoders.
sdk=$(xcrun --sdk iphoneos --show-sdk-path)
cat >main.c <<'C'
extern void moq_net_open(void);
extern _Bool moq_audio_open(void), moq_video_open(void);
int main(void) {
    moq_net_open();
#ifdef MEDIA
    return !(moq_audio_open() & moq_video_open());
#else
    return 0;
#endif
}
C
for name in net all; do
    read -ra ios_libs <<<"$(sed -n 's/^note: native-static-libs: //p' "$name/ios.log")"
    read -ra mac_libs <<<"$(sed -n 's/^note: native-static-libs: //p' "$name/mac.log")"
    "$(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin/llvm-objcopy" \
        --strip-debug --remove-section=__LLVM,__bitcode --remove-section=__LLVM,__cmdline \
        "$name/libfamily.a" "$name/go.a"
    for app in net media; do
        if [[ $name = net && $app = media ]]; then continue; fi
        flags=()
        calls=''
        if [[ $app = media ]]; then
            flags=(-DMEDIA)
            calls='C.moq_audio_open(); C.moq_video_open()'
        fi
        stem=$PWD/$name/$app
        clang -target "arm64-apple-ios$(xcrun --sdk iphoneos --show-sdk-version)" -isysroot "$sdk" -Os "${flags[@]}" main.c \
            "$name/Family.xcframework/ios-arm64/libfamily.a" "${ios_libs[@]}" \
            -Wl,-dead_strip,-map,"$stem.ios.map" -o "$stem.ios"
        strip "$stem.ios"
        cat >main.go <<GO
package main
/*
#cgo LDFLAGS: \${SRCDIR}/$name/go.a ${mac_libs[*]}
extern void moq_net_open(void);
extern _Bool moq_audio_open(void), moq_video_open(void);
*/
import "C"
func main() { C.moq_net_open(); $calls }
GO
        go build -ldflags="-s -w -extldflags=-Wl,-dead_strip,-map,$stem.go.map" -o "$stem.go" main.go
        wc -c "$stem.ios" "$stem.go"
        if [[ $app = net ]]; then
            "$stem.go"
            go build -ldflags="-s -w" -o "$stem.plain" main.go
            wc -c "$stem.plain"
        fi
        for map in "$stem.ios.map" "$stem.go.map"; do
            sed '/^# Dead Stripped Symbols:/,$d' "$map" >live
            awk -v map="$map" '/^0x.*Wels/{v++} /^0x.*kodecs_opus/{a++} END{print map, "OpenH264", v+0, "Opus", a+0}' live
            if [[ $lto != fat && $app = net ]] && grep -E '^0x.*(Wels|kodecs_opus)' live; then
                echo "codec retained in $map" >&2
                exit 1
            fi
            for codec in WelsCreateSVCEncoder opus_encode_native; do
                if grep -E "^0x.*$codec" live >/dev/null; then
                    [[ $app = media ]] || {
                        echo "$codec retained in $map"
                        exit 1
                    }
                elif [[ $app = media ]]; then
                    echo "missing positive control for $codec in $map"
                    exit 1
                fi
            done
        done
    done
done
