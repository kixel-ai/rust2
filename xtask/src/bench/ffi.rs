//! Compile callers once. A round measures complete programs in their native runtimes.
use super::*;
use crate::{Toolchain::Stable, clear, ffi::command, run};
use std::io::Write;
use std::path::PathBuf;
mod report;

const ALL: &str = "rust c cpp moq-c kotlin python swift go ts-node ts-addon ts-chromium ts-firefox";
// Not ts-node: SwoleSim takes hours and over 12 GB to count it (bench/ffi/README.md).
const COUNT: &str = "rust c cpp moq-c python";

fn compile(repo: &Repo, task: &str, args: &[String]) -> Result<()> {
	run(command(repo, "bash")?
		.env("RUST2_STABLE_PATH", std::env::var_os("PATH").unwrap_or_default())
		.arg("../bench/ffi/compile.sh")
		.arg(task)
		.args(args))
}
fn recipe(repo: &Repo, args: &[&str]) -> Result<()> {
	crate::ffi::parse(args[0].as_ref(), args[1..].iter().map(OsString::from).collect())?.run(repo, repo.root())
}

pub(crate) fn execute(repo: &Repo, name: &std::ffi::OsStr, args: Vec<OsString>) -> Result<()> {
	let args = strings(args)?;
	let arg = args.first().map_or("", String::as_str);
	match name.to_str() {
		Some("count") => swole(repo, &args),
		Some("bench-program") => run(&mut program(repo, arg)?),
		Some("bench-rust") => rust(repo),
		Some("self-profile") => profile(repo, arg),
		Some("bench" | "bench-build") => {
			let selection = std::env::var("RUST2_COUNT_LANGS").ok();
			if name == "bench" && selection.is_some() {
				return Err(Error::msg("RUST2_COUNT_LANGS only selects counting builds".into()));
			}
			build(repo, arg, selection.as_deref())?;
			if name == "bench" {
				rounds(repo, 3, ALL, true)
			} else {
				Ok(())
			}
		}
		Some("bench-run") => rounds(repo, if args.is_empty() { 3 } else { count(arg)? }, ALL, true),
		Some("bench-android") if arg == "--prepare" && args.len() == 2 => compile(repo, "bench-android", &args[1..]),
		Some("bench-android") => {
			let n = if args.is_empty() { 3 } else { count(arg)? };
			android(repo, n, args.get(1).map(String::as_str))
		}
		Some(task) => compile(repo, task, &args),
		None => Err(Error::msg("invalid benchmark".into())),
	}
}
pub(super) fn smoke(repo: &Repo) -> Result<()> {
	recipe(repo, &["standin"])?;
	rust(repo)?;
	rounds(repo, 1, "rust", false)
}

