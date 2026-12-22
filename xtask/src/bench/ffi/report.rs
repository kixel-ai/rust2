use super::*;
pub(super) const LANGS: &[(&str, &str)] = &[
	("rust", "Rust"),
	("c", "C"),
	("cpp", "C++"),
	("moq-c", "moq-c"),
	("kotlin", "Kotlin"),
	("kotlin-art", "Kotlin (ART)"),
	("python", "Python"),
	("swift", "Swift"),
	("go", "Go"),
	("ts-node", "TS (Node)"),
	("ts-addon", "TS (Node-API)"),
	("ts-chromium", "TS (Chromium)"),
	("ts-firefox", "TS (Firefox)"),
];
pub(super) const CALLS: &[(&str, &str)] = &[
	("call", "`track.is_closed()`, a handle call"),
	("getter", "`demand.start()`, a u64 getter"),
	("shared:call", "the handle call on 4 threads, one shared handle"),
	("own:call", "the same, a handle per thread"),
	("shared:getter", "the u64 getter on 4 threads, one shared handle"),
	("own:getter", "the same, a handle per thread"),
	(
		"bounded:record",
		"`group.timescale()`, a record return the export proves bounded",
	),
	("bounded:borrow", "`broadcast.info()`, a borrow, so proven"),
	("bounded:handle", "`info.with_priority(1)`, a new handle, so proven"),
	("shared:record", "that record return on 4 threads, one shared handle"),
	("shared:borrow", "that borrow on 4 threads, one shared handle"),
	("own:handle", "that new handle on 4 threads, a handle per thread"),
	("record", "`track.largest()`, a record return"),
	("object", "`track.info()`, an object return"),
	("objects", "the same from 4 threads at once, Kotlin only"),
	("field", "`info.priority`, a primitive `pub` field: a leaf"),
	("write", "write 100 B `Frame` records with one timestamp per group"),
	("stamped", "the same, with a new `Timestamp` each"),
	("ready", "a 100 B frame written and read, ready"),
	("woken", "the same, read after a wake"),
	(
		"loop",
		"one managed reader and writer, including their handoff; Go writes only after the read pends",
	),
	(
		"drained",
		"Swift only: one reader on a drained executor, no writer handoff",
	),
	("payload", "`frame.payload` getter, 100 B"),
	("payload-byte", "first byte of the returned payload, 100 B"),
];
pub(super) const BUILDS: &[(&str, &str)] = &[
	(
		"export",
		"rust2-ffi's export, a release `cargo check` of moq under its driver",
	),
	("export-warm", "the same through mbx, from a store one export filled"),
	(
		"web",
		"rust2-ffi's wasm32-wasip1 export, std from the dev shell's MIR sysroot",
	),
	("web-warm", "the same through mbx, from a store one export filled"),
	("check", "moq's own release `cargo check` of the same crates"),
	(
		"generated",
		"the generated crate's release build, Kotlin and Node glue included",
	),
	("moq", "moq's own release build of the same crates"),
];
pub(super) const SIZED_CASES: &[(&str, &str, &str)] = &[
	("payload", "`frame.payload` getter by size", "call"),
	("field-copy", "Frame payload copied, disposed", "call"),
	("field-lend", "Frame payload lent, disposed", "call"),
	("field-copy-gc", "Frame payload copied, left to GC", "call"),
	("field-lend-gc", "Frame payload lent within budget, left to GC", "call"),
	(
		"ready-read",
		"Ready frame read by payload size, including reader setup and close",
		"read",
	),
];

fn formatted(x: f64) -> String {
	if x < 10. {
		return format!("{x:.1}");
	}
	grouped(x)
}
fn grouped(x: f64) -> String {
	let mut s = format!("{x:.0}");
	for i in (1..s.len()).rev().skip(2).step_by(3) {
		s.insert(i, ',')
	}
	s
}
fn table(md: &mut String, header: &[&str]) {
	*md += &format!("| {} |\n|{}\n", header.join(" | "), "---|".repeat(header.len()));
}
fn payload(n: usize) -> String {
	match n {
		1048576 => "1 MiB".into(),
		n if n >= 1024 => format!("{} KiB", n / 1024),
		_ => format!("{n} B"),
	}
}

