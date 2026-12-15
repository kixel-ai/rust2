//! Browser entry point for the shared report.
pub mod harness {
	/// Resolve with the same text as the native test.
	#[cfg_attr(not(rust2_ts), wasm_bindgen::prelude::wasm_bindgen)]
	pub fn run() -> js_sys::Promise {
		wasm_bindgen_futures::future_to_promise(async {
			Ok(wasm_bindgen::JsValue::from(rust2_web_harness::report().await))
		})
	}
}
