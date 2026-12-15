use crate::Error;
use js_sys::Reflect;
use wasm_bindgen::JsValue;

pub(crate) fn error(value: JsValue) -> Error {
	let name = Reflect::get(&value, &"name".into()).ok().and_then(|s| s.as_string());
	match name.as_deref() {
		Some("NotSupportedError") => Error::NotSupported,
		Some("InvalidStateError") => Error::InvalidState,
		Some("RangeError" | "TypeError") => Error::Range,
		Some("QuotaExceededError") => Error::Quota,
		_ => Error::Data,
	}
}
