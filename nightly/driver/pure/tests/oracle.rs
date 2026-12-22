//! rust2-pure's proofs, checked against what the functions they are proven of really do: see
//! `nightly/extract/oracle/mod.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

#[path = "../../../extract/oracle/mod.rs"]
mod generated;
use generated::Claim;

#[test]
fn gate() {
	proofs("oracle", generated::GATE);
}

#[test]
#[ignore = "the nightly's fresh seed: `just driver test --run-ignored only --test oracle`"]
fn nightly() {
	proofs("oracle_nightly", rust2_step::day_seed(generated::SEED));
}

fn proofs(name: &str, seed: u64) {
	println!("oracle seed {seed}");
	let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
	let generated::Package { files, roots } = generated::package(seed, "");
	for (path, text) in files {
		rust2_step::write(&dir.join(path), text);
	}
	let mut native = Command::new("cargo");
	generated::run(&mut native, &dir);
	native.env("CARGO_TARGET_DIR", dir.join("native"));
	let mut pure = Command::new(env!("CARGO_BIN_EXE_rust2-pure"));
	pure.arg("--manifest-path")
		.arg(dir.join("Cargo.toml"))
		.args(["--annotated-only", "--", "--offline", "-p", "oracle"])
		.env("CARGO_TARGET_DIR", dir.join("pure"))
		.env("RUSTC_WRAPPER", "")
		.env_remove("RUSTC_WORKSPACE_WRAPPER")
		.env_remove("CARGO_BUILD_WARNINGS");
	let (checked, printed) = std::thread::scope(|scope| {
		let checked = scope.spawn(|| rust2_step::output(&mut pure));
		let printed = rust2_step::output(&mut native);
		(checked.join().unwrap(), printed)
	});
	rust2_step::check(&native, &printed);
	let refused = refused(&String::from_utf8(checked.stderr).unwrap());
	let claim = |fact, hazards| {
		let refused = refused.get(fact).cloned().unwrap_or_default();
		let unknown: Vec<_> = refused.difference(&roots).collect();
		assert!(unknown.is_empty(), "{fact} is refused of {unknown:?}, which is no root");
		Claim {
			fact,
			hazards,
			proven: roots.difference(&refused).cloned().collect(),
		}
	};
	let claims = [
		claim("panic", &["panic"]),
		claim("no_lock", &["lock"]),
		claim("no_alloc", &["alloc"]),
	];
	generated::check(
		seed,
		"just driver test --run-ignored only --test oracle",
		&String::from_utf8(printed.stdout).unwrap(),
		&claims,
	);
}

/// The items each fact is refused of, from what rust2-pure `printed`. Any other error, which
/// would leave items unchecked, fails.
fn refused(printed: &str) -> BTreeMap<&'static str, BTreeSet<String>> {
	let mut refused = BTreeMap::<_, BTreeSet<_>>::new();
	for (item, _) in printed.lines().filter_map(|line| {
		line.strip_prefix("warning: rust_pure::")?
			.split_once(": `")?
			.1
			.split_once("` may panic: ")
	}) {
		refused.entry("panic").or_default().insert(item.to_string());
	}
	// Cargo's progress leads.
	for error in printed.split("\nerror").skip(1) {
		let line = error.lines().next().unwrap_or_default();
		if let Some(rest) = line.strip_prefix(": rust2-pure: `") {
			let (item, _) = rest.split_once("` reaches ").unwrap_or_else(|| panic!("{error}"));
			let fact = match error {
				error if error.contains("checking rust_pure::alloc") => "no_alloc",
				error if error.contains("checking rust_pure::lock") => "no_lock",
				_ => panic!("error{error}"),
			};
			refused.entry(fact).or_default().insert(item.to_string());
		} else {
			assert!(line.starts_with(": could not compile `oracle`"), "error{error}");
		}
	}
	refused
}
