use super::*;
use crate::scratch::Scratch;

const READ: &str = "export declare function bytesRead(n: number): number;\n";

/// A repository whose HEAD records the web std package with `declarations`.
fn recorded(declarations: &str) -> Scratch {
	let scratch = Scratch::new();
	scratch.write("ffi/release/std/web.d.ts", declarations);
	scratch.write("ffi/release/std/web.json", "{\"std.js\": \"0\"}\n");
	scratch.commit("base");
	scratch
}

fn chain(result: Result<()>) -> String {
	format!("{:#}", result.unwrap_err())
}

#[test]
fn the_record_is_frozen_under_the_version_release_holds() {
	let scratch = recorded(READ);
	let repo = &scratch.repo;
	record(repo, "HEAD", "0.1.0", "0.1.0").unwrap();
	scratch.write("ffi/release/std/web.json", "{\"std.js\": \"1\"}\n");
	let error = chain(record(repo, "HEAD", "0.1.0", "0.1.0"));
	assert_eq!(
		error,
		"the web std package changes (web.json) under 0.1.0, the version HEAD holds: bump its patch in ffi/release/std.json"
	);
	// The next patch changes freely, but for its declarations' callers.
	record(repo, "HEAD", "0.1.1", "0.1.0").unwrap();
	scratch.git(&["rm", "-q", "--cached", "ffi/release/std/web.json"]);
	scratch.git(&["commit", "-q", "-m", "unrecorded"]);
	let error = chain(record(repo, "HEAD", "0.1.1", "0.1.0"));
	assert_eq!(
		error,
		"HEAD names the web std package's version, 0.1.0, without its record ffi/release/std/web.json"
	);
}

#[test]
fn check_reads_the_versions_release_holds() {
	let scratch = recorded(READ);
	// A release without std.json, or without its web version, holds nothing.
	check(&scratch.repo, "HEAD").unwrap();
	scratch.write("ffi/release/std.json", "{\"c\": \"0.1.0\"}\n");
	scratch.commit("versions");
	scratch.write("ffi/release/std/web.json", "{\"std.js\": \"1\"}\n");
	check(&scratch.repo, "HEAD").unwrap();
	scratch.write("ffi/release/std.json", "{\"c\": \"0.1.0\", \"web\": \"0.1.0\"}\n");
	scratch.write("ffi/release/std/web.json", "{\"std.js\": \"0\"}\n");
	scratch.commit("web");
	check(&scratch.repo, "HEAD").unwrap();
	scratch.write("ffi/release/std/web.json", "{\"std.js\": \"1\"}\n");
	assert!(chain(check(&scratch.repo, "HEAD")).contains("changes (web.json) under 0.1.0"));
	scratch.write("ffi/release/std.json", "{\"c\": \"0.1.0\"}\n");
	assert_eq!(
		chain(check(&scratch.repo, "HEAD")),
		"ffi/release/std.json holds no web version"
	);
	assert_eq!(chain(check(&scratch.repo, "release")), "release names no commit");
}

#[test]
fn a_changed_web_package_needs_its_next_patch_against_release() {
	let scratch = recorded(READ);
	let repo = &scratch.repo;
	for (declarations, compatible) in [
		("export {};\n".to_string(), false),
		(READ.replace("n: number", "n: string"), false),
		(format!("{READ}export declare const added: number;\n"), true),
		(READ.replace("n: number", "n: number, end?: number"), true),
	] {
		scratch.write("ffi/release/std/web.d.ts", &declarations);
		let result = record(repo, "HEAD", "0.1.1", "0.1.0");
		if compatible {
			result.unwrap();
		} else {
			assert!(chain(result).contains("bytesRead"), "{declarations}");
		}
	}
	// An older version reports itself, not its predecessor's breaks.
	let error = chain(record(repo, "HEAD", "0.0.9", "0.1.0"));
	assert_eq!(
		error,
		"the web std package's version, 0.0.9, is older than 0.1.0, which HEAD holds"
	);
	// A new ABI may break its callers.
	scratch.write("ffi/release/std/web.d.ts", "export {};\n");
	record(repo, "HEAD", "0.2.0", "0.1.0").unwrap();
	// Callers hold what release holds, which a new patch must keep.
	scratch.write(
		"ffi/release/std/web.d.ts",
		format!("{READ}export declare const added: number;\n"),
	);
	scratch.commit("added");
	record(repo, "HEAD", "0.1.2", "0.1.1").unwrap();
	scratch.write("ffi/release/std/web.d.ts", READ);
	let error = chain(record(repo, "HEAD", "0.1.2", "0.1.1"));
	assert!(
		error.starts_with("the web std package 0.1.2 breaks the declarations of 0.1.1's"),
		"{error}"
	);
	assert!(error.contains("added"), "{error}");
}

#[test]
fn web_callers_use_the_replacement_class_and_brand() {
	let previous = "declare const brand: unique symbol;\n\
		export type Offset = number & { readonly [brand]: true };\n\
		export declare class Bytes { #private; private constructor(); at(index: number): number; }\n\
		export declare function bytesRead(b: Bytes, offset: Offset): number;\n";
	compatible(
		previous,
		&previous.replace("offset: Offset)", "offset: Offset, end?: number)"),
	)
	.unwrap()
	.unwrap();
	let error = compatible(previous, &previous.replace("at(index: number)", "at(index: 1)"))
		.unwrap()
		.unwrap_err();
	assert!(error.contains("index") || error.contains("number"), "{error}");
}

#[test]
fn web_callers_can_still_name_construct_and_mutate_types() {
	let previous = "export type Place<T = number> = { v: T, label?: string };";
	for candidate in [
		previous.replace("v: T", "readonly v: T"),
		previous.replace(", label?: string", ""),
		previous.replace(" = number", ""),
		previous.replace("export type", "type"),
	] {
		let error = compatible(previous, &candidate).unwrap().unwrap_err();
		assert!(error.contains("Place"), "{candidate}: {error}");
	}
}
