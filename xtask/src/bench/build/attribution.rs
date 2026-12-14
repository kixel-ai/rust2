//! Join cargo's build-analysis events with measureme profiles. A pipelined dependent
//! can start at rmeta, before its dependency finishes code generation.
use super::*;
use std::collections::BTreeSet;

pub(super) fn execute(runbook: &Run, c: &Corpus, metadata: &Value) -> Result<()> {
	let mut macros = BTreeSet::new();
	for p in array(&metadata["packages"])? {
		if array(&p["targets"])?
			.iter()
			.any(|t| t["kind"].as_array().is_some_and(|k| k.contains(&json!("proc-macro"))))
		{
			macros.insert(string(&p["id"])?);
		}
	}
	let target = runbook.work.path().join("target/attribution");
	let profile = target.join("self-profile");
	let steps = SCENARIOS[1..6]
		.iter()
		.copied()
		.filter(|s| *s == "build" || c.edit(s).is_some())
		.collect::<Vec<_>>();
	for edit in steps.iter().filter_map(|s| c.edit(s)) {
		runbook.edit(edit)?;
	}
	for step in steps {
		if let Some(edit) = c.edit(step) {
			runbook.edit(edit)?;
		}
		fs::create_dir_all(&profile)?;
		let dest = runbook.out.join(format!("attribution/{}.{step}", c.name));
		fs::create_dir_all(&dest)?;
		let log = fs::File::create(runbook.log(&format!("{}.attribution.{step}", c.name)))?;
		run(runbook
			.cmd("cargo")
			.env("PATH", &runbook.nightly)
			.env("CARGO_TARGET_DIR", &target)
			.env("RUSTFLAGS", format!("-Z self-profile={}", profile.display()))
			.args([
				"-Z",
				"build-analysis",
				"-Z",
				"section-timings",
				"build",
				"--config",
				"build.analysis.enabled=true",
				"--locked",
				"--offline",
			])
			.args(&c.args)
			.stdout(log.try_clone()?)
			.stderr(log))?;
		// Every matched log moves out before the next step; this Cargo home is private.
		let mut logs = vec![];
		let mut dirs = vec![runbook.work.path().join("cargo-home/log")];
		while let Some(dir) = dirs.pop() {
			for entry in fs::read_dir(dir)? {
				let path = entry?.path();
				if path.is_dir() {
					dirs.push(path);
				} else if path.extension().is_some_and(|e| e == "jsonl") {
					use std::io::BufRead;
					let first = std::io::BufReader::new(fs::File::open(&path)?)
						.lines()
						.next()
						.transpose()?;
					if let Some(first) = first
						&& json(first.as_bytes())?["target_dir"] == json!(target)
					{
						logs.push(path);
					}
				}
			}
		}
		let [log] = logs.as_slice() else {
			return Err(Error::msg(format!(
				"expected one build log for {}, got {logs:?}",
				target.display()
			)));
		};
		let cargo = dest.join("cargo.jsonl");
		fs::copy(log, &cargo)?;
		fs::remove_file(log)?;
		for file in crate::files(&profile, "mm_profdata")? {
			run(Command::new("summarize")
				.args(["summarize", "--json"])
				.arg(file)
				.stdout(Stdio::null()))?;
		}
		let profiles = profiles(&profile)?;
		write_json(&dest.join("self-profile.json"), &profiles)?;
		clear(&profile)?;
		let events = lines::<Value>(&cargo)?;
		let summary = analyze(&events, &macros, profiles, &c.name, step)?;
		write_json(&dest.join("summary.json"), &summary)?;
	}
	Ok(())
}

