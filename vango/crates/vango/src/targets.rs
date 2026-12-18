//! Cargo target filters select roots only. Their dependencies remain in the graph.
use crate::{
	package::{CrateType, PackageId, Target, TargetKind, is_lib},
	unit::{Command, Mode},
	workspace::Workspace,
};
use anyhow::{Result, ensure};
use glob::Pattern;
use std::collections::HashSet;

#[derive(clap::Args, Default)]
pub struct Targets {
	#[arg(long)]
	lib: bool,
	#[arg(long, value_name = "NAME")]
	bin: Vec<Pattern>,
	#[arg(long)]
	bins: bool,
	#[arg(long, value_name = "NAME")]
	test: Vec<Pattern>,
	#[arg(long)]
	tests: bool,
	#[arg(long, value_name = "NAME")]
	example: Vec<Pattern>,
	#[arg(long)]
	examples: bool,
	#[arg(long, value_name = "NAME")]
	bench: Vec<Pattern>,
	#[arg(long)]
	benches: bool,
	#[arg(long)]
	all_targets: bool,
	#[arg(long)]
	doc: bool,
}

/// One selected root, before feature resolution. A missing feature fails an explicit request.
pub struct Request<'a> {
	pub id: &'a PackageId,
	pub target: &'a Target,
	pub mode: Mode,
	pub explicit: bool,
}

impl Targets {
	/// Resolve names and validate the complete selection once, including for overlay rebuilds.
	pub fn requests<'a>(
		&self,
		command: Command,
		workspace: &'a Workspace,
		roots: &'a [PackageId],
		mir: bool,
	) -> Result<Vec<Request<'a>>> {
		use TargetKind::*;
		let targets = || {
			roots
				.iter()
				.flat_map(|id| workspace.package(id).targets.iter().map(move |target| (id, target)))
		};
		let mut named = HashSet::new();
		for (kind, patterns) in [
			(Bin, &self.bin),
			(Test, &self.test),
			(Example, &self.example),
			(Bench, &self.bench),
		] {
			for pattern in patterns {
				ensure!(
					command != Command::Run || !pattern.as_str().contains(['*', '?', '[']),
					"run does not support glob patterns"
				);
				let mut matches = targets()
					.filter(|(_, t)| t.kind.contains(&kind) && pattern.matches(&t.name))
					.peekable();
				ensure!(matches.peek().is_some(), "no {kind} target named `{pattern}`");
				named.extend(matches.map(|(_, t)| (kind, t.name.as_str())));
			}
		}
		let plural = self.bins || self.tests || self.examples || self.benches || self.all_targets;
		if command == Command::Run {
			ensure!(
				!plural
					&& !self.lib && self.test.is_empty()
					&& self.bench.is_empty()
					&& self.bin.len() + self.example.len() <= 1,
				"run requires a binary or executable example"
			);
			// Cargo treats a workspace default as a --bin name, which may itself be ambiguous.
			if named.is_empty() {
				let mut defaults = roots
					.iter()
					.filter_map(|id| workspace.package(id).default_run.as_deref());
				if let Some(name) = defaults.next() {
					ensure!(
						defaults.next().is_none(),
						"multiple default-run binaries, specify --bin"
					);
					named.insert((Bin, name));
				}
			}
		}
		let filtered = self.lib || plural || !named.is_empty();
		ensure!(
			!mir || (!plural && named.is_empty() && !self.doc),
			"MIR tests support only library unit tests"
		);
		ensure!(
			!self.doc || (command == Command::Test && !filtered),
			"--doc requires test without other target selectors"
		);
		ensure!(
			!self.lib || targets().any(|(_, t)| is_lib(t)),
			"no library target in selected packages"
		);
		let check = matches!(command, Command::Check | Command::Clippy);
		let normal = if check { Mode::Check } else { Mode::Build };
		let harness = if check { Mode::CheckTest } else { Mode::Test };
		let mut requests = Vec::new();
		for (id, target) in targets() {
			let lib = is_lib(target);
			let bin = target.kind.contains(&Bin);
			let example = target.is_example();
			if target.kind.contains(&CustomBuild) || (mir && (!lib || !target.test)) {
				continue;
			}
			let mut push = |mode, explicit| {
				requests.push(Request {
					id,
					target,
					mode,
					explicit,
				})
			};
			if !filtered {
				if command == Command::Test
					&& lib && !mir && (self.doc || target.doctest)
					&& target
						.crate_types
						.iter()
						.any(|t| matches!(t, CrateType::Lib | CrateType::RLib | CrateType::ProcMacro))
				{
					push(Mode::Doctest, self.doc);
				}
				if !self.doc {
					match command {
						Command::Run if bin => push(normal, true),
						Command::Build | Command::Check | Command::Clippy if bin || lib => push(normal, false),
						Command::Test if target.test => push(harness, false),
						Command::Test if example => push(normal, false),
						Command::Bench if target.bench => push(harness, false),
						_ => (),
					}
				}
				continue;
			}
			let explicit = target
				.kind
				.iter()
				.any(|kind| named.contains(&(*kind, target.name.as_str())))
				|| self.lib && lib;
			let selected =
				explicit || self.bins && bin || self.examples && example || self.all_targets && (bin || lib || example);
			let as_test = matches!(command, Command::Test | Command::Bench)
				|| target.kind.contains(&Test)
				|| target.kind.contains(&Bench);
			if selected && !as_test {
				push(normal, explicit);
			}
			if selected && as_test
				|| (self.tests || self.all_targets) && target.test
				|| (self.benches || self.all_targets) && target.bench
			{
				push(harness, explicit);
			}
		}
		ensure!(
			!self.doc || !requests.is_empty(),
			"no doctestable library in selected packages"
		);
		if command == Command::Run {
			ensure!(
				requests.len() == 1 && requests[0].target.crate_types.contains(&CrateType::Bin),
				"run requires one executable, specify --bin or --example"
			);
		}
		Ok(requests)
	}
}