fn swole(repo: &Repo, args: &[String]) -> Result<()> {
	let Some(mode @ ("run" | "compare" | "sim")) = args.first().map(String::as_str) else {
		return Err(Error::msg("count needs run, compare or sim".into()));
	};
	let base = args.get(1).is_some_and(|arg| !arg.starts_with('-'));
	if (mode == "compare" && !base) || (mode == "run" && base) {
		return Err(Error::msg("use count compare <base> or count run".into()));
	}
	let selection = std::env::var("RUST2_COUNT_LANGS").unwrap_or_else(|_| COUNT.into());
	let mut langs: Vec<_> = selection.split_whitespace().collect();
	for lang in &langs {
		if !matches!(
			*lang,
			"rust" | "c" | "cpp" | "moq-c" | "python" | "ts-node" | "kotlin" | "swift" | "go"
		) {
			return Err(Error::msg(format!("unknown count language {lang}")));
		}
	}
	let dir = repo.root().join("ffi");
	for arg in args {
		if matches!(arg.split('=').next(), Some("--" | "--build" | "--program")) {
			return Err(Error::msg(format!("count owns {arg}")));
		}
	}
	let mut options = args.iter().skip(if base { 2 } else { 1 });
	while let Some(flag) = options.next() {
		if matches!(flag.as_str(), "--benchmarks" | "--jobs" | "--out" | "--report") {
			let v = options
				.next()
				.ok_or_else(|| Error::msg(format!("{flag} takes a value")))?;
			if flag == "--benchmarks" {
				let names = fs::read_to_string(dir.join(v))?;
				langs.retain(|lang| {
					let key = if *lang == "ts-node" { "ts" } else { lang };
					names
						.lines()
						.any(|line| matches!(line.trim().splitn(3,"::").collect::<Vec<_>>()[..],[_,l,_] if l==key))
				});
			}
		}
	}
	if langs.is_empty() {
		return Err(Error::msg("no benchmark selected".into()));
	}
	let just = "just --justfile ../justfile ffi";
	let selection = format!("RUST2_COUNT_LANGS='{}'", langs.join(" "));
	let build = format!("{selection} {just} bench-build");
	let mut cmd = repo.command(Stable, "swole")?;
	cmd.current_dir(&dir);
	if base {
		// Each revision builds with its own root justfile and harness, including old compare bases.
		cmd.arg("sim").args(&args[1..]).arg("--build").arg(build);
	} else {
		run(repo.command(Stable, "sh")?.current_dir(&dir).args(["-c", &build]))?;
		// xtask and CPython read their whole environment, which SwoleSim then hashes into each
		// metric's name. `nix develop` and CI set some of it afresh, such as TMPDIR, so launch
		// with only what the programs need, or every run would start a new series.
		cmd.env_clear();
		for name in ["HOME", "KOTLINX_COROUTINES", "PATH", "RUST2_STD", "RUST2_TOOLCHAIN"] {
			if let Some(value) = std::env::var_os(name) {
				cmd.env(name, value);
			}
		}
		cmd.arg("sim").args(&args[1..]);
	}
	cmd.env("RUST2_COUNT", "1");
	for lang in langs {
		// The xtask that `bench-build` just built, since SwoleSim can't run the cargo and mbx
		// that `just` calls first.
		cmd.arg("--program").arg(format!(
			"cd .. && exec target/xtask/debug/xtask ffi bench-program {lang}"
		));
	}
	run(&mut cmd)
}

fn rust(repo: &Repo) -> Result<()> {
	let root = repo.root();
	let ffi = root.join("ffi");
	let dir = ffi.join("target/bench-rust");
	clear(&dir)?;
	fs::create_dir_all(&dir)?;
	let lock = json(&fs::read("flake.lock")?)?;
	let nodes = &lock["nodes"];
	let pin = &nodes[nodes["root"]["inputs"]["swole"]
		.as_str()
		.ok_or_else(|| Error::msg("no swole input".into()))?]["locked"];
	let field = |k: &str| {
		pin[k]
			.as_str()
			.ok_or_else(|| Error::msg(format!("swole pin lacks {k}")))
	};
	let hash = field("narHash")?
		.replace('+', "%2B")
		.replace('/', "%2F")
		.replace('=', "%3D");
	let url = format!(
		"github:{}/{}/{}?narHash={hash}",
		field("owner")?,
		field("repo")?,
		field("rev")?
	);
	let fetched = json(&crate::project::output(
		command(repo, "nix")?.args(["flake", "prefetch", "--json", &url]),
	)?)?;
	let path = fetched["storePath"]
		.as_str()
		.ok_or_else(|| Error::msg("missing swole storePath".into()))?;
	let manifest = format!(
		r#"[package]
name = "bench"
version = "0.0.0"
edition = "2024"
publish = false
[[bin]]
name = "bench"
path = {:?}
[dependencies]
libc = "0.2"
moq = {{ package = "moq-ffi", path = {:?} }}
swole = {{ path = "{path}/crates/swole" }}
[workspace]
"#,
		ffi.join("moq/bench/export.rs"),
		ffi.join(".work/moq-ffi")
	);
	fs::write(dir.join("Cargo.toml"), manifest)?;
	fs::copy(ffi.join(".work/moq-ffi/Cargo.lock"), dir.join("Cargo.lock"))?;
	run(command(repo, "cargo")?
		.args([
			"rustc",
			"--quiet",
			"--release",
			"--manifest-path",
			"target/bench-rust/Cargo.toml",
			"--",
		])
		.arg(format!("--remap-path-prefix={}/=", root.display())))
}