fn stage(label: &str) -> &'static str {
	let starts = |prefixes: &str| prefixes.split_whitespace().any(|p| label.starts_with(p));
	if label == "codegen_crate" || starts("LLVM_ codegen_module") {
		"backend"
	} else if starts("run_linker link_") {
		"link"
	} else if starts(
		"incr_comp_ encode_query_results drop_dep_graph write_dep_info codegen_copy_artifacts_from_incr_cache copy_all_cgu_workproducts",
	) {
		"incremental"
	} else if starts("generate_crate_metadata metadata_") {
		"metadata"
	} else if starts(
		"parse_crate expand_ macro_expand late_resolve_crate lower_to_hir early_lint_checks pre_AST_expansion AST_validation drop_ast index_ast complete_gated_feature_checking crate_injection configure_and_expand setup_global_ctxt hir_crate",
	) || matches!(
		label,
		"resolve_crate" | "resolve_main" | "resolve_postprocess" | "resolve_check_unused" | "resolve_report_errors"
	) {
		"expand"
	} else if label == "codegen_unit"
		|| starts(
			"monomorphization_ items_of_instance cgu_ collect_and_partition_mono_items assert_symbols_are_distinct symbol_name find_cgu_reuse size_estimate",
		) {
		"mono"
	} else {
		"analysis"
	}
}

fn profiles(dir: &Path) -> Result<Value> {
	let mut crates = vec![];
	let mut totals = BTreeMap::<String, f64>::new();
	let mut stages = BTreeMap::<&str, f64>::new();
	let mut macros = 0.;
	let mut expansion = 0.;
	for path in crate::files(dir, "json")? {
		let data: Value = read(&path)?;
		let name = path
			.file_stem()
			.and_then(|s| s.to_str())
			.and_then(|s| s.rsplit_once('-'))
			.ok_or_else(|| Error::msg(format!("invalid profile {path:?}")))?
			.0;
		let metadata = array(&data["artifact_sizes"])?
			.iter()
			.any(|v| v["label"] == "crate_metadata");
		let mut own = BTreeMap::<&str, f64>::new();
		for q in array(&data["query_data"])? {
			let label = string(&q["label"])?;
			let duration = |v: &Value| -> Result<f64> { Ok(num(&v["secs"])? + num(&v["nanos"])? / 1e9) };
			let time = duration(&q["self_time"])?;
			*totals.entry(label.into()).or_default() += time;
			*own.entry(stage(label)).or_default() += time;
			*stages.entry(stage(label)).or_default() += time;
			match label {
				"macro_expand_crate" => expansion += duration(&q["time"])?,
				"expand_proc_macro" => macros += duration(&q["time"])?,
				"expand_derive_proc_macro_outer" => macros += time,
				_ => (),
			}
		}
		crates.push(json!({"crate":name,"metadata":metadata,"stages":own}));
	}
	if crates.is_empty() {
		return Err(Error::msg("no self profiles".into()));
	}
	let mut queries = totals.into_iter().collect::<Vec<_>>();
	queries.sort_by(|a, b| b.1.total_cmp(&a.1));
	let top = queries
		.iter()
		.take(12)
		.map(|(label, t)| json!({"label":label,"self_time":t}))
		.collect::<Vec<_>>();
	Ok(
		json!({"invocations":crates.len(),"self_time":stages.values().sum::<f64>(),"macro_expansion":expansion,"proc_macros":macros,"top":top,"stages":stages,"crates":crates}),
	)
}

