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
			"-Cdebuginfo=line-tables-only",
			// With link-dead-code, automatic cross-crate inlining adds an
			// instantiating crate suffix absent from the checked symbol.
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
		if line.starts_with('!')
			&& let Some((key, value)) = line.split_once(" = ")
		{
			module.metadata.insert(key.into(), value.into());
			continue;
		}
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
			calls.push(Call {
				target: target.map(String::from),
				location: field(op, "!dbg ").map(String::from),
			});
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub(super) enum Trap {
	Bounds,
	Overflow,
	Slice,
	Division,
	Unwrap,
	Explicit,
	Capacity,
	Other,
}

impl Trap {
	pub(super) fn label(self) -> &'static str {
		match self {
			Self::Bounds => "bounds",
			Self::Overflow => "overflow",
			Self::Slice => "slice",
			Self::Division => "div-by-zero",
			Self::Unwrap => "unwrap/expect",
			Self::Explicit => "explicit-panic",
			Self::Capacity => "alloc-capacity",
			Self::Other => "other",
		}
	}

	// The pinned backend retains these path components in Rust symbols.
	pub(super) fn classify(path: &str) -> Option<Self> {
		Some(if path.contains("panic_bounds_check") {
			Self::Bounds
		} else if path.contains("overflow_panic") {
			Self::Overflow
		} else if path.contains("capacity_overflow") {
			Self::Capacity
		} else if path.contains("index_fail") || path.contains("slice_") && path.contains("_fail") {
			Self::Slice
		} else if path.contains("unwrap_failed") || path.contains("expect_failed") {
			Self::Unwrap
		} else if path.starts_with("core::panicking::")
			|| path.contains("4core9panicking")
			|| path.contains("rust_begin_unwind")
		{
			if path.contains("_by_zero") {
				Self::Division
			} else if path.contains("overflow") {
				Self::Overflow
			} else {
				Self::Explicit
			}
		} else if path.starts_with("llvm.trap") || path.starts_with("llvm.debugtrap") {
			Self::Other
		} else {
			return None;
		})
	}
}

struct Call {
	target: Option<String>,
	location: Option<String>,
}

#[derive(Default)]
pub(super) struct Module {
	functions: FxHashMap<String, Vec<Call>>,
	metadata: FxHashMap<String, String>,
}

#[derive(Default)]
pub(super) struct Report {
	pub traps: Vec<(Trap, String)>,
	pub incomplete: bool,
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
	let (_, value) = line.split_once(key)?;
	value.split([',', ')']).next()
}

impl Module {
	// Debug metadata is diagnostic only. Missing locations never discharge a call.
	fn frames(&self, call: &Call) -> Vec<String> {
		let mut frames = Vec::new();
		let mut location = call.location.as_deref();
		while let Some(loc) = location.and_then(|id| self.metadata.get(id)) {
			let Some(scope) = field(loc, "scope: ").and_then(|id| self.metadata.get(id)) else {
				break;
			};
			let Some(file) = field(scope, "file: ").and_then(|id| self.metadata.get(id)) else {
				break;
			};
			let Some((_, file)) = file.split_once("filename: \"") else {
				break;
			};
			let file = file.split('"').next().unwrap_or_default();
			let name = scope
				.split_once("name: \"")
				.and_then(|(_, s)| s.split('"').next())
				.unwrap_or("block");
			let line = field(loc, "line: ").unwrap_or("?");
			let column = field(loc, "column: ").unwrap_or("?");
			frames.push(format!("{name} at {file}:{line}:{column}"));
			location = field(loc, "inlinedAt: ");
		}
		frames.reverse();
		frames
	}

	/// Follow `root`'s calls. MIR already cleared the symbols in `proven`, which need no definition.
	pub(super) fn inspect(&self, root: &str, proven: &FxHashSet<&str>) -> Report {
		let mut report = Report::default();
		let mut pending = std::collections::VecDeque::from([(root, Vec::new())]);
		let mut seen = FxHashSet::default();
		while let Some((name, path)) = pending.pop_front() {
			if !seen.insert(name) {
				continue;
			}
			let Some(calls) = self.functions.get(name) else {
				report.incomplete |= !proven.contains(name);
				continue;
			};
			for call in calls {
				let Some(target) = call.target.as_deref() else {
					report.incomplete = true;
					continue;
				};
				let mut chain = path.clone();
				let frames = self.frames(call);
				if frames.is_empty() {
					chain.push(name.to_string());
				}
				chain.extend(frames);
				if let Some(kind) = Trap::classify(target)
					&& (!self.functions.contains_key(target) || target.contains("4core9panicking13assert_failed"))
				{
					report.traps.push((kind, chain.join(" -> ")));
				} else {
					pending.push_back((target, chain));
				}
			}
		}
		report
	}
}
