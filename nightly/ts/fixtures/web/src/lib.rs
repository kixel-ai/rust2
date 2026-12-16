//! Browser entry point for the shared report.
pub mod harness {
	use js_sys::{Array, Object, Reflect, Uint8Array};
	use wasm_bindgen::JsValue;

	/// Resolve with shared metadata and separate browser media for host checks.
	#[cfg_attr(not(rust2_ts), wasm_bindgen::prelude::wasm_bindgen)]
	pub fn run() -> js_sys::Promise {
		wasm_bindgen_futures::future_to_promise(async {
			let (report, runs, streams) = rust2_web_harness::report().await;
			let audio = Array::new();
			for run in runs {
				let item = Object::new();
				let packets = Array::new();
				for chunk in run.packets {
					packets.push(&Uint8Array::from(&chunk.data[..]));
				}
				Reflect::set(&item, &"packets".into(), &packets)?;
				Reflect::set(
					&item,
					&"description".into(),
					&Uint8Array::from(&run.config.description[..]),
				)?;
				Reflect::set(&item, &"channels".into(), &run.config.channels.into())?;
				Reflect::set(&item, &"pcm".into(), &Uint8Array::from(&run.pcm[..]))?;
				audio.push(&item);
			}
			let video = Array::new();
			for run in streams {
				let item = Object::new();
				let packets = Array::new();
				for chunk in run.packets {
					packets.push(&Uint8Array::from(&chunk.data[..]));
				}
				Reflect::set(&item, &"packets".into(), &packets)?;
				Reflect::set(
					&item,
					&"description".into(),
					&Uint8Array::from(&run.config.description.unwrap()[..]),
				)?;
				Reflect::set(&item, &"codec".into(), &run.config.codec.to_string().into())?;
				video.push(&item);
			}
			let result = Object::new();
			Reflect::set(&result, &"video".into(), &video)?;
			Reflect::set(&result, &"report".into(), &JsValue::from(report))?;
			Reflect::set(&result, &"audio".into(), &audio)?;
			Ok(result.into())
		})
	}
}