#[derive(Default)]
struct Unit<'a> {
	registration: Option<&'a Value>,
	start: Option<f64>,
	finish: Option<f64>,
	metadata: Option<f64>,
	cause: Option<&'static str>,
	sections: BTreeMap<(&'a str, &'a str), f64>,
}
pub(super) fn analyze(
	events: &[Value],
	macros: &BTreeSet<&str>,
	mut profile: Value,
	corpus: &str,
	step: &str,
) -> Result<Value> {
	let mut units = BTreeMap::<u64, Unit>::new();
	for event in events {
		let reason = string(&event["reason"])?;
		if !reason.starts_with("unit-") {
			continue;
		}
		let Some(i) = event["index"].as_u64() else { continue };
		let u = units.entry(i).or_default();
		match reason {
			"unit-registered" => u.registration = Some(event),
			"unit-started" => u.start = Some(num(&event["elapsed"])?),
			"unit-finished" => u.finish = Some(num(&event["elapsed"])?),
			"unit-rmeta-finished" => u.metadata = Some(num(&event["elapsed"])?),
			"unit-fingerprint" => {
				u.cause = match event["cause"]["fs_status"].as_str() {
					Some("stale-item") => Some("edited"),
					Some("stale-dep-fingerprint") => Some("dependency"),
					_ => None,
				}
			}
			_ => {
				if let Some(phase) = reason.strip_prefix("unit-section-") {
					u.sections
						.insert((string(&event["section"])?, phase), num(&event["elapsed"])?);
				}
			}
		}
	}
	let (last, wall) = units
		.iter()
		.filter_map(|(&i, u)| Some((i, u.finish?)))
		.max_by(|a, b| a.1.total_cmp(&b.1))
		.ok_or_else(|| Error::msg("no finished units".into()))?;
	let mut cursor = Some((last, wall));
	let mut path = BTreeMap::new();
	let missing = || Error::msg("incomplete cargo unit events".into());
	while let Some((i, until)) = cursor {
		let unit = &units[&i];
		let start = unit.start.ok_or_else(missing)?;
		if path.insert(i, until - start).is_some() {
			return Err(Error::msg("cyclic build graph".into()));
		}
		cursor = unit.registration.ok_or_else(missing)?["dependencies"]
			.as_array()
			.into_iter()
			.flatten()
			.filter_map(|d| {
				let id = d.as_u64()?;
				let dep = units.get(&id)?;
				dep.start?;
				let at = [dep.finish, dep.metadata]
					.into_iter()
					.flatten()
					.filter(|t| *t <= start)
					.max_by(f64::total_cmp)?;
				Some((id, at))
			})
			.max_by(|a, b| a.1.total_cmp(&b.1));
	}
	let profiles = profile["crates"].take();
	profile.as_object_mut().ok_or_else(missing)?.remove("crates");
	let mut compiled = vec![];
	let mut classes = BTreeMap::new();
	for (i, u) in units {
		let Some(start) = u.start else { continue };
		let end = u.finish.ok_or_else(missing)?;
		let r = u.registration.ok_or_else(missing)?;
		let kind = string(&r["target"]["kind"])?;
		let name = string(&r["target"]["name"])?;
		let pkg = string(&r["package_id"])?;
		let script = r["mode"] == "run-custom-build";
		let class = if script {
			"build script (run)"
		} else if kind == "build-script" {
			"build script (compile)"
		} else if macros.contains(pkg) {
			"proc macro"
		} else if kind != "lib" {
			"binary"
		} else if pkg.starts_with("path+") {
			"workspace lib"
		} else {
			"dependency"
		};
		let total = end - start;
		let frontend = if script {
			0.
		} else {
			u.sections
				.get(&("codegen", "started"))
				.or_else(|| u.sections.get(&("link", "started")))
				.copied()
				.unwrap_or(end)
				- start
		};
		let duration = |s| {
			u.sections.get(&(s, "finished")).copied().unwrap_or_default()
				- u.sections.get(&(s, "started")).copied().unwrap_or_default()
		};
		let codegen = duration("codegen");
		let link = duration("link");
		let other = total - frontend - codegen - link;
		let krate = name.replace('-', "_");
		let matches = array(&profiles)?
			.iter()
			.filter(|p| p["crate"] == krate && p["metadata"] == (kind == "lib"))
			.collect::<Vec<_>>();
		let stages = if let [p] = matches[..] {
			&p["stages"]
		} else {
			&Value::Null
		};
		let path = path.get(&i).copied().unwrap_or_default();
		compiled.push((start,json!({"name":name,"class":class,"cause":u.cause,"start":start,"path":path,"total":total,"frontend":frontend,"codegen":codegen,"link":link,"other":other,"stages":stages})));
		let (count, sums) = classes.entry(class).or_insert((0usize, [0.; 5]));
		*count += 1;
		for (s, v) in sums.iter_mut().zip([frontend, codegen, link, other, total]) {
			*s += v;
		}
	}
	compiled.sort_by(|a, b| a.0.total_cmp(&b.0));
	let startup = compiled.first().ok_or_else(missing)?.0;
	let mut classes = classes
		.into_iter()
		.map(|(class, (units, [frontend, codegen, link, other, total]))| {
			(
				total,
				json!({"class":class,"units":units,"frontend":frontend,"codegen":codegen,"link":link,"other":other,"total":total}),
			)
		})
		.collect::<Vec<_>>();
	classes.sort_by(|a, b| b.0.total_cmp(&a.0));
	Ok(
		json!({"corpus":corpus,"step":step,"wall":wall,"startup":startup,"classes":classes.into_iter().map(|v|v.1).collect::<Vec<_>>(),"units":compiled.into_iter().map(|v|v.1).collect::<Vec<_>>(),"profile":profile}),
	)
}