fn build(repo: &Repo, checkout: &str, selection: Option<&str>) -> Result<()> {
	let langs = selection.unwrap_or(ALL).split_whitespace().collect::<Vec<_>>();
	if langs.is_empty() {
		return Err(Error::msg("no benchmark languages".into()));
	}
	if langs.contains(&"moq-c") {
		env("LIBCLANG_PATH")?;
	}
	let needs = |set: &str| set.split_whitespace().any(|lang| langs.contains(&lang));
	let mut export = vec!["moq-export", checkout];
	for (group, feature) in [
		("python", "python"),
		("c cpp swift go", "c"),
		("kotlin", "kotlin"),
		("ts-addon", "node"),
	] {
		if needs(group) {
			export.push(feature);
		}
	}
	if needs("ts-addon") {
		crate::ffi::benchmark_export(repo, checkout, &export[2..])?;
	} else if export.len() > 2 {
		recipe(repo, &export)?;
	} else if needs("rust") {
		recipe(repo, &["standin", checkout])?;
	} else if needs("moq-c") && checkout.is_empty() {
		recipe(repo, &["moq-pin"])?;
	}
	if needs("ts-node ts-chromium ts-firefox") {
		compile(repo, "web", &[checkout.into()])?;
		run(command(repo, "cargo")?.args([
			"build",
			"--locked",
			"--quiet",
			"--release",
			"--manifest-path",
			"target/export/moq-web/Cargo.toml",
			"--target",
			"wasm32-wasip1",
			"--features",
			"web",
		]))?;
		compile(repo, "ts-program", &[])?;
	}
	if needs("ts-addon") {
		compile(repo, "node-bench", &[])?;
	}
	let mut hooks = vec![];
	for (group, lib) in [
		("c cpp moq-c swift go", "static"),
		("kotlin python", "shared"),
		("ts-node", "addon"),
	] {
		if needs(group) {
			hooks.push(lib.to_owned());
		}
	}
	if !hooks.is_empty() {
		compile(repo, "hooks", &hooks)?;
	}
	let dir = repo.root().join("ffi");
	let hooks = dir.join("target/hooks");
	for lang in langs {
		match lang {
			"rust" => rust(repo)?,
			"swift" => recipe(repo, &["bench-swift"])?,
			"go" => {
				recipe(repo, &["bench-go"])?;
				run(command(repo, "go")?
					.current_dir(dir.join("target/bench-go"))
					.env("CGO_CPPFLAGS", format!("-I{}", hooks.display()))
					.env("CGO_LDFLAGS", hooks.join("libhooks.a"))
					.env("GOFLAGS", "-buildvcs=false")
					.args(["build", "-o", "bench", "."]))?;
			}
			"kotlin" => {
				clear(&dir.join("target/bench-kt"))?;
				run(command(repo, "kotlinc")?.env("JAVA_OPTS", "-Xmx2g -Xms128M").args([
					"-Werror",
					"-cp",
					&env("KOTLINX_COROUTINES")?,
					"target/export/moq/kotlin",
					"moq/bench/export.kt",
					"-d",
					"target/bench-kt",
				]))?;
			}
			"c" | "cpp" | "moq-c" => {
				let mut include = dir.join("target/export/moq/include");
				let mut lib = dir.join("target/export/moq/target/release/libmoq.a");
				if lang == "moq-c" {
					let src = dir.join(if checkout.is_empty() {
						"../.work/moq/ffi"
					} else {
						checkout
					});
					let messages = text(command(repo, "cargo")?.current_dir(&src).args([
						"build",
						"--locked",
						"--quiet",
						"--release",
						"--package",
						"libmoq",
						"--message-format=json",
					]))?;
					let mut found = None;
					for line in messages.lines() {
						let msg = json(line.as_bytes())?;
						if msg["reason"] == "build-script-executed"
							&& msg["package_id"].as_str().is_some_and(|s| s.contains("libmoq#"))
						{
							found = msg["out_dir"].as_str().map(PathBuf::from);
						}
					}
					include = found
						.ok_or_else(|| Error::msg("missing libmoq header directory".into()))?
						.join("include");
					lib = src.join("target/release/libmoq.a");
				}
				let (compiler, std, source, dest) = match lang {
					"cpp" => ("c++", "-std=c++23", "export.cpp", "bench-export-cpp"),
					"c" => ("cc", "-std=c11", "export.c", "bench-export"),
					_ => ("cc", "-std=c11", "moq-c.c", "bench-moq-c"),
				};
				run(command(repo, compiler)?
					.args(["-O2", std, "-Wall", "-Wextra", "-Werror", "-I"])
					.arg(include)
					.arg("-I")
					.arg(&hooks)
					.arg(format!("moq/bench/{source}"))
					.arg(lib)
					.arg(hooks.join("libhooks.a"))
					.args(["-lpthread", "-ldl", "-lm", "-o"])
					.arg(format!("target/{dest}")))?;
			}
			"python" | "ts-node" | "ts-chromium" | "ts-firefox" | "ts-addon" => (),
			_ => return Err(Error::msg(format!("unknown language {lang}"))),
		}
	}
	Ok(())
}

