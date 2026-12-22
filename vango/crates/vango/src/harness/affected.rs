//! Local impact evidence. Instrumented executions never yield test verdicts for replay.
mod baseline;
use super::{Launch, Options, batch, report::Verdict};
use crate::{
	Common, Session, cache,
	exec::{self, Outputs},
	link,
	profile::Panic,
	rustc,
	unit::Mode as UnitMode,
};
use anyhow::{Context, Result, ensure};
use baseline::{Baseline, Checkout, Evidence};
use object::{Object, ObjectSection, ObjectSymbol, SymbolKind};
use serde::{Deserialize, Serialize};
use std::{
	collections::{BTreeMap, BTreeSet, HashMap, HashSet},
	fs,
	path::{Path, PathBuf},
	process::Command,
	sync::Mutex,
	time::SystemTime,
};
use vango_cache::{InputSet, Reads};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Collection {
	Clean,
	Dirty,
	Oracle,
}

#[derive(Clone)]
pub(super) struct Selection {
	pub selected: BTreeSet<String>,
	pub cases: BTreeSet<String>,
}

pub(crate) struct Instrumentation {
	pub units: HashSet<usize>,
	pub runtime: PathBuf,
}

pub(crate) struct Build {
	pub(crate) outputs: Outputs,
	units: HashSet<usize>,
	inputs: BTreeMap<usize, InputSet>,
	_scratch: Option<tempfile::TempDir>,
	pub(super) dirty: Option<BTreeMap<usize, Selection>>,
}

fn runtime() -> Result<&'static [u8]> {
	#[cfg(all(
		target_os = "linux",
		target_env = "gnu",
		any(target_arch = "x86_64", target_arch = "aarch64")
	))]
	let runtime = Some(include_bytes!(concat!(env!("OUT_DIR"), "/coverage.o")).as_slice());
	#[cfg(not(all(
		target_os = "linux",
		target_env = "gnu",
		any(target_arch = "x86_64", target_arch = "aarch64")
	)))]
	let runtime: Option<&[u8]> = None;
	runtime.context("indexing requires a native GNU/Linux build")
}

pub(crate) fn build(
	session: &mut Session,
	common: &Common,
	ordinary: Option<&Outputs>,
	options: &Options,
	kind: Collection,
) -> Result<Build> {
	let bytes = runtime()?;
	ensure!(
		session.toolchain.target.is_none(),
		"indexing requires a native GNU/Linux build"
	);
	let scratch_root = ordinary.map_or_else(
		|| {
			session
				.config
				.target_dir
				.clone()
				.unwrap_or_else(|| session.workspace.root.join("target"))
		},
		|outputs| outputs.layouts.host.root.clone(),
	);
	let scratch = tempfile::tempdir_in(scratch_root)?;
	let layout = scratch.path().to_owned();
	let units = &session.graph.units;
	// Never make a build script, proc macro or package binary depend on our runtime.
	let mut selected: HashSet<_> = units
		.iter()
		.enumerate()
		.filter(|(_, u)| {
			session.workspace.is_member(&u.package)
				&& (u.mode == UnitMode::Test || (u.mode == UnitMode::Build && rustc::emits_rlib(u)))
		})
		.map(|(i, _)| i)
		.collect();
	for (i, u) in units.iter().enumerate() {
		if u.mode != UnitMode::Test && rustc::links(u) {
			for dep in link::closure(units, i) {
				selected.remove(&dep);
			}
		}
	}
	// The digest in the linker argument keys the runtime. Keep it with rustc's
	// private objects so tracing compares the same source inputs in both builds.
	let dir = layout.join("vango").join(&session.profile_dir).join("deps");
	fs::create_dir_all(&dir)?;
	let runtime = dir.join(format!("coverage-{}.o", cache::digest_of(bytes)));
	fs::write(&runtime, bytes)?;
	let previous_build = std::mem::replace(
		&mut session.build,
		crate::Build::Instrumented(Instrumentation {
			units: selected,
			runtime,
		}),
	);
	let previous = session.config.target_dir.replace(layout);
	let trace = std::mem::replace(&mut session.trace, crate::explain::Trace::new(&session.graph));
	let result = exec::run(session, common);
	let paired_trace = std::mem::replace(&mut session.trace, trace);
	let inputs = paired_trace.build_inputs();
	session.config.target_dir = previous;
	let crate::Build::Instrumented(instrumentation) = std::mem::replace(&mut session.build, previous_build) else {
		unreachable!()
	};
	let outputs = result?;
	let (outputs, dirty) = if kind == Collection::Clean {
		(outputs, None)
	} else {
		let candidate = Build {
			outputs,
			units: instrumentation.units.clone(),
			inputs: inputs.clone(),
			_scratch: None,
			dirty: None,
		};
		let mode = Mode::new(session, &candidate.outputs, options, None, Some(&candidate.inputs))?;
		let mut targets = BTreeMap::new();
		for test in &candidate.outputs.tests {
			let root = test.unit;
			if !session.graph.units[root].target.harness {
				continue;
			}
			let mut action = crate::explain::Action::test(session, root, false);
			let mut launch = super::prepare(
				session,
				&candidate.outputs,
				root,
				&[],
				options,
				&mut action,
				&mut String::new(),
			)?;
			if let Err(error) = mode.select(session, &candidate.outputs, root, &mut launch, &candidate) {
				eprintln!(
					"vango: affected: unfiltered {} {}: {error}",
					session.graph.units[root].package, session.graph.units[root].target.name
				);
				continue;
			}
			if let Some(Coverage::Select(selection)) = launch.coverage {
				if selection.selected.is_empty() {
					continue;
				}
				targets.insert(root, selection);
			}
		}
		ensure!(!targets.is_empty(), "no selected dirty coverage cases");
		(candidate.outputs, Some(targets))
	};
	Ok(Build {
		outputs,
		units: instrumentation.units,
		inputs,
		_scratch: Some(scratch),
		dirty,
	})
}

