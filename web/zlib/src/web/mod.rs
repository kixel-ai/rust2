//! All pointers belong to the nested instance, never the calling WASM module.
use std::{cell::OnceCell, sync::Arc};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
	fn atob(s: &str) -> String;
	#[wasm_bindgen(js_namespace = WebAssembly)]
	type Module;
	#[wasm_bindgen(constructor, js_namespace = WebAssembly)]
	fn new(bytes: &[u8]) -> Module;
	#[wasm_bindgen(js_namespace = WebAssembly)]
	type Instance;
	#[wasm_bindgen(constructor, js_namespace = WebAssembly)]
	fn new(module: &Module) -> Instance;
	#[wasm_bindgen(method, getter, structural)]
	fn exports(this: &Instance) -> Exports;
	type Exports;
	#[wasm_bindgen(method, getter, structural)]
	fn memory(this: &Exports) -> Memory;
	#[wasm_bindgen(js_namespace = WebAssembly)]
	type Memory;
	#[wasm_bindgen(method, getter, structural)]
	fn buffer(this: &Memory) -> ArrayBuffer;
	type ArrayBuffer;
	type Uint8Array;
	#[wasm_bindgen(constructor)]
	fn new(buffer: &ArrayBuffer, offset: u32, len: usize) -> Uint8Array;
	#[wasm_bindgen(method)]
	fn set(this: &Uint8Array, bytes: &[u8]);
	#[wasm_bindgen(method)]
	fn subarray(this: &Uint8Array, start: usize, end: usize) -> Vec<u8>;
	type DataView;
	#[wasm_bindgen(constructor)]
	fn new(buffer: &ArrayBuffer, offset: u32) -> DataView;
	#[wasm_bindgen(method, js_name = getUint32)]
	fn word(this: &DataView, offset: u32, little_endian: bool) -> u32;
	#[wasm_bindgen(method, structural)]
	fn abi_version(this: &Exports) -> u32;
	#[wasm_bindgen(method, structural)]
	fn zlib_rs_version_ptr(this: &Exports) -> u32;
	#[wasm_bindgen(method, structural)]
	fn zlib_rs_version_len(this: &Exports) -> usize;
	#[wasm_bindgen(method, structural)]
	fn alloc(this: &Exports, len: usize) -> u32;
	#[wasm_bindgen(method, structural)]
	fn dealloc(this: &Exports, ptr: u32, len: usize);
	#[wasm_bindgen(method, structural)]
	fn deflate_new(this: &Exports, level: i32, bits: i32) -> u32;
	#[wasm_bindgen(method, structural)]
	fn inflate_new(this: &Exports, bits: i32) -> u32;
	#[wasm_bindgen(method, structural)]
	fn deflate_reset(this: &Exports, h: u32);
	#[wasm_bindgen(method, structural)]
	fn inflate_reset(this: &Exports, h: u32, bits: i32);
	#[wasm_bindgen(method, structural)]
	fn deflate_free(this: &Exports, h: u32);
	#[wasm_bindgen(method, structural)]
	fn inflate_free(this: &Exports, h: u32);
	#[wasm_bindgen(method, structural)]
	fn deflate_step(this: &Exports, h: u32, input: u32, n: usize, output: u32, m: usize, flush: i32, meta: u32) -> i32;
	#[wasm_bindgen(method, structural)]
	fn inflate_step(this: &Exports, h: u32, input: u32, n: usize, output: u32, m: usize, flush: i32, meta: u32) -> i32;
}

fn load() -> Arc<Exports> {
	let bytes: Vec<u8> = atob(include_str!("zlib.wasm.b64")).chars().map(|c| c as u8).collect();
	let api = Instance::new(&Module::new(&bytes)).exports();
	assert_eq!(api.abi_version(), 1, "wrong zlib module ABI");
	let n = api.zlib_rs_version_len();
	let version = Uint8Array::new(&api.memory().buffer(), api.zlib_rs_version_ptr(), n);
	assert_eq!(version.subarray(0, n).as_slice(), b"0.6.9", "wrong zlib-rs version");
	Arc::new(api)
}
thread_local! {
 static CORE: OnceCell<Arc<Exports>> = const { OnceCell::new() };
}