pub(super) fn render(repo: &Repo, dir: &Path, mut md: String, full: bool) -> Result<()> {
	let raw = fs::read_to_string(dir.join("raw.tsv"))?;
	let mut sample = Sample::default();
	let mut rows = BTreeMap::new();
	for line in raw.lines() {
		let parts = line.split('\t').collect::<Vec<_>>();
		let [lang, _, case, wall, cpu, avg] = parts[..] else {
			return Err(Error::msg(format!("invalid FFI sample {line}")));
		};
		// JVM process CPU can advance in 10 ms ticks. A throughput run inside one
		// tick divides by zero, so only its wall rate and load are observable.
		let cpu = if matches!(lang, "ts-chromium" | "ts-firefox") && cpu == "NaN"
			|| matches!(lang, "kotlin" | "kotlin-art") && case.starts_with("mbps:") && cpu == "Infinity"
		{
			None
		} else {
			Some(number(cpu)?)
		};
		rows.entry((lang, case))
			.or_insert_with(Vec::new)
			.push([Some(number(wall)?), cpu, Some(number(avg)?)]);
	}
	let mut results = BTreeMap::new();
	for ((lang, case), rounds) in rows {
		let key = format!("ffi::{lang}::{case}");
		let mut values = [None; 3];
		let (names, unit) = if case.starts_with("mbps:") {
			(["wall throughput", "cpu throughput"], "MB/s")
		} else {
			(["wall time", "cpu time"], "ns")
		};
		for (i, (name, unit)) in [(names[0], unit), (names[1], unit), ("load", "jobs")]
			.into_iter()
			.enumerate()
		{
			let xs = rounds.iter().filter_map(|r| r[i]).collect::<Vec<_>>();
			if !xs.is_empty() {
				let v = median(xs);
				sample.add(&key, name, unit, v)?;
				values[i] = Some(v);
			}
		}
		results.insert((lang, case), values);
	}
	let langs = LANGS
		.iter()
		.copied()
		.filter(|(lang, _)| results.keys().any(|(l, _)| l == lang))
		.collect::<Vec<_>>();
	for (i, clock, rate) in [(1, "CPU", "MB per CPU second"), (0, "wall", "MB/s")] {
		let mut block = |title: String, header: &str, cols: &[(&str, &str)], cases: &[(String, String)]| {
			md += &format!("### {title}\n\n");
			let mut headers = vec![header];
			headers.extend(cols.iter().map(|c| c.1));
			table(&mut md, &headers);
			for (case, label) in cases {
				let cells = cols
					.iter()
					.map(|&(lang, _)| {
						if lang.starts_with("ts-")
							&& matches!(
								case.as_str(),
								"shared:call" | "own:call" | "shared:getter" | "own:getter"
							) {
							return "no: one thread".into();
						}
						let Some(values) = results.get(&(lang, case.as_str())) else {
							return String::new();
						};
						values[i].map_or_else(String::new, |v| format!("{} ({:.0})", formatted(v), values[2].unwrap()))
					})
					.collect::<Vec<_>>();
				if header != "call" || cells.iter().any(|s| !s.is_empty()) {
					md += &format!("| {label} | {} |\n", cells.join(" | "));
				}
			}
			md.push('\n');
		};
		block(
			format!("Calls (ns per call, {clock} time; load average)"),
			"call",
			&langs,
			&CALLS.iter().map(|&(c, l)| (c.into(), l.into())).collect::<Vec<_>>(),
		);
		let thru = langs
			.iter()
			.copied()
			.filter(|(l, _)| results.contains_key(&(l, "mbps:100")))
			.collect::<Vec<_>>();
		block(
			format!("Throughput ({rate}, write plus ready read; load average)"),
			"frame",
			&thru,
			&[100, 1024, 16384, 65536, 1048576].map(|n| (format!("mbps:{n}"), payload(n))),
		);
		for &(prefix, label, unit) in SIZED_CASES {
			let mut sizes = std::collections::BTreeSet::new();
			for (_, case) in results.keys() {
				if let Some(n) = case.strip_prefix(&format!("{prefix}:")) {
					sizes.insert(count(n)?);
				}
			}
			if sizes.is_empty() {
				continue;
			}
			let cases = sizes
				.into_iter()
				.map(|n| (format!("{prefix}:{n}"), payload(n)))
				.collect::<Vec<_>>();
			let columns = langs
				.iter()
				.copied()
				.filter(|(l, _)| cases.iter().any(|(c, _)| results.contains_key(&(l, c.as_str()))))
				.collect::<Vec<_>>();
			block(
				format!("{label} (ns per {unit}, {clock} time; load average)"),
				"payload",
				&columns,
				&cases,
			);
		}
	}
	if full {
		md += "### Build (median, from an emptied target)\n\n";
		table(&mut md, &["step", "wall s", "CPU s", "peak RSS", "load average"]);
		let builds = fs::read_to_string(dir.join("build.tsv"))?;
		for &(step, label) in BUILDS {
			let mut rows = vec![];
			for line in builds.lines() {
				let fields = line.split('\t').collect::<Vec<_>>();
				let [s, _, wall, cpu, rss, load] = fields[..] else {
					return Err(Error::msg(format!("invalid build row {line}")));
				};
				if s == step {
					rows.push([number(wall)?, number(cpu)?, number(rss)?, number(load)?]);
				}
			}
			if rows.is_empty() {
				return Err(Error::msg(format!("no {step} results")));
			}
			let [wall, cpu, rss, load] = [0, 1, 2, 3].map(|i| median(rows.iter().map(|r| r[i]).collect()));
			for (k, u, v) in [
				("wall", "s", wall),
				("cpu", "s", cpu),
				("rss", "bytes", rss),
				("load", "jobs", load),
			] {
				sample.add(&format!("ffi::build::{step}"), k, u, v)?;
			}
			md += &format!(
				"| {label} | {wall:.1} | {cpu:.1} | {} MiB | {load:.0} |\n",
				grouped(rss / 1048576.)
			);
		}
		sizes(repo, &mut md, &mut sample)?;
	}
	sample.publish(dir, &md)
}

