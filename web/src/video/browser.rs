use super::*;
use js_sys::{Array, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen]
extern "C" {
	type VideoFrame;
	#[wasm_bindgen(method, getter, js_name = codedWidth)]
	fn width(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, getter, js_name = codedHeight)]
	fn height(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, getter)]
	fn timestamp(this: &VideoFrame) -> f64;
	#[wasm_bindgen(method, getter)]
	fn duration(this: &VideoFrame) -> Option<f64>;
	#[wasm_bindgen(constructor, catch)]
	fn new(data: &[u8], init: &Object) -> Result<VideoFrame, JsValue>;
	#[wasm_bindgen(method, js_name = clone)]
	fn duplicate(this: &VideoFrame) -> VideoFrame;
	#[wasm_bindgen(method)]
	fn close(this: &VideoFrame);
	#[wasm_bindgen(method, js_name = allocationSize)]
	fn allocation_size(this: &VideoFrame) -> u32;
	#[wasm_bindgen(method, js_name = copyTo, catch)]
	fn copy_to(this: &VideoFrame, dst: &Uint8Array) -> Result<Promise, JsValue>;

	#[wasm_bindgen(method, getter, js_name = visibleRect)]
	fn visible_rect(this: &VideoFrame) -> DOMRectReadOnly;
	type DOMRectReadOnly;
	#[wasm_bindgen(method, getter, js_name = width)]
	fn rect_width(this: &DOMRectReadOnly) -> f64;
	#[wasm_bindgen(method, getter, js_name = height)]
	fn rect_height(this: &DOMRectReadOnly) -> f64;

	type PlaneLayout;
	#[wasm_bindgen(method, getter, structural)]
	fn offset(this: &PlaneLayout) -> u32;
	#[wasm_bindgen(method, getter, structural)]
	fn stride(this: &PlaneLayout) -> u32;
}

fn error(value: JsValue) -> Error {
	let name = Reflect::get(&value, &"name".into()).ok().and_then(|s| s.as_string());
	match name.as_deref() {
		Some("NotSupportedError") => Error::NotSupported,
		Some("InvalidStateError") => Error::InvalidState,
		Some("RangeError" | "TypeError") => Error::Range,
		Some("QuotaExceededError") => Error::Quota,
		_ => Error::Data,
	}
}

pub(super) struct Storage(VideoFrame);

impl Clone for Storage {
	fn clone(&self) -> Self {
		Self(self.0.duplicate())
	}
}

impl Drop for Storage {
	fn drop(&mut self) {
		self.0.close();
	}
}

impl Storage {
	pub(super) fn new(init: FrameInit, data: &[u8]) -> Result<Self, Error> {
		let dict = Object::new();
		let set = |key: &str, value: JsValue| Reflect::set(&dict, &key.into(), &value).map_err(error);
		let format = match init.format {
			Format::I420 => "I420",
			Format::Nv12 => "NV12",
			Format::Rgba => "RGBA",
			Format::Bgra => "BGRA",
		};
		set("format", format.into())?;
		set("codedWidth", init.size.width.into())?;
		set("codedHeight", init.size.height.into())?;
		set("timestamp", (init.timestamp.as_micros() as f64).into())?;
		if let Some(duration) = init.duration {
			set("duration", (duration.as_micros() as f64).into())?;
		}
		Ok(Self(VideoFrame::new(data, &dict).map_err(error)?))
	}

	pub(super) fn size(&self) -> Size {
		Size {
			width: self.0.width(),
			height: self.0.height(),
		}
	}

	pub(super) fn visible_size(&self) -> Size {
		let rect = self.0.visible_rect();
		Size {
			width: rect.rect_width() as u32,
			height: rect.rect_height() as u32,
		}
	}

	// Only frames constructed here and their clones can reach these getters.
	pub(super) fn timestamp(&self) -> Timestamp {
		Timestamp(self.0.timestamp() as i64)
	}
	pub(super) fn duration(&self) -> Option<Duration> {
		self.0.duration().map(|us| Duration(us as u64))
	}

	pub(super) fn len(&self) -> usize {
		self.0.allocation_size() as usize
	}

	pub(super) async fn copy_to(&self, dst: &mut [u8]) -> Result<Vec<Plane>, Error> {
		// JS can retain the buffer after cancellation or a WASM memory growth.
		let buffer = Uint8Array::new_with_length(dst.len() as u32);
		let result = JsFuture::from(self.0.copy_to(&buffer).map_err(error)?)
			.await
			.map_err(error)?;
		let layouts: Array = result.unchecked_into();
		let mut planes = Vec::new();
		for i in 0..layouts.length() {
			let layout: PlaneLayout = layouts.get(i).unchecked_into();
			planes.push(Plane {
				offset: layout.offset(),
				stride: layout.stride(),
			});
		}
		buffer.copy_to(dst);
		Ok(planes)
	}
}
