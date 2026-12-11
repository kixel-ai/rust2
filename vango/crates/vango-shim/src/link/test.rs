use super::*;

fn detect(linker: &str, args: &[&str], target: &str) -> Method {
	let args: Vec<OsString> = args.iter().map(OsString::from).collect();
	Method::detect(linker, &args, target)
}

#[test]
fn flavors() {
	const LINUX: &str = "x86_64-unknown-linux-gnu";
	const MAC: &str = "aarch64-apple-darwin";
	assert_eq!(detect("cc", &["-fuse-ld=lld"], LINUX), Method::DepFile { driver: true });
	assert_eq!(
		detect("/nix/store/x/bin/x86_64-unknown-linux-gnu-gcc", &[], LINUX),
		Method::DepFile { driver: true }
	);
	assert_eq!(detect("clang", &[], MAC), Method::DependencyInfo { driver: true });
	assert_eq!(detect("rust-lld", &["-flavor", "wasm"], "wasm32-wasip1"), Method::Trace);
	assert_eq!(
		detect("rust-lld", &["-flavor", "gnu"], LINUX),
		Method::DepFile { driver: false }
	);
	assert_eq!(detect("ld.lld", &[], LINUX), Method::DepFile { driver: false });
	assert_eq!(detect("mold", &[], LINUX), Method::DepFile { driver: false });
	assert_eq!(detect("ld", &[], MAC), Method::DependencyInfo { driver: false });
	assert!(matches!(
		detect("cc", &["-fuse-ld=gold"], LINUX),
		Method::Unsupported(_)
	));
	assert!(matches!(
		detect("link.exe", &[], "x86_64-pc-windows-msvc"),
		Method::Unsupported(_)
	));
	assert!(matches!(detect("frobnicate", &[], LINUX), Method::Unsupported(_)));
}
