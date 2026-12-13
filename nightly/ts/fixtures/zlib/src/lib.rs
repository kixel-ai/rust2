#[path = "../../../../../web/zlib/harness/report.rs"]
pub mod harness;

#[cfg(all(target_arch = "wasm32", not(rust2_ts)))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run() -> String {
	harness::run()
}
