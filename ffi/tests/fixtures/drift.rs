//! The std source the export's proofs rest on, compared between the nightly that proves and the
//! workspace's stable toolchain, whose std a library builds with. `nightly/extract/src/walked.rs`
//! lists each stretch of source. One that differs fails until `drift.toml` holds its review.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};
use similar::{Algorithm, DiffOp};

use super::step;
use super::{api_export, manifest_dir, package, run, scratch, workspace_dir};

/// The exporter's variable that names the directory it lists each target's stretches in.
pub(super) const WALKED: &str = "RUST2_FFI_WALKED";

/// Where the api fixture's export lists its.
pub(super) fn api_walked() -> PathBuf {
	scratch().join("api").join("walked")
}

#[test]
fn api() {
	api_export();
	check(&api_walked());
}

#[test]
#[ignore = "exports moq first: just ffi drift"]
fn moq() {
	check(&PathBuf::from(
		std::env::var_os(WALKED).expect("RUST2_FFI_WALKED names what `just ffi drift` exported"),
	));
}

/// Against a copy of the nightly's own source, nothing differs but the one function edited.
#[test]
fn an_edited_function_differs() {
	api_export();
	let walked = Walked::read(&api_walked());
	let nightly = nightly();
	let copy = package("drift", &[]).join("library");
	for file in walked.0.keys() {
		let text = std::fs::read(nightly.join(file)).unwrap();
		step::write(&copy.join(file), text);
	}
	let none = Reviewed::default();
	assert!(walked.differ(&nightly, &copy, &none).is_empty());

	// Lines added above it move it, which is no difference.
	let file = copy.join("core/src/option.rs");
	let text = std::fs::read_to_string(&file).unwrap();
	let head = "pub const fn is_some(&self) -> bool {\n";
	assert_eq!(text.matches(head).count(), 1, "Option::is_some reads as it did");
	let moved = format!("// Moved.\n//\n{text}");
	step::write(&file, &moved);
	assert!(walked.differ(&nightly, &copy, &none).is_empty());

	step::write(
		&file,
		moved.replace(head, &format!("{head}        std::thread::yield_now();\n")),
	);
	let differ = walked.differ(&nightly, &copy, &none);
	let [found] = &differ[..] else {
		panic!("one function was edited, not {}", differ.len());
	};
	assert!(found.names.contains("std::option::Option::<T>::is_some"), "{found:?}");

	// Its review holds only for those two texts.
	let mut reviewed = Reviewed {
		reviewed: vec![Review {
			item: "Option::is_some".into(),
			nightly: found.nightly.clone(),
			stable: found.stable.clone(),
			why: "a test".into(),
		}],
		..Default::default()
	};
	assert!(walked.differ(&nightly, &copy, &reviewed).is_empty());
	reviewed.reviewed[0].stable = hash("another");
	assert_eq!(walked.differ(&nightly, &copy, &reviewed).len(), 1);

	// A field stable has after the nightly's last one is one more for the drop glue.
	step::write(&file, &text);
	let file = copy.join("alloc/src/string.rs");
	let text = std::fs::read_to_string(&file).unwrap();
	let last = "pub struct String {\n    vec: Vec<u8>,\n";
	assert_eq!(text.matches(last).count(), 1, "String's field reads as it did");
	step::write(&file, text.replace(last, &format!("{last}    more: Box<u8>,\n")));
	let differ = walked.differ(&nightly, &copy, &none);
	assert!(
		matches!(&differ[..], [found] if found.names.contains("std::string::String")),
		"{differ:?}"
	);

	step::remove(&file);
	assert!(
		walked.differ(&nightly, &copy, &none).len() > 1,
		"a file stable lacks differs"
	);
}

fn check(walked: &Path) {
	let reviewed = manifest_dir().join("tests/fixtures/drift.toml");
	let reviewed: Reviewed = toml::from_str(&std::fs::read_to_string(reviewed).unwrap()).unwrap();
	let differ = Walked::read(walked).differ(&nightly(), &library(&mut Command::new("rustc")), &reviewed);
	let report: Vec<String> = differ.iter().map(Difference::report).collect();
	assert!(
		differ.is_empty(),
		"the export's proofs rest on {} stretches of std that stable has otherwise. For each, check on \
		 stable's text that it still runs no foreign code, waits on nothing, and loops only where the \
		 nightly's does, then add it to ffi/tests/fixtures/drift.toml with why:\n\n{}",
		differ.len(),
		report.join("\n")
	);
}

fn nightly() -> PathBuf {
	let mut rustc = Command::new("rustc");
	step::nightly_env(&mut rustc, &workspace_dir());
	library(&mut rustc)
}

/// The `rust-src` of the toolchain `rustc` is.
fn library(rustc: &mut Command) -> PathBuf {
	let sysroot = run(rustc.args(["--print", "sysroot"]));
	let sysroot = String::from_utf8(sysroot.stdout).unwrap();
	let library = Path::new(sysroot.trim()).join("lib/rustlib/src/rust/library");
	assert!(library.is_dir(), "no rust-src at {}", library.display());
	library
}