fn files(paths: &[PathBuf]) -> Result<Vec<PathBuf>> {
	let mut out = vec![];
	let mut pending = paths.to_vec();
	while let Some(path) = pending.pop() {
		if path.is_dir() {
			for e in fs::read_dir(path)? {
				pending.push(e?.path());
			}
		} else if path.extension().is_none_or(|s| s != "pyc") {
			out.push(path);
		}
	}
	Ok(out)
}

// Compress each file independently, as shipped. Node supplies both codecs on every bench host.
fn compressed(paths: &[PathBuf], brotli: bool) -> Result<[u64; 3]> {
	let mut cmd = Command::new("node");
	let data = text(
		cmd.args([
			"-e",
			r#"
const z = require('node:zlib'), fs = require('node:fs');
let raw = 0, gzip = 0, br = 0;
for (const path of process.argv.slice(2)) {
 const data = fs.readFileSync(path);
 raw += data.length;
 gzip += z.gzipSync(data,{level:6}).length;
 if (process.argv[1] === 'true') br += z.brotliCompressSync(data).length;
}
console.log(JSON.stringify([raw,gzip,br]));
"#,
			&brotli.to_string(),
		])
		.args(paths),
	)?;
	serde_json::from_str(&data).map_err(|e| Error::msg(e.to_string()))
}

fn strip_wasm(bytes: &[u8]) -> Result<Vec<u8>> {
	let invalid = || Error::msg("truncated or invalid wasm".into());
	let mut out = bytes.get(..8).ok_or_else(invalid)?.to_vec();
	let mut rest = &bytes[8..];
	while let Some((&id, mut data)) = rest.split_first() {
		let mut size = 0usize;
		for shift in (0..35).step_by(7) {
			let (&b, next) = data.split_first().ok_or_else(invalid)?;
			if shift == 28 && b > 15 {
				return Err(invalid());
			}
			data = next;
			size |= usize::from(b & 127) << shift;
			if b < 128 {
				break;
			}
		}
		let next = data.get(size..).ok_or_else(invalid)?;
		if id != 0 {
			out.extend(&rest[..rest.len() - next.len()]);
		}
		rest = next;
	}
	Ok(out)
}

fn js_module(path: &Path) -> bool {
	path.extension().is_some_and(|ext| ext == "js") || path.to_string_lossy().ends_with(".d.ts")
}

pub(super) fn node_source(path: &Path) -> bool {
	js_module(path) || path.ends_with("js/runtime/std.ts")
}