pub(super) enum Mode<'a> {
	Ordinary,
	Active {
		checkout: Checkout,
		paired: Option<&'a Build>,
	},
}

pub(crate) fn clean(session: &Session) -> Result<String> {
	Ok(Checkout::read(session, true, None)?.commit)
}

fn git(session: &Session, args: &[&str]) -> Result<String> {
	let out = Command::new("git")
		.current_dir(&session.workspace.root)
		.args(args)
		.output()?;
	ensure!(out.status.success(), "git {} failed", args[0]);
	Ok(String::from_utf8(out.stdout)?)
}

impl<'a> Mode<'a> {
	pub fn new(
		session: &Session,
		outputs: &Outputs,
		options: &Options,
		paired: Option<&'a Build>,
		input_override: Option<&BTreeMap<usize, InputSet>>,
	) -> Result<Self> {
		if paired.is_none() {
			let reason = if options.all_tests {
				Some("--all-tests")
			} else if std::env::var_os("CI").is_some() || std::env::var_os("GITHUB_ACTIONS").is_some() {
				Some("CI")
			} else if options.host {
				Some("--host")
			} else if !outputs.cache.enabled() {
				Some("--no-cache")
			} else if outputs.cache.clients.as_ref().and_then(|c| c.local_tests()).is_none() {
				Some("trusted or read-only cache")
			} else if options.retries != 0 {
				Some("retries")
			} else {
				None
			};
			if let Some(reason) = reason {
				eprintln!("vango: affected: unfiltered requested roots: {reason}");
				return Ok(Self::Ordinary);
			}
		}
		match Checkout::read(
			session,
			paired.is_some_and(|b| b.dirty.is_none()),
			input_override.or_else(|| paired.and_then(|b| b.dirty.as_ref().map(|_| &b.inputs))),
		) {
			Ok(checkout) => {
				if let crate::Build::Pristine(commit) = &session.build {
					ensure!(commit == &checkout.commit, "HEAD changed during indexing");
				}
				Ok(Self::Active { checkout, paired })
			}
			Err(e) if paired.is_none() => {
				eprintln!("vango: affected: unfiltered requested roots: {e}");
				Ok(Self::Ordinary)
			}
			Err(e) => Err(e),
		}
	}