/// `drift.toml`.
#[derive(Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Reviewed {
	/// Files stable has elsewhere, by their path in the nightly.
	#[serde(default)]
	moved: BTreeMap<String, String>,
	#[serde(default)]
	reviewed: Vec<Review>,
}

/// A difference the facts hold through, for its two texts alone.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
	item: String,
	nightly: String,
	stable: String,
	why: String,
}

#[derive(Debug)]
struct Difference {
	names: BTreeSet<String>,
	/// The file and the nightly's lines, from 1.
	at: String,
	nightly: String,
	stable: String,
	diff: String,
}

impl Difference {
	fn report(&self) -> String {
		let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
		format!(
			"{}\n[[reviewed]]\nitem = {:?}\nnightly = {:?}\nstable = {:?}\nwhy = \"\"\n\n{}",
			self.at,
			names.join(", "),
			self.nightly,
			self.stable,
			self.diff
		)
	}
}

/// The names of what each stretch of lines holds, by its file under `library`.
struct Walked(BTreeMap<String, BTreeMap<(usize, usize), BTreeSet<String>>>);

impl Walked {
	/// What every target in `dir` walked.
	fn read(dir: &Path) -> Self {
		let mut files: BTreeMap<_, BTreeMap<_, BTreeSet<_>>> = BTreeMap::new();
		let listed = std::fs::read_dir(dir).unwrap_or_else(|err| panic!("reading {}: {err}", dir.display()));
		for target in listed {
			type Stretch = (String, [usize; 2], [usize; 2]);
			let text = std::fs::read(target.unwrap().path()).unwrap();
			let items: BTreeMap<String, Vec<Stretch>> = serde_json::from_slice(&text).unwrap();
			for (name, stretches) in items {
				for (file, [start, _], [end, _]) in stretches {
					let lines = files.entry(file).or_default();
					lines.entry((start - 1, end)).or_default().insert(name.clone());
				}
			}
		}
		assert!(!files.is_empty(), "no proof rests on std");
		Self(files)
	}

	/// Every stretch whose text `stable` has otherwise than `nightly`, but for the `reviewed`.
	fn differ(&self, nightly: &Path, stable: &Path, reviewed: &Reviewed) -> Vec<Difference> {
		for review in &reviewed.reviewed {
			assert!(
				!review.why.trim().is_empty(),
				"{} lacks why its facts hold",
				review.item
			);
		}
		let mut differ = Vec::new();
		for (file, stretches) in &self.0 {
			let ours = std::fs::read_to_string(nightly.join(file)).unwrap_or_else(|err| panic!("{file}: {err}"));
			let theirs = stable.join(reviewed.moved.get(file).unwrap_or(file));
			let theirs = match std::fs::read_to_string(&theirs) {
				Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
				read => read.unwrap_or_else(|err| panic!("{}: {err}", theirs.display())),
			};
			if ours == theirs {
				continue;
			}
			let ours: Vec<&str> = ours.lines().collect();
			let theirs: Vec<&str> = theirs.lines().collect();
			let ops = similar::capture_diff_slices(Algorithm::Myers, &ours, &theirs);
			for (&(start, end), names) in stretches {
				let text = &ours[start..end];
				let to = across(&ops, start..end);
				// Lines added beside the stretch may be like its own first or last, so the diff may
				// say either copy is the added one.
				if theirs[to.start..].starts_with(text) || theirs[..to.end].ends_with(text) {
					continue;
				}
				let found = Difference {
					names: names.clone(),
					at: format!("{file}:{}-{end}", start + 1),
					nightly: hash(&text.join("\n")),
					stable: hash(&theirs[to.clone()].join("\n")),
					diff: (similar::TextDiff::from_slices(text, &theirs[to]).iter_all_changes())
						.filter(|change| change.tag() != similar::ChangeTag::Equal)
						.map(|change| format!("{} {}\n", change.tag(), change.value()))
						.collect(),
				};
				let known = (reviewed.reviewed.iter()).any(|r| r.nightly == found.nightly && r.stable == found.stable);
				if !known {
					differ.push(found);
				}
			}
		}
		differ
	}
}

/// The lines of the new text that `ops` makes of the old one's `lines`.
fn across(ops: &[DiffOp], lines: Range<usize>) -> Range<usize> {
	let new = |line: usize, end: bool| {
		let op = (ops.iter())
			.find(|op| op.old_range().contains(&line))
			.expect("the diff covers every line");
		let (old, new) = (op.old_range(), op.new_range());
		match (op, end) {
			(DiffOp::Equal { .. }, _) => new.start + (line - old.start) + usize::from(end),
			(_, true) => new.end,
			(_, false) => new.start,
		}
	};
	new(lines.start, false)..new(lines.end - 1, true)
}

fn hash(text: &str) -> String {
	let digest = Sha256::digest(text.as_bytes());
	digest[..8].iter().map(|byte| format!("{byte:02x}")).collect()
}
