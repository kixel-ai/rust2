use super::*;
use rust2_ir::ir::Literal;

/// Node's runtime checks the protocol of the rust2-std it was written beside.
#[test]
fn node_protocol_matches_std() {
	let declared = |source: &str, decl: &str| -> u32 {
		let at = source.find(decl).unwrap_or_else(|| panic!("no `{decl}`")) + decl.len();
		let digits: String = source[at..].chars().take_while(char::is_ascii_digit).collect();
		digits.parse().unwrap()
	};
	assert_eq!(
		declared(NODE_RUNTIME, "\nconst PROTOCOL = "),
		declared(STD, "\nconst PROTOCOL: u32 = ")
	);
}

/// Node serves each 64-bit little-endian target, and no 32-bit pointer ABI of a 64-bit one.
#[test]
fn node_targets() {
	for served in [
		"x86_64-unknown-linux-gnu",
		"x86_64h-apple-darwin",
		"aarch64-apple-darwin",
		"arm64e-apple-ios",
		"riscv64a23-unknown-linux-gnu",
		"loongarch64-unknown-linux-gnu",
		"powerpc64le-unknown-linux-gnu",
		"mips64el-unknown-linux-gnuabi64",
		"mipsisa64r6el-unknown-linux-gnuabi64",
		"aarch64-linux-android",
		"x86_64-pc-windows-msvc",
		"x86_64-unknown-freebsd",
		"x86_64-unknown-illumos",
		"x86_64-pc-solaris",
	] {
		assert!(node_target(served), "{served}");
	}
	for refused in [
		"wasm32-wasip1",
		"armv7-linux-androideabi",
		"i686-pc-windows-msvc",
		"x86_64-unknown-linux-gnux32",
		"aarch64-unknown-linux-gnu_ilp32",
		"aarch64_be-unknown-linux-gnu",
		"arm64_32-apple-watchos",
		"powerpc64-unknown-linux-gnu",
		"s390x-unknown-linux-gnu",
		"mips64-unknown-linux-gnuabi64",
		"x86_64-unknown-haiku",
		"x86_64-unknown-uefi",
		"x86_64-fortanix-unknown-sgx",
		"aarch64-unknown-fuchsia",
	] {
		assert!(!node_target(refused), "{refused}");
	}
}

/// Node's package keeps a constant all its targets have a constant, whatever targets it
/// does not serve lack, and refuses one some of its own lack, which has no form there.
#[test]
fn node_constant_on_some_targets() {
	let constant = |name: &str, on: u64| rust2_ir::ir::Constant {
		path: vec!["ns".into(), name.into()],
		home: rust2_ir::ir::Home {
			krate: "ns".into(),
			outside: 1,
		},
		span: rust2_ir::SourceSpan::DUMMY,
		on: rust2_ir::ir::On(on),
		docs: String::new(),
		deprecated: None,
		value: Literal::Bool(true),
	};
	let mut api = rust2_ir::ir::Api::of(vec![]);
	api.targets = [
		"aarch64-unknown-linux-gnu",
		"x86_64-unknown-linux-gnu",
		"wasm32-unknown-unknown",
	]
	.map(String::from)
	.to_vec();
	let facade = Package {
		name: "ns".into(),
		lib: "ns".into(),
		version: "0.1.0".into(),
		dir: Default::default(),
		features: vec![],
	};
	// On both of Node's targets, though not the web's, which the package does not serve.
	api.constants = vec![constant("BOTH", 0b011)];
	let output = generate(&Abi::new(&api, "ns"), &facade, 0)
		.unwrap()
		.expect("a target Node serves");
	let index = &output.files.iter().find(|(name, _)| name == "index.ts").unwrap().1;
	assert!(index.contains("export const BOTH: boolean = true;"), "{index}");
	// On one of them alone.
	api.constants.push(constant("WIDE", 0b101));
	let err = generate(&Abi::new(&api, "ns"), &facade, 0)
		.err()
		.expect("WIDE is refused");
	assert!(
		err.contains("const `ns::WIDE` is missing on the Node target(s) x86_64-unknown-linux-gnu"),
		"{err}"
	);
}