pub(super) fn render(dir: &Path, md: &mut String) -> Result<()> {
	let root = dir.join("attribution");
	if !root.exists() {
		return Ok(());
	}
	let mut dirs = crate::subdirs(&root)?;
	dirs.sort();
	let mut previous = String::new();
	for dir in dirs {
		let data: Value = read(&dir.join("summary.json"))?;
		let corpus = string(&data["corpus"])?;
		if previous != corpus {
			*md += &format!(
				"\n## Where the time goes: {corpus}\n\nNightly self-profile. Unit-seconds sum parallel work across crates.\n"
			);
			previous = corpus.into();
		}
		let step = string(&data["step"])?;
		let classes = array(&data["classes"])?;
		let total = classes.iter().map(|c| num(&c["total"])).sum::<Result<f64>>()?;
		let wall = num(&data["wall"])?;
		*md += &format!(
			"\n### {step}: {} s wall, {} unit-s\n\n| unit | count | frontend | codegen | link | other | total | share |\n| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
			secs(wall),
			secs(total)
		);
		for c in classes {
			*md += &format!("| {} | {} |", string(&c["class"])?, c["units"]);
			for field in ["frontend", "codegen", "link", "other", "total"] {
				*md += &format!(" {} |", secs(num(&c[field])?));
			}
			*md += &format!(" {:.0}% |\n", num(&c["total"])? / total * 100.);
		}
		let p = &data["profile"];
		let top = array(&p["top"])?
			.iter()
			.map(|q| Ok(format!("`{}` {} s", string(&q["label"])?, secs(num(&q["self_time"])?))))
			.collect::<Result<Vec<_>>>()?;
		*md += &format!(
			"\nMacro expansion {} s, running proc macros {} s, of {} s rustc self-time across {} invocations.\nCostliest queries: {}.\n",
			secs(num(&p["macro_expansion"])?),
			secs(num(&p["proc_macros"])?),
			secs(num(&p["self_time"])?),
			p["invocations"],
			top.join(", ")
		);
		if step.starts_with("edit-") {
			*md += &format!(
				"\n| unit | rebuilt for | critical path | expand & resolve | analysis | metadata | incremental | mono | backend | link |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n| cargo |  | {} |  |  |  |  |  |  |  |\n",
				secs(num(&data["startup"])?)
			);
			let mut carried = 0.;
			for u in array(&data["units"])? {
				let path = num(&u["path"])?;
				if u["cause"] == "dependency" {
					carried += path;
				}
				*md += &format!(
					"| {} ({}) | {} | {} |",
					string(&u["name"])?,
					string(&u["class"])?,
					u["cause"].as_str().unwrap_or("?"),
					if path > 0. { secs(path) } else { String::new() }
				);
				for field in [
					"expand",
					"analysis",
					"metadata",
					"incremental",
					"mono",
					"backend",
					"link",
				] {
					let s = &u["stages"];
					*md += &format!(
						" {} |",
						if s.is_null() {
							"?".into()
						} else {
							secs(s[field].as_f64().unwrap_or_default())
						}
					);
				}
				md.push('\n');
			}
			*md += &format!(
				"\nUnits rebuilt only because a dependency changed hold {} s of the {} s critical path ({:.0}%).\n",
				secs(carried),
				secs(wall),
				100. * carried / wall
			);
		}
	}
	Ok(())
}
