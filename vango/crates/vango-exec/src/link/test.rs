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
		Method::Coff { msvc: true }
	));
	assert_eq!(
		detect("lld-link.exe", &[], "x86_64-pc-windows-msvc"),
		Method::Coff { msvc: false }
	);
	assert_eq!(
		detect("rust-lld", &["-flavor", "link"], "x86_64-pc-windows-msvc"),
		Method::Coff { msvc: false }
	);
	assert!(matches!(detect("frobnicate", &[], LINUX), Method::Unsupported(_)));
}

#[test]
fn coff_requires_a_complete_absolute_input_list() {
	let root = env::temp_dir();
	let object = root.join("a b.obj");
	let lib = root.join("f.lib");
	let text = format!("\"{}\"\r\n\"/defaultlib:{}\"\r\n", object.display(), lib.display());
	assert_eq!(
		coff_inputs(text.as_bytes()).unwrap(),
		[object.to_str().unwrap(), lib.to_str().unwrap()]
	);
	let natvis = root.join("rust.natvis");
	let mut utf16: Vec<_> = format!("\u{feff}{text}\"/natvis:{}\"\r\n", natvis.display())
		.encode_utf16()
		.flat_map(u16::to_le_bytes)
		.collect();
	assert_eq!(
		coff_inputs(&utf16).unwrap(),
		[
			object.to_str().unwrap(),
			lib.to_str().unwrap(),
			natvis.to_str().unwrap()
		]
	);
	utf16.pop();
	assert!(coff_inputs(&utf16).is_err());
	assert!(coff_inputs(format!("{text}unexpected").as_bytes()).is_err());
	assert!(coff_inputs(b"\"relative.lib\"").is_err());
	assert!(coff_inputs(b"").is_err());
}

#[test]
fn truncated_link_reports_are_not_inputs() {
	let listing = tempfile::NamedTempFile::new().unwrap();
	let parse = |text: &str| {
		fs::write(listing.path(), text).unwrap();
		inputs(Method::DepFile { driver: true }, listing.path(), Vec::new())
	};
	assert!(parse("app: a.o \\\n").is_err());
	assert!(parse("app: a.o b").is_err());
	assert_eq!(
		parse("app: a.o \\\n b.o\n").unwrap(),
		[PathBuf::from("a.o"), PathBuf::from("b.o")]
	);
}