enum Handle {
	Deflate(u32),
	Inflate(u32),
}
// Each Rust slice fits a wasm32 allocation, even if the two lengths together do not.
struct Buffer {
	ptr: u32,
	capacity: usize,
}
impl Buffer {
	fn new(api: &Exports) -> Self {
		Self {
			ptr: api.alloc(0),
			capacity: 0,
		}
	}
	fn reserve(&mut self, api: &Exports, len: usize) -> u32 {
		if self.capacity < len {
			// A trap during allocation must leave the previous allocation live for Drop.
			let ptr = api.alloc(len);
			api.dealloc(self.ptr, self.capacity);
			self.ptr = ptr;
			self.capacity = len;
		}
		self.ptr
	}
}
struct Stream {
	api: Arc<Exports>,
	handle: Handle,
	input: Buffer,
	output: Buffer,
	meta: u32,
}
impl Stream {
	fn new(make: impl FnOnce(&Exports) -> Handle) -> Self {
		let api = CORE.with(|cell| Arc::clone(cell.get_or_init(load)));
		let handle = make(&api);
		Self {
			handle,
			input: Buffer::new(&api),
			output: Buffer::new(&api),
			meta: api.alloc(12),
			api,
		}
	}
	fn step(&mut self, input: &[u8], output: &mut [u8], flush: i32) -> (i32, [u32; 3]) {
		let api = &self.api;
		let n = input.len();
		let m = output.len();
		let src = self.input.reserve(api, n);
		let dst = self.output.reserve(api, m);
		Uint8Array::new(&api.memory().buffer(), src, n).set(input);
		let code = match self.handle {
			Handle::Deflate(h) => api.deflate_step(h, src, n, dst, m, flush, self.meta),
			Handle::Inflate(h) => api.inflate_step(h, src, n, dst, m, flush, self.meta),
		};
		// A call can grow memory, detaching every previous view.
		let buffer = api.memory().buffer();
		let meta = DataView::new(&buffer, self.meta);
		let stats = [meta.word(0, true), meta.word(4, true), meta.word(8, true)];
		let len = stats[1] as usize;
		output
			.split_at_mut(len)
			.0
			.copy_from_slice(&Uint8Array::new(&buffer, dst, len).subarray(0, len));
		(code, stats)
	}
}
impl Drop for Stream {
	fn drop(&mut self) {
		match self.handle {
			Handle::Deflate(h) => self.api.deflate_free(h),
			Handle::Inflate(h) => self.api.inflate_free(h),
		}
		self.api.dealloc(self.input.ptr, self.input.capacity);
		self.api.dealloc(self.output.ptr, self.output.capacity);
		self.api.dealloc(self.meta, 12);
	}
}
pub(super) struct Encoder(Stream);
pub(super) struct Decoder(Stream);
impl Encoder {
	pub fn new(level: i32, bits: i32) -> Self {
		Self(Stream::new(|api| Handle::Deflate(api.deflate_new(level, bits))))
	}
	pub fn reset(&mut self) {
		let Handle::Deflate(h) = self.0.handle else {
			unreachable!()
		};
		self.0.api.deflate_reset(h)
	}
	pub fn step(&mut self, input: &[u8], output: &mut [u8], flush: i32) -> (i32, [u32; 3]) {
		self.0.step(input, output, flush)
	}
}
impl Decoder {
	pub fn new(bits: i32) -> Self {
		Self(Stream::new(|api| Handle::Inflate(api.inflate_new(bits))))
	}
	pub fn reset(&mut self, bits: i32) {
		let Handle::Inflate(h) = self.0.handle else {
			unreachable!()
		};
		self.0.api.inflate_reset(h, bits)
	}
	pub fn step(&mut self, input: &[u8], output: &mut [u8], flush: i32) -> (i32, [u32; 3]) {
		self.0.step(input, output, flush)
	}
}
