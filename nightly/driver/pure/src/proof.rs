//! Ask the pinned backend for an independent optimized copy of the checked crate.
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_middle::ty::TyCtxt;

pub(super) fn compile(tcx: TyCtxt<'_>, args: &[String]) -> Result<Module, String> {
	let rustc = rust2_driver::launch::Toolchain::resolve(crate::TOOL)?.bin("rustc");
	let mut cmd = std::process::Command::new(rustc);
	let mut args = args.iter().peekable();
	while let Some(arg) = args.next() {
		if arg == "-C" && args.peek().is_some_and(|s| s.starts_with("incremental=")) {
			args.next();
		} else if !arg.starts_with("--emit=") && !arg.starts_with("--json=") && !arg.starts_with("--error-format=") {
			cmd.arg(arg);
		}
	}
	let output = cmd
		.args([
			"--emit=llvm-ir=-",
			"-Copt-level=3",
			"-Cpanic=abort",
			"-Ccodegen-units=1",
			"-Clink-dead-code=yes",
		])
		.arg(format!("-Cdebug-assertions={}", tcx.sess.opts.debug_assertions))
		.arg(format!("-Coverflow-checks={}", tcx.sess.overflow_checks()))
		.output()
		.map_err(|e| e.to_string())?;
	if !output.status.success() {
		return Err(format!(
			"LLVM proof compilation failed: {}",
			String::from_utf8_lossy(&output.stderr)
		));
	}
	let ir = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
	let mut functions = FxHashMap::default();
	let mut lines = ir.lines();
	while let Some(line) = lines.next() {
		if !line.starts_with("define ") {
			continue;
		}
		let Some(name) = symbol(line) else {
			continue;
		};
		let mut calls = Some(Vec::new());
		for instruction in lines.by_ref() {
			if instruction == "}" {
				functions.insert(name.to_owned(), calls);
				break;
			}
			let op = instruction.split_once(';').unwrap_or((instruction, "")).0;
			if !op
				.split_whitespace()
				.any(|word| matches!(word, "call" | "invoke" | "callbr"))
			{
				// A returned function pointer or vtable can expose a panic
				// without ever calling it in the constructor's own IR.
				if op.contains('@') {
					calls = None;
				}
				continue;
			}
			match symbol(op) {
				Some(target) if target.starts_with("llvm.") && !target.starts_with("llvm.trap") => {}
				Some(target) if let Some(edges) = &mut calls => edges.push(target.to_owned()),
				_ => calls = None,
			}
		}
	}
	Ok(Module(functions))
}

// Only accept direct, unquoted symbols from the pinned rustc printer.
// Aliases, indirect calls and missing definitions cannot discharge a witness.
fn symbol(line: &str) -> Option<&str> {
	let (_, rest) = line.split_once('@')?;
	let (name, _) = rest.split_once('(')?;
	(!name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.$".contains(&c))).then_some(name)
}

pub(super) struct Module(FxHashMap<String, Option<Vec<String>>>);

impl Module {
	pub(super) fn proven(&self, root: &str) -> bool {
		let mut pending = vec![root];
		let mut seen = FxHashSet::default();
		while let Some(name) = pending.pop() {
			if !seen.insert(name) {
				continue;
			}
			if name.contains("panicking")
				|| name.contains("rust_begin_unwind")
				|| name.contains("index_fail")
				|| name.contains("unwrap_failed")
				|| name.contains("expect_failed")
				|| name.contains("capacity_overflow")
			{
				return false;
			}
			let Some(Some(calls)) = self.0.get(name) else {
				return false;
			};
			pending.extend(calls.iter().map(String::as_str));
		}
		true
	}
}