	pub fn select<'b>(
		&self,
		session: &'b Session,
		outputs: &'b Outputs,
		root: usize,
		launch: &mut Launch<'b>,
		candidate: &Build,
	) -> Result<()> {
		let Self::Active { checkout, .. } = self else {
			return Ok(());
		};
		let base = outputs.tests.iter().find(|l| l.unit == root).unwrap();
		let lib = launch.library.as_ref().context("no deterministic preload")?;
		let target = super::verdict::Target::coverage(session, outputs, root, lib.path())?;
		let baseline = Baseline::new(
			session,
			outputs,
			&checkout.commit,
			base,
			target.key(launch, &[])?.context("missing runtime identity")?,
		)?;
		let index = baseline.load(!base.applied_patch_digests.is_empty())?;
		let evidence = checkout.evidence(session, outputs, root, Some(candidate))?;
		let changes = index.evidence.changes(&evidence, checkout, session, outputs, true)?;
		launch.coverage = Some(index.select(&target.inputs(launch), changes)?);
		Ok(())
	}

	pub fn prepare<'b>(
		&self,
		session: &'b Session,
		outputs: &'b Outputs,
		root: usize,
		launch: &mut Launch<'b>,
	) -> Result<()> {
		let Self::Active { checkout, paired } = self else {
			return Ok(());
		};
		let base = outputs.tests.iter().find(|l| l.unit == root).unwrap();
		let unit = &session.graph.units[root];
		let prepare = || -> Result<Coverage<'b>> {
			ensure!(launch.invocation.args.is_empty(), "explicit libtest arguments");
			ensure!(
				unit.profile.panic == Panic::Unwind
					&& !session
						.toolchain
						.platform(unit.kind)
						.rustflags
						.iter()
						.any(|s| s.contains("panic-abort-tests") || s.contains("panic=abort")),
				"abort lane"
			);
			ensure!(
				base.isolated != Some(link::Isolation::CurrentExe),
				"self-executing target"
			);
			ensure!(
				launch.workspace.is_some() && vango_cache::Trace::probe().is_ok(),
				"sandbox or tracing unavailable"
			);
			let lib = launch.library.as_ref().context("no deterministic preload")?;
			let target = super::verdict::Target::coverage(session, outputs, root, lib.path())?;

			let baseline = Baseline::new(
				session,
				outputs,
				&checkout.commit,
				base,
				target.key(launch, &[])?.context("missing runtime identity")?,
			)?;
			let evidence = checkout.evidence(session, outputs, root, *paired)?;
			if let Some(build) = paired {
				let instrumented = build
					.outputs
					.tests
					.iter()
					.find(|l| l.unit == root)
					.context("missing paired unit")?;
				ensure!(
					instrumented.test_id.is_none() && instrumented.applied_patch_digests.is_empty(),
					"paired link was not isolated"
				);
				let destination = match &build.dirty {
					Some(roots) => Destination::Dirty(roots[&root].clone()),
					None => Destination::Clean(Box::new(baseline)),
				};
				Coverage::recorder(target, launch, destination, &instrumented.executable, evidence)
			} else {
				let index = baseline.load(!base.applied_patch_digests.is_empty())?;
				let changes = index.evidence.changes(&evidence, checkout, session, outputs, false)?;
				index.select(&target.inputs(launch), changes)
			}
		};
		match prepare() {
			Ok(c) => {
				if matches!(c, Coverage::Record { .. }) {
					launch.verdict = None;
				}
				launch.coverage = Some(c);
			}
			Err(e) if paired.is_some_and(|b| b.dirty.is_some()) => return Err(e),
			Err(e) => eprintln!("vango: affected: unfiltered {} {}: {e}", base.package, base.target),
		}
		Ok(())
	}
}

#[derive(Serialize, Deserialize, Clone)]
pub(super) struct Entry {
	symbols: Vec<String>,
	location: Option<(String, usize)>,
}

#[derive(Serialize, Deserialize)]
enum Observation {
	Ignored,
	Untraced,
	Traced(String),
}

#[derive(Serialize, Deserialize)]
pub(super) struct Index {
	evidence: Evidence,
	cases: Vec<(String, Observation)>,
	inputs: BTreeMap<String, InputSet>,
	entries: Vec<Entry>,
	hits: BTreeMap<usize, Vec<usize>>,
	#[serde(skip)]
	incomplete: Option<&'static str>,
}

