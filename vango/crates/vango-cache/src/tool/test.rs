use super::*;

#[test]
fn knows_only_some_default_linkers() {
	assert_eq!(default_linker("x86_64-pc-windows-msvc"), Some("link.exe"));
	assert_eq!(default_linker("x86_64-unknown-linux-gnu"), Some("cc"));
	assert_eq!(default_linker("aarch64-apple-darwin"), Some("cc"));
	assert_eq!(default_linker("wasm32-wasip1"), Some("rust-lld"));
	assert_eq!(default_linker("wasm32-wasip2"), Some("wasm-component-ld"));
	for target in [
		"x86_64-pc-windows-gnu",
		"thumbv7em-none-eabihf",
		"x86_64-unknown-uefi",
		"wasm32-unknown-emscripten",
	] {
		assert_eq!(default_linker(target), None, "{target}");
	}
}