fn env(key: &str) -> Result<String> {
	std::env::var(key).map_err(|_| Error::msg(format!("missing {key}")))
}

fn program(repo: &Repo, lang: &str) -> Result<Command> {
	let hooks = repo.root().join("ffi/target/hooks");
	let wasm = "target/export/moq-web/target/wasm32-wasip1/release/moq.wasm";
	let mut cmd = command(
		repo,
		match lang {
			"rust" => "target/bench-rust/target/release/bench",
			"c" => "target/bench-export",
			"cpp" => "target/bench-export-cpp",
			"moq-c" => "target/bench-moq-c",
			"kotlin" => "kotlin",
			"python" => "python3",
			"swift" => "target/bench-export-swift",
			"go" => "target/bench-go/bench",
			"ts-node" | "ts-addon" => "node",
			"ts-chromium" | "ts-firefox" => "bun",
			_ => return Err(Error::msg(format!("unknown language {lang}"))),
		},
	)?;
	match lang {
		"kotlin" => {
			cmd.arg(format!(
				"-Djava.library.path=target/export/moq/target/kotlin/release:{}",
				hooks.display()
			))
			.arg("-cp")
			.arg(format!("target/bench-kt:{}", env("KOTLINX_COROUTINES")?))
			.arg("ExportKt");
		}
		"python" => {
			// A bytecode cache would make a build's first count differ from its later ones.
			cmd.env("PYTHONPATH", "target/export/moq/python")
				.env("PYTHONDONTWRITEBYTECODE", "1")
				.args(["-P", "moq/bench/export.py"])
				.arg(hooks.join("libhooks.so"));
		}
		"ts-node" => {
			if std::env::var_os("RUST2_COUNT").is_some() {
				cmd.args([
					"--expose-gc",
					"--predictable",
					"--predictable-gc-schedule",
					"--single-threaded",
					"--wasm-sync-tier-up",
				]);
			}
			cmd.args(["target/bench-ts/export.ts", wasm])
				.arg(hooks.join("hooks.node"));
		}
		"ts-addon" => {
			cmd.arg("target/bench-node/main.ts");
		}
		"ts-chromium" | "ts-firefox" => {
			let engine = &lang[3..];
			cmd.args(["target/bench-ts/browser.ts", engine, wasm])
				.arg(format!("target/bench-browser/{engine}"));
		}
		_ => (),
	}
	Ok(cmd)
}

fn cases(file: &mut fs::File, lang: &str, r: usize, expected: Option<&[&str]>, cmd: &mut Command) -> Result<()> {
	let before = load()?;
	let output = text(cmd)?;
	let avg = f64::midpoint(before, load()?);
	if output.is_empty() {
		return Err(Error::msg(format!("{lang}: no results")));
	}
	if let Some(expected) = expected {
		let mut actual = output
			.lines()
			.filter_map(|line| line.split('\t').next())
			.collect::<Vec<_>>();
		actual.sort_unstable();
		let mut expected = expected.to_vec();
		expected.sort_unstable();
		if actual != expected {
			return Err(Error::msg(format!(
				"{lang}: expected cases {expected:?}, got {actual:?}"
			)));
		}
	}
	for line in output.lines() {
		if line.split('\t').count() != 3 {
			return Err(Error::msg(format!("{lang}: unexpected line {line}")));
		}
		writeln!(file, "{lang}\t{r}\t{line}\t{avg}")?;
	}
	Ok(())
}

fn rounds(repo: &Repo, n: usize, langs: &str, full: bool) -> Result<()> {
	let dir = repo.root().join(if full {
		"ffi/target/bench"
	} else {
		"ffi/target/bench-smoke"
	});
	fs::create_dir_all(&dir)?;
	let mut raw = fs::File::create(dir.join("raw.tsv"))?;
	let mut builds = fs::File::create(dir.join("build.tsv"))?;
	let exporter = full.then(|| crate::ffi::build_exporter(repo, true)).transpose()?;
	for round in 1..=n {
		if let Some(exporter) = &exporter {
			measure_builds(repo, exporter, &dir, &mut builds, round)?;
		}
		for lang in langs.split_whitespace() {
			cases(&mut raw, lang, round, None, &mut program(repo, lang)?)?;
		}
	}
	report::render(repo, &dir, String::new(), full)
}