impl Index {
	fn select(
		self,
		map: &cache::Inputs,
		changes: Vec<(String, crate::splice::classify::Edits)>,
	) -> Result<Coverage<'static>> {
		let mut selected = BTreeSet::new();
		let mut include = |id: usize| -> Result<()> {
			for &case in &self.hits[&id] {
				selected.insert(self.cases.get(case).context("invalid test ID")?.0.clone());
			}
			Ok(())
		};
		let mut tests = BTreeSet::new();
		for (file, edits) in changes {
			tests.extend(edits.tests);
			let mut found = vec![false; edits.bodies.len()];
			for (id, entry) in self.entries.iter().enumerate() {
				let Some((path, line)) = &entry.location else {
					ensure!(
						edits.moved.is_empty()
							|| matches!(entry.symbols.as_slice(),[name] if name=="main" || name=="__rust_try"),
						"incomplete source locations"
					);
					continue;
				};
				if *path != file {
					continue;
				}
				if edits.moved.iter().any(|r| r.contains(line)) && self.hits.contains_key(&id) {
					include(id)?;
				}
				for (body, seen) in edits.bodies.iter().zip(&mut found) {
					if !body.lines.contains(line) {
						continue;
					}
					for symbol in &entry.symbols {
						if !symbol.starts_with("_RNv") {
							continue;
						}
						let Some(path) = addr2line::demangle(symbol, addr2line::gimli::DW_LANG_Rust) else {
							continue;
						};
						if path != body.path
							&& !path
								.strip_prefix('<')
								.is_some_and(|p| p.replace(">::", "::") == body.path)
						{
							continue;
						}
						ensure!(!*seen && entry.symbols.len() == 1, "ambiguous definition {}", body.path);
						*seen = true;
						ensure!(self.hits.contains_key(&id), "unobserved symbol {}", body.path);
						include(id)?;
					}
				}
			}
			for (body, seen) in edits.bodies.iter().zip(found) {
				ensure!(seen, "missing guard for {}", body.path);
			}
		}
		selected.extend(tests);
		for inputs in self.inputs.values() {
			ensure!(map.matches(inputs)?, "traced fixture changed");
		}
		for (name, inputs) in &self.cases {
			if matches!(inputs, Observation::Untraced) {
				selected.insert(name.clone());
			}
		}
		Ok(Coverage::Select(Selection {
			selected,
			cases: self.cases.into_iter().map(|(name, _)| name).collect(),
		}))
	}
}

pub(super) enum Destination<'a> {
	Clean(Box<Baseline<'a>>),
	Dirty(Selection),
}

pub(super) enum Coverage<'a> {
	Record {
		target: super::verdict::Target<'a>,
		destination: Destination<'a>,
		program: PathBuf,
		count: usize,
		symbols: HashMap<u64, Entry>,
		address: u64,
		index: Box<Mutex<Index>>,
	},
	Select(Selection),
}

impl<'a> Coverage<'a> {
	fn recorder(
		target: super::verdict::Target<'a>,
		launch: &Launch,
		destination: Destination<'a>,
		executable: &Path,
		evidence: Evidence,
	) -> Result<Self> {
		let bytes = fs::read(executable)?;
		let elf = object::File::parse(&*bytes)?;
		let count = elf
			.section_by_name("__sancov_guards")
			.context("missing guards")?
			.data()?
			.len()
			/ 4;
		ensure!(
			count > 0
				&& elf
					.section_by_name("__sancov_pcs")
					.is_some_and(|s| s.size() == count as u64 * 16),
			"missing entry table"
		);
		use addr2line::gimli::{Dwarf, EndianSlice, LittleEndian};
		let sections = Dwarf::load(|id| -> Result<_> {
			let data = elf
				.section_by_name(id.name())
				.map(|s| s.data())
				.transpose()?
				.unwrap_or_default();
			Ok(EndianSlice::new(data, LittleEndian))
		})?;
		let lines = addr2line::Context::from_dwarf(sections)?;
		let mut symbols = HashMap::new();
		for sym in elf
			.symbols()
			.filter(|s| s.kind() == SymbolKind::Text && s.is_definition())
		{
			let location = lines.find_location(sym.address())?.and_then(|l| {
				let file = Path::new(l.file?);
				let file = file
					.strip_prefix(".")
					.or_else(|_| file.strip_prefix("/vango/ws"))
					.unwrap_or(file);
				Some((file.to_str()?.to_owned(), l.line? as usize))
			});
			symbols
				.entry(sym.address())
				.or_insert_with(|| Entry {
					symbols: Vec::new(),
					location,
				})
				.symbols
				.push(sym.name()?.to_owned());
		}
		let address = elf
			.segments()
			.map(|s| object::ObjectSegment::address(&s))
			.min()
			.context("no load segment")?;
		Ok(Coverage::Record {
			target,
			destination,
			program: launch
				.mounts
				.map_or_else(|| executable.to_owned(), |m| m.guest(executable)),
			count,
			symbols,
			address,
			index: Box::new(Mutex::new(Index {
				evidence,
				cases: vec![],
				inputs: BTreeMap::new(),
				entries: vec![],
				hits: BTreeMap::new(),
				incomplete: None,
			})),
		})
	}

