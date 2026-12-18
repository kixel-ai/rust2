use crate::Error;
use crate::output::{Sink, fail};
use js_sys::Reflect;
use js_sys::{Object, Promise};
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;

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
pub(crate) fn set(dict: &Object, key: &str, value: &JsValue) {
	Reflect::set(dict, &key.into(), value).unwrap();
}
pub(crate) fn get(obj: &JsValue, key: &str) -> JsValue {
	Reflect::get(obj, &key.into()).unwrap()
}

pub(crate) async fn supported(p: Result<Promise, JsValue>) -> bool {
	let Ok(p) = p else { return false };
	let Ok(value) = JsFuture::from(p).await else {
		return false;
	};
	get(&value, "supported").as_bool() == Some(true)
}
pub(crate) type Failure = Closure<dyn FnMut(JsValue)>;
pub(crate) fn callbacks<T: 'static>(queue: Sink<T>, output: &JsValue) -> (Object, Failure) {
	let init = Object::new();
	let failure = Closure::<dyn FnMut(JsValue)>::new(move |e| {
		fail(&queue, error(e));
	});
	set(&init, "error", failure.as_ref());
	set(&init, "output", output);
	(init, failure)
}