fn sizes(repo: &Repo, md: &mut String, sample: &mut Sample) -> Result<()> {
	let dir = repo.root().join("ffi");
	let export = dir.join("target/export/moq");
	let web = dir.join("target/export/moq-web");
	let tmp = tempfile::tempdir()?;
	let kib = |n: u64| format!("{} KiB", grouped(n as f64 / 1024.));
	let ts = |p: &PathBuf| p.extension().is_some_and(|s| s == "ts") && !p.to_string_lossy().ends_with(".d.ts");
	*md += "\n### Size\n\n";
	table(md, &["binding", "files", "raw", "gzip", "Rust glue, raw / gzip"]);
	for (lang, bindings, glue) in [
		("C", "include/moq.h include/rust2/std.h", "src/lib.rs src/c.rs"),
		("C++", "include/moq.hpp include/moq include/rust2/std.hpp", ""),
		("Kotlin", "kotlin", "src/jni"),
		("Python", "python/moq.py", "src/python"),
		("Swift", "swift @swift/runtime/std.swift", ""),
		("Go", "go", ""),
		("Node", "node @js/runtime/std.ts", "src/node @std/relay.rs"),
		("TypeScript", "web @js/runtime/std.ts", "src/lib.rs src/c.rs src/web"),
	] {
		let root = if lang == "TypeScript" { &web } else { &export };
		let paths = |s: &str| {
			files(
				&s.split_whitespace()
					.map(|p| p.strip_prefix('@').map_or_else(|| root.join(p), |p| dir.join(p)))
					.collect::<Vec<_>>(),
			)
		};
		let mut ours = paths(bindings)?;
		ours.retain(|p| match lang {
			"Kotlin" => !p.starts_with(root.join("kotlin/rust2")),
			"Node" => node_source(p),
			"TypeScript" => ts(p),
			_ => true,
		});
		let [raw, gzip, _] = compressed(&ours, false)?;
		let key = format!("ffi::size::{lang}");
		sample.add(&key, "raw", "bytes", raw as f64)?;
		sample.add(&key, "gzip", "bytes", gzip as f64)?;
		let mut glue = paths(glue)?;
		if matches!(lang, "C" | "TypeScript") {
			glue.extend(paths(
				"@std/lib.rs @std/borrow.rs @std/lend.rs @std/refs.rs @std/thread.rs @std/future.rs",
			)?);
		}
		let cell = if glue.is_empty() {
			"none".into()
		} else {
			let [a, b, _] = compressed(&glue, false)?;
			format!("{} / {}", kib(a), kib(b))
		};
		*md += &format!("| {lang} | {} | {} | {} | {cell} |\n", ours.len(), kib(raw), kib(gzip));
	}
	md.push('\n');
	table(
		md,
		&["native library", "as built", "gzip", "stripped", "stripped, gzip"],
	);
	let suffix = std::env::consts::DLL_EXTENSION;
	let stripped = tmp.path().join("moq.wasm");
	for (label, path) in [
		(
			"`libmoq.a`, the C ABI that C, C++, Swift, and Go link",
			"target/release/libmoq.a",
		),
		(
			"`kotlin/libmoq.EXT`, the Kotlin glue alone",
			"target/kotlin/release/libmoq.EXT",
		),
		("`python/libmoq.EXT`, the CPython extension", "python/libmoq.EXT"),
		("`node/moq.node`, the Node-API addon", "node/moq.node"),
		(
			"`moq.wasm`, the wasm32 stand-in's module, with the web glue",
			"target/wasm32-wasip1/release/moq.wasm",
		),
	] {
		let wasm = path.ends_with(".wasm");
		let full = if wasm {
			web.join(path)
		} else {
			export.join(path.replace("EXT", suffix))
		};
		let copy = tmp.path().join(full.file_name().unwrap());
		if wasm {
			fs::write(&copy, strip_wasm(&fs::read(&full)?)?)?;
		} else {
			fs::copy(&full, &copy)?;
			run(Command::new("strip")
				.arg(if cfg!(target_os = "macos") { "-x" } else { "--strip-all" })
				.arg(&copy))?;
		}
		let [a, b, _] = compressed(&[full], false)?;
		let [c, d, _] = compressed(&[copy], false)?;
		*md += &format!(
			"| {} | {} | {} | {} | {} |\n",
			label.replace("EXT", suffix),
			kib(a),
			kib(b),
			kib(c),
			kib(d)
		);
	}
	md.push('\n');
	table(md, &["web binding", "raw", "gzip", "brotli"]);
	let bundle = tmp.path().join("bundle.js");
	run(command(repo, "esbuild")?
		.args([
			"target/bench-ts/export.ts",
			"--bundle",
			"--minify",
			"--format=esm",
			"--platform=browser",
			"--target=es2024",
			"--log-level=warning",
		])
		.arg(format!("--outfile={}", bundle.display())))?;
	let mut package = files(&[web.join("web")])?;
	let modules = package.iter().filter(|p| ts(p)).cloned().collect::<Vec<_>>();
	package.retain(|p| js_module(p));
	for (label, paths) in [
		("`moq.wasm`, stripped".to_owned(), vec![stripped]),
		(format!("the TypeScript, {} modules", modules.len()), modules),
		("the npm package's JavaScript and declarations".into(), package),
		("`export.ts` bundled by esbuild, minified".into(), vec![bundle]),
	] {
		let [a, b, c] = compressed(&paths, true)?;
		*md += &format!("| {label} | {} | {} | {} |\n", kib(a), kib(b), kib(c));
	}
	Ok(())
}