	pub fn record(
		&self,
		launch: &Launch,
		batch: &Path,
		reads: Option<Reads>,
		started: SystemTime,
		part: &batch::Part,
	) -> Result<()> {
		let Self::Record {
			target,
			count,
			symbols,
			address,
			index,
			..
		} = self
		else {
			return Ok(());
		};
		let [case] = part.run.cases.as_slice() else {
			anyhow::bail!("expected one exact case")
		};
		if matches!(case.verdict, Verdict::Ignored) {
			let mut index = index.lock().expect("coverage lock");
			index.cases.push((case.name.clone(), Observation::Ignored));
			return Ok(());
		}
		let Some(reads) = reads else {
			let mut index = index.lock().expect("coverage lock");
			index.incomplete = Some("missing trace");
			index.cases.push((case.name.clone(), Observation::Untraced));
			return Ok(());
		};
		let subprocess = reads.subprocess();
		let inputs = target.observations(launch, batch, reads, started)?;
		let mut index = index.lock().expect("coverage lock");
		let mut hits = Vec::new();
		if matches!(case.verdict, Verdict::Passed) {
			let bytes = match fs::read(batch.join("tmp/coverage")) {
				Ok(bytes) => bytes,
				Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
					index.incomplete = Some("missing coverage dump");
					index.cases.push((case.name.clone(), Observation::Untraced));
					return Ok(());
				}
				Err(e) => return Err(e.into()),
			};
			ensure!(
				bytes.len() == 8 + 16 * count + 4 * count.div_ceil(32),
				"invalid guard dump"
			);
			let word = |b: &[u8]| u64::from_ne_bytes(b[..8].try_into().unwrap());
			let base = word(&bytes);
			let (pcs, bits) = bytes[8..].split_at(16 * count);
			if index.entries.is_empty() {
				for pair in pcs.as_chunks::<16>().0 {
					ensure!(word(&pair[8..]) == 1, "non-entry instrumentation");
					let addr = word(pair).wrapping_sub(base).wrapping_add(*address);
					index.entries.push(symbols.get(&addr).cloned().unwrap_or(Entry {
						symbols: vec![],
						location: None,
					}));
				}
			}
			for i in 0..*count {
				if bits[i / 8] & (1 << (i % 8)) != 0 {
					hits.push(i);
				}
			}
		}
		if subprocess {
			index.incomplete = Some("subprocess observed");
		}
		let id = index.cases.len();
		let key = if let Some(inputs) = inputs {
			let key = cache::digest_of(&serde_json::to_vec(&inputs)?).to_hex().to_string();
			index.inputs.entry(key.clone()).or_insert(inputs);
			Observation::Traced(key)
		} else {
			Observation::Untraced
		};
		index.cases.push((case.name.clone(), key));
		for entry in hits {
			index.hits.entry(entry).or_default().push(id);
		}
		Ok(())
	}

	pub fn save(&self, names: &[String]) -> Result<bool> {
		let Self::Record {
			destination,
			index,
			target,
			..
		} = self
		else {
			return Ok(false);
		};
		let index = index.lock().expect("coverage lock");
		ensure!(
			index.cases.len() == names.len()
				&& names.iter().collect::<BTreeSet<_>>() == index.cases.iter().map(|(n, _)| n).collect(),
			"incomplete coverage observations"
		);
		if let Some(reason) = index.incomplete {
			eprintln!("vango: affected: not published: {reason}");
			return Ok(false);
		}
		match destination {
			Destination::Clean(baseline) => baseline.save(&index)?,
			Destination::Dirty(_) => {
				let mut reached = vec![BTreeSet::new(); index.cases.len()];
				for (&entry, ids) in &index.hits {
					let entry = &index.entries[entry];
					ensure!(entry.symbols.len() == 1, "ambiguous dirty coverage entry");
					for &id in ids {
						reached[id].insert((&entry.symbols[0], &entry.location));
					}
				}
				for ((name, inputs), hits) in index.cases.iter().zip(reached) {
					if matches!(inputs, Observation::Ignored) {
						continue;
					}
					if hits.is_empty() {
						anyhow::bail!("missing dirty coverage for {name}");
					}
					let row = (
						&target.outputs.metas[target.root],
						name,
						matches!(inputs, Observation::Traced(_)),
						hits,
					);
					eprintln!("vango: reached {}", serde_json::to_string(&row)?);
				}
				return Ok(true);
			}
		}
		eprintln!(
			"vango: affected: indexed {} tests, {} symbols, {} incomplete traces",
			names.len(),
			index.hits.len(),
			index
				.cases
				.iter()
				.filter(|(_, v)| matches!(v, Observation::Untraced))
				.count(),
		);
		Ok(true)
	}
}