fn android(repo: &Repo, n: usize, source: Option<&str>) -> Result<()> {
	let adb = PathBuf::from(env("ANDROID_HOME")?).join("platform-tools/adb");
	let shell = |s: &str| text(command(repo, &adb)?.args(["shell", s])).map(|s| s.trim().to_owned());
	let abi = shell("getprop ro.product.cpu.abi")?;
	match abi.as_str() {
		"arm64-v8a" | "x86_64" => (),
		_ => return Err(Error::msg(format!("unsupported Android ABI {abi}"))),
	}
	match source {
		Some("--reuse") => (),
		Some(flag) if flag.starts_with('-') => return Err(Error::msg(format!("unknown bench-android flag {flag}"))),
		Some(checkout) => compile(repo, "bench-android", &[abi.clone(), checkout.into()])?,
		None => compile(repo, "bench-android", std::slice::from_ref(&abi))?,
	}
	let bundle = repo.root().join("ffi/target/bench-android");
	let bundled_abi = fs::read_to_string(bundle.join("abi"))?;
	if bundled_abi.trim() != abi {
		return Err(Error::msg(format!("Android benchmark bundle ABI does not match {abi}")));
	}
	run(command(repo, "sha256sum")?
		.current_dir(&bundle)
		.args(["-c", "checksums"]))?;
	let device = "/data/local/tmp/rust2-bench";
	run(command(repo, &adb)?.args(["shell", &format!("rm -rf {device} && mkdir -p {device}/dalvik-cache")]))?;
	run(command(repo, &adb)?.args([
		"push",
		"--sync",
		&bundle.join("dex/classes.dex").to_string_lossy(),
		&bundle.join(format!("lib/{abi}/libmoq.so")).to_string_lossy(),
		device,
	]))?;
	let sdk = shell("getprop ro.build.version.sdk")?;
	let dir = repo.root().join(format!("ffi/target/bench-android-api{sdk}"));
	clear(&dir)?;
	fs::create_dir_all(&dir)?;
	let mut md = String::from("## Kotlin on HotSpot and ART\n\n");
	md += &format!(
		"ART: Android {} (API {}), {}, {} cores.\n\n",
		shell("getprop ro.build.version.release")?,
		shell("getprop ro.build.version.sdk")?,
		shell("getprop ro.product.cpu.abi")?,
		shell("grep -c ^processor /proc/cpuinfo")?
	);
	let mut raw = fs::File::create(dir.join("raw.tsv"))?;
	let expected = [
		"call",
		"getter",
		"shared:call",
		"own:call",
		"shared:getter",
		"own:getter",
		"record",
		"object",
		"objects",
		"field",
		"write",
		"stamped",
		"ready",
		"woken",
		"loop",
		"mbps:100",
		"mbps:1024",
		"mbps:16384",
		"mbps:65536",
		"mbps:1048576",
		"payload-byte",
	];
	for round in 1..=n {
		cases(
			&mut raw,
			"kotlin",
			round,
			Some(&expected),
			command(repo, "java")?.args([
				"-Djava.library.path=target/export/moq/target/android-host/release",
				"-cp",
				&format!("target/bench-android/bench.jar:{}", env("KOTLINX_COROUTINES")?),
				"ExportKt",
			]),
		)?;
		cases(
			&mut raw,
			"kotlin-art",
			round,
			Some(&expected),
			command(repo, &adb)?.args([
				"shell",
				&format!(
					"ANDROID_DATA={device} dalvikvm -Xusejit:true -Djava.library.path={device} -cp {device}/classes.dex ExportKt"
				),
			]),
		)?;
	}
	report::render(repo, &dir, md, false)
}

