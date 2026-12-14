#[path = "../../../../../web/zlib/harness/report.rs"]
pub mod harness;

#[cfg(all(target_arch = "wasm32", not(rust2_ts)))]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run() -> String {
	harness::run()
}

// moq-net stores both streams in shared group state. wasm-bindgen permits
// Send + Sync only when the target cannot share memory across workers.
#[cfg(not(target_feature = "atomics"))]
const _: () = {
	fn shared<T: Send + Sync>() {}
	let _ = shared::<rust2_zlib::Encoder>;
	let _ = shared::<rust2_zlib::Decoder>;
};
