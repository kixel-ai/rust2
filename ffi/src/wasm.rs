//! The hosts of the wasm32 targets whose bindings implement their modules' imports, for
//! rust2-extract's walk of what each host lacks.

pub(crate) use rust2_extract::wasm::{Host, STD, env, sysroot};

/// Each target the export knows the host of.
const HOSTS: &[Host] = &[Host {
	target: crate::web::TARGET,
	name: "the web target",
	implements: |module, name| match module {
		"wasi_snapshot_preview1" => crate::web::wasi().contains(&name),
		_ => false,
	},
}];

/// The host of `target`, if the export knows it.
pub(crate) fn host(target: &str) -> Option<&'static Host> {
	HOSTS.iter().find(|host| host.target == target)
}

/// What each crate for `target` adds to rustc's flags, if the target has a host.
pub(crate) fn flags(target: &str) -> Result<Vec<String>, String> {
	rust2_extract::wasm::flags(target, host(target).is_some())
}