fn measure_builds(
	repo: &Repo,
	exporter: &crate::driver::Driver<'_>,
	dir: &Path,
	file: &mut fs::File,
	round: usize,
) -> Result<()> {
	let scratch = dir.join("scratch");
	let target = scratch.join("target");
	let wipe = || -> Result<()> {
		if scratch.exists() {
			run(command(repo, "chmod")?.args(["-R", "u+w"]).arg(&scratch))?;
			clear(&scratch)?;
		}
		Ok(())
	};
	wipe()?;
	let mut measure = |step: Option<&str>, cache: Option<&str>, cmd: &mut Command| -> Result<()> {
		clear(&target)?;
		cmd.env("CARGO_TARGET_DIR", &target);
		if let Some(store) = cache {
			cmd.env("MBX_REMOTE_MODE", "write-only")
				.env("MBX_REMOTE_TRUST_WRITES", "false")
				.env("MBX_CACHE_DIR", scratch.join(store));
		} else {
			uncached(cmd)?;
		}
		let t = timed(cmd)?;
		if let Some(step) = step {
			writeln!(
				file,
				"{step}\t{round}\t{:.3}\t{:.3}\t{}\t{}",
				t.wall, t.cpu, t.rss, t.load
			)?;
		}
		Ok(())
	};
	for (name, warm, store, suffix) in [
		("export", "export-warm", "mbx-native", ""),
		("web", "web-warm", "mbx-web", "-web"),
	] {
		let out = scratch.join(format!("moq{suffix}"));
		for (step, cache) in [(Some(name), None), (None, Some(store)), (Some(warm), Some(store))] {
			clear(&out)?;
			let mut cmd = exporter.command()?;
			cmd.current_dir(repo.root().join("ffi"))
				.env("RUST2_STD", repo.root().join("ffi/std"));
			cmd.arg("--manifest-path")
				.arg(format!(".work/moq-ffi{suffix}/Cargo.toml"))
				.arg("--out")
				.arg(&out);
			if !suffix.is_empty() {
				cmd.args(["--target", "wasm32-wasip1"]);
			}
			measure(step, cache, &mut cmd)?;
		}
	}
	for (step, verb) in [("check", "check"), ("generated", "build"), ("moq", "build")] {
		let mut cmd = command(repo, "cargo")?;
		cmd.arg(verb).args(["--quiet", "--release"]);
		if step == "generated" {
			cmd.args(["--locked", "--features", "kotlin,node", "--manifest-path"])
				.arg(scratch.join("moq/Cargo.toml"));
		} else {
			cmd.args(["--lib", "--manifest-path", ".work/moq-ffi/Cargo.toml"]);
		}
		measure(Some(step), None, &mut cmd)?;
	}
	wipe()
}

fn profile(repo: &Repo, checkout: &str) -> Result<()> {
	recipe(repo, &["standin", checkout])?;
	recipe(repo, &["standin", checkout, "web"])?;
	let exporter = crate::ffi::build_exporter(repo, true)?;
	let dir = repo.root().join("ffi/target/self-profile");
	clear(&dir)?;
	for (name, manifest, flags) in [
		(
			"api",
			"fixtures/api/Cargo.toml",
			&["--", "--profile", "dev", "--features", "doubled"][..],
		),
		("moq", ".work/moq-ffi/Cargo.toml", &[]),
		(
			"moq-web",
			".work/moq-ffi-web/Cargo.toml",
			&["--target", "wasm32-wasip1"],
		),
	] {
		let dest = dir.join(name);
		let profile = dest.join("profile");
		fs::create_dir_all(&profile)?;
		let mut cmd = exporter.command()?;
		cmd.current_dir(repo.root().join("ffi"))
			.env("RUST2_STD", repo.root().join("ffi/std"));
		uncached(&mut cmd)?;
		let t = timed(
			cmd.env("CARGO_TARGET_DIR", dest.join("target"))
				.env("RUSTFLAGS", format!("-Zself-profile={}", profile.display()))
				.arg("--out")
				.arg(dest.join("out"))
				.args(["--manifest-path", manifest])
				.args(flags),
		)?;
		fs::write(
			dest.join("measure.tsv"),
			format!("{:.3}\t{:.3}\t{}\n", t.wall, t.cpu, t.rss),
		)?;
	}
	let md = text(
		command(repo, "nix")?
			.args([
				"shell",
				"nixpkgs#measureme",
				"--command",
				"python3",
				"-I",
				"../bench/ffi/self_profile.py",
			])
			.arg(&dir)
			.args(["api", "moq", "moq-web"]),
	)?;
	fs::write(dir.join("report.md"), &md)?;
	print!("{md}");
	Ok(())
}

#[cfg(test)]
mod test;
