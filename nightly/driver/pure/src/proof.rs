//! Ask the pinned backend for an independent optimized copy of the checked crate.
use crate::lints::{Kind, Kinds};
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_middle::ty::TyCtxt;

/// What the check already knows of a symbol.
#[derive(Clone, Copy)]
pub(super) enum Symbol {
	/// Starts this kind of panic.
	Panics(Kind),
	/// Reaches no panic that its callers would have to answer for.
	Trusted,
	Followed,
}

/// The checked functions by their symbols in the check's own session.
pub(super) type Symbols<'tcx> = FxHashMap<&'tcx str, Symbol>;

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
			"-Cdebuginfo=0",
			// This and link-dead-code shape symbol names, so `Check::config` sets both too.
			"-Zcross-crate-inline-threshold=never",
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
	let mut module = Module::default();
	let mut lines = ir.lines();
	while let Some(line) = lines.next() {
		if !line.starts_with("define ") {
			continue;
		}
		let Some(name) = symbol(line) else { continue };
		let mut calls = Vec::new();
		for instruction in lines.by_ref() {
			if instruction == "}" {
				module.functions.insert(name.into(), calls);
				break;
			}
			let op = instruction.split(';').next().unwrap_or_default();
			if !op
				.split_whitespace()
				.any(|word| matches!(word, "call" | "invoke" | "callbr"))
			{
				continue;
			}
			let target = symbol(op);
			if target.is_some_and(|s| {
				s.starts_with("llvm.") && !s.starts_with("llvm.trap") && !s.starts_with("llvm.debugtrap")
			}) {
				continue;
			}
			calls.push(target.map(Into::into));
		}
	}
	Ok(module)
}

// Only accept direct, unquoted symbols from the pinned rustc printer.
// Aliases, indirect calls and missing definitions cannot discharge a witness.
fn symbol(line: &str) -> Option<&str> {
	let (_, rest) = line.split_once('@')?;
	let (name, _) = rest.split_once('(')?;
	(!name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.$".contains(&c))).then_some(name)
}

/// The calls of each function the optimized crate defines, `None` where one is indirect.
#[derive(Default)]
pub(super) struct Module {
	functions: FxHashMap<String, Vec<Option<String>>>,
}

impl Module {
	/// The kinds of panic left in what `root` calls, unless LLVM left a call that cannot be followed.
	pub(super) fn surviving(&self, root: &str, symbols: &Symbols<'_>) -> Option<Kinds> {
		let mut left = Kinds::default();
		let mut pending = vec![root];
		let mut seen = FxHashSet::default();
		while let Some(name) = pending.pop() {
			if !seen.insert(name) {
				continue;
			}
			match symbols.get(name) {
				Some(&Symbol::Panics(kind)) => {
					left.insert(kind);
					continue;
				}
				// Its body answers for itself, wherever it is defined.
				Some(Symbol::Trusted) if name != root => continue,
				_ => {}
			}
			for target in self.functions.get(name)? {
				pending.push(target.as_deref()?);
			}
		}
		Some(left)
	}
}
