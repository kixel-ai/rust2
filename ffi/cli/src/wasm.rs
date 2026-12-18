//! The runtime used by the web binding determines which imports the walk accepts.
use rust2_driver_launch::sysroot;
use rust2_ir::extract::wasm::Host;
pub(crate) use rust2_ir::extract::wasm::env;

pub(crate) fn host() -> Result<String, String> {
	serde_json::to_string(&Host {
		target: rust2_wasm::TARGET.into(),
		name: "the web target".into(),
		wasi: rust2_wasm::wasi().iter().map(|s| s.to_string()).collect(),
		modules: (rust2_wasm::host_imports().into_iter())
			.map(|(module, functions)| (module.to_string(), functions.iter().map(|f| f.to_string()).collect()))
			.collect(),
	})
	.map_err(|e| e.to_string())
}

pub(crate) fn flags(target: &str) -> Result<Vec<String>, String> {
	if target != rust2_wasm::TARGET {
		return Ok(Vec::new());
	}
	// Preserve the call sites the walk reports, including those in std.
	Ok(vec![
		"-Zinline-mir=no".into(),
		"--sysroot".into(),
		sysroot::argument(sysroot::resolve("rust2-ffi", target)?)?,
	])
}
